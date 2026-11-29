//! Offline recovery for an attempt that never reserved/started a supervisor.
//! Does not open, migrate, restore or write the worker's SQLite database.
use crate::{journal::UpdateJournal, UpdateConfig};
use serde::Serialize;
use winbridge_protocol::update::{UpdatePhase, UpdateRecord};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnstartedRecovery {
    pub kind: &'static str,
    pub runtime_applied: bool,
    pub worker_journal_modified: bool,
    pub already_retired: bool,
    pub update: UpdateRecord,
}

pub fn retire(config: &UpdateConfig, id: &str, key: &str) -> Result<UnstartedRecovery, String> {
    winbridge_core::update::validate_update_key(key)?;
    uuid::Uuid::parse_str(id).map_err(|_| "Expected an exact update UUID")?;
    if config.schema_version != 4 || config.installation.is_none() {
        return Err("Offline retirement requires explicit installed-update policy".into());
    }
    let worker_bytes = crate::read(&config.worker_config_path, 1024 * 1024)?;
    let worker: winbridge_core::config::WorkerConfig =
        serde_json::from_slice(&worker_bytes).map_err(|_| "Invalid worker config")?;
    // Recovery needs the original state binding, not runnable project roots.
    // An unavailable project directory must not prevent retiring an unstarted update.
    if worker.schema_version != 1 {
        return Err("Unsupported worker config schema".into());
    }
    let state = crate::shutdown::ShutdownStatePins::capture(&worker.state_directory)
        .and_then(|pins| pins.try_lock())
        .map_err(|e| format!("Worker must be stopped before offline retirement: {e}"))?;
    let directory = config.runtime_directory.join("update-state");
    let scope = crate::installation_scope(config)?;
    let (info, record) =
        UpdateJournal::read_snapshot(&directory, Some(id)).map_err(|e| e.to_string())?;
    let original = record.ok_or("Original update missing")?;
    if info.schema_version != crate::journal::UPDATE_SCHEMA_VERSION
        || info.scope_sha256 != scope
        || original.request.expected.installation_id != info.installation_id
        || original.request.expected.scope_sha256 != scope
        || original.request.expected.worker_config_sha256 != crate::sha256(&worker_bytes)
        || original.request.idempotency_key != key
    {
        return Err("Original update/config/installation differs; no recovery performed".into());
    }
    let already_retired = original.phase == UpdatePhase::FailedBeforeCutover
        && original.revision == 1
        && original.reason.as_deref() == Some(crate::journal::unstarted::RETIRED_REASON);
    let update = if already_retired {
        original
    } else {
        if original.phase != UpdatePhase::Requested
            || original.revision != 0
            || info.active_update_id.as_deref() != Some(id)
        {
            return Err(
                "Only an active Requested revision 0 may be retired; preserve original recovery"
                    .into(),
            );
        }
        if UpdateJournal::inspect_bootstrap(&directory, id)
            .map_err(|e| e.to_string())?
            .is_some()
        {
            return Err("Delegation already reserved; preserve original recovery".into());
        }
        match UpdateJournal::inspect_supervisor(&directory, id) {
            Err(error) if error.code == crate::journal::JournalErrorCode::NotFound => {}
            Err(error) => return Err(error.to_string()),
            Ok(_) => return Err("Supervisor already reserved; preserve original recovery".into()),
        }
        let mut journal = UpdateJournal::open(&directory, &scope).map_err(|e| e.to_string())?;
        let authority = journal.acquire_owner().map_err(|e| e.to_string())?;
        state.revalidate().map_err(|e| e.to_string())?;
        journal
            .retire_unstarted(&authority, id, key)
            .map_err(|e| e.to_string())?
    };
    state.revalidate().map_err(|e| e.to_string())?;
    Ok(UnstartedRecovery {
        kind: "unstarted_update_retired",
        runtime_applied: false,
        worker_journal_modified: false,
        already_retired,
        update,
    })
}

#[cfg(test)]
#[path = "unstarted_recovery_tests.rs"]
mod tests;
