//! SAME original worker/guard/authority; reads own journal only, never updater DB.
use super::*;
use crate::update_control::{OriginalPreSqlWorkerGrant, OriginalPreSqlWorkerScope};
enum Phase {
    NotIssued,
    Issued,
    Confirmed(Box<UpdaterBridgePreSqlCleanupV2Confirmation>),
}
#[must_use = "Retain SAME own-worker observation after uncertainty"]
pub(crate) struct PreSqlWorkerAttempt {
    scope: OriginalPreSqlWorkerScope,
    phase: Phase,
    nonce: String,
    first_error: Option<String>,
}
impl PreSqlWorkerAttempt {
    pub(crate) fn new(grant: OriginalPreSqlWorkerGrant) -> Self {
        Self {
            scope: grant.into_scope(),
            phase: Phase::NotIssued,
            nonce: uuid::Uuid::new_v4().to_string(),
            first_error: None,
        }
    }
    pub(crate) fn challenge(&self) -> &UpdaterBridgePreSqlCleanupV2Challenge {
        &self.scope.challenge
    }
    pub(crate) fn confirmation(&self) -> Option<&UpdaterBridgePreSqlCleanupV2Confirmation> {
        match &self.phase {
            Phase::Confirmed(w) => Some(w),
            _ => None,
        }
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"issued":!matches!(self.phase,Phase::NotIssued),"confirmed":self.confirmation().is_some(),"firstError":self.first_error,
            "workerWritesIssued":false,"updaterJournalRead":false})
    }
}
impl Worker {
    pub(crate) fn observe_original_pre_sql_worker(
        &self,
        a: &mut PreSqlWorkerAttempt,
    ) -> Result<UpdaterBridgePreSqlCleanupV2Confirmation> {
        let result = (|| -> Result<UpdaterBridgePreSqlCleanupV2Confirmation> {
            let mut s = self.store()?;
            a.scope.origin.require_worker(self, &s)?;
            if matches!(a.phase, Phase::NotIssued) {
                a.phase = Phase::Issued
            } // BEFORE own lease snapshot.
            if s.original_abort_lease_snapshot(None, |_| {})?.is_some() {
                return Err("Worker has an active update lease; no pre-SQL confirmation".into());
            }
            a.scope.origin.require_worker(self, &s)?;
            if let Some(first) = a.confirmation() {
                return Ok(first.clone());
            }
            let w = UpdaterBridgePreSqlCleanupV2Confirmation {
                challenge_sha256: updater_bridge_pre_sql_cleanup_v2_sha256(&a.scope.challenge)?,
                observation_id: a.nonce.clone(),
                observed_at_ms: crate::store::now_ms(),
                worker: a.scope.origin.binding.clone(),
            };
            a.phase = Phase::Confirmed(Box::new(w.clone())); // BEFORE foreign IPC/delivery.
            Ok(w)
        })();
        if let Err(e) = &result {
            if a.first_error.is_none() {
                a.first_error = Some(e.chars().take(1000).collect())
            }
        }
        result
    }
}
#[cfg(test)]
mod tests;
