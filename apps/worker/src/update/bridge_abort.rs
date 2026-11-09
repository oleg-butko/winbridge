//! Original worker journal/marker only. Never opens the updater database.
use super::*;
use crate::update_control::{OriginalBridgeAbortWorkerGrant, OriginalBridgeAbortWorkerScope};
use std::sync::Arc;

#[must_use = "Retain this same worker release/receipt/guard attempt after uncertainty"]
pub(crate) struct BridgeAbortWorkerAttempt {
    scope: OriginalBridgeAbortWorkerScope,
    process: SupervisorProcess,
    nonce: String,
    issued: bool,
    before: Option<Option<WorkerUpdateLease>>,
    command: Option<WorkerUpdateCommand>,
    expected: Option<WorkerUpdateLease>,
    restore_issued: bool,
    #[cfg(test)]
    fault_restore_before: bool,
    #[cfg(test)]
    fault_restore_after: bool,
    outcome: Option<UpdaterBridgeAbortWorkerConfirmation>,
    first_error: Option<String>,
}
impl BridgeAbortWorkerAttempt {
    pub(crate) fn new(grant: OriginalBridgeAbortWorkerGrant) -> Result<Self> {
        Ok(Self {
            scope: grant.into_scope(),
            process: winbridge_platform::infrastructure::stamp(std::process::id())
                .map_err(|e| e.to_string())?,
            nonce: uuid::Uuid::new_v4().to_string(),
            issued: false,
            before: None,
            command: None,
            expected: None,
            restore_issued: false,
            #[cfg(test)]
            fault_restore_before: false,
            #[cfg(test)]
            fault_restore_after: false,
            outcome: None,
            first_error: None,
        })
    }
    #[cfg(windows)]
    pub(crate) fn issued(&self) -> bool {
        self.issued
    }
    pub(crate) fn confirmation(&self) -> Option<&UpdaterBridgeAbortWorkerConfirmation> {
        self.outcome.as_ref()
    }
    #[cfg(windows)]
    pub(crate) fn challenge(&self) -> &UpdaterBridgeAbortCleanupChallenge {
        &self.scope.challenge
    }
    #[cfg(windows)]
    pub(crate) fn retain_error(&mut self, error: &str) {
        if self.first_error.is_none() {
            self.first_error = Some(error.chars().take(1000).collect());
        }
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"issued":self.issued,"expectedReceiptHeld":self.expected.is_some(),
            "guardRestoreIssued":self.restore_issued,"workerConfirmed":self.outcome.is_some(),"firstError":self.first_error})
    }
    fn require_worker(&self, w: &Worker, s: &Store) -> Result<()> {
        if w.inspection
            || w.stop.load(Ordering::Acquire)
            || !std::ptr::eq(w, Arc::as_ptr(&self.scope.worker))
            || s.journal_authority() != &self.scope.authority
            || self.process
                != winbridge_platform::infrastructure::stamp(std::process::id())
                    .map_err(|e| e.to_string())?
        {
            return Err(
                "Original worker/process/journal authority changed; no release grant".into(),
            );
        }
        s.check_authority()?;
        self.scope.require_origin(s)?;
        w._instance_lock.revalidate()
    }
    fn require_before(&self, b: &WorkerUpdateLease) -> Result<()> {
        if self.scope.expected.as_ref() != Some(&b.spec)
            || b.phase != WorkerUpdatePhase::SourcePending
            || b.revision != 0
        {
            return Err(
                "Original before-source lease belongs to another scope/owner/phase; no release"
                    .into(),
            );
        }
        Ok(())
    }
    fn require_final_guard(&self, w: &Worker) -> Result<()> {
        let expected = self.scope.previous.as_ref().map(|spec| StartupGuard {
            schema_version: 1,
            spec: spec.clone(),
        });
        if read_guard(&w.config.state_directory)? != expected {
            return Err(
                "Original Active startup guard restoration unconfirmed; retain same attempt".into(),
            );
        }
        Ok(())
    }
    fn restore_original_guard(&mut self, w: &Worker) -> Result<()> {
        if !self.restore_issued {
            self.restore_issued = true; // BEFORE publication/removal; no repeat on unknown outcome.
            #[cfg(test)]
            if self.fault_restore_before {
                return Err("Injected original guard publication uncertainty".into());
            }
            let owned = self
                .scope
                .expected
                .as_ref()
                .ok_or("Original worker lease scope missing")?;
            match &self.scope.previous {
                Some(previous) => write_guard(&w.config.state_directory, previous, Some(owned))?,
                None => clear_guard(&w.config.state_directory, owned)?,
            }
        }
        #[cfg(test)]
        if self.fault_restore_after {
            return Err("Injected original guard return loss after publication".into());
        }
        self.require_final_guard(w)
    }
    fn remember_outcome(&mut self, lease: Option<UpdaterBridgeAbortLeaseRelease>) -> Result<()> {
        let value = UpdaterBridgeAbortWorkerConfirmation {
            challenge_sha256: updater_bridge_abort_cleanup_sha256(&self.scope.challenge)?,
            observation_id: self.nonce.clone(),
            observed_at_ms: crate::store::now_ms(),
            lease,
        };
        if let Some(before) = &self.outcome {
            if before.challenge_sha256 != value.challenge_sha256
                || before.observation_id != value.observation_id
                || before.lease != value.lease
            {
                return Err(
                    "Original worker confirmation changed; preserve first observation".into(),
                );
            }
            // Retain its original observation time rather than renew it.
            return Ok(());
        }
        self.outcome = Some(value);
        Ok(())
    }
}
impl Worker {
    pub(crate) fn issue_original_bridge_abort_worker(
        &self,
        a: &mut BridgeAbortWorkerAttempt,
    ) -> Result<()> {
        let mut s = self.store()?;
        a.require_worker(self, &s)?;
        if a.issued {
            return Err("Original worker release already issued; observe without reissue".into());
        }
        a.issued = true;
        let id = a.scope.expected.as_ref().map(|spec| spec.update_id.clone());
        let before = &mut a.before;
        let observed =
            s.original_abort_lease_snapshot(id.as_deref(), |row| *before = Some(row.clone()))?;
        let Some(current) = observed else {
            a.require_final_guard(self)?;
            return a.remember_outcome(None);
        };
        a.require_before(&current)?;
        if read_guard(&self.config.state_directory)?.is_none_or(|g| g.spec != current.spec) {
            return Err("Original pending lease startup guard missing/changed".into());
        }
        a.command = Some(WorkerUpdateCommand {
            command_id: format!("abort-release-{}", current.spec.update_id),
            expected_revision: current.revision,
            action: WorkerUpdateAction::Release,
            source_manifest_sha256: None,
            reason: BRIDGE_ABORT_RELEASE_REASON.into(),
        });
        let command = a.command.as_ref().unwrap();
        // SourcePending never granted source files. These are actual logical
        // observations; this Release does not assert physical quiescence.
        let blockers = Store::update_blockers_on(&s.connection, Some(&current.spec.projects))?;
        let expected = &mut a.expected;
        let receipt =
            s.advance_worker_update_with_remember(&current.spec, command, blockers, |r| {
                *expected = Some(r.clone())
            })?;
        if a.expected.as_ref() != Some(&receipt) {
            return Err(
                "Outside-issued release receipt cannot construct an original confirmation".into(),
            );
        }
        a.restore_original_guard(self)?;
        drop(s);
        self.observe_original_bridge_abort_worker(a).map(|_| ())
    }
    /// Known completion only. Guard publication cannot run here: an actual
    /// lease receipt must already have its one restore issue latched. The
    /// absent-lease branch only checks the original guard without publishing.
    #[cfg(any(windows, test))]
    pub(crate) fn revalidate_completed_bridge_abort_worker(
        &self,
        a: &mut BridgeAbortWorkerAttempt,
    ) -> Result<UpdaterBridgeAbortWorkerConfirmation> {
        let known = a
            .outcome
            .clone()
            .ok_or("Original worker completion is not known")?;
        if !a.issued || a.before.is_none() || (known.lease.is_some() && !a.restore_issued) {
            return Err("Original worker completion cannot be reconstructed or reissued".into());
        }
        let current = self
            .observe_original_bridge_abort_worker(a)?
            .ok_or("Known original worker confirmation disappeared")?;
        if current != known {
            return Err("Original worker confirmation changed before reentry".into());
        }
        Ok(current)
    }
    pub(crate) fn observe_original_bridge_abort_worker(
        &self,
        a: &mut BridgeAbortWorkerAttempt,
    ) -> Result<Option<UpdaterBridgeAbortWorkerConfirmation>> {
        let mut s = self.store()?;
        a.require_worker(self, &s)?;
        if !a.issued {
            return Err("Unissued worker abort cannot be observed as a release".into());
        }
        let Some(before) = a.before.clone() else {
            return Ok(None);
        };
        let Some(before) = before else {
            let id = a
                .scope
                .expected
                .as_ref()
                .map(|spec| spec.update_id.as_str());
            if s.original_abort_lease_snapshot(id, |_| {})?.is_some() {
                return Err("Original absent lease observation changed".into());
            }
            a.require_final_guard(self)?;
            a.remember_outcome(None)?;
            return Ok(a.outcome.clone());
        };
        a.require_before(&before)?;
        let Some(expected) = a.expected.clone() else {
            return Ok(None);
        };
        let command = a
            .command
            .as_ref()
            .ok_or("Original worker release command missing")?;
        let Some(receipt) = s.worker_update_receipt(&before.spec, command)? else {
            if a.outcome.is_some() {
                return Err("Known original worker release receipt regressed".into());
            }
            return Ok(None);
        };
        if receipt != expected
            || s.worker_update_lease(&before.spec.update_id)? != expected
            || receipt.phase != WorkerUpdatePhase::Released
        {
            return Err("Original worker release receipt/lease changed".into());
        }
        let release = UpdaterBridgeAbortLeaseRelease {
            before,
            command: command.clone(),
            released_revision: receipt.revision,
            released_at_ms: receipt.updated_at_ms,
            released_reason: receipt.reason.clone(),
            receipt_sha256: updater_bridge_abort_cleanup_sha256(&receipt)?,
        };
        a.restore_original_guard(self)?;
        a.require_worker(self, &s)?;
        a.remember_outcome(Some(release))?;
        Ok(a.outcome.clone())
    }
}

#[cfg(test)]
pub(super) mod tests;
