//! First action reservation under the same physical owner lease. No worker
//! decision, callback authority, effect permission or cold reconstruction.
use super::*;
use winbridge_protocol::update::{SupervisorPhase, SupervisorProcess};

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
    gate: Arc<Mutex<Option<Arc<BridgeActionBinding>>>>,
    _lock: Arc<File>,
    owner_id: String,
    owner_epoch: u64,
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
}

fn require_initial_handoff(
    c: &Connection,
    a: &UpdateAuthority,
    handoff: &winbridge_protocol::update::SupervisorRecord,
    process: &SupervisorProcess,
) -> Result<()> {
    check_owner_identity(c, a)?;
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
    /// Freeze ALL ordinary authority callbacks before the first worker RPC.
    /// The Handoff object must come from this live process's known COMMIT.
    /// This reservation deliberately has no approval/unlock API: the worker
    /// decision and action-scoped callback path are not implemented yet.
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
        tx.commit().map_err(storage)?;
        *gate = Some(binding.clone());
        Ok(BridgeActionReservation {
            binding,
            gate: a.bridge_action.clone(),
            _lock: a.lock.clone(),
            owner_id: a.owner_id.clone(),
            owner_epoch: a.epoch,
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
            || !gate
                .as_ref()
                .is_some_and(|b| Arc::ptr_eq(b, &action.binding))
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
