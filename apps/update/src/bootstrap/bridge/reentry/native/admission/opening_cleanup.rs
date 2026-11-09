//! Actual original worker peer + original no-row SQL, then direct keeper ACK.
use super::*;
impl OriginalReentryAdmission {
    fn opening_creation(&self) -> Result<KeeperBridgeReentryCreationEvidence> {
        Ok(self
            .original
            .evidence()
            .ok_or("Original V2 worker authorization missing")?
            .creation
            .clone())
    }
    fn require_opening_no_admission(&mut self) -> Result<()> {
        self.original.require_observation_scope()?;
        need(
            self.original.abort_pending()
                && self.sql_attempted
                && self.commit.is_none()
                && self.existing.is_none()
                && self.ready.is_none()
                && !self.ready_sent,
            "Opening cleanup requires original latched abort/SQL attempt and no admission/Ready",
        )?;
        need(
            !self.observe_original_sql()?,
            "Original admission committed; use its original root abort",
        )?;
        need(
            self.opening_observation.is_some(),
            "Original full no-admission proof missing",
        )
    }
    /// Dedicated versioned local IPC. Expiry allows observation/cleanup only;
    /// no startup refresh, binding replacement or authority reconstruction.
    pub async fn accept_opening_cleanup(&mut self) -> Result<()> {
        self.original.require_observation_scope()?;
        enum Incoming {
            Abort(ipc::Stream, u32),
            Opening(ipc::Stream, u32),
        }
        let opening = self
            .opening_cleanup_listener
            .as_mut()
            .ok_or("Original opening cleanup listener missing")?;
        let abort = self.original.abort_listener()?;
        let incoming = tokio::time::timeout(ipc::TIMEOUT, async {
            tokio::select! {
                biased;
                a=abort.accept()=>a.map(|(s,p)|Incoming::Abort(s,p)),
                o=opening.accept()=>o.map(|(s,p)|Incoming::Opening(s,p)),
            }
        })
        .await
        .map_err(|_| "Opening cleanup accept timeout; SAME resources retained")?
        .map_err(|e| e.to_string())?;
        let (mut stream, pid) = match incoming {
            Incoming::Abort(stream, pid) => {
                self.original.handle_abort_stream(stream, pid).await?;
                return Ok(());
            }
            Incoming::Opening(stream, pid) => (stream, pid),
        };
        let mut reply_attempted = false;
        let result = async {
            self.original.require_worker_peer(pid)?;
            let q: UpdaterBridgeOpeningCleanupV2Request =
                tokio::time::timeout(ipc::TIMEOUT, ipc::read(&mut stream))
                    .await
                    .map_err(|_| "Opening cleanup frame timeout")?
                    .map_err(|e| e.to_string())?;
            let e = self.original.bootstrap().clone();
            let c = self.opening_creation()?;
            let abort = self
                .original
                .abort_binding()
                .ok_or("Original V2 abort not latched")?
                .clone();
            // Validate the actual peer/correlation before even reading its SQL scope.
            need(
                q.bridge_opening_cleanup_v2_version == UPDATER_BRIDGE_OPENING_CLEANUP_V2_CONTRACT
                    && q.abort == abort
                    && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(&c)?
                    && q.token_sha256 == e.original.token_sha256
                    && uuid(&q.request_id),
                "Opening cleanup changed original scope/version/token",
            )?;
            if !self.opening_retired {
                need(
                    self.opening_retirement.is_none(),
                    "Original SQL close unresolved; observe direct keeper report",
                )?;
                self.require_opening_no_admission()?;
                self.opening_cleanup.prepare(
                    &e,
                    &c,
                    &abort,
                    self.opening_observation.clone().unwrap(),
                )?;
            } else {
                need(
                    matches!(
                        q.command,
                        UpdaterBridgeOpeningCleanupV2Command::Observe { .. }
                    ),
                    "Retired opening only observes its retained confirmation",
                )?;
            }
            let response = self.opening_cleanup.receive(&e, &c, &abort, &q)?;
            self.original.require_worker_peer(pid)?;
            reply_attempted = true;
            tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut stream, &response))
                .await
                .map_err(|_| "Opening cleanup ACK unknown; first confirmation retained")?
                .map_err(|e| e.to_string())?;
            self.original.require_observation_scope()
        }
        .await;
        if let Err(message) = &result {
            if !reply_attempted {
                let r = UpdaterBridgeOpeningCleanupV2Response {
                    bridge_opening_cleanup_v2_version: UPDATER_BRIDGE_OPENING_CLEANUP_V2_CONTRACT,
                    request_id: None,
                    result: UpdaterBridgeOpeningCleanupV2Result::Rejected {
                        message: message.chars().take(1000).collect(),
                    },
                };
                let _ = tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut stream, &r)).await;
            }
        }
        self.reason = result
            .as_ref()
            .err()
            .map(|s: &String| s.chars().take(1000).collect());
        result
    }
    /// true only after known direct ACK and actual SAME SQL/lease retirement.
    /// Caller still owns creator/input pins and must return normally from SAME
    /// child. This grants neither next-owner custody nor a new native session.
    pub async fn progress_original_opening_closing(&mut self) -> Result<bool> {
        let result = self.progress_opening_closing_once().await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s| s.chars().take(1000).collect());
        result
    }
    async fn progress_opening_closing_once(&mut self) -> Result<bool> {
        self.original.require_observation_scope()?;
        if self.opening_retired {
            return Ok(true);
        }
        if self.opening_retirement.is_some() {
            return self.retire_opening_sql();
        }
        if self.opening_cleanup.confirmation().is_none() {
            return Ok(false);
        }
        self.require_opening_no_admission()?;
        let e = self.original.bootstrap();
        let c = self.opening_creation()?;
        let challenge = self
            .opening_cleanup
            .challenge()
            .ok_or("Original opening challenge missing")?;
        need(
            self.opening_observation.as_ref() == Some(&challenge.opening),
            "Opening SQL changed after worker confirmation",
        )?;
        let report = crate::bootstrap::bridge::reentry::opening_cleanup::report(
            e,
            &c,
            challenge,
            self.opening_cleanup.confirmation().unwrap(),
        )?;
        if self.opening_closing.is_none() {
            self.opening_closing = Some(
                crate::bootstrap::bridge::closing_v2_client::ClosingV2Client::new(
                    report.clone(),
                    e.original.keeper.clone(),
                )?,
            );
        }
        need(
            self.opening_closing.as_ref().unwrap().report() == &report,
            "Opening closing changed; no replacement report",
        )?;
        if !self.opening_closing.as_ref().unwrap().acknowledged() {
            let request = self.opening_closing.as_mut().unwrap().request();
            let endpoint = ipc::endpoint(
                &self.original.runtime_directory().join("update-state"),
                &e.original.keeper.launch_id,
            )
            .map_err(|e| e.to_string())?;
            let response = ipc::call(
                &endpoint,
                e.original.keeper.coordinator.process_id,
                &request,
            )
            .await
            .map_err(|e| e.to_string())?;
            self.original.require_observation_scope()?;
            self.opening_closing
                .as_mut()
                .unwrap()
                .accept(&request, response)?;
        }
        // Re-read through SAME writer after every foreign await, no SQL tx across IPC.
        self.require_opening_no_admission()?;
        let expected = self.opening_cleanup.challenge().unwrap().opening.clone();
        need(
            self.opening_observation.as_ref() == Some(&expected),
            "Original opening changed after direct ACK",
        )?;
        self.original.require_observation_scope()?;
        need(
            self.spec.is_some()
                && (self.opening.is_some() || (self.journal.is_some() && self.owner.is_some())),
            "Original retirement components missing",
        )?;
        // The SAME issued admission was resolved absent above. Drop its borrowed
        // owner reference before the exclusive retirement checks, never before ACK.
        drop(self.attempt.take());
        let spec = self.spec.clone().unwrap();
        let b = &self.original.bootstrap().original;
        let parent = crate::journal::BridgeParentExpectation {
            owner_id: b.keeper_owner_id.clone(),
            owner_epoch: b.keeper_owner_epoch,
        };
        self.opening_retirement = Some(if let Some(f) = self.opening.take() {
            f.prepare_original_opening_retirement(spec, parent, expected)
        } else {
            self.journal
                .take()
                .unwrap()
                .prepare_original_opening_retirement(
                    self.owner.take().unwrap(),
                    spec,
                    parent,
                    expected,
                )
        });
        self.retire_opening_sql()
    }
    fn retire_opening_sql(&mut self) -> Result<bool> {
        let original = self
            .opening_retirement
            .take()
            .ok_or("Original SQL retirement missing")?;
        match original.try_retire() {
            Ok(()) => {
                self.opening_retired = true;
                Ok(true)
            }
            Err(original) => {
                self.opening_retirement = Some(original);
                Err("Original SQL close unconfirmed; SAME writer/lease retained".into())
            }
        }
    }
    pub fn opening_cleanup_diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"challenge":self.opening_cleanup.challenge(),"workerConfirmed":self.opening_cleanup.confirmation().is_some(),"closing":self.opening_closing.as_ref().map(|c|c.diagnostics()),"retirement":self.opening_retirement.as_ref().map(|r|r.diagnostics()),"sqlRetired":self.opening_retired,"creatorPinsRetained":true})
    }
}
