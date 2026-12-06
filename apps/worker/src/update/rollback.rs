use super::*;
use crate::domain;
use winbridge_core::config::WorkerConfig;
use winbridge_platform::{execution_domain::observe_domain, process_identity::ProcessObservation};
use winbridge_protocol::update::WorkerStateBackupReport;
use winbridge_protocol::RequestContext;

pub fn refresh_idle_standard(
    config_path: &Path,
    runtime: &Path,
    request_path: &Path,
) -> Result<serde_json::Value> {
    let request: winbridge_update::runtime_replacement::IdleStandardRefresh =
        serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
            request_path,
            32 * 1024,
        )?)
        .map_err(|e| e.to_string())?;
    let config = WorkerConfig::load(config_path)?;
    let canonical = |path: &Path| path.canonicalize().map_err(|e| e.to_string());
    let state = canonical(&config.state_directory)?;
    winbridge_update::runtime_replacement::refresh_idle_standard(
        &runtime.join("winbridge-update.local.json"),
        config_path,
        &state,
        &request,
        || {
            let config = WorkerConfig::load(config_path)?;
            crate::recovery::reject_normal_start(&config)?;
            if canonical(&config.state_directory)? != state
                || config.instance_id != request.context.instance_id
            {
                return Err("Offline refresh worker state or instance differs".into());
            }
            let guard = state.join(super::UPDATE_STARTUP_GUARD);
            winbridge_platform::require_safe_path(&guard).map_err(|e| e.to_string())?;
            if guard.try_exists().map_err(|e| e.to_string())? {
                return Err(
                    "Resolve the existing worker startup guard before offline refresh".into(),
                );
            }
            let journal = Store::open_read_only(&state.join("journal.sqlite"))?;
            if journal.state_backup_authority()?.incarnation != request.context.journal_incarnation
            {
                return Err("Offline refresh worker journal incarnation differs".into());
            }
            journal.require_test_worker_idle()?;
            require_empty_domains(&state, &request.context)
        },
    )
}

fn require_empty_domains(state: &Path, context: &RequestContext) -> Result<()> {
    let witness = domain::load(state, context)?;
    if !witness.complete() {
        return Err(witness.info().reason);
    }
    for identity in domain::all_identities(&witness)? {
        match observe_domain(&identity) {
            ProcessObservation::Empty(_) => {}
            ProcessObservation::Occupied(reason) | ProcessObservation::Unknown(reason) => {
                return Err(reason);
            }
        }
    }
    Ok(())
}

pub fn rollback_interrupted(
    config_path: &Path,
    runtime: &Path,
    id: &str,
    idle_snapshot: &Path,
    snapshot_sha256: &str,
    standard: bool,
) -> Result<serde_json::Value> {
    rollback_inner(
        config_path,
        runtime,
        id,
        idle_snapshot,
        snapshot_sha256,
        standard,
        false,
    )
}

pub fn rollback_unfinalized(
    config_path: &Path,
    runtime: &Path,
    id: &str,
    idle_snapshot: &Path,
    snapshot_sha256: &str,
) -> Result<serde_json::Value> {
    rollback_inner(
        config_path,
        runtime,
        id,
        idle_snapshot,
        snapshot_sha256,
        true,
        true,
    )
}

fn rollback_inner(
    config_path: &Path,
    runtime: &Path,
    id: &str,
    idle_snapshot: &Path,
    snapshot_sha256: &str,
    standard: bool,
    unfinalized: bool,
) -> Result<serde_json::Value> {
    let error = |e: std::io::Error| e.to_string();
    let runtime = runtime.canonicalize().map_err(error)?;
    let config_path = config_path.canonicalize().map_err(error)?;
    let config = WorkerConfig::load(&config_path)?;
    crate::recovery::reject_normal_start(&config)?;
    let updater = winbridge_update::load_config(&runtime.join("winbridge-update.local.json"))?;
    if updater.runtime_directory.canonicalize().map_err(error)? != runtime
        || updater.worker_config_path.canonicalize().map_err(error)? != config_path
    {
        return Err("Rollback configuration differs from the installed runtime".into());
    }
    let state = config.state_directory.canonicalize().map_err(error)?;
    let check_domains = |backup: &WorkerStateBackupReport| -> Result<()> {
        if Path::new(&backup.state.state_directory) != state
            || backup.shutdown_receipt.lease.spec.instance_id != config.instance_id
        {
            return Err("Original worker state or instance differs".into());
        }
        let context = RequestContext {
            instance_id: config.instance_id.clone(),
            journal_incarnation: backup.source_authority.incarnation.clone(),
        };
        require_empty_domains(&state, &context)
    };
    let path = state.join("journal.sqlite");
    let open_journal = |backup: &WorkerStateBackupReport, authority: &StateBackupAuthority| {
        check_domains(backup)?;
        let journal = Store::open_read_only(&path)?;
        if journal.state_backup_authority()? != *authority {
            return Err("Worker journal authority differs from its validated receipt".into());
        }
        Ok(journal)
    };
    let release = |backup: &WorkerStateBackupReport,
                   authority: &StateBackupAuthority,
                   restore: &mut dyn FnMut() -> Result<()>| {
        open_journal(backup, authority)?.release_offline_rollback(
            &path,
            &backup.shutdown_receipt,
            &mut || {
                check_domains(backup)?;
                restore()
            },
        )
    };
    if unfinalized {
        return winbridge_update::runtime_replacement::rollback_unfinalized_standard(
            &updater,
            id,
            idle_snapshot,
            snapshot_sha256,
            |backup, authority| open_journal(backup, authority).map(drop),
            release,
        );
    }
    if standard {
        winbridge_update::runtime_replacement::rollback_interrupted_standard(
            &updater,
            id,
            idle_snapshot,
            snapshot_sha256,
            |backup| open_journal(backup, &backup.source_authority).map(drop),
            |backup, restore| release(backup, &backup.source_authority, restore),
        )
    } else {
        #[cfg(not(feature = "update-validation"))]
        return Err("Fixture rollback requires a validation build".into());
        #[cfg(feature = "update-validation")]
        winbridge_update::runtime_replacement::finish_fixture_rollback(
            &updater,
            id,
            idle_snapshot,
            snapshot_sha256,
            |backup, restore| release(backup, &backup.source_authority, restore),
        )
    }
}
