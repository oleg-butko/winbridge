//! Original update graph protected by the existing owner lock during offline repair.
use super::*;
use crate::{runtime_replacement::RuntimeReplacementRecord, state_backup::StateBackupPhase};
use winbridge_protocol::update::{SupervisorProcess, WorkerStateBackupReport};

pub(crate) struct RollbackEvidence {
    _lock: File,
    snapshot: RollbackSnapshot,
}
impl std::ops::Deref for RollbackEvidence {
    type Target = RollbackSnapshot;
    fn deref(&self) -> &Self::Target {
        &self.snapshot
    }
}
/// Historical evidence only. A readonly snapshot never carries the owner lock.
pub(crate) struct RollbackSnapshot {
    failed_creation: Option<Box<crate::activation::ActivationRecord>>,
    pub writer: Option<crate::activation::ActivationWriterRecord>,
    pub replacement: RuntimeReplacementRecord,
    pub backup: WorkerStateBackupReport,
    pub supervisor: SupervisorProcess,
    pub root: UpdateRecord,
    pub info: UpdateJournalInfo,
}

pub(crate) fn lock_idle(
    directory: &Path,
    scope: &str,
    key: &str,
) -> Result<(File, UpdateJournalInfo)> {
    // A freshly initialized Standard installation can reach Prepare before any
    // updater has created its owner lock. Use the same lock as normal admission.
    let lock = owner_lock(directory)?;
    winbridge_platform::require_single_link_handle(&lock).map_err(storage)?;
    let mut db = connection(&directory.join("updates.sqlite"), true)?;
    let tx = db.transaction().map_err(storage)?;
    let info = info(&tx)?;
    let used = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM updates WHERE key=?1)",
            [key],
            |row| row.get::<_, bool>(0),
        )
        .map_err(storage)?;
    if info.schema_version != UPDATE_SCHEMA_VERSION
        || info.scope_sha256 != scope
        || info.active_update_id.is_some()
        || used
    {
        return Err(bad(
            "Rollback checkpoint requires an idle installation and a new update key",
        ));
    }
    tx.commit().map_err(storage)?;
    Ok((lock, info))
}

pub(crate) fn lock(directory: &Path, scope: &str, id: &str) -> Result<RollbackEvidence> {
    lock_mode(directory, scope, id, None)
}
pub(crate) fn lock_unfinalized(
    directory: &Path,
    scope: &str,
    id: &str,
    writer: &crate::activation::ActivationWriterRecord,
) -> Result<RollbackEvidence> {
    lock_mode(directory, scope, id, Some(writer))
}
fn lock_mode(
    directory: &Path,
    scope: &str,
    id: &str,
    writer: Option<&crate::activation::ActivationWriterRecord>,
) -> Result<RollbackEvidence> {
    let lock = open_owner_lock(directory, false)?;
    winbridge_platform::require_single_link_handle(&lock).map_err(storage)?;
    let mut db = connection(&directory.join("updates.sqlite"), true)?;
    let tx = db.transaction().map_err(storage)?;
    let snapshot = load(&tx, scope, id, writer.is_some())?;
    if writer.is_some_and(|expected| snapshot.writer.as_ref() != Some(expected)) {
        return Err(bad("Unfinalized writer changed after inspection"));
    }
    tx.commit().map_err(storage)?;
    Ok(RollbackEvidence {
        _lock: lock,
        snapshot,
    })
}
pub(crate) fn inspect_unfinalized(
    directory: &Path,
    scope: &str,
    id: &str,
) -> Result<RollbackSnapshot> {
    check_files(directory)?;
    let mut db = connection(&directory.join("updates.sqlite"), true)?;
    let tx = db.transaction().map_err(storage)?;
    let value = load(&tx, scope, id, true)?;
    tx.commit().map_err(storage)?;
    Ok(value)
}
fn load(tx: &Connection, scope: &str, id: &str, unfinalized: bool) -> Result<RollbackSnapshot> {
    let info = info(tx)?;
    let root = record(tx, id)?;
    if info.schema_version != UPDATE_SCHEMA_VERSION
        || info.active_update_id.as_deref() != Some(id)
        || info.scope_sha256 != scope
        || root.request.expected.scope_sha256 != scope
        || root.request.expected.installation_id != info.installation_id
        || if unfinalized {
            root.phase != UpdatePhase::AwaitingController
        } else {
            !matches!(
                root.phase,
                UpdatePhase::Replacing | UpdatePhase::VerifyingLocal
            )
        }
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "The original replacement must still own the update",
        ));
    }
    let replacement = runtime_replacement::read(tx, id)?
        .ok_or_else(|| bad("Missing original runtime replacement"))?;
    let plan = &replacement.intent.preparation.plan;
    if migrating_owner::owner_stamp(tx)? != (plan.owner_id.clone(), plan.owner_epoch)
        || plan.owner_epoch != info.owner_epoch
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "The updater owner changed or activation was admitted",
        ));
    }
    let (writer, failed_creation) = if unfinalized {
        for table in [
            "activation_finalization_intents",
            "activation_finalization_records",
            "activation_finalization_history",
        ] {
            let count: i64 = tx
                .query_row(
                    &format!("SELECT count(*) FROM {table} WHERE id=?1"),
                    [id],
                    |r| r.get(0),
                )
                .map_err(storage)?;
            if count != 0 {
                return Err(bad(
                    "Finalization was admitted; readonly rollback is forbidden",
                ));
            }
        }
        let graph = activation_lifetime::snapshot(tx, id)?
            .ok_or_else(|| bad("Original lifetime record missing"))?;
        let receiver = &graph.controller.writer.command.binding.physical.process;
        graph
            .lifetime
            .check_offline_recovery(now_ms()?, || {
                winbridge_platform::infrastructure::require_process_gone(receiver)
                    .map_err(|error| format!("Cannot confirm exit of lifetime receiver: {error}"))
            })
            .map_err(|error| bad(&error))?;
        let writer = graph.controller.writer;
        if !matches!(
            writer.state,
            crate::activation::ActivationWriterState::Confirmed { .. }
        ) {
            return Err(bad("Readonly recovery needs confirmed original writer"));
        }
        (Some(writer), None)
    } else {
        let failed =
            activation::require_no_receiver(tx, id, root.phase, root.revision, &replacement)?;
        (None, failed.map(Box::new))
    };
    let supervisor = supervisor::read(tx, &plan.launch_id)?
        .process
        .ok_or_else(|| bad("Missing original replacement supervisor process"))?;
    let backup = state_backup::read(tx, id)?
        .filter(|saved| saved.phase == StateBackupPhase::Verified)
        .and_then(|saved| saved.report)
        .ok_or_else(|| bad("Missing verified final worker backup"))?;
    if writer
        .as_ref()
        .is_some_and(|writer| writer.command.binding.expected_authority != backup.source_authority)
    {
        return Err(bad(
            "Writer predecessor differs from final backup authority",
        ));
    }
    Ok(RollbackSnapshot {
        failed_creation,
        writer,
        replacement,
        backup: *backup,
        supervisor,
        root,
        info,
    })
}

fn bad(message: &str) -> JournalError {
    fail(JournalErrorCode::PreconditionsChanged, message)
}

impl UpdateJournal {
    /// Read-only evidence for a TEST launcher that still holds the original
    /// process handles. This does not acquire ownership or authorize rollback.
    pub fn inspect_failed_creation(
        directory: &Path,
        expected: &UpdateJournalInfo,
        id: &str,
    ) -> Result<Box<crate::activation::ActivationRecord>> {
        check_files(directory)?;
        let mut db = connection(&directory.join("updates.sqlite"), true)?;
        let tx = db.transaction().map_err(storage)?;
        let snapshot = load(&tx, &expected.scope_sha256, id, false)?;
        let failed = snapshot
            .failed_creation
            .ok_or_else(|| bad("No confirmed creation failure"))?;
        if snapshot.info != *expected
            || snapshot.supervisor != failed.intent.context.supervisor
            || snapshot.backup.shutdown_receipt.process != failed.intent.context.previous_worker
        {
            return Err(bad(
                "Failed creation differs from the original supervisor or backup",
            ));
        }
        tx.commit().map_err(storage)?;
        Ok(failed)
    }
}

/// Keep both locks until the TEST launcher has persisted release of its run.
/// This is neither an updater lease nor a permit to restore or start anything.
#[must_use]
pub struct PartialReplacementGuard {
    _owner: RollbackEvidence,
    _worker: crate::shutdown::LockedShutdownState,
}

impl UpdateJournal {
    pub fn lock_partial_replacement(
        directory: &Path,
        expected: &UpdateJournalInfo,
        id: &str,
        state: &Path,
        predecessor: &SupervisorProcess,
    ) -> Result<PartialReplacementGuard> {
        use winbridge_platform::infrastructure::require_process_gone;
        use winbridge_protocol::update::SupervisorPhase;

        // The normal rollback reader rejects activation and orphaned stage rows
        // in Replacing, and checks the retained replacement and owner graph.
        check_files(directory)?;
        let owner = lock(directory, &expected.scope_sha256, id)?;
        let plan = &owner.replacement.intent.preparation.plan;
        let receipt = &owner.backup.shutdown_receipt;
        let (journal, supervisor, root) = Self::supervisor_snapshot(directory, id)?;
        if owner.info != *expected
            || journal != *expected
            || root != owner.root
            || root.phase != UpdatePhase::Replacing
            || supervisor.phase != SupervisorPhase::Active
            || supervisor.spec.launch_id != plan.launch_id
            || supervisor.spec.update_id != id
            || supervisor.owner_id.as_ref() != Some(&plan.owner_id)
            || supervisor.owner_epoch != Some(plan.owner_epoch)
            || supervisor.process.as_ref() != Some(&owner.supervisor)
            || owner.supervisor.host_id != predecessor.host_id
            || owner.supervisor.session_id != predecessor.session_id
            || supervisor.spec.worker.as_ref().map(|w| &w.process) != Some(predecessor)
            || receipt.process != *predecessor
            || receipt.launch_id != plan.launch_id
            || receipt.update_id != id
            || receipt.updater_owner_id != plan.owner_id
            || receipt.updater_epoch != plan.owner_epoch
            || Path::new(&owner.backup.state.state_directory) != state
        {
            return Err(bad(
                "Partial replacement differs from the original run or owner",
            ));
        }
        let worker = crate::shutdown::ShutdownStatePins::capture(state)
            .and_then(crate::shutdown::ShutdownStatePins::try_lock)
            .map_err(storage)?;
        if worker.observation() != &owner.backup.state {
            return Err(bad("Partial replacement worker state changed"));
        }
        require_process_gone(predecessor).map_err(storage)?;
        require_process_gone(&owner.supervisor).map_err(storage)?;
        Ok(PartialReplacementGuard {
            _owner: owner,
            _worker: worker,
        })
    }
}

/// The committed root is terminal, so it is deliberately excluded from
/// lock_mode and cannot be used as an unfinalized rollback snapshot.
#[derive(PartialEq)]
pub(crate) struct ReleasedInspection {
    pub command: winbridge_protocol::update::WorkerFinalizationCommand,
    pub writer: crate::activation::ActivationWriterRecord,
    pub backup: WorkerStateBackupReport,
}

pub(crate) fn inspect_released(
    directory: &Path,
    scope: &str,
    id: &str,
) -> Result<ReleasedInspection> {
    check_files(directory)?;
    let mut db = connection(&directory.join("updates.sqlite"), true)?;
    let tx = db.transaction().map_err(storage)?;
    let result = read_released(&tx, scope, id)?;
    tx.commit().map_err(storage)?;
    Ok(result)
}

fn read_released(tx: &Connection, scope: &str, id: &str) -> Result<ReleasedInspection> {
    let info = info(tx)?;
    let graph =
        activation_finalization::snapshot(tx, id)?.ok_or_else(|| bad("Missing original V8"))?;
    activation_finalization::require_unknown_release(
        info.active_update_id.as_deref(),
        id,
        &graph.record,
    )?;
    let command = graph.record.command;
    let binding = &command.binding.lifetime_command.binding;
    if info.schema_version != UPDATE_SCHEMA_VERSION
        || info.scope_sha256 != scope
        || command.binding.scope_sha256 != scope
        || command.binding.installation_id != info.installation_id
        || migrating_owner::owner_stamp(tx)?
            != (binding.updater_owner_id.clone(), binding.updater_epoch)
        || info.owner_epoch != binding.updater_epoch
    {
        return Err(bad("V8 installation or updater owner changed"));
    }
    let backup = state_backup::read(tx, id)?
        .filter(|b| b.phase == StateBackupPhase::Verified)
        .and_then(|b| b.report)
        .ok_or_else(|| bad("Missing verified final worker backup"))?;
    let crate::shutdown::ShutdownDeliveryState::Exited { receipt, .. } = graph.shutdown.delivery
    else {
        return Err(bad("No original shutdown exit"));
    };
    if *receipt != backup.shutdown_receipt || backup.update_id != id {
        return Err(bad("Final backup differs from shutdown before V8"));
    }
    Ok(ReleasedInspection {
        command,
        writer: graph.lifetime.controller.writer,
        backup: *backup,
    })
}

// Re-read the entire decision under the real owner lock in each phase.
// Nothing here can confirm Active, retire a keeper or release a worker lease.
pub(crate) fn lock_released(
    directory: &Path,
    scope: &str,
    id: &str,
    expected: &ReleasedInspection,
) -> Result<RollbackEvidence> {
    use winbridge_platform::process_identity::{observe_activation_job, ProcessObservation};
    let lock = open_owner_lock(directory, false)?;
    winbridge_platform::require_single_link_handle(&lock).map_err(storage)?;
    let mut db = connection(&directory.join("updates.sqlite"), true)?;
    let tx = db.transaction().map_err(storage)?;
    let e = read_released(&tx, scope, id)?;
    if &e != expected {
        return Err(bad("V8 evidence changed since inspection"));
    }
    let binding = &e.command.binding.lifetime_command.binding;
    let info = installation_info(&tx)?;
    let root = record(&tx, id)?;
    let replacement =
        runtime_replacement::read(&tx, id)?.ok_or_else(|| bad("Missing V8 replacement"))?;
    let plan = &replacement.intent.preparation.plan;
    let supervisor = supervisor::read(&tx, &binding.launch_id)?;
    if root.phase != UpdatePhase::Committed
        || info.active_update_id.is_some()
        || plan.launch_id != binding.launch_id
        || plan.owner_id != binding.updater_owner_id
        || plan.owner_epoch != binding.updater_epoch
        || !matches!(
            replacement.state,
            crate::runtime_replacement::RuntimeReplacementState::FilesMoved { .. }
        )
        || supervisor.phase != winbridge_protocol::update::SupervisorPhase::Active
        || supervisor.process.as_ref() != Some(&binding.keeper)
        || keeper::read(&tx, id)?.is_some()
        || keeper::read(&tx, &binding.launch_id)?.is_some()
        || e.writer.command.binding.physical.process != binding.compatibility.identity.process
        || e.writer.command.binding.expected_authority != e.backup.source_authority
    {
        return Err(bad(
            "Released recovery needs the original committed runtime and no keeper selection",
        ));
    }
    for process in [
        &binding.keeper,
        &binding.compatibility.identity.process,
        &e.backup.shutdown_receipt.process,
    ] {
        winbridge_platform::infrastructure::require_process_gone(process).map_err(storage)?;
    }
    match observe_activation_job(
        &binding.job_name,
        &binding.compatibility.identity.process.host_id,
    ) {
        ProcessObservation::Empty(_) => {}
        ProcessObservation::Unknown(reason) | ProcessObservation::Occupied(reason) => {
            return Err(bad(&reason))
        }
    }
    let snapshot = RollbackSnapshot {
        failed_creation: None,
        writer: Some(e.writer),
        replacement,
        backup: e.backup,
        supervisor: binding.keeper.clone(),
        root,
        info,
    };
    tx.commit().map_err(storage)?;
    Ok(RollbackEvidence {
        _lock: lock,
        snapshot,
    })
}
