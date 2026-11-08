//! Original intent callback and separate cleanup custody. No cold grants.
use super::*;
#[cfg(any(windows, test))]
use crate::abort::{AbortPhase, AbortRecord, AbortSpec};
use winbridge_protocol::update::{SupervisorProcess, UpdateEvent, UpdaterBridgeAbortBinding};
mod cleanup;
pub(super) use cleanup::CleanupAuthority;
#[cfg(any(windows, test))]
pub(crate) use cleanup::{BridgeAbortCleanupExecution, BridgeAbortRetirement};

pub(super) struct BridgeAbortState {
    lease: Arc<File>,
    process: SupervisorProcess,
    admission: BridgeAdmission,
    binding: UpdaterBridgeAbortBinding,
    before: UpdateRecord,
    runtime: PathBuf,
    runtime_identity: String,
}
#[cfg(any(windows, test))]
#[must_use = "Retain the SAME abort intent/process/lease after uncertainty; observe without reissue"]
pub(crate) struct BridgeAbortIntentExecution {
    authority: UpdateAuthority,
    spec: AbortSpec,
    issued: bool,
    expected: Option<(AbortRecord, UpdateRecord)>,
    known: bool,
    cleanup_bound: bool,
}
#[cfg(any(windows, test))]
impl BridgeAbortIntentExecution {
    pub(crate) fn issued(&self) -> bool {
        self.issued
    }
    pub(crate) fn known(&self) -> bool {
        self.known
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"requestId":self.authority.bridge_abort_permit.as_ref().unwrap().binding.request_id,
            "issued":self.issued,"expectedReceiptHeld":self.expected.is_some(),"knownCommit":self.known,
            "cleanupConfirmed":false,"leaseReleased":false})
    }
    #[cfg(test)]
    pub(in crate::journal) fn fixture_authority(&self) -> &UpdateAuthority {
        &self.authority
    }
    #[cfg(test)]
    pub(in crate::journal) fn fixture_spec(&self) -> AbortSpec {
        self.spec.clone()
    }
}
pub(super) fn require_unreserved(a: &UpdateAuthority) -> Result<()> {
    if a.bridge_abort.lock().map_err(storage)?.is_some() {
        return Err(fail(
            JournalErrorCode::InstallationBusy,
            "Original bridge abort is reserved; no ordinary or baseline callbacks",
        ));
    }
    Ok(())
}
pub(super) fn check_intent_authority(c: &Connection, a: &UpdateAuthority, id: &str) -> Result<()> {
    let Some(permit) = &a.bridge_abort_permit else {
        return check_authority(c, a);
    };
    require_original_scope(c, a, id, permit)?;
    let root = record(c, id)?;
    if root.request != permit.before.request
        || root.accepted_at_ms != permit.before.accepted_at_ms
        || !(root == permit.before
            || root.phase == UpdatePhase::Aborting && root.revision == permit.before.revision + 1)
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Original abort-intent root changed",
        ));
    }
    Ok(())
}
fn require_original_scope(
    c: &Connection,
    a: &UpdateAuthority,
    id: &str,
    permit: &Arc<BridgeAbortState>,
) -> Result<()> {
    check_owner_identity(c, a)?;
    let gate = a.bridge_abort.lock().map_err(storage)?;
    let same_gate = gate.as_ref().is_some_and(|s| Arc::ptr_eq(s, permit));
    drop(gate);
    if !same_gate
        || !Arc::ptr_eq(&a.lock, &permit.lease)
        || permit.process
            != winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?
        || id != permit.before.update_id
        || a.owner_id != permit.admission.owner_id
        || a.epoch != permit.admission.owner_epoch
        || permit.binding.session_id != permit.admission.spec.session_id
        || permit.binding.launch_id != permit.admission.spec.launch_id
        || permit.binding.envelope_sha256 != permit.admission.spec.envelope_sha256
        || bridge_admission::read(c, id)?.as_ref() != Some(&permit.admission)
        || winbridge_platform::source_files::directory_identity(&permit.runtime).map_err(storage)?
            != permit.runtime_identity
        || abort::evidence(c, id)? != (None, None, None)
    {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original abort process/physical lease/session/input/effects changed",
        ));
    }
    Ok(())
}
pub(super) fn check_driver(
    c: &Connection,
    a: &UpdateAuthority,
    id: &str,
    event: UpdateEvent,
) -> Result<()> {
    check_intent_authority(c, a, id)?;
    if a.bridge_abort_permit.is_some() && event != UpdateEvent::BeginAbort {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Original intent callback cannot verify cleanup, release, finish or run another driver",
        ));
    }
    Ok(())
}

#[cfg(any(windows, test))]
fn require_execution(j: &UpdateJournal, e: &BridgeAbortIntentExecution) -> Result<()> {
    j.check_directory(&e.authority)?;
    if !j.connection.is_autocommit() {
        return Err(fail(
            JournalErrorCode::Storage,
            "Original abort transaction still open; no observation grant",
        ));
    }
    check_intent_authority(&j.connection, &e.authority, &e.spec.update_id)
}
#[cfg(any(windows, test))]
impl UpdateJournal {
    #[cfg(test)]
    pub(in crate::journal) fn reserve_bridge_abort_fixture(
        &mut self,
        a: &UpdateAuthority,
        known: &BridgeAdmissionCommit,
        binding: UpdaterBridgeAbortBinding,
        runtime: &Path,
        updater: &SupervisorProcess,
    ) -> Result<BridgeAbortIntentExecution> {
        self.reserve_bridge_abort_intent(a, known, binding, runtime, updater)
    }
    #[cfg(test)]
    pub(in crate::journal) fn issue_bridge_abort_intent_fixture(
        &mut self,
        e: &mut BridgeAbortIntentExecution,
        lose_return: bool,
    ) -> Result<()> {
        self.issue_bridge_abort_intent_using(e, || {
            if lose_return {
                Err(storage(
                    "Injected original abort return loss after real COMMIT",
                ))
            } else {
                Ok(())
            }
        })
    }

    #[cfg(windows)]
    pub(crate) fn authorize_original_bridge_abort_intent(
        &mut self,
        a: &UpdateAuthority,
        known: &BridgeAdmissionCommit,
        verified: crate::bootstrap::OriginalBridgeAbortApproval,
    ) -> Result<BridgeAbortIntentExecution> {
        let (binding, runtime) = verified.into_parts();
        let process =
            winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?;
        self.reserve_bridge_abort_intent(a, known, binding, &runtime, &process)
    }
    fn reserve_bridge_abort_intent(
        &mut self,
        a: &UpdateAuthority,
        known: &BridgeAdmissionCommit,
        binding: UpdaterBridgeAbortBinding,
        runtime: &Path,
        updater: &SupervisorProcess,
    ) -> Result<BridgeAbortIntentExecution> {
        self.check_directory(a)?;
        if !self.connection.is_autocommit() {
            return Err(fail(
                JournalErrorCode::Storage,
                "Cannot reserve abort inside an open transaction",
            ));
        }
        let runtime = runtime.canonicalize().map_err(storage)?;
        if runtime
            .join("update-state")
            .canonicalize()
            .map_err(storage)?
            != self.directory
        {
            return Err(fail(
                JournalErrorCode::ScopeMismatch,
                "Abort runtime differs from original journal",
            ));
        }
        let runtime_identity =
            winbridge_platform::source_files::directory_identity(&runtime).map_err(storage)?;
        let tx = self.connection.transaction().map_err(storage)?;
        check_owner_identity(&tx, a)?;
        let admission = known.record();
        let root = record(&tx, &admission.update.update_id)?;
        if admission.updater != *updater
            || admission.owner_id != a.owner_id
            || admission.owner_epoch != a.epoch
            || bridge_admission::read(&tx, &root.update_id)?.as_ref() != Some(admission)
            || !Uuid::parse_str(&binding.request_id)
                .is_ok_and(|u| u.to_string() == binding.request_id)
            || binding.session_id != admission.spec.session_id
            || binding.launch_id != admission.spec.launch_id
            || binding.envelope_sha256 != admission.spec.envelope_sha256
            || root.request != admission.update.request
            || root.accepted_at_ms != admission.update.accepted_at_ms
            || root.phase != UpdatePhase::Requested
            || root.revision > 2
            || abort::evidence(&tx, &root.update_id)? != (None, None, None)
        {
            return Err(fail(JournalErrorCode::PreconditionsChanged,
                "Abort intent requires the same original known admission and implemented no-effects prefix"));
        }
        match abort::read(&tx, &root.update_id) {
            Err(e) if e.code == JournalErrorCode::NotFound => {}
            Err(e) => return Err(e),
            Ok(_) => {
                return Err(fail(
                    JournalErrorCode::KeyConflict,
                    "Existing abort cannot construct an original intent callback",
                ))
            }
        }
        admission.spec.require_parent(&tx)?;
        let state = Arc::new(BridgeAbortState {
            lease: a.lock.clone(),
            process: winbridge_platform::infrastructure::stamp(std::process::id())
                .map_err(storage)?,
            admission: admission.clone(),
            binding,
            before: root.clone(),
            runtime: runtime.clone(),
            runtime_identity: runtime_identity.clone(),
        });
        let spec = AbortSpec {
            update_id: root.update_id,
            owner_id: a.owner_id.clone(),
            owner_epoch: a.epoch,
            original_phase: UpdatePhase::Requested,
            runtime_directory: runtime.to_string_lossy().into_owned(),
            runtime_identity,
            source_digest: None,
            build_digest: None,
            candidate_digest: None,
            accepted_at_ms: now_ms()?.max(root.updated_at_ms),
        };
        // Snapshot before the small gate lock; no SQL/foreign IPC under that
        // in-memory mutex. A failed post-reservation outcome never clears it.
        tx.commit().map_err(storage)?;
        let mut gate = a.bridge_abort.lock().map_err(storage)?;
        if gate.is_some() {
            return Err(fail(
                JournalErrorCode::InstallationBusy,
                "Original abort already reserved",
            ));
        }
        *gate = Some(state.clone());
        drop(gate);
        Ok(BridgeAbortIntentExecution {
            authority: UpdateAuthority {
                lock: a.lock.clone(),
                bridge_action: a.bridge_action.clone(),
                bridge_action_permit: None,
                bridge_abort: a.bridge_abort.clone(),
                bridge_abort_permit: Some(state),
                directory: a.directory.clone(),
                installation_id: a.installation_id.clone(),
                scope_sha256: a.scope_sha256.clone(),
                epoch: a.epoch,
                owner_id: a.owner_id.clone(),
            },
            spec,
            issued: false,
            expected: None,
            known: false,
            cleanup_bound: false,
        })
    }
    pub(crate) fn issue_original_bridge_abort_intent(
        &mut self,
        e: &mut BridgeAbortIntentExecution,
    ) -> Result<()> {
        self.issue_bridge_abort_intent_using(e, || Ok(()))
    }
    fn issue_bridge_abort_intent_using(
        &mut self,
        e: &mut BridgeAbortIntentExecution,
        acknowledge: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        require_execution(self, e)?;
        if e.issued {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Original abort intent already issued; observe without reissue",
            ));
        }
        e.issued = true;
        let expected = &mut e.expected;
        let (record, fresh) = self.admit_abort_using(&e.authority, e.spec.clone(), |r, root| {
            *expected = Some((r.clone(), root.clone()))
        })?;
        acknowledge()?;
        if !fresh || !e.expected.as_ref().is_some_and(|(r, _)| *r == record) {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Existing receipt is not this original abort COMMIT",
            ));
        }
        e.known = true;
        Ok(())
    }
    pub(crate) fn observe_original_bridge_abort_intent(
        &mut self,
        e: &mut BridgeAbortIntentExecution,
    ) -> Result<Option<AbortRecord>> {
        require_execution(self, e)?;
        if !e.issued {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Unissued abort cannot be observed as a COMMIT",
            ));
        }
        let Some((expected, root)) = &e.expected else {
            return Ok(None);
        };
        let tx = self.connection.transaction().map_err(storage)?;
        check_intent_authority(&tx, &e.authority, &e.spec.update_id)?;
        let observed = match abort::read(&tx, &e.spec.update_id) {
            Ok(r)
                if r == *expected
                    && record(&tx, &e.spec.update_id)? == *root
                    && r.phase == AbortPhase::Intent
                    && !r.cleanup_verified =>
            {
                Some(r)
            }
            Err(err) if err.code == JournalErrorCode::NotFound && !e.known => None,
            Err(err) => return Err(err),
            _ => {
                return Err(fail(
                    JournalErrorCode::PreconditionsChanged,
                    "Original abort receipt/root regressed or changed",
                ))
            }
        };
        tx.commit().map_err(storage)?;
        if observed.is_some() {
            e.known = true;
        }
        Ok(observed)
    }
}
