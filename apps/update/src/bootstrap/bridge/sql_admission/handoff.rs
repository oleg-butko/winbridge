//! Same live startup actor owns one Handoff attempt, control listener and lease.
use super::*;
use crate::journal::{BridgeHandoffAttempt, BridgeHandoffCommit, BridgeHandoffSpec};

pub(super) struct OriginalFreshHandoff {
    spec: BridgeHandoffSpec,
    attempt: Option<BridgeHandoffAttempt>,
    commit: Option<Box<BridgeHandoffCommit>>,
    control_listener: Option<ipc::Listener>,
    issued: bool,
}
impl OriginalFreshHandoff {
    pub(super) fn control_listener_if_bound(&mut self) -> Option<&mut ipc::Listener> {
        self.control_listener.as_mut()
    }
    pub(super) fn known_commit(&self) -> Result<&BridgeHandoffCommit> {
        self.commit
            .as_deref()
            .ok_or("Original Handoff COMMIT missing".into())
    }
    pub(super) fn control_listener(&mut self) -> Result<&mut ipc::Listener> {
        self.control_listener
            .as_mut()
            .ok_or("Original control listener missing".into())
    }
    pub(super) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"requestId":self.spec.binding.request_id,"issued":self.issued,
            "sqlIssued":self.attempt.as_ref().is_some_and(|a|a.issued()),"knownCommit":self.commit.is_some(),
            "controlEndpointBound":self.control_listener.is_some(),"effectsAuthorized":false})
    }
}
impl FreshBridgeAdmission {
    fn original_handoff_spec(
        &mut self,
        binding: &UpdaterBridgeHandoffBinding,
    ) -> Result<BridgeHandoffSpec> {
        let ready = self.current_ready()?;
        let e = self.original.bootstrap();
        super::super::validate_bridge_handoff_binding(
            e,
            &ready.creation,
            &ready,
            binding,
            super::super::launch::clock()?,
        )?;
        let runtime = self.original.runtime_directory();
        let supervisor = SupervisorSpec {
            launch_id: e.launch_id.clone(),
            update_id: ready.update_id.clone(),
            parent: e.worker.process.clone(),
            parent_owner_id: e.keeper_owner_id.clone(),
            parent_epoch: e.keeper_owner_epoch,
            token_sha256: e.token_sha256.clone(),
            config_path: runtime
                .join("winbridge-update.local.json")
                .to_string_lossy()
                .into_owned(),
            config_sha256: e.updater_config.sha256.clone(),
            runtime_directory: runtime.to_string_lossy().into_owned(),
            image_path: runtime
                .join("update-bridge")
                .join(&e.session_id)
                .join("supervisor/winbridge-update.exe")
                .to_string_lossy()
                .into_owned(),
            image_sha256: e.image.sha256.clone(),
            image_identity: e.image.file_identity.clone(),
            excluded_domain: Some(e.excluded_job.clone()),
            endpoint: ipc::endpoint(
                &runtime.join("update-state"),
                &updater_bridge_control_endpoint_id(binding)?,
            )
            .map_err(|e| e.to_string())?,
            accepted_at_ms: e.prepared_at_ms,
            startup_deadline_at_ms: Some(e.startup_deadline_at_ms),
            worker: Some(e.worker.clone()),
        };
        Ok(BridgeHandoffSpec {
            binding: binding.clone(),
            ready,
            supervisor,
        })
    }
    fn issue_original_handoff(&mut self, binding: &UpdaterBridgeHandoffBinding) -> Result<()> {
        self.require_no_abort()?;
        need(
            self.handoff.is_none(),
            "Original Handoff already attempted; Observe, never reissue",
        )?;
        need(
            self.ready_reply_sent,
            "Original Ready response must precede Handoff",
        )?;
        let spec = self.original_handoff_spec(binding)?;
        self.handoff = Some(OriginalFreshHandoff {
            spec,
            attempt: None,
            commit: None,
            control_listener: None,
            issued: true,
        });
        let pending = self.handoff.as_mut().unwrap();
        // Persist the attempt on self before binding or any SQL. No await below.
        pending.control_listener = Some(
            ipc::Listener::bind(&pending.spec.supervisor.endpoint).map_err(|e| e.to_string())?,
        );
        self.original.require_authorized_current()?;
        let journal = self
            .journal
            .as_mut()
            .ok_or("Original Handoff journal missing")?;
        let owner = self
            .owner
            .as_ref()
            .ok_or("Original Handoff owner missing")?;
        pending.attempt = Some(
            journal
                .begin_bridge_handoff(
                    owner,
                    self.commit
                        .as_ref()
                        .ok_or("Original admission COMMIT missing")?,
                    pending.spec.clone(),
                )
                .map_err(|e| e.to_string())?,
        );
        let committed = journal
            .commit_bridge_handoff(owner, pending.attempt.as_mut().unwrap())
            .map_err(|e| e.to_string())?;
        pending.commit = Some(Box::new(committed));
        Ok(())
    }
    pub(super) fn observe_original_handoff(
        &mut self,
        binding: &UpdaterBridgeHandoffBinding,
    ) -> Result<Option<UpdaterBridgeHandoffReceipt>> {
        let Some(pending) = self.handoff.as_mut() else {
            return Ok(None);
        };
        need(
            pending.spec.binding == *binding,
            "Observation changed original Handoff nonce/Ready/keeper",
        )?;
        if let Some(attempt) = pending.attempt.as_ref().filter(|a| a.issued()) {
            let observed = self
                .journal
                .as_mut()
                .ok_or("Original Handoff journal missing")?
                .observe_bridge_handoff(
                    self.owner
                        .as_ref()
                        .ok_or("Original Handoff owner missing")?,
                    attempt,
                )
                .map_err(|e| e.to_string())?;
            match observed {
                Some(observed) => pending.commit = Some(Box::new(observed)),
                None if pending.commit.is_some() => {
                    return Err(
                        "Original Handoff receipt is no longer observed; no cached grant".into(),
                    )
                }
                None => {}
            }
        }
        Ok(pending.commit.as_ref().map(|c| c.receipt().clone()))
    }
    /// Late Observe can confirm the same timely issued attempt. It cannot bind
    /// a new control pipe, issue SQL, renew startup or reconstruct from rows.
    pub async fn serve_handoff_once(&mut self) -> Result<()> {
        let result = async {
            let late = self.handoff.is_some();
            if !late {
                self.current_ready()?;
            }
            let budget = if late {
                ipc::TIMEOUT
            } else {
                self.original.remaining_startup()?
            };
            let (stream, pid) = tokio::time::timeout(
                budget,
                self.handoff_listener
                    .as_mut()
                    .ok_or("Original Handoff listener missing")?
                    .accept(),
            )
            .await
            .map_err(|_| "Original Handoff accept timeout; retain same attempt")?
            .map_err(|e| e.to_string())?;
            self.handle_handoff_stream(stream, pid).await
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|e: &String| e.chars().take(1000).collect());
        result
    }
    pub(super) async fn handle_handoff_stream(
        &mut self,
        mut stream: ipc::Stream,
        pid: u32,
    ) -> Result<()> {
        let late = self.handoff.is_some();
        if !late {
            self.current_ready()?;
        }
        let budget = if late {
            ipc::TIMEOUT
        } else {
            self.original.remaining_startup()?
        };
        if late {
            self.original.require_handoff_observation_scope(pid)?;
        } else {
            self.original.require_actual_worker_peer(pid)?;
        }
        let q: UpdaterBridgeHandoffRequest = tokio::time::timeout(budget, ipc::read(&mut stream))
            .await
            .map_err(|_| "Original Handoff read timeout")?
            .map_err(|e| e.to_string())?;
        need(
            q.bridge_handoff_version == UPDATER_BRIDGE_HANDOFF_CONTRACT,
            "Handoff contract rejected; no fallback",
        )?;
        self.original.require_handoff_observation_scope(pid)?;
        match q.command {
            UpdaterBridgeHandoffCommand::Commit => self.issue_original_handoff(&q.binding)?,
            UpdaterBridgeHandoffCommand::Observe => {}
        }
        let result = match self.observe_original_handoff(&q.binding)? {
            Some(receipt) => UpdaterBridgeHandoffResult::Committed {
                receipt: Box::new(receipt),
            },
            None => UpdaterBridgeHandoffResult::Pending {},
        };
        self.original.require_handoff_observation_scope(pid)?;
        let response = UpdaterBridgeHandoffResponse {
            bridge_handoff_version: UPDATER_BRIDGE_HANDOFF_CONTRACT,
            request_id: Some(q.binding.request_id),
            result,
        };
        tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut stream, &response))
            .await
            .map_err(|_| "Original Handoff ACK unknown; retain commit/lease")?
            .map_err(|e| e.to_string())?;
        self.handoff_reply_sent |= matches!(
            response.result,
            UpdaterBridgeHandoffResult::Committed { .. }
        );
        Ok(())
    }
}
