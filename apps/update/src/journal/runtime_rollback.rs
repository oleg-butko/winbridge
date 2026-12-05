//! Original update graph protected by the existing owner lock during offline repair.
use super::*;
use crate::{runtime_replacement::RuntimeReplacementRecord, state_backup::StateBackupPhase};
use winbridge_protocol::update::{SupervisorProcess, WorkerStateBackupReport};

pub(crate) struct RollbackEvidence {
    _lock: File,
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
    let lock = open_owner_lock(directory, false)?;
    winbridge_platform::require_single_link_handle(&lock).map_err(storage)?;
    let mut db = connection(&directory.join("updates.sqlite"), true)?;
    let tx = db.transaction().map_err(storage)?;
    let info = info(&tx)?;
    let root = record(&tx, id)?;
    if info.schema_version != UPDATE_SCHEMA_VERSION
        || info.active_update_id.as_deref() != Some(id)
        || info.scope_sha256 != scope
        || root.request.expected.scope_sha256 != scope
        || root.request.expected.installation_id != info.installation_id
        || !matches!(
            root.phase,
            UpdatePhase::Replacing | UpdatePhase::VerifyingLocal
        )
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "The original replacement must still own the update",
        ));
    }
    let replacement = runtime_replacement::read(&tx, id)?
        .ok_or_else(|| bad("Missing original runtime replacement"))?;
    let plan = &replacement.intent.preparation.plan;
    if migrating_owner::owner_stamp(&tx)? != (plan.owner_id.clone(), plan.owner_epoch)
        || plan.owner_epoch != info.owner_epoch
        || activation::read(&tx, id)?.is_some()
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "The updater owner changed or activation was admitted",
        ));
    }
    let supervisor = supervisor::read(&tx, &plan.launch_id)?
        .process
        .ok_or_else(|| bad("Missing original replacement supervisor process"))?;
    let backup = state_backup::read(&tx, id)?
        .filter(|saved| saved.phase == StateBackupPhase::Verified)
        .and_then(|saved| saved.report)
        .ok_or_else(|| bad("Missing verified final worker backup"))?;
    tx.commit().map_err(storage)?;
    Ok(RollbackEvidence {
        _lock: lock,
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
