//! Durable bridge Active receipt in existing supervisor storage. No legacy
//! parent-epoch fabrication, cold-row permit or generic effect authorization.
use super::*;
use winbridge_protocol::update::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeHandoffSpec {
    pub binding: UpdaterBridgeHandoffBinding,
    pub ready: UpdaterBridgeReady,
    pub supervisor: SupervisorSpec,
}
#[must_use = "Retain this same original attempt/owner after uncertain COMMIT; Observe, never reissue"]
pub struct BridgeHandoffAttempt {
    spec: BridgeHandoffSpec,
    owner_id: String,
    owner_epoch: u64,
    process: SupervisorProcess,
    issued: bool,
}
/// Known result of this original process's issued attempt. No Deserialize,
/// Clone or constructor from a saved supervisor/receipt. Still no effects.
pub struct BridgeHandoffCommit {
    record: SupervisorRecord,
    receipt: UpdaterBridgeHandoffReceipt,
}
impl BridgeHandoffCommit {
    pub fn record(&self) -> &SupervisorRecord {
        &self.record
    }
    pub fn receipt(&self) -> &UpdaterBridgeHandoffReceipt {
        &self.receipt
    }
}
impl BridgeHandoffAttempt {
    pub fn spec(&self) -> &BridgeHandoffSpec {
        &self.spec
    }
    pub fn issued(&self) -> bool {
        self.issued
    }
}
fn invalid(message: &str) -> JournalError {
    fail(JournalErrorCode::PreconditionsChanged, message)
}
fn current_process() -> Result<SupervisorProcess> {
    winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)
}
impl BridgeHandoffSpec {
    fn validate(&self, c: &Connection, admission: &BridgeAdmission) -> Result<()> {
        let b = &self.binding;
        let ready = &self.ready;
        let spec = &self.supervisor;
        let original = &admission.spec;
        let parent = original.require_parent(c)?;
        let epoch =
            ready
                .original_owner_epoch
                .checked_add(if ready.from_schema == ready.to_schema {
                    1
                } else {
                    2
                });
        let runtime = Path::new(&spec.runtime_directory);
        let image = runtime
            .join("update-bridge")
            .join(&original.session_id)
            .join("supervisor/winbridge-update.exe");
        let endpoint = winbridge_transport::supervisor::endpoint(
            &runtime.join("update-state"),
            &updater_bridge_control_endpoint_id(b).map_err(|e| invalid(&e))?,
        )
        .map_err(storage)?;
        if !Uuid::parse_str(&b.request_id).is_ok_and(|u| u.to_string() == b.request_id)
            || b.session_id != original.session_id
            || b.launch_id != original.launch_id
            || b.ready_sha256 != updater_bridge_ready_sha256(ready).map_err(|e| invalid(&e))?
            || !valid_hash(&b.token_sha256, &[64])
            || b.keeper.phase != KeeperLaunchPhase::ReadyConfirmed
            || b.keeper.launch_id != original.launch_id
            || b.keeper.ticket_sha256 != ready.creation.ticket_sha256
            || b.keeper.process.as_ref() != Some(&admission.updater)
            || b.keeper.expires_at_ms != original.startup_deadline_at_ms
            || b.keeper.reason.as_ref().is_some_and(|r| r.len() > 4096)
            || ready.bridge_ready_version != UPDATER_BRIDGE_READY_CONTRACT
            || ready.creation.session_id != original.session_id
            || ready.creation.launch_id != original.launch_id
            || ready.creation.envelope_sha256 != original.envelope_sha256
            || ready.creation.process != admission.updater
            || ready.creation.expires_at_ms != original.startup_deadline_at_ms
            || !valid_hash(&ready.creation.ticket_sha256, &[64])
            || ready.worker != original.worker
            || ready.request != original.request
            || ready.update_id != admission.update.update_id
            || ready.owner_id != admission.owner_id
            || ready.owner_epoch != admission.owner_epoch
            || epoch != Some(ready.owner_epoch)
            || ready.to_schema != UPDATE_SCHEMA_VERSION
            || !(25..=ready.to_schema).contains(&ready.from_schema)
            || parent.selected.owner_id.as_ref() != Some(&ready.original_owner_id)
            || parent.selected.owner_epoch != Some(ready.original_owner_epoch)
            || ready.admitted_at_ms != admission.admitted_at_ms
            || spec.launch_id != original.launch_id
            || spec.update_id != ready.update_id
            || spec.parent != original.worker.process
            || spec.parent_owner_id != ready.original_owner_id
            || spec.parent_epoch != ready.original_owner_epoch
            || spec.worker.as_ref() != Some(&original.worker)
            || spec.accepted_at_ms != original.prepared_at_ms
            || spec.startup_deadline_at_ms != Some(original.startup_deadline_at_ms)
            || spec.token_sha256 != b.token_sha256
            || spec.endpoint != endpoint
            || spec.excluded_domain.as_ref() != Some(&ready.creation.excluded_job)
            || !runtime.is_absolute()
            || Path::new(&spec.image_path) != image
            || Path::new(&spec.config_path) != runtime.join("winbridge-update.local.json")
            || spec.image_sha256 != ready.creation.image.sha256
            || spec.image_identity != ready.creation.image.file_identity
            || spec.config_sha256 != ready.creation.config.sha256
        {
            return Err(invalid(
                "Bridge Handoff changed original admission/Ready/keeper/owner/runtime binding",
            ));
        }
        Ok(())
    }
}
fn absence(c: &Connection, id: &str) -> Result<()> {
    let found: bool = c
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM supervisor_launches WHERE update_id=?1 OR launch_id=?1)",
            [id],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if found {
        Err(fail(
            JournalErrorCode::KeyConflict,
            "Existing supervisor cannot become a new original Handoff attempt",
        ))
    } else {
        Ok(())
    }
}
fn require_attempt(
    a: &UpdateAuthority,
    attempt: &BridgeHandoffAttempt,
    process: &SupervisorProcess,
) -> Result<()> {
    if a.owner_id != attempt.owner_id
        || a.epoch != attempt.owner_epoch
        || process != &attempt.process
    {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original Handoff owner/process changed; no takeover",
        ));
    }
    Ok(())
}
fn confirmed(
    c: &Connection,
    a: &UpdateAuthority,
    attempt: &BridgeHandoffAttempt,
) -> Result<Option<BridgeHandoffCommit>> {
    let raw: Option<String> = c
        .query_row(
            "SELECT record FROM supervisor_receipts WHERE launch_id=?1 AND phase=?2",
            params![
                attempt.spec.supervisor.launch_id,
                encode(&SupervisorPhase::Active)?
            ],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage)?;
    let Some(raw) = raw else { return Ok(None) };
    let initial: SupervisorRecord = decode(&raw)?;
    let r = supervisor::read(c, &attempt.spec.supervisor.launch_id)?;
    if initial.spec != attempt.spec.supervisor
        || r != initial
        || initial.phase != SupervisorPhase::Active
        || initial.revision != 0
        || initial.owner_id.as_deref() != Some(&a.owner_id)
        || initial.owner_epoch != Some(a.epoch)
        || initial.process.as_ref() != Some(&attempt.process)
        || initial.updated_at_ms < attempt.spec.ready.admitted_at_ms
        || initial.updated_at_ms >= attempt.spec.ready.creation.expires_at_ms
    {
        return Err(invalid(
            "Original Handoff receipt/current supervisor changed",
        ));
    }
    Ok(Some(BridgeHandoffCommit {
        receipt: UpdaterBridgeHandoffReceipt {
            binding: attempt.spec.binding.clone(),
            ready: attempt.spec.ready.clone(),
            committed_at_ms: initial.updated_at_ms,
        },
        record: initial,
    }))
}
impl UpdateJournal {
    #[cfg(test)]
    pub(in crate::journal) fn begin_bridge_handoff_fixture(
        &mut self,
        a: &UpdateAuthority,
        admission: &BridgeAdmissionCommit,
        spec: BridgeHandoffSpec,
        process: SupervisorProcess,
    ) -> Result<BridgeHandoffAttempt> {
        self.begin_bridge_handoff_using(a, admission, spec, process)
    }
    #[cfg(test)]
    pub(in crate::journal) fn commit_bridge_handoff_fixture(
        &mut self,
        a: &UpdateAuthority,
        attempt: &mut BridgeHandoffAttempt,
        process: &SupervisorProcess,
        at: u64,
        after: impl FnOnce() -> Result<()>,
    ) -> Result<BridgeHandoffCommit> {
        self.commit_bridge_handoff_using(a, attempt, process, || Ok(at), after)
    }
    #[cfg(test)]
    pub(in crate::journal) fn observe_bridge_handoff_fixture(
        &mut self,
        a: &UpdateAuthority,
        attempt: &BridgeHandoffAttempt,
        process: &SupervisorProcess,
    ) -> Result<Option<BridgeHandoffCommit>> {
        self.observe_bridge_handoff_using(a, attempt, process)
    }
    pub fn begin_bridge_handoff(
        &mut self,
        a: &UpdateAuthority,
        admission: &BridgeAdmissionCommit,
        spec: BridgeHandoffSpec,
    ) -> Result<BridgeHandoffAttempt> {
        self.begin_bridge_handoff_using(a, admission, spec, current_process()?)
    }
    fn begin_bridge_handoff_using(
        &mut self,
        a: &UpdateAuthority,
        admission: &BridgeAdmissionCommit,
        spec: BridgeHandoffSpec,
        process: SupervisorProcess,
    ) -> Result<BridgeHandoffAttempt> {
        self.require_original_bridge_admission(a, admission)?;
        spec.validate(&self.connection, admission.record())?;
        if admission.record().updater != process
            || Path::new(&spec.supervisor.runtime_directory).join("update-state") != self.directory
        {
            return Err(invalid(
                "Handoff requires the original actual fresh process/runtime",
            ));
        }
        absence(&self.connection, &spec.supervisor.launch_id)?;
        absence(&self.connection, &spec.supervisor.update_id)?;
        Ok(BridgeHandoffAttempt {
            spec,
            owner_id: a.owner_id.clone(),
            owner_epoch: a.epoch,
            process,
            issued: false,
        })
    }
    pub fn commit_bridge_handoff(
        &mut self,
        a: &UpdateAuthority,
        attempt: &mut BridgeHandoffAttempt,
    ) -> Result<BridgeHandoffCommit> {
        self.commit_bridge_handoff_using(a, attempt, &current_process()?, now_ms, || Ok(()))
    }
    fn commit_bridge_handoff_using(
        &mut self,
        a: &UpdateAuthority,
        attempt: &mut BridgeHandoffAttempt,
        process: &SupervisorProcess,
        clock: impl FnOnce() -> Result<u64>,
        after_commit: impl FnOnce() -> Result<()>,
    ) -> Result<BridgeHandoffCommit> {
        self.check_directory(a)?;
        require_attempt(a, attempt, process)?;
        if attempt.issued {
            return Err(invalid(
                "Original Handoff already issued; Observe same attempt, never reissue",
            ));
        }
        attempt.issued = true;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        check_authority(&tx, a)?;
        let original = bridge_admission::read(&tx, &attempt.spec.binding.session_id)?
            .ok_or_else(|| invalid("Original bridge admission missing"))?;
        attempt.spec.validate(&tx, &original)?;
        if record(&tx, &original.update.update_id)? != original.update {
            return Err(invalid("Bridge root changed before original Handoff"));
        }
        absence(&tx, &attempt.spec.supervisor.launch_id)?;
        absence(&tx, &attempt.spec.supervisor.update_id)?;
        if supervisor::active(&tx)? {
            return Err(fail(
                JournalErrorCode::InstallationBusy,
                "Another supervisor is still active",
            ));
        }
        let at = clock()?;
        if at < attempt.spec.ready.admitted_at_ms || at >= attempt.spec.ready.creation.expires_at_ms
        {
            return Err(invalid("Original Handoff deadline expired; no renewal"));
        }
        let r = SupervisorRecord {
            schema_version: 1,
            spec: attempt.spec.supervisor.clone(),
            phase: SupervisorPhase::Active,
            revision: 0,
            process: Some(process.clone()),
            owner_id: Some(a.owner_id.clone()),
            owner_epoch: Some(a.epoch),
            updated_at_ms: at,
            reason:
                "Original bridge Handoff confirmed; live control interlock required before effects"
                    .into(),
        };
        one(tx
            .execute(
                "INSERT INTO supervisor_launches VALUES(?1,?2,?3,0,1,?4)",
                params![
                    r.spec.update_id,
                    r.spec.launch_id,
                    encode(&r.spec)?,
                    encode(&r)?
                ],
            )
            .map_err(storage)?)?;
        one(tx
            .execute(
                "INSERT INTO supervisor_receipts VALUES(?1,?2,?3)",
                params![r.spec.launch_id, encode(&r.phase)?, encode(&r)?],
            )
            .map_err(storage)?)?;
        let known = confirmed(&tx, a, attempt)?
            .ok_or_else(|| invalid("Original Handoff readback missing"))?;
        tx.commit().map_err(storage)?;
        after_commit()?;
        Ok(known)
    }
    pub fn observe_bridge_handoff(
        &mut self,
        a: &UpdateAuthority,
        attempt: &BridgeHandoffAttempt,
    ) -> Result<Option<BridgeHandoffCommit>> {
        self.observe_bridge_handoff_using(a, attempt, &current_process()?)
    }
    fn observe_bridge_handoff_using(
        &mut self,
        a: &UpdateAuthority,
        attempt: &BridgeHandoffAttempt,
        process: &SupervisorProcess,
    ) -> Result<Option<BridgeHandoffCommit>> {
        self.check_directory(a)?;
        require_attempt(a, attempt, process)?;
        if !attempt.issued {
            return Err(invalid("Observation cannot issue an original Handoff"));
        }
        let tx = self.connection.transaction().map_err(storage)?;
        check_owner_identity(&tx, a)?;
        let known = confirmed(&tx, a, attempt)?;
        tx.commit().map_err(storage)?;
        Ok(known)
    }
}
/// Historical integrity only. This never mints the original attempt/COMMIT or
/// permits effects; generic bridge lifecycle remains blocked pending interlock.
pub(super) fn require_supervisor(c: &Connection, r: &SupervisorRecord) -> Result<bool> {
    let Some(admission) = bridge_admission::read(c, &r.spec.update_id)? else {
        return Ok(false);
    };
    let parent = admission.spec.require_parent(c)?;
    if r.spec.launch_id != admission.spec.launch_id
        || r.spec.parent != admission.spec.worker.process
        || r.spec.worker.as_ref() != Some(&admission.spec.worker)
        || r.spec.parent_owner_id != parent.selected.owner_id.as_deref().unwrap_or("")
        || Some(r.spec.parent_epoch) != parent.selected.owner_epoch
        || r.owner_id.as_deref() != Some(&admission.owner_id)
        || r.owner_epoch != Some(admission.owner_epoch)
        || r.process.as_ref() != Some(&admission.updater)
        || r.spec.accepted_at_ms != admission.spec.prepared_at_ms
        || r.spec.startup_deadline_at_ms != Some(admission.spec.startup_deadline_at_ms)
        || !matches!(
            r.phase,
            SupervisorPhase::Active | SupervisorPhase::Keeper | SupervisorPhase::Stopped
        )
    {
        return Err(fail(
            JournalErrorCode::Corrupt,
            "Bridge supervisor differs from retained admission/actual acquired owner",
        ));
    }
    let raw: String = c
        .query_row(
            "SELECT record FROM supervisor_receipts WHERE launch_id=?1 AND phase=?2",
            params![r.spec.launch_id, encode(&SupervisorPhase::Active)?],
            |r| r.get(0),
        )
        .map_err(storage)?;
    let initial: SupervisorRecord = decode(&raw)?;
    if initial.spec != r.spec
        || initial.phase != SupervisorPhase::Active
        || initial.revision != 0
        || initial.process != r.process
        || initial.owner_id != r.owner_id
        || initial.owner_epoch != r.owner_epoch
        || initial.updated_at_ms < admission.admitted_at_ms
        || initial.updated_at_ms >= admission.spec.startup_deadline_at_ms
    {
        return Err(fail(
            JournalErrorCode::Corrupt,
            "Bridge supervisor lost its original timely Active receipt",
        ));
    }
    Ok(true)
}
