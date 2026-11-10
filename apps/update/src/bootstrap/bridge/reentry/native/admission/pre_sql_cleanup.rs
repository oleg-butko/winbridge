//! SAME retained actor only: no SQL acquisition/inspection, no owner claim or reopen.
use super::*;
impl OriginalReentryAdmission {
    fn require_pre_sql_abort(&self) -> Result<()> {
        self.original.require_observation_scope()?;
        need(self.original.abort_pending() && !self.sql_attempted
            && self.spec.is_none() && self.journal.is_none() && self.owner.is_none()
            && self.opening.is_none() && self.attempt.is_none() && self.migration.is_none()
            && self.commit.is_none() && self.existing.is_none() && self.opening_observation.is_none()
            && self.opening_retirement.is_none() && self.opening_closing.is_none() && !self.opening_retired
            && self.ready.is_none() && !self.ready_sent,
            "Pre-SQL cleanup requires SAME original abort and no SQL attempt/resources/admission/Ready")
    }
    pub fn pre_sql_cleanup_receiver_available(&self) -> bool {
        !self.sql_attempted && self.original.pre_sql_cleanup_receiver_bound()
    }
    pub async fn accept_pre_sql_cleanup(&mut self) -> Result<()> {
        self.original.require_observation_scope()?;
        let Some((mut stream, pid)) = self.original.accept_pre_sql_frame().await? else {
            return Ok(());
        };
        let mut reply_attempted = false;
        let result = async {
            self.original.require_worker_peer(pid)?;
            let q: UpdaterBridgePreSqlCleanupV2Request =
                tokio::time::timeout(ipc::TIMEOUT, ipc::read(&mut stream))
                    .await
                    .map_err(|_| "Pre-SQL cleanup frame timeout")?
                    .map_err(|e| e.to_string())?;
            self.require_pre_sql_abort()?;
            let e = self.original.bootstrap().clone();
            let c = self.original.creation().clone();
            let abort = self
                .original
                .abort_binding()
                .ok_or("Original pre-SQL abort missing")?
                .clone();
            need(
                q.bridge_pre_sql_cleanup_v2_version == UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT
                    && q.abort == abort
                    && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(&c)?
                    && q.token_sha256 == e.original.token_sha256
                    && uuid(&q.request_id),
                "Pre-SQL cleanup changed original peer/version/scope",
            )?;
            need(
                !self.pre_sql_retired
                    || matches!(
                        q.command,
                        UpdaterBridgePreSqlCleanupV2Command::Observe { .. }
                    ),
                "Retired pre-SQL child only observes its original confirmation",
            )?;
            self.pre_sql_cleanup.prepare(&e, &c, &abort)?;
            let r = self.pre_sql_cleanup.receive(&e, &c, &abort, &q)?;
            self.original.require_worker_peer(pid)?;
            self.require_pre_sql_abort()?;
            reply_attempted = true;
            tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut stream, &r))
                .await
                .map_err(|_| "Pre-SQL cleanup ACK unknown; SAME first state retained")?
                .map_err(|e| e.to_string())?;
            self.original.require_observation_scope()
        }
        .await;
        if let Err(message) = &result {
            if !reply_attempted {
                let r = UpdaterBridgePreSqlCleanupV2Response {
                    bridge_pre_sql_cleanup_v2_version: UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT,
                    request_id: None,
                    result: UpdaterBridgePreSqlCleanupV2Result::Rejected {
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
    pub async fn progress_original_pre_sql_closing(&mut self) -> Result<bool> {
        if self.pre_sql_cleanup.confirmation().is_none() {
            return Ok(false);
        }
        let result = self.progress_pre_sql_closing_once().await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s: &String| s.chars().take(1000).collect());
        result
    }
    async fn progress_pre_sql_closing_once(&mut self) -> Result<bool> {
        self.require_pre_sql_abort()?;
        if self.pre_sql_retired {
            return Ok(true);
        }
        let e = self.original.bootstrap();
        let report = self.pre_sql_cleanup.report(e, self.original.creation())?;
        if self.pre_sql_closing.is_none() {
            self.pre_sql_closing = Some(
                crate::bootstrap::bridge::closing_v2_client::ClosingV2Client::new(
                    report.clone(),
                    e.original.keeper.clone(),
                )?,
            );
        }
        need(
            self.pre_sql_closing.as_ref().unwrap().report() == &report,
            "Pre-SQL closing changed; preserve first",
        )?;
        if !self.pre_sql_closing.as_ref().unwrap().acknowledged() {
            let q = self.pre_sql_closing.as_mut().unwrap().request();
            let endpoint = ipc::endpoint(
                &self.original.runtime_directory().join("update-state"),
                &e.original.keeper.launch_id,
            )
            .map_err(|e| e.to_string())?;
            let r = ipc::call(&endpoint, e.original.keeper.coordinator.process_id, &q)
                .await
                .map_err(|e| e.to_string())?;
            self.require_pre_sql_abort()?;
            self.pre_sql_closing.as_mut().unwrap().accept(&q, r)?;
        }
        self.require_pre_sql_abort()?;
        self.pre_sql_retired = true; // No SQL to retire; physical pins outlive known direct ACK.
        Ok(true)
    }
    pub fn pre_sql_cleanup_diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"state":self.pre_sql_cleanup.diagnostics(),"closing":self.pre_sql_closing.as_ref().map(|c|c.diagnostics()),"retired":self.pre_sql_retired,"updaterJournalRead":false})
    }
}
