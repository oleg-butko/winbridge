//! Original action reservation and narrow baseline callbacks under the same
//! physical owner lease. Serialized facts never construct a live capability.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(any(windows, test))]
use winbridge_protocol::update::UpdaterBridgeActionApproval;
use winbridge_protocol::update::{
    SupervisorPhase, SupervisorProcess, UpdaterBridgeActionBinding, UpdaterBridgeActionFamily,
};

pub(super) struct BridgeActionState {
    binding: Arc<BridgeActionBinding>,
    approved: AtomicBool,
    completed: AtomicBool,
}

/// Owned callback capability, constructed only from the original native worker
/// approval. It never exposes a generic writable authority or a wire constructor.
#[cfg(any(windows, test))]
pub struct BridgeBaselineExecution {
    authority: UpdateAuthority,
    approval: UpdaterBridgeActionApproval,
    capture_issued: bool,
    capture_failure: Option<String>,
    expected_receipt: Option<crate::runtime_baseline::RuntimeBaselineReceipt>,
    complete_known: bool,
}
#[cfg(any(windows, test))]
impl BridgeBaselineExecution {
    #[cfg(test)]
    pub(in crate::journal) fn fixture_authority(&self) -> &UpdateAuthority {
        &self.authority
    }
    pub fn approval(&self) -> &UpdaterBridgeActionApproval {
        &self.approval
    }
    pub fn capture_issued(&self) -> bool {
        self.capture_issued
    }
    pub fn capture_failure(&self) -> Option<&str> {
        self.capture_failure.as_deref()
    }
    pub(crate) fn retain_capture_failure(&mut self, message: &str) {
        if self.capture_issued && self.capture_failure.is_none() {
            let message: String = message
                .chars()
                .filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
                .take(1000)
                .collect();
            self.capture_failure = Some(if message.trim().is_empty() {
                "Original baseline capture unconfirmed; observe without reissue".into()
            } else {
                message
            });
        }
    }
    pub fn complete_known(&self) -> bool {
        self.complete_known
    }
    pub(crate) fn capture_inputs(
        &mut self,
    ) -> Result<(
        &UpdateAuthority,
        &winbridge_protocol::LoadedWorkerIdentity,
        &mut Option<crate::runtime_baseline::RuntimeBaselineReceipt>,
    )> {
        if self.capture_issued {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Baseline capture already issued; observe original receipt, never reissue",
            ));
        }
        self.capture_issued = true;
        Ok((
            &self.authority,
            &self.approval.loaded_worker,
            &mut self.expected_receipt,
        ))
    }
}

// All other mutators continue to use check_authority, which rejects ANY occupied
// gate even when passed this derived authority. Only the baseline driver enters
// this narrowly scoped check, before/inside each of its actual CAS callbacks.
pub(super) fn check_baseline_authority(
    c: &Connection,
    a: &UpdateAuthority,
    id: &str,
) -> Result<()> {
    let Some(permit) = &a.bridge_action_permit else {
        return check_authority(c, a);
    };
    check_owner_identity(c, a)?;
    super::bridge_abort::require_unreserved(a)?;
    let gate = a.bridge_action.lock().map_err(storage)?;
    if !gate
        .as_ref()
        .is_some_and(|current| Arc::ptr_eq(current, permit))
        || !permit.approved.load(Ordering::Acquire)
        || permit.completed.load(Ordering::Acquire)
        || permit.binding.update_id != id
        || permit.binding.family != "runtime_baseline"
        || permit.binding.root_revision != 0
        || permit.binding.root_phase != UpdatePhase::Requested
    {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original baseline action capability changed or retired",
        ));
    }
    drop(gate);
    let root = record(c, id)?;
    if root.phase != UpdatePhase::Requested
        || root.revision > 2
        || !bridge_admission::pending(c, id)?
        || winbridge_protocol::update::updater_bridge_baseline_input_sha256(&root.request)
            .map_err(storage)?
            != permit.binding.input_sha256
    {
        return Err(fail(
            JournalErrorCode::RevisionConflict,
            "Baseline callback changed its exact root/phase/revision/input",
        ));
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub struct BridgeActionBinding {
    pub action_id: String,
    pub handoff_request_id: String,
    pub update_id: String,
    pub root_revision: u64,
    pub root_phase: UpdatePhase,
    /// Domain of the first trusted driver, not a wire dispatch name.
    pub family: &'static str,
    pub input_sha256: String,
}

/// Retain across caller cancellation and unknown worker replies. Dropping this
/// object does NOT clear the fence in the owner. It also retains the SAME lock
/// file handle if the ordinary authority is dropped. No Clone/Deserialize.
#[must_use = "Retain the original action across unknown outcomes; never create a replacement"]
pub struct BridgeActionReservation {
    binding: Arc<BridgeActionBinding>,
    gate: Arc<Mutex<Option<Arc<BridgeActionState>>>>,
    state: Arc<BridgeActionState>,
    _lock: Arc<File>,
    owner_id: String,
    owner_epoch: u64,
    session_id: String,
    handoff: winbridge_protocol::update::SupervisorRecord,
    process: SupervisorProcess,
    issued: bool,
}
impl BridgeActionReservation {
    pub fn binding(&self) -> &BridgeActionBinding {
        &self.binding
    }
    pub fn issued(&self) -> bool {
        self.issued
    }
    pub fn wire_binding(&self) -> UpdaterBridgeActionBinding {
        UpdaterBridgeActionBinding {
            action_id: self.binding.action_id.clone(),
            handoff_request_id: self.binding.handoff_request_id.clone(),
            session_id: self.session_id.clone(),
            launch_id: self.handoff.spec.launch_id.clone(),
            update_id: self.binding.update_id.clone(),
            owner_id: self.owner_id.clone(),
            owner_epoch: self.owner_epoch,
            root_revision: self.binding.root_revision,
            family: UpdaterBridgeActionFamily::RuntimeBaseline,
            input_sha256: self.binding.input_sha256.clone(),
        }
    }
}

fn require_initial_handoff(
    c: &Connection,
    a: &UpdateAuthority,
    handoff: &winbridge_protocol::update::SupervisorRecord,
    process: &SupervisorProcess,
) -> Result<()> {
    check_owner_identity(c, a)?;
    super::bridge_abort::require_unreserved(a)?;
    let current = supervisor::read(c, &handoff.spec.launch_id)?;
    let root = record(c, &handoff.spec.update_id)?;
    if current != *handoff
        || handoff.phase != SupervisorPhase::Active
        || handoff.revision != 0
        || handoff.process.as_ref() != Some(process)
        || handoff.owner_id.as_deref() != Some(&a.owner_id)
        || handoff.owner_epoch != Some(a.epoch)
        || root.phase != UpdatePhase::Requested
        || root.revision != 0
        || !bridge_admission::pending(c, &root.update_id)?
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "First bridge action requires the same original Active Handoff and unchanged Requested root",
        ));
    }
    Ok(())
}

impl UpdateJournal {
    pub(crate) fn check_runtime_baseline_authority(
        &self,
        a: &UpdateAuthority,
        s: &winbridge_protocol::update::SupervisorRecord,
    ) -> Result<()> {
        self.check_directory(a)?;
        check_baseline_authority(&self.connection, a, &s.spec.update_id)?;
        runtime_baseline::current_supervisor(&self.connection, a, s)
    }
    #[cfg(windows)]
    pub(crate) fn authorize_original_bridge_baseline(
        &mut self,
        a: &UpdateAuthority,
        action: &mut BridgeActionReservation,
        approval: crate::bootstrap::OriginalBridgeControlApproval,
    ) -> Result<BridgeBaselineExecution> {
        self.authorize_original_bridge_baseline_using(
            a,
            action,
            approval.into_receipt(),
            &winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?,
        )
    }
    #[cfg(any(windows, test))]
    fn authorize_original_bridge_baseline_using(
        &mut self,
        a: &UpdateAuthority,
        action: &mut BridgeActionReservation,
        approval: UpdaterBridgeActionApproval,
        process: &SupervisorProcess,
    ) -> Result<BridgeBaselineExecution> {
        self.check_directory(a)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        require_initial_handoff(&tx, a, &action.handoff, process)?;
        let root = record(&tx, &action.binding.update_id)?;
        let gate = a.bridge_action.lock().map_err(storage)?;
        if !action.issued
            || action.state.approved.load(Ordering::Acquire)
            || !Arc::ptr_eq(&action.gate, &a.bridge_action)
            || !gate
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, &action.state))
            || action.owner_id != a.owner_id
            || action.owner_epoch != a.epoch
            || action.process != *process
            || approval.action != action.wire_binding()
            || approval.action.input_sha256
                != winbridge_protocol::update::updater_bridge_baseline_input_sha256(&root.request)
                    .map_err(storage)?
            || approval.loaded_worker.process
                != action
                    .handoff
                    .spec
                    .worker
                    .as_ref()
                    .ok_or_else(|| storage("Original worker missing"))?
                    .process
            || approval.loaded_worker.descriptor.build
                != action.handoff.spec.worker.as_ref().unwrap().build
        {
            return Err(fail(JournalErrorCode::PreconditionsChanged,
                "Original issued action/worker decision/owner/input changed; no callback capability"));
        }
        tx.commit().map_err(storage)?;
        action.state.approved.store(true, Ordering::Release);
        Ok(BridgeBaselineExecution {
            authority: UpdateAuthority {
                lock: a.lock.clone(),
                bridge_action: a.bridge_action.clone(),
                bridge_action_permit: Some(action.state.clone()),
                bridge_abort: a.bridge_abort.clone(),
                bridge_abort_permit: None,
                directory: a.directory.clone(),
                installation_id: a.installation_id.clone(),
                scope_sha256: a.scope_sha256.clone(),
                epoch: a.epoch,
                owner_id: a.owner_id.clone(),
            },
            approval,
            capture_issued: false,
            capture_failure: None,
            expected_receipt: None,
            complete_known: false,
        })
    }
    #[cfg(any(windows, test))]
    pub(crate) fn observe_original_bridge_baseline(
        &mut self,
        action: &BridgeActionReservation,
        execution: &mut BridgeBaselineExecution,
    ) -> Result<bool> {
        let a = &execution.authority;
        self.check_directory(a)?;
        if execution.approval.action != action.wire_binding()
            || !a
                .bridge_action_permit
                .as_ref()
                .is_some_and(|p| Arc::ptr_eq(p, &action.state))
        {
            return Err(fail(
                JournalErrorCode::StaleOwner,
                "Original baseline observer changed",
            ));
        }
        // Read-only observation of this SAME owned capture after an uncertain
        // COMMIT. It cannot reconstruct a capability or issue another capture.
        let tx = self.connection.transaction().map_err(storage)?;
        check_owner_identity(&tx, a)?;
        let gate = a.bridge_action.lock().map_err(storage)?;
        if !gate
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, &action.state))
            || !action.state.approved.load(Ordering::Acquire)
        {
            return Err(fail(
                JournalErrorCode::StaleOwner,
                "Original baseline action is no longer current",
            ));
        }
        drop(gate);
        let root = record(&tx, &action.binding.update_id)?;
        if root.phase != UpdatePhase::Requested
            || root.revision > 2
            || (!execution.capture_issued && root.revision != 0)
            || winbridge_protocol::update::updater_bridge_baseline_input_sha256(&root.request)
                .map_err(storage)?
                != action.binding.input_sha256
        {
            return Err(fail(
                JournalErrorCode::RevisionConflict,
                "Original baseline observation lost its phase/revision/input",
            ));
        }
        let view = runtime_baseline::read(&tx, &action.binding.update_id)?;
        let known = match (&execution.expected_receipt, &view.receipt) {
            (Some(expected), Some(actual)) if expected == actual => true,
            (_, Some(_)) => {
                return Err(fail(
                    JournalErrorCode::PreconditionsChanged,
                    "Baseline receipt is not this original capture",
                ))
            }
            _ => false,
        };
        if execution.complete_known && !known {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Original baseline completion regressed",
            ));
        }
        tx.commit().map_err(storage)?;
        if known {
            execution.complete_known = true;
            action.state.completed.store(true, Ordering::Release);
        }
        Ok(known)
    }
    /// Data projection of this original execution only. A later successful RPC
    /// must not erase an unconfirmed physical capture, or create a new grant.
    #[cfg(any(windows, test))]
    pub(crate) fn original_bridge_baseline_control_observation(
        &mut self,
        action: &BridgeActionReservation,
        execution: &mut BridgeBaselineExecution,
    ) -> Result<winbridge_protocol::update::UpdaterBridgeControlResult> {
        use winbridge_protocol::update::UpdaterBridgeControlResult;
        let complete = self.observe_original_bridge_baseline(action, execution)?;
        let approval = Box::new(execution.approval().clone());
        if complete {
            Ok(UpdaterBridgeControlResult::BaselineCaptured {
                baseline: self.runtime_baseline(&approval.action.update_id)?.view(),
                approval,
            })
        } else if let Some(message) = execution.capture_failure() {
            Ok(UpdaterBridgeControlResult::BaselineUnconfirmed {
                approval,
                message: message.into(),
            })
        } else {
            Ok(UpdaterBridgeControlResult::Approved { approval })
        }
    }
    /// Freeze ALL ordinary authority callbacks before the first worker RPC.
    /// The Handoff object must come from this live process's known COMMIT.
    /// The reservation cannot approve itself or unlock the ordinary owner.
    /// Native original-worker proof is required for scoped baseline callbacks.
    pub fn reserve_bridge_baseline_action(
        &mut self,
        a: &UpdateAuthority,
        handoff: &BridgeHandoffCommit,
        input_sha256: &str,
    ) -> Result<BridgeActionReservation> {
        let process =
            winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?;
        self.reserve_bridge_baseline_action_using(a, handoff, input_sha256, process)
    }
    fn reserve_bridge_baseline_action_using(
        &mut self,
        a: &UpdateAuthority,
        handoff: &BridgeHandoffCommit,
        input_sha256: &str,
        process: SupervisorProcess,
    ) -> Result<BridgeActionReservation> {
        self.check_directory(a)?;
        if !valid_hash(input_sha256, &[64]) {
            return Err(fail(
                JournalErrorCode::InvalidRequest,
                "Invalid action input hash",
            ));
        }
        // Acquire SQLite BEFORE the small in-memory gate lock, matching all
        // ordinary writer checks. Never hold either across foreign IPC.
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        require_initial_handoff(&tx, a, handoff.record(), &process)?;
        let mut gate = a.bridge_action.lock().map_err(storage)?;
        if gate.is_some() {
            return Err(fail(
                JournalErrorCode::InstallationBusy,
                "Original action already reserved",
            ));
        }
        let binding = Arc::new(BridgeActionBinding {
            action_id: Uuid::new_v4().to_string(),
            handoff_request_id: handoff.receipt().binding.request_id.clone(),
            update_id: handoff.record().spec.update_id.clone(),
            root_revision: 0,
            root_phase: UpdatePhase::Requested,
            family: "runtime_baseline",
            input_sha256: input_sha256.into(),
        });
        let state = Arc::new(BridgeActionState {
            binding: binding.clone(),
            approved: AtomicBool::new(false),
            completed: AtomicBool::new(false),
        });
        tx.commit().map_err(storage)?;
        *gate = Some(state.clone());
        Ok(BridgeActionReservation {
            binding,
            gate: a.bridge_action.clone(),
            state,
            _lock: a.lock.clone(),
            owner_id: a.owner_id.clone(),
            owner_epoch: a.epoch,
            session_id: handoff.receipt().binding.session_id.clone(),
            handoff: handoff.record().clone(),
            process,
            issued: false,
        })
    }

    /// Set before sending the worker request. An unknown return permits only
    /// observation of this same object; it never permits another send.
    pub fn issue_bridge_baseline_action(
        &mut self,
        a: &UpdateAuthority,
        action: &mut BridgeActionReservation,
    ) -> Result<()> {
        let process =
            winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?;
        self.issue_bridge_baseline_action_using(a, action, &process)
    }
    fn issue_bridge_baseline_action_using(
        &mut self,
        a: &UpdateAuthority,
        action: &mut BridgeActionReservation,
        process: &SupervisorProcess,
    ) -> Result<()> {
        self.check_directory(a)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        require_initial_handoff(&tx, a, &action.handoff, process)?;
        let gate = a.bridge_action.lock().map_err(storage)?;
        if action.issued
            || !Arc::ptr_eq(&action.gate, &a.bridge_action)
            || action.owner_id != a.owner_id
            || action.owner_epoch != a.epoch
            || action.process != *process
            || !gate.as_ref().is_some_and(|b| Arc::ptr_eq(b, &action.state))
        {
            return Err(fail(JournalErrorCode::PreconditionsChanged,
                "Original action already issued or its owner/binding changed; observe without resending"));
        }
        tx.commit().map_err(storage)?;
        action.issued = true;
        Ok(())
    }
}

#[cfg(test)]
impl UpdateJournal {
    pub(in crate::journal) fn authorize_bridge_baseline_fixture(
        &mut self,
        a: &UpdateAuthority,
        action: &mut BridgeActionReservation,
        approval: UpdaterBridgeActionApproval,
        process: &SupervisorProcess,
    ) -> Result<BridgeBaselineExecution> {
        self.authorize_original_bridge_baseline_using(a, action, approval, process)
    }
    pub(in crate::journal) fn reserve_bridge_baseline_fixture(
        &mut self,
        a: &UpdateAuthority,
        handoff: &BridgeHandoffCommit,
        input: &str,
        process: SupervisorProcess,
    ) -> Result<BridgeActionReservation> {
        self.reserve_bridge_baseline_action_using(a, handoff, input, process)
    }
    pub(in crate::journal) fn issue_bridge_baseline_fixture(
        &mut self,
        a: &UpdateAuthority,
        action: &mut BridgeActionReservation,
        process: &SupervisorProcess,
    ) -> Result<()> {
        self.issue_bridge_baseline_action_using(a, action, process)
    }
}
