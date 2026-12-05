//! Trusted in-process coordination only. No install/shutdown/source-write RPC yet.
use crate::{store::Store, Result, Worker};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};
use winbridge_protocol::update::*;
#[cfg(windows)]
mod completed_restart;
#[cfg(windows)]
pub use completed_restart::reconcile_installed_restart;
#[cfg(all(windows, feature = "update-validation"))]
mod rollback_fixture;
#[cfg(all(windows, feature = "update-validation"))]
pub use rollback_fixture::finish_interrupted_rollback_fixture;
pub const UPDATE_STARTUP_GUARD: &str = "worker-update-guard.json";
const MAX_GUARD_BYTES: u64 = 32 * 1024;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StartupGuard {
    schema_version: u16,
    spec: WorkerUpdateSpec,
}

fn read_guard(state: &Path) -> Result<Option<StartupGuard>> {
    let path = state.join(UPDATE_STARTUP_GUARD);
    winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
    let file = match File::open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut bytes = Vec::new();
    file.take(MAX_GUARD_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    decode_guard(&bytes).map(Some)
}
fn decode_guard(bytes: &[u8]) -> Result<StartupGuard> {
    if bytes.len() as u64 > MAX_GUARD_BYTES {
        return Err(
            "Update startup guard exceeds limit; preserve it and inspect updater journal".into(),
        );
    }
    let guard: StartupGuard = serde_json::from_slice(bytes).map_err(|_| {
        "Update startup guard is incomplete/unsupported; preserve it and inspect updater journal"
    })?;
    if guard.schema_version != 1 {
        return Err("Unsupported update startup guard; normal startup is blocked".into());
    }
    Ok(guard)
}

pub(crate) fn update_start_blocked(update_id: Option<&str>, reason: &str) -> String {
    let id = update_id.filter(|value| {
        uuid::Uuid::parse_str(value).is_ok_and(|parsed| parsed.to_string() == *value)
    });
    let (summary, argument) = match id {
        Some(id) => (format!("обновлением {id}"), format!(" {id}")),
        None => ("состоянием журнала обновлений".into(), String::new()),
    };
    format!(
        "Запуск WinBridge worker заблокирован {summary}. Причина — {reason}\n\
         Для просмотра журнала выполните в каталоге runtime следующую команду.\n\
         .\\winbridge-update.exe journal status{argument}\n\
         Сохраните guard и вывод команды для диагностики."
    )
}

pub(crate) fn reject_start(state: &Path) -> Result<()> {
    if let Some(guard) = read_guard(state).map_err(|error| update_start_blocked(None, &error))? {
        return Err(update_start_blocked(
            Some(&guard.spec.update_id),
            "для этого обновления ещё действует барьер запуска.",
        ));
    }
    Store::reject_pending_update_start(&state.join("journal.sqlite"))
}

#[cfg(test)]
#[test]
fn startup_diagnostic_uses_only_a_valid_update_id_in_the_command() {
    let update_id = "2ffc4e06-b7f4-4096-bd2e-b3cfe0ec7468";
    let reason = "Сохранённый Windows Job ещё содержит процессы.";
    for valid_id in [
        None,
        Some("bad-id\nother command"),
        Some("{2ffc4e06-b7f4-4096-bd2e-b3cfe0ec7468}"),
        Some(update_id),
    ] {
        let message = update_start_blocked(valid_id, reason);
        assert!(message.contains(reason), "{message}");
        assert!(!message.contains("other command"), "{message}");
        let command = message.lines().nth(2).unwrap();
        let base = r".\winbridge-update.exe journal status";
        let expected = if valid_id == Some(update_id) {
            format!("{base} {update_id}")
        } else {
            base.to_owned()
        };
        assert_eq!(command, expected);
    }
}
fn write_guard(
    state: &Path,
    spec: &WorkerUpdateSpec,
    previous: Option<&WorkerUpdateSpec>,
) -> Result<()> {
    let value = StartupGuard {
        schema_version: 1,
        spec: spec.clone(),
    };
    let existing = read_guard(state)?;
    if let Some(existing) = &existing {
        if existing == &value {
            return Ok(());
        }
        if previous != Some(&existing.spec) {
            return Err("Another update startup guard exists; preserve it and reconcile".into());
        }
    }
    let bytes = serde_json::to_vec(&value).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_GUARD_BYTES {
        return Err("Update spec exceeds startup guard limit; no marker created".into());
    }
    let destination = state.join(UPDATE_STARTUP_GUARD);
    // A finalized Active worker still has the previous barrier. Rotate it
    // atomically: removing it before creating the next one would leave an
    // unguarded crash window while the old SQL lease is already Released.
    let path = if existing.is_some() {
        state.join(format!(
            "{UPDATE_STARTUP_GUARD}.pending-{}",
            uuid::Uuid::new_v4()
        ))
    } else {
        destination.clone()
    };
    winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|e| e.to_string())?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    drop(file);
    if existing.is_some() {
        if read_guard(state)? != existing {
            return Err("Startup guard changed during staging; preserve both guards".into());
        }
        winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
        fs::rename(&path, &destination).map_err(|e| {
            format!("Atomic startup guard rotation failed; preserve both guards: {e}")
        })?;
    }
    if read_guard(state)? != Some(value) {
        return Err("Update guard readback failed; no lease acknowledged".into());
    }
    Ok(())
}
fn clear_guard(state: &Path, spec: &WorkerUpdateSpec) -> Result<()> {
    let Some(guard) = read_guard(state)? else {
        return Ok(());
    };
    if guard.spec != *spec {
        return Err("Update release cannot remove another update's startup guard".into());
    }
    fs::remove_file(state.join(UPDATE_STARTUP_GUARD))
        .map_err(|e| format!("Lease released, but startup guard cleanup is unconfirmed: {e}"))
}
fn source_root(path: &Path) -> Result<PathBuf> {
    winbridge_platform::require_local_path_prefix(path).map_err(|e| e.to_string())?;
    winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
    winbridge_platform::require_local_disk(path).map_err(|e| e.to_string())?;
    if !path.is_dir() {
        return Err("Update source root must be an existing local directory".into());
    }
    path.canonicalize().map_err(|e| e.to_string())
}
impl Worker {
    /// Build/freeze this spec before sending a command; retries reuse it unchanged.
    pub fn update_source_spec(
        &self,
        update_id: &str,
        updater_owner_id: &str,
        updater_epoch: u64,
        source: &Path,
        (baseline, target): (&str, &str),
    ) -> Result<WorkerUpdateSpec> {
        let root = source_root(source)?;
        let mut projects = Vec::new();
        for project in &self.config.projects {
            let workspace = source_root(&project.workspace_root)?;
            if root.starts_with(&workspace) || workspace.starts_with(&root) {
                projects.push(project.id.clone());
            }
        }
        projects.sort();
        Ok(WorkerUpdateSpec {
            update_id: update_id.into(),
            instance_id: self.config.instance_id.clone(),
            journal_incarnation: self.store()?.journal_authority().incarnation.clone(),
            worker_generation: self.generation.clone(),
            updater_owner_id: updater_owner_id.into(),
            updater_epoch,
            source_directory: root.to_str().ok_or("Source path must be UTF-8")?.into(),
            baseline_manifest_sha256: baseline.into(),
            target_manifest_sha256: target.into(),
            projects,
        })
    }
    fn require_update_config_current(&self) -> Result<()> {
        let has_path = self
            .config_path
            .lock()
            .map_err(|_| "Config lock poisoned")?
            .is_some();
        if has_path && self.runtime_settings()?.restart_required {
            return Err("ConfigRestartPending: saved settings differ from the running worker; restart explicitly before requesting update".into());
        }
        Ok(())
    }
    pub fn begin_source_update(&self, spec: WorkerUpdateSpec) -> Result<WorkerUpdateLease> {
        let mut store = self.store()?;
        if spec.instance_id != self.config.instance_id
            || spec.journal_incarnation != store.journal_authority().incarnation
        {
            return Err("Update belongs to another worker instance/journal".into());
        }
        if let Some(existing) = store.existing_worker_update(&spec)? {
            return Ok(existing);
        }
        Store::validate_worker_update_spec(&spec)?;
        if self.inspection
            || self.stop.load(Ordering::Acquire)
            || self.journal_recovery_required()?.is_some()
        {
            return Err("Worker update coordination unavailable during recovery/stop".into());
        }
        if spec.worker_generation != self.generation {
            return Err("Worker generation changed; no source lease accepted".into());
        }
        // Construct while already holding Store; update_source_spec takes Store too.
        let root = source_root(Path::new(&spec.source_directory))?;
        if root.to_str() != Some(spec.source_directory.as_str()) {
            return Err("Source spec must use the canonical path".into());
        }
        let mut projects = Vec::new();
        for project in &self.config.projects {
            let workspace = source_root(&project.workspace_root)?;
            if root.starts_with(&workspace) || workspace.starts_with(&root) {
                projects.push(project.id.clone());
            }
        }
        projects.sort();
        if projects != spec.projects {
            return Err(
                "Source lease projects differ from actual registered workspace overlap".into(),
            );
        }
        self.require_update_config_current()?;
        if store.active_worker_update()?.is_some() {
            return Err("Another worker update is active".into());
        }
        // Persist the startup barrier before acceptance. A crash/orphan blocks startup,
        // never authorizes source writes or a silent takeover of either journal.
        let previous = self.finalized_startup_guard_spec(&store)?;
        self._instance_lock.revalidate()?;
        write_guard(&self.config.state_directory, &spec, previous.as_ref())?;
        store.begin_worker_update(spec)
    }
    pub fn advance_source_update(
        &self,
        spec: &WorkerUpdateSpec,
        command: &WorkerUpdateCommand,
    ) -> Result<WorkerUpdateLease> {
        self.advance_source_update_checked(spec, command, &|| Ok(()))
    }
    pub(crate) fn advance_source_update_checked(
        &self,
        spec: &WorkerUpdateSpec,
        command: &WorkerUpdateCommand,
        authorize: &dyn Fn() -> Result<()>,
    ) -> Result<WorkerUpdateLease> {
        self.advance_source_update_inner(spec, command, authorize, false, &|root, hash| {
            winbridge_workspace_sync::source_tree::verify_source(root, hash).map(|_| ())
        })
    }
    #[cfg(test)]
    pub(crate) fn advance_source_update_test_verifier(
        &self,
        spec: &WorkerUpdateSpec,
        command: &WorkerUpdateCommand,
        authorize: &dyn Fn() -> Result<()>,
        verify: &dyn Fn(&Path, &str) -> Result<()>,
    ) -> Result<WorkerUpdateLease> {
        self.advance_source_update_inner(spec, command, authorize, false, verify)
    }
    fn advance_source_update_inner(
        &self,
        spec: &WorkerUpdateSpec,
        command: &WorkerUpdateCommand,
        authorize: &dyn Fn() -> Result<()>,
        verified: bool,
        verify: &dyn Fn(&Path, &str) -> Result<()>,
    ) -> Result<WorkerUpdateLease> {
        // Scheduler takes active_projects -> Store; keep this order for close/grant.
        let active = self
            .active_projects
            .lock()
            .map_err(|_| "Process registry lock poisoned")?;
        let mut store = self.store()?;
        if spec.instance_id != self.config.instance_id
            || spec.journal_incarnation != store.journal_authority().incarnation
        {
            return Err("Worker update scope changed".into());
        }
        if let Some(receipt) = store.worker_update_receipt(spec, command)? {
            if !self.inspection
                && receipt.phase == WorkerUpdatePhase::Released
                && store.active_worker_update()?.is_none()
            {
                clear_guard(&self.config.state_directory, spec)?;
            }
            return Ok(receipt);
        }
        if self.inspection
            || self.stop.load(Ordering::Acquire)
            || spec.worker_generation != self.generation
            || self.journal_recovery_required()?.is_some()
        {
            return Err(
                "Worker update owner/generation unavailable; preserve both journals".into(),
            );
        }
        if read_guard(&self.config.state_directory)?.is_none_or(|g| g.spec != *spec) {
            return Err("Worker update startup guard missing/changed; no effect permitted".into());
        }
        authorize()?;
        if command.action != WorkerUpdateAction::Release {
            self.require_update_config_current()?;
        }
        let current = store.worker_update_lease(&spec.update_id)?;
        if current.spec != *spec {
            return Err("Worker update owner/scope mismatch".into());
        }
        let source_only = current.phase == WorkerUpdatePhase::SourcePending;
        let in_flight = if source_only {
            active.keys().filter(|p| spec.projects.contains(p)).count() as u64
        } else {
            self.active_jobs.load(Ordering::Acquire) as u64
                + active.len() as u64
                + self
                    .checks
                    .lock()
                    .map_err(|_| "Readiness check lock poisoned")?
                    .len() as u64
        };
        let mut blockers = WorkerUpdateBlockers {
            accepted_operations: 0,
            logical_owners: 0,
            in_flight_effects: in_flight
                + u64::from(self.maintenance_running.load(Ordering::Acquire)),
            physical_owners: 0,
            uncertain_owners: 0,
        };
        if command.action == WorkerUpdateAction::AcquireSource
            && cfg!(windows)
            && self
                .coverage
                .lock()
                .map_err(|_| "Coverage lock poisoned")?
                .as_ref()
                .is_none_or(|c| !c.complete)
        {
            blockers.uncertain_owners += 1;
        }
        if command.action == WorkerUpdateAction::ConfirmQuiesced {
            if current.phase != WorkerUpdatePhase::Quiescing {
                return Err("Physical scan requires committed dispatch closure first".into());
            }
            // No source scan/OS inventory can race a new DB claim after Quiescing.
            #[cfg(windows)]
            {
                use winbridge_platform::process_identity::ProcessObservation as O;
                let domain = self.execution_domain.get().and_then(Option::as_ref);
                match domain
                    .map(|d| winbridge_platform::execution_domain::observe_domain(d.identity()))
                {
                    Some(O::Empty(_)) => {}
                    Some(O::Occupied(_)) => blockers.physical_owners += 1,
                    Some(O::Unknown(_)) | None => blockers.uncertain_owners += 1,
                }
            }
        }
        let manifest = if command.action == WorkerUpdateAction::AcquireSource {
            Some(spec.baseline_manifest_sha256.as_str())
        } else if command.action == WorkerUpdateAction::Release
            && current.phase != WorkerUpdatePhase::SourcePending
        {
            let hash = command
                .source_manifest_sha256
                .as_deref()
                .ok_or("Source release requires a verified full manifest")?;
            if hash != spec.baseline_manifest_sha256 && hash != spec.target_manifest_sha256 {
                return Err("Release source manifest is not pinned by the lease".into());
            }
            Some(hash)
        } else {
            None
        };
        if let Some(hash) = manifest.filter(|_| !verified) {
            store.require_source_verification(spec, command, blockers)?;
            // Never hold the global process registry or journal while scanning
            // source bytes. The durable admission barrier remains in place.
            drop(store);
            drop(active);
            verify(Path::new(&spec.source_directory), hash)?;
            return self.advance_source_update_inner(spec, command, authorize, true, verify);
        }
        let lease = store.advance_worker_update(spec, command, blockers)?;
        if lease.phase == WorkerUpdatePhase::Released {
            clear_guard(&self.config.state_directory, spec)?;
        }
        Ok(lease)
    }
}

#[cfg(any(windows, test))]
mod bridge_abort;
#[cfg(windows)]
pub(crate) use bridge_abort::BridgeAbortWorkerAttempt;

#[cfg(any(windows, test))]
mod bridge_opening;
#[cfg(windows)]
pub(crate) use bridge_opening::OpeningWorkerAttempt;
