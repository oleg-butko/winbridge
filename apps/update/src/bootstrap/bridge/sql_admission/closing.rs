//! Known direct ACK is required BEFORE any writer/authority retirement.
use super::super::closing::ClosingClient;
use super::*;

impl FreshBridgeAdmission {
    pub(in crate::bootstrap) async fn progress_original_closing(&mut self) -> Result<bool> {
        if !self.abort_pending() {
            return Ok(false);
        }
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
        if self.writer_retired {
            return Ok(true);
        }
        if self.retirement.is_some() {
            return self.retire_original_sql();
        }
        let Some(subject) = self.original_closing_subject()? else {
            return Ok(false);
        };
        if self.closing.is_none() {
            let original = self.original.original_creation();
            let e = original.bootstrap();
            let report = KeeperBridgeClosingReport {
                closing_id: uuid::Uuid::new_v4().to_string(),
                creation: original.evidence().clone(),
                abort: self.abort_binding_for_closing()?,
                original_owner_id: e.keeper_owner_id.clone(),
                original_owner_epoch: e.keeper_owner_epoch,
                original_journal_schema: e.original_journal_schema,
                token_sha256: e.token_sha256.clone(),
                subject: subject.clone(),
            };
            self.closing = Some(ClosingClient::new(report, e.keeper.clone())?);
        }
        need(
            self.closing.as_ref().unwrap().report().subject == subject,
            "Original closing subject changed; no replacement report or retirement",
        )?;
        if !self.closing.as_ref().unwrap().acknowledged() {
            let q = self.closing.as_mut().unwrap().request();
            let e = self.original.bootstrap();
            let endpoint = ipc::endpoint(
                &self.original.runtime_directory().join("update-state"),
                &e.keeper.launch_id,
            )
            .map_err(|e| e.to_string())?;
            let response = ipc::call(&endpoint, e.keeper.coordinator.process_id, &q)
                .await
                .map_err(|e| e.to_string())?;
            self.original
                .original_creation()
                .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
            self.closing.as_mut().unwrap().accept(&q, response)?;
        }
        // Recheck this SAME SQL/peer after the foreign await, without a SQL tx
        // across IPC. A cached ACK cannot authorize a changed receipt/root.
        need(
            self.original_closing_subject()?.as_ref() == Some(&subject),
            "Original closing proof changed after ACK",
        )?;
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
        if matches!(subject, KeeperBridgeClosingSubject::NoSqlAttempt { .. }) {
            self.writer_retired = true;
            return Ok(true);
        }
        // No work can resume: abort remains latched. Retire these original
        // callback/attempt references while the same writer/owner still exist.
        need(
            self.original_retirement_components_present()
                && self.journal.is_some()
                && self.owner.is_some(),
            "Original retiring writer/owner/callback missing; retain all existing resources",
        )?;
        drop(self.action.take());
        drop(self.admission_attempt.take());
        drop(self.handoff.take());
        let intent = self
            .take_original_abort_intent()
            .expect("Checked original intent");
        let cleanup = self
            .take_original_cleanup_execution()
            .expect("Checked original cleanup");
        let journal = self.journal.take().expect("Checked original journal");
        let owner = self.owner.take().expect("Checked original owner");
        self.retirement =
            Some(journal.prepare_original_bridge_abort_retirement(owner, intent, cleanup));
        self.retire_original_sql()
    }
    fn retire_original_sql(&mut self) -> Result<bool> {
        let retirement = self
            .retirement
            .take()
            .ok_or("Original retirement missing")?;
        match retirement.try_retire() {
            Ok(()) => {
                self.writer_retired = true;
                Ok(true)
            }
            Err(retirement) => {
                self.retirement = Some(retirement);
                Err(
                    "Original SQL close/authority retirement unconfirmed; SAME resources retained"
                        .into(),
                )
            }
        }
    }
}
