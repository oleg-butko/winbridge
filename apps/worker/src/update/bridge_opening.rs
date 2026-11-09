//! No-admission confirmation reads the SAME worker journal/guard only.
use super::*;
use crate::update_control::{OriginalOpeningWorkerGrant, OriginalOpeningWorkerScope};
use std::sync::Arc;
#[must_use = "Keep SAME worker observation after uncertainty; never issue another confirmation"]
pub(crate) struct OpeningWorkerAttempt {
    scope: OriginalOpeningWorkerScope,
    issued: bool,
    nonce: String,
    outcome: Option<UpdaterBridgeOpeningCleanupV2Confirmation>,
    first_error: Option<String>,
}
impl OpeningWorkerAttempt {
    pub(crate) fn new(grant: OriginalOpeningWorkerGrant) -> Self {
        Self {
            scope: grant.into_scope(),
            issued: false,
            nonce: uuid::Uuid::new_v4().to_string(),
            outcome: None,
            first_error: None,
        }
    }
    pub(crate) fn challenge(&self) -> &UpdaterBridgeOpeningCleanupV2Challenge {
        &self.scope.challenge
    }
    pub(crate) fn confirmation(&self) -> Option<&UpdaterBridgeOpeningCleanupV2Confirmation> {
        self.outcome.as_ref()
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"issued":self.issued,"confirmed":self.outcome.is_some(),"firstError":self.first_error,"workerWritesIssued":false,"updaterJournalRead":false})
    }
    fn require_scope(&self, w: &Worker, s: &Store) -> Result<()> {
        if !std::ptr::eq(w, Arc::as_ptr(&self.scope.worker))
            || w.inspection
            || w.stop.load(Ordering::Acquire)
            || s.journal_authority() != &self.scope.authority
            || w.generation != self.scope.binding.generation
            || self.scope.binding.process
                != winbridge_platform::infrastructure::stamp(std::process::id())
                    .map_err(|e| e.to_string())?
            || self.scope.binding.build != crate::build_identity()
        {
            return Err("Original worker/process/journal changed; no opening confirmation".into());
        }
        s.check_authority()?;
        self.scope.require_origin(s)?;
        w._instance_lock.revalidate()?;
        if read_guard(&w.config.state_directory)?
            .as_ref()
            .map(|g| &g.spec)
            != Some(&self.scope.previous)
        {
            return Err(
                "Original startup guard changed; never restore it from opening cleanup".into(),
            );
        }
        Ok(())
    }
}
impl Worker {
    /// One logical read observation; repeats resolve the same object/nonce. No SQL
    /// mutation, worker lease release, guard publication or future updater DB read.
    pub(crate) fn observe_original_opening_worker(
        &self,
        a: &mut OpeningWorkerAttempt,
    ) -> Result<UpdaterBridgeOpeningCleanupV2Confirmation> {
        let result: Result<UpdaterBridgeOpeningCleanupV2Confirmation> = (|| {
            let mut s = self.store()?;
            a.require_scope(self, &s)?;
            a.issued = true; // BEFORE even the read transaction; retained on every error.
            if s.original_abort_lease_snapshot(None, |_| {})?.is_some() {
                return Err(
                    "Worker has an active update lease; no no-admission confirmation".into(),
                );
            }
            a.require_scope(self, &s)?;
            if let Some(known) = &a.outcome {
                return Ok(known.clone());
            }
            let confirmation = UpdaterBridgeOpeningCleanupV2Confirmation {
                challenge_sha256: updater_bridge_opening_cleanup_v2_sha256(&a.scope.challenge)?,
                observation_id: a.nonce.clone(),
                observed_at_ms: crate::store::now_ms(),
                worker: a.scope.binding.clone(),
            };
            a.outcome = Some(confirmation.clone()); // BEFORE caller sends an IPC ACK.
            Ok(confirmation)
        })();
        if let Err(error) = &result {
            if a.first_error.is_none() {
                a.first_error = Some(error.chars().take(1000).collect());
            }
        }
        result
    }
}
#[cfg(test)]
mod tests;
