//! Same owner/actor handles the actual original worker, never a cold receipt.
use super::*;
use crate::journal::{BridgeActionReservation, BridgeBaselineExecution};

/// Only the actual peer handler below can construct this proof. A wire reply,
/// saved receipt or caller-supplied PID cannot mint a core callback capability.
pub(crate) struct OriginalBridgeControlApproval {
    receipt: UpdaterBridgeActionApproval,
}
impl OriginalBridgeControlApproval {
    pub(crate) fn into_receipt(self) -> UpdaterBridgeActionApproval {
        self.receipt
    }
}
pub(super) struct FreshAction {
    reservation: BridgeActionReservation,
    execution: Option<BridgeBaselineExecution>,
}
impl FreshAction {
    pub(super) fn require_abort_before_source(&self) -> Result<()> {
        // Exhaustive typed family: adding an effectful driver must add its real
        // physical cleanup, not inherit the baseline's synchronous read proof.
        match self.reservation.wire_binding().family {
            UpdaterBridgeActionFamily::RuntimeBaseline => Ok(()),
        }
    }
    pub(super) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"actionId":self.reservation.binding().action_id,
            "proposalIssued":self.reservation.issued(),"baselineApprovalHeld":self.execution.is_some(),
            "captureIssued":self.execution.as_ref().is_some_and(|e|e.capture_issued()),
            "captureFailure":self.execution.as_ref().and_then(|e|e.capture_failure()),
            "baselineKnown":self.execution.as_ref().is_some_and(|e|e.complete_known()),
            "ordinaryEffectsAuthorized":false})
    }
}
impl FreshBridgeAdmission {
    pub fn control_observation(&mut self) -> Result<UpdaterBridgeControlResult> {
        self.control_handoff()?;
        self.control_result()
    }
    pub fn baseline_capture_issued(&self) -> bool {
        self.action
            .as_ref()
            .and_then(|p| p.execution.as_ref())
            .is_some_and(|e| e.capture_issued())
    }
    pub(in crate::bootstrap) fn baseline_capture_pending(&self) -> bool {
        if self.abort_pending() {
            return false;
        }
        self.action
            .as_ref()
            .and_then(|p| p.execution.as_ref())
            .is_some_and(|e| !e.capture_issued())
    }
    fn control_handoff(&mut self) -> Result<UpdaterBridgeHandoffReceipt> {
        need(
            self.handoff_reply_sent,
            "Original Handoff reply must precede control",
        )?;
        let binding = self
            .handoff
            .as_ref()
            .ok_or("Original Handoff missing")?
            .known_commit()?
            .receipt()
            .binding
            .clone();
        self.observe_original_handoff(&binding)?
            .ok_or("Original Handoff not observed".into())
    }
    fn prepare_first_action(&mut self) -> Result<()> {
        if self.action.is_some() {
            return Ok(());
        }
        let handoff = self.control_handoff()?;
        let input = updater_bridge_baseline_input_sha256(&handoff.ready.request)?;
        let reservation = self
            .journal
            .as_mut()
            .ok_or("Original control journal missing")?
            .reserve_bridge_baseline_action(
                self.owner
                    .as_ref()
                    .ok_or("Original control owner missing")?,
                self.handoff.as_ref().unwrap().known_commit()?,
                &input,
            )
            .map_err(|e| e.to_string())?;
        self.action = Some(FreshAction {
            reservation,
            execution: None,
        });
        self.journal
            .as_mut()
            .unwrap()
            .issue_bridge_baseline_action(
                self.owner.as_ref().unwrap(),
                &mut self.action.as_mut().unwrap().reservation,
            )
            .map_err(|e| e.to_string())
    }
    fn control_result(&mut self) -> Result<UpdaterBridgeControlResult> {
        let pending = self
            .action
            .as_mut()
            .ok_or("Original control action missing")?;
        need(
            pending.reservation.issued(),
            "Original proposal unconfirmed; retain reservation",
        )?;
        match pending.execution.as_mut() {
            None => Ok(UpdaterBridgeControlResult::Proposed {
                action: Box::new(pending.reservation.wire_binding()),
            }),
            Some(execution) => self
                .journal
                .as_mut()
                .ok_or("Original control journal missing")?
                .original_bridge_baseline_control_observation(&pending.reservation, execution)
                .map_err(|e| e.to_string()),
        }
    }
    fn handle_control(
        &mut self,
        q: &UpdaterBridgeControlRequest,
        pid: u32,
    ) -> Result<UpdaterBridgeControlResult> {
        self.require_no_abort()?;
        self.original.require_handoff_observation_scope(pid)?;
        let handoff = self.control_handoff()?;
        need(
            q.bridge_control_version == UPDATER_BRIDGE_CONTROL_CONTRACT
                && q.handoff == handoff.binding
                && hash(&q.token, 64)
                && crate::sha256(q.token.as_bytes()) == self.original.bootstrap().token_sha256,
            "Control contract/original Handoff/token rejected; no fallback",
        )?;
        match &q.command {
            UpdaterBridgeControlCommand::Propose {} => self.prepare_first_action()?,
            UpdaterBridgeControlCommand::Approve {
                action,
                loaded_worker,
            } => {
                super::super::control::validate_bridge_action(&handoff, action)?;
                super::super::control::validate_bridge_loaded_worker(&handoff, loaded_worker)?;
                let pending = self.action.as_mut().ok_or("Unproposed approval refused")?;
                need(
                    pending.reservation.issued() && pending.reservation.wire_binding() == **action,
                    "Approval changed the original proposed action",
                )?;
                if let Some(execution) = &pending.execution {
                    need(
                        execution.approval().loaded_worker == **loaded_worker,
                        "Original worker approval changed its loaded identity",
                    )?;
                } else {
                    self.original.require_handoff_observation_scope(pid)?;
                    let at = super::super::launch::clock()?;
                    need(
                        at >= handoff.committed_at_ms,
                        "Approval clock precedes original Handoff",
                    )?;
                    let verified = OriginalBridgeControlApproval {
                        receipt: UpdaterBridgeActionApproval {
                            action: (**action).clone(),
                            loaded_worker: (**loaded_worker).clone(),
                            approved_at_ms: at,
                        },
                    };
                    let execution = self
                        .journal
                        .as_mut()
                        .ok_or("Original control journal missing")?
                        .authorize_original_bridge_baseline(
                            self.owner
                                .as_ref()
                                .ok_or("Original control owner missing")?,
                            &mut pending.reservation,
                            verified,
                        )
                        .map_err(|e| e.to_string())?;
                    // Before any response/await: lost ACK keeps the same live
                    // callback capability, not a new grant from cached data.
                    pending.execution = Some(execution);
                }
            }
            UpdaterBridgeControlCommand::Observe { action } => {
                super::super::control::validate_bridge_action(&handoff, action)?;
                need(
                    self.action
                        .as_ref()
                        .is_some_and(|pending| pending.reservation.wire_binding() == **action),
                    "Observation cannot reconstruct a control action",
                )?;
            }
        }
        self.original.require_handoff_observation_scope(pid)?;
        self.control_result()
    }
    pub async fn serve_control_once(&mut self) -> Result<()> {
        let result = async {
            self.control_handoff()?;
            let (stream, pid) = tokio::time::timeout(
                ipc::TIMEOUT,
                self.handoff
                    .as_mut()
                    .ok_or("Original Handoff missing")?
                    .control_listener()?
                    .accept(),
            )
            .await
            .map_err(|_| "Original control accept timeout; retain same action")?
            .map_err(|e| e.to_string())?;
            self.handle_control_stream(stream, pid).await
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|e: &String| e.chars().take(1000).collect());
        result
    }
    pub(super) async fn handle_control_stream(
        &mut self,
        mut stream: ipc::Stream,
        pid: u32,
    ) -> Result<()> {
        let handoff = self.control_handoff()?;
        self.original.require_handoff_observation_scope(pid)?;
        let q: UpdaterBridgeControlRequest =
            tokio::time::timeout(ipc::TIMEOUT, ipc::read(&mut stream))
                .await
                .map_err(|_| "Original control read timeout")?
                .map_err(|e| e.to_string())?;
        let result = self.handle_control(&q, pid).unwrap_or_else(|message| {
            UpdaterBridgeControlResult::Rejected {
                message: message.chars().take(1000).collect(),
            }
        });
        let rejected = match &result {
            UpdaterBridgeControlResult::Rejected { message } => Some(message.clone()),
            _ => None,
        };
        self.original.require_handoff_observation_scope(pid)?;
        let response = UpdaterBridgeControlResponse {
            bridge_control_version: UPDATER_BRIDGE_CONTROL_CONTRACT,
            handoff_request_id: handoff.binding.request_id,
            result,
        };
        tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut stream, &response))
            .await
            .map_err(|_| "Original control reply unknown; retain action/capability")?
            .map_err(|e| e.to_string())?;
        match rejected {
            Some(message) => Err(message),
            None => Ok(()),
        }
    }
    /// Dedicated blocking owner thread only. No foreign RPC/Store mutex under
    /// SQLite; the old worker's original approval supplies loaded identity.
    pub fn capture_authorized_baseline(&mut self) -> Result<()> {
        let was_issued = self.baseline_capture_issued();
        let result = self.capture_authorized_baseline_inner();
        if !was_issued {
            if let Err(message) = &result {
                if let Some(execution) = self.action.as_mut().and_then(|p| p.execution.as_mut()) {
                    execution.retain_capture_failure(message);
                }
            }
        }
        self.reason = result
            .as_ref()
            .err()
            .map(|e| e.chars().take(1000).collect());
        result
    }
    fn capture_authorized_baseline_inner(&mut self) -> Result<()> {
        self.require_no_abort()?;
        let pid = self.original.bootstrap().worker.process.process_id;
        self.original.require_handoff_observation_scope(pid)?;
        let supervisor = self
            .handoff
            .as_ref()
            .ok_or("Original Handoff missing")?
            .known_commit()?
            .record()
            .clone();
        let pending = self
            .action
            .as_mut()
            .ok_or("Original control action missing")?;
        let execution = pending
            .execution
            .as_mut()
            .ok_or("Original worker approval missing")?;
        let original = &self.original;
        let result = crate::runtime_baseline::capture_bridge(
            self.journal
                .as_mut()
                .ok_or("Original control journal missing")?,
            execution,
            &supervisor,
            || original.require_handoff_observation_scope(pid),
        );
        self.reason = result
            .as_ref()
            .err()
            .map(|e| e.chars().take(1000).collect());
        result?;
        self.journal
            .as_mut()
            .unwrap()
            .observe_original_bridge_baseline(&pending.reservation, execution)
            .map_err(|e| e.to_string())?;
        self.original.require_handoff_observation_scope(pid)
    }
}
