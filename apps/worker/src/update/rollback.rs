use super::*;
use crate::domain;
use winbridge_core::config::WorkerConfig;
use winbridge_platform::{execution_domain::observe_domain, process_identity::ProcessObservation};
use winbridge_protocol::update::WorkerStateBackupReport;
use winbridge_protocol::RequestContext;

pub fn rollback_interrupted(
    config_path: &Path,
    runtime: &Path,
    id: &str,
    idle_snapshot: &Path,
    snapshot_sha256: &str,
    standard: bool,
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
        let witness = domain::load(&state, &context)?;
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
    };
    let path = state.join("journal.sqlite");
    let open_original_journal = |backup: &WorkerStateBackupReport| {
        check_domains(backup)?;
        let journal = Store::open_read_only(&path)?;
        if journal.state_backup_authority()? != backup.source_authority {
            return Err("Original worker journal authority changed".into());
        }
        Ok(journal)
    };
    let release = |backup: &WorkerStateBackupReport, restore: &mut dyn FnMut() -> Result<()>| {
        open_original_journal(backup)?.release_offline_rollback(
            &path,
            &backup.shutdown_receipt,
            &mut || {
                check_domains(backup)?;
                restore()
            },
        )
    };
    if standard {
        winbridge_update::runtime_replacement::rollback_interrupted_standard(
            &updater,
            id,
            idle_snapshot,
            snapshot_sha256,
            |backup| open_original_journal(backup).map(drop),
            release,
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
            release,
        )
    }
}
