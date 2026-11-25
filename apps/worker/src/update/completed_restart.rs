//! Reconcile a retained startup barrier after a completed installed update.
use super::*;
use winbridge_core::config::WorkerConfig;
use winbridge_platform::{
    process_identity::{observe_activation_job, ProcessObservation},
    runtime_files::OwnedRuntimeFile,
};
use winbridge_update::{
    bootstrap::BootstrapConfigPins, installed_set::pin_installed_set, journal::UpdateJournal,
    shutdown::ShutdownStatePins,
};

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Ordinary startup uses this only for a known installed runtime. An operator
/// can also reconcile an older installed image by supplying its exact update ID.
/// Both existing locks are held across the archive, and no journal is written.
pub fn reconcile_installed_restart(
    worker_config: &Path,
    runtime: &Path,
    expected_update: Option<&str>,
) -> Result<Option<PathBuf>> {
    let worker_config = std::path::absolute(worker_config).map_err(error)?;
    winbridge_platform::require_safe_path(&worker_config).map_err(error)?;
    let worker_config = worker_config.canonicalize().map_err(error)?;
    let config = WorkerConfig::load(&worker_config)?;
    let path = config.state_directory.join(UPDATE_STARTUP_GUARD);
    winbridge_platform::require_safe_path(&path).map_err(error)?;
    if !path.try_exists().map_err(error)? {
        return if expected_update.is_none() {
            Ok(None)
        } else {
            Err("The specified update has no startup guard to reconcile".into())
        };
    }
    crate::recovery::reject_normal_start(&config)?;
    let state = ShutdownStatePins::capture(&config.state_directory)
        .and_then(ShutdownStatePins::try_lock)
        .map_err(|e| {
            format!("Restart reconciliation requires the original idle worker state: {e}")
        })?;
    let directory = Path::new(&state.observation().state_directory);
    let path = directory.join(UPDATE_STARTUP_GUARD);
    winbridge_platform::require_safe_path(&path).map_err(error)?;
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && expected_update.is_none() => {
            return Ok(None);
        }
        Err(e) => return Err(error(e)),
    };
    winbridge_platform::require_single_link_handle(&file).map_err(error)?;
    let identity = winbridge_platform::file_identity(&file).map_err(error)?;
    let mut bytes = Vec::new();
    file.take(MAX_GUARD_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    let guard = decode_guard(&bytes).map_err(|reason| {
        if expected_update.is_none() {
            update_start_blocked(None, &reason)
        } else {
            reason
        }
    })?;
    let id = &guard.spec.update_id;
    if !uuid::Uuid::parse_str(id).is_ok_and(|value| value.to_string() == *id) {
        return Err(update_start_blocked(
            None,
            "в guard записан некорректный ID обновления.",
        ));
    }
    if expected_update.is_some_and(|value| value != id) {
        return Err("Startup guard differs from the exact requested update".into());
    }

    let result = (|| -> Result<PathBuf> {
        winbridge_platform::require_safe_path(runtime).map_err(error)?;
        let runtime = runtime.canonicalize().map_err(error)?;
        let updater_config = runtime.join("winbridge-update.local.json");
        winbridge_platform::require_safe_path(&updater_config).map_err(error)?;
        let updater_sha = winbridge_update::sha256(&winbridge_workspace_sync::read_bounded(
            &updater_config,
            65536,
        )?);
        let settings = winbridge_update::load_config(&updater_config)?;
        if settings.installation.is_none()
            || settings.runtime_directory.canonicalize().map_err(error)? != runtime
            || settings.worker_config_path.canonicalize().map_err(error)? != worker_config
        {
            return Err("Current configuration differs from the installed runtime".into());
        }
        let scope = winbridge_update::installation_scope(&settings)?;
        let evidence =
            UpdateJournal::lock_completed_restart(&runtime.join("update-state"), &scope, id)
                .map_err(error)?;
        let receipt = &evidence.receipt;
        let compatibility = &receipt.compatibility;
        // Settings may have been saved in preparation for a restart. Pin the
        // current bytes and compare their instance and physical state below.
        let worker_sha = winbridge_update::sha256(&winbridge_workspace_sync::read_bounded(
            &worker_config,
            65536,
        )?);
        let pins = BootstrapConfigPins::acquire(
            &updater_config,
            &updater_sha,
            &worker_config,
            &worker_sha,
        )?;
        let pinned = WorkerConfig::load(&worker_config)?;
        let installed = pin_installed_set(&runtime, &evidence.installation_id, &scope)?;
        let set = installed.observation();
        let saved = &compatibility.identity;
        let journal = Store::open_read_only(&directory.join("journal.sqlite"))?;
        if guard.spec != receipt.released_lease.spec
            || receipt.released_lease.phase != WorkerUpdatePhase::Released
            || pinned.instance_id != compatibility.context.instance_id
            || pinned.state_directory.canonicalize().map_err(error)? != directory
            || state.observation() != &evidence.worker_state
            || saved.set_id != set.manifest.set_id
            || saved.runtime_identity != set.runtime_identity
            || saved.manifest_sha256 != set.manifest_file.sha256
            || set.images.first() != Some(&saved.image)
            || set
                .manifest
                .artifacts
                .first()
                .map(|artifact| &artifact.descriptor)
                != Some(&saved.descriptor)
            || journal.active_worker_update()?.is_some()
            || journal.worker_update_lease(id)? != receipt.released_lease
            || journal.state_backup_authority()? != receipt.authority
        {
            return Err(
                "Completed restart evidence differs across the guard, runtime or journals".into(),
            );
        }
        crate::recovery::reject_normal_start(&pinned)?;
        match observe_activation_job(&evidence.job_name, &saved.process.host_id) {
            ProcessObservation::Empty(_) => {}
            ProcessObservation::Occupied(reason) | ProcessObservation::Unknown(reason) => {
                return Err(reason)
            }
        }
        // The confirmed worker belongs to this activation Job; its emptiness
        // covers the worker and descendants. Both original store locks are
        // held above, excluding an authoritative keeper or another worker.
        // Looking up historical PIDs adds no custody proof and can fail after
        // reboot when Windows assigns the number to a protected service.
        pins.require_current()?;
        state.revalidate().map_err(error)?;

        let archive = directory.join(format!("worker-update-guard.completed-{id}.json"));
        let mut original = OwnedRuntimeFile::acquire(
            &path,
            &identity,
            bytes.len() as u64,
            &winbridge_update::sha256(&bytes),
        )
        .map_err(error)?;
        original
            .move_new(&archive, &state.observation().directory_identity)
            .map_err(error)?;
        Ok(archive)
    })()
    .map(Some);
    if expected_update.is_none() {
        result.map_err(|reason| update_start_blocked(Some(id), &reason))
    } else {
        result
    }
}
