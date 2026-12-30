//! Intrinsic Active-worker scope for the next updater. Saved Active/keeper rows
//! cannot construct this owner. Checkpoints never wait for Worker mutexes while
//! an updater SQL transaction may be holding its own locks.
use super::*;
use crate::local_service::ORIGINAL_SESSION_STORE_WAIT;
use std::sync::{Mutex, MutexGuard, TryLockError};

#[derive(Debug)]
enum ActiveCheckFailure {
    Busy(&'static str),
    Invalid(String),
}
impl From<String> for ActiveCheckFailure {
    fn from(error: String) -> Self {
        Self::Invalid(error)
    }
}
impl From<&str> for ActiveCheckFailure {
    fn from(error: &str) -> Self {
        Self::Invalid(error.into())
    }
}
impl From<ActiveCheckFailure> for String {
    fn from(error: ActiveCheckFailure) -> Self {
        match error {
            ActiveCheckFailure::Busy(name) => format!("Bootstrap {name} busy"),
            ActiveCheckFailure::Invalid(error) => error,
        }
    }
}

fn try_bootstrap_lock<'a, T>(
    mutex: &'a Mutex<T>,
    name: &'static str,
) -> std::result::Result<MutexGuard<'a, T>, ActiveCheckFailure> {
    mutex.try_lock().map_err(|error| match error {
        TryLockError::Poisoned(_) => ActiveCheckFailure::from(format!("Bootstrap {name} poisoned")),
        TryLockError::WouldBlock => ActiveCheckFailure::Busy(name),
    })
}

/// For preparation outside updater SQL transactions. Each attempt releases
/// its Worker locks before returning, including on transient Worker-lock contention.
#[cfg(any(windows, test))]
fn retry_staging_checks<T>(
    budget: Duration,
    mut check: impl FnMut() -> std::result::Result<T, ActiveCheckFailure>,
) -> Result<T> {
    let started = Instant::now();
    let until = started + budget;
    let mut busy_lock = None;
    loop {
        match check() {
            Err(ActiveCheckFailure::Busy(name)) if Instant::now() < until => {
                busy_lock = Some(name);
                std::thread::sleep(Duration::from_millis(5));
            }
            result => {
                if busy_lock.is_some() || matches!(result, Err(ActiveCheckFailure::Busy(_))) {
                    eprintln!(
                        "WinBridge bootstrap lock contention {}",
                        serde_json::json!({
                            "elapsedMs": started.elapsed().as_millis(),
                            "lock": busy_lock,
                            "result": if result.is_ok() { "ready" } else { "refused" },
                        })
                    );
                }
                return result.map_err(Into::into);
            }
        }
    }
}

struct ActiveModeWitness {
    active: Arc<ActiveLifetime>,
    authority: store::JournalAuthority,
}
impl ActiveModeWitness {
    fn request_pin(&self) -> Result<UpdateInstallationPin> {
        let c = &self.active.receipt.compatibility;
        Ok(UpdateInstallationPin {
            installation_id: self.active.installation.0.clone(),
            scope_sha256: self.active.installation.1.clone(),
            worker_build_id: c.identity.descriptor.build.build_id.clone(),
            worker_config_sha256: c.worker_config_sha256.clone(),
            baseline_manifest_sha256: c
                .identity
                .descriptor
                .build
                .source_manifest_sha256
                .clone()
                .ok_or("Original Active worker has no clean source manifest pin")?,
        })
    }
    fn require_request(&self, request: &UpdateRequest) -> Result<()> {
        winbridge_core::update::validate_update_request(request)?;
        if request.expected != self.request_pin()? {
            return Err(
                "Update request differs from the original Active installation/config/source".into(),
            );
        }
        Ok(())
    }
    fn capture(worker: &Worker) -> std::result::Result<Self, ActiveCheckFailure> {
        let scope = worker
            .local_activation
            .as_ref()
            .ok_or("Bootstrap requires the original resident worker; no cold Active adoption")?;
        // Keep the established Store -> mode order. The capture itself must
        // remain nonblocking for callers with an updater transaction.
        let state = try_bootstrap_lock(&worker.store, "Store")?;
        let mode = try_bootstrap_lock(&scope.lifetime, "mode")?;
        let ServiceLifetime::Active(active) = &*mode else {
            return Err("Bootstrap requires the sealed in-memory Active mode".into());
        };
        let value = Self {
            active: Arc::clone(active),
            authority: state.journal_authority().clone(),
        };
        value.require_locked(worker, &state, &mode)?;
        Ok(value)
    }
    fn require_locked(
        &self,
        worker: &Worker,
        state: &Store,
        mode: &ServiceLifetime,
    ) -> std::result::Result<(), ActiveCheckFailure> {
        if worker.inspection || worker.stop.load(Ordering::Acquire) {
            return Err("Bootstrap unavailable during inspection/stop".into());
        }
        if !matches!(mode, ServiceLifetime::Active(v) if Arc::ptr_eq(v, &self.active)) {
            return Err("Bootstrap lost the original sealed Active owner".into());
        }
        let recovery = try_bootstrap_lock(&worker.unreconciled_tasks, "recovery registry")?;
        if !recovery.is_empty() {
            return Err("Bootstrap unavailable during journal recovery".into());
        }
        let c = &self.active.receipt.compatibility;
        if state.journal_authority() != &self.authority
            || state.state_backup_authority()? != self.active.receipt.authority
            || c.generation != worker.generation
            || c.context.instance_id != worker.config.instance_id
            || c.context.journal_incarnation != self.authority.incarnation
        {
            return Err("Bootstrap Active/Store authority or worker context changed".into());
        }
        // Running tasks and a nonempty domain are legitimate here. Drain is a
        // later operation, not an admission prerequisite.
        worker._instance_lock.revalidate()?;
        self.active
            .resident
            .keeper
            .require_live()
            .map_err(Into::into)
    }
    fn require_current(&self, worker: &Worker) -> std::result::Result<(), ActiveCheckFailure> {
        let scope = worker
            .local_activation
            .as_ref()
            .ok_or("Original resident scope missing")?;
        let state = try_bootstrap_lock(&worker.store, "Store")?;
        let mode = try_bootstrap_lock(&scope.lifetime, "mode")?;
        self.require_locked(worker, &state, &mode)
    }
    #[cfg(any(windows, test))]
    fn require_with_store(
        &self,
        worker: &Worker,
        state: &Store,
    ) -> std::result::Result<(), ActiveCheckFailure> {
        let scope = worker
            .local_activation
            .as_ref()
            .ok_or("Original resident scope missing")?;
        let mode = try_bootstrap_lock(&scope.lifetime, "mode")?;
        self.require_locked(worker, state, &mode)
    }
}

#[cfg(any(windows, test))]
#[derive(Default)]
struct BootstrapStoreTimings {
    admission: std::sync::OnceLock<serde_json::Value>,
    publish_spawned: std::sync::OnceLock<serde_json::Value>,
}

impl BootstrapStoreTimings {
    fn snapshot(&self) -> serde_json::Value {
        let mut data = serde_json::Map::new();
        for (phase, timing) in [
            ("admission", &self.admission),
            ("publish_spawned", &self.publish_spawned),
        ] {
            if let Some(value) = timing.get() {
                data.insert(phase.to_owned(), value.clone());
            }
        }
        data.into()
    }
}

fn with_locked_bootstrap_store<T>(
    worker: &Worker,
    timings: &BootstrapStoreTimings,
    scope: &'static str,
    key: &str,
    mut validate: impl FnMut(&Store) -> Result<()>,
    operation: impl FnOnce(&mut dyn FnMut() -> Result<()>) -> T,
) -> Result<T> {
    let started = Instant::now();
    let state = retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
        try_bootstrap_lock(&worker.store, "Store")
    })?;
    let acquired = Instant::now();
    let result = {
        let mut checkpoint = || validate(&state);
        checkpoint().map(|()| operation(&mut checkpoint))
    };
    let held_ms = acquired.elapsed().as_millis();
    drop(state);
    // On-demand diagnostics only. Output happens after releasing Store;
    // completing this scope does not itself claim update acceptance.
    // Only the first released interval per phase belongs in this session's
    // handoff. No key, process metadata or authority is copied to the snapshot.
    let sample = serde_json::json!({
        "waitMs": acquired.duration_since(started).as_millis(),
        "heldMs": held_ms,
        "operationEntered": result.is_ok(),
        "released": true
    });
    match scope {
        "bootstrap_admission" => {
            let _ = timings.admission.set(sample.clone());
        }
        "bootstrap_publish_spawned" => {
            let _ = timings.publish_spawned.set(sample.clone());
        }
        _ => {}
    }
    let mut log = sample;
    log["key"] = key.into();
    log["generation"] = serde_json::json!(worker.generation);
    log["scope"] = scope.into();
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr().lock(),
        "WinBridge bootstrap Store timing {}",
        log
    );
    result
}

/// Retains the actual worker, its sealed Active owner and loaded-runtime pins.
/// This is preparation scope, NOT a keeper capture, SQL commit or spawn permit.
/// There is deliberately no constructor from a receipt, JSON or journal row.
#[cfg(windows)]
pub struct ActiveWorkerBootstrap {
    store_timings: BootstrapStoreTimings,
    worker: Arc<Worker>,
    mode: ActiveModeWitness,
    runtime: Arc<RuntimeGuard>,
    domain: winbridge_platform::execution_domain::DomainIdentity,
    process: winbridge_platform::infrastructure::PinnedProcess,
}
#[cfg(windows)]
impl Worker {
    pub(crate) fn require_unused_standard_keeper(&self, journal: &std::path::Path) -> Result<()> {
        let original = retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            ActiveModeWitness::capture(self)
        })?;
        let launch_id = &original.active.resident.command.binding.launch_id;
        let previous = winbridge_update::journal::UpdateJournal::inspect_bootstrap_successor(
            journal, launch_id,
        )
        .map_err(|error| error.to_string())?;
        retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            original.require_current(self)
        })?;
        if let Some(update_id) = previous {
            return Err(format!(
                "Keeper already delegated update {update_id}. Inspect that update before retrying; no new request or build was started"
            ));
        }
        Ok(())
    }

    /// Trusted Rust preparation before acquiring any updater-journal locks.
    /// Ordinary workers keep the refusal to launch from an unverified Job.
    pub fn active_worker_bootstrap(self: &Arc<Self>) -> Result<ActiveWorkerBootstrap> {
        let mode = retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            ActiveModeWitness::capture(self)
        })?;
        let (runtime, domain) = retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            let runtime = try_bootstrap_lock(&self.runtime_guard, "runtime guard")?
                .clone()
                .ok_or("Actual loaded runtime guard missing")?;
            let domain = self
                .execution_domain
                .get()
                .and_then(Option::as_ref)
                .ok_or("Actual execution domain missing")?
                .identity()
                .clone();
            Ok((runtime, domain))
        })?;
        let process =
            winbridge_platform::infrastructure::PinnedProcess::live(&runtime.identity().process)
                .map_err(|e| e.to_string())?;
        let value = ActiveWorkerBootstrap {
            store_timings: Default::default(),
            worker: Arc::clone(self),
            mode,
            runtime,
            domain,
            process,
        };
        retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || value.check_current())?;
        Ok(value)
    }
}
#[cfg(windows)]
impl ActiveWorkerBootstrap {
    pub(crate) fn store_timings(&self) -> serde_json::Value {
        self.store_timings.snapshot()
    }

    /// Data from the same actual pinned loaded runtime. It cannot construct an
    /// Active owner and never opens the updater journal, including future SQL.
    pub(crate) fn original_loaded_identity(
        &self,
    ) -> Result<winbridge_protocol::LoadedWorkerIdentity> {
        self.require_current()?;
        let identity = self.runtime.identity().clone();
        self.require_current()?;
        Ok(identity)
    }
    /// Per-chunk staging fence only. Full process/image/content checks remain
    /// mandatory before/after copying and before any capture/Start.
    pub(crate) fn require_copy_guard(&self) -> Result<()> {
        // Used only by filesystem staging, before updater SQL is acquired.
        retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || self.check_copy_guard())
    }
    fn check_copy_guard(&self) -> std::result::Result<(), ActiveCheckFailure> {
        self.mode.require_current(&self.worker)?;
        let runtime = try_bootstrap_lock(&self.worker.runtime_guard, "runtime guard")?;
        if !runtime
            .as_ref()
            .is_some_and(|r| Arc::ptr_eq(r, &self.runtime))
        {
            return Err("Forward copy lost original runtime owner".into());
        }
        let domain = self.worker.execution_domain.get().and_then(Option::as_ref);
        if domain.map(|d| d.identity()) != Some(&self.domain) {
            return Err("Forward copy execution domain changed".into());
        }
        self.mode.require_current(&self.worker)
    }
    /// Immutable data from the sealed original lifetime, never updater SQL.
    pub(crate) fn keeper_update_id(&self) -> &str {
        &self.mode.active.resident.command.binding.update_id
    }
    pub(crate) fn bridge_origin(
        &self,
    ) -> (
        &winbridge_platform::execution_domain::DomainIdentity,
        &str,
        u64,
    ) {
        let b = &self.mode.active.resident.command.binding;
        (&self.domain, &b.updater_owner_id, b.updater_epoch)
    }
    /// Bind a requested next source to the actual loaded generation. No updater
    /// journal is read, and a caller's expected pin is never adopted as truth.
    pub fn require_request(&self, request: &UpdateRequest) -> Result<()> {
        self.require_current()?;
        self.require_request_pin(request)
    }
    /// Only for filesystem preparation before the keeper probe and SQL
    /// reservation. A scheduler pass may be using Store at this checkpoint.
    pub(crate) fn require_request_during_staging(
        &self,
        request: &UpdateRequest,
        store_wait: Duration,
    ) -> Result<()> {
        retry_staging_checks(store_wait, || self.check_current())?;
        self.require_request_pin(request)
    }
    fn require_request_pin(&self, request: &UpdateRequest) -> Result<()> {
        self.mode.require_request(request)?;
        self.runtime.require_installation(
            &self.mode.active.installation.0,
            &self.mode.active.installation.1,
        )
    }
    /// Immutable correlation only. The caller separately checks this scope's
    /// liveness and the current registration/configuration at each checkpoint.
    pub(crate) fn require_worker_binding(
        &self,
        binding: &SupervisorWorkerBinding,
        config: &Path,
        directory: &Path,
        scope: &str,
    ) -> Result<()> {
        let c = &self.mode.active.receipt.compatibility;
        if binding.context != c.context
            || binding.generation != c.generation
            || binding.process != c.identity.process
            || binding.build != c.identity.descriptor.build
            || binding.config_sha256 != c.worker_config_sha256
        {
            return Err(
                "Bootstrap registration differs from original Active worker binding".into(),
            );
        }
        self.runtime
            .require_update_location(config, directory, scope)
    }
    /// Nonblocking Worker-lock checkpoint, safe to use in updater SQL callbacks.
    /// Physical file/kernel checks remain necessary; this is not a time budget.
    pub fn require_current(&self) -> Result<()> {
        self.check_current().map_err(Into::into)
    }
    /// Outside updater SQL only. In particular, keeper discovery does not
    /// acquire the updater journal and may race the normal task scheduler.
    fn require_current_at_keeper_probe(&self, checkpoint: &str) -> Result<()> {
        retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || self.check_current())
            .map_err(|error| format!("Original keeper {checkpoint} checkpoint: {error}"))
    }
    /// Acquire Store before entering the synchronous admission or Spawned publication.
    /// Its callback rechecks the live authority using this guard; it never waits
    /// for Worker locks under an updater transaction. No guard crosses an await.
    pub(crate) fn with_bootstrap_store<T>(
        &self,
        scope: &'static str,
        request: &UpdateRequest,
        operation: impl FnOnce(&mut dyn FnMut() -> Result<()>) -> T,
    ) -> Result<T> {
        with_locked_bootstrap_store(
            &self.worker,
            &self.store_timings,
            scope,
            &request.idempotency_key,
            |state| {
                self.check_current_using_store(Some(state))
                    .map_err(String::from)?;
                self.require_request_pin(request)
            },
            operation,
        )
    }
    fn check_current(&self) -> std::result::Result<(), ActiveCheckFailure> {
        self.check_current_using_store(None)
    }
    fn check_current_using_store(
        &self,
        state: Option<&Store>,
    ) -> std::result::Result<(), ActiveCheckFailure> {
        let require_mode = || match state {
            Some(state) => self.mode.require_with_store(&self.worker, state),
            None => self.mode.require_current(&self.worker),
        };
        require_mode()?;
        let runtime = try_bootstrap_lock(&self.worker.runtime_guard, "runtime guard")?;
        if !runtime
            .as_ref()
            .is_some_and(|r| Arc::ptr_eq(r, &self.runtime))
        {
            return Err("Bootstrap loaded runtime owner changed".into());
        }
        let domain = self.worker.execution_domain.get().and_then(Option::as_ref);
        if domain.map(|d| d.identity()) != Some(&self.domain) {
            return Err("Bootstrap execution domain changed".into());
        }
        let original = &self.mode.active.resident.command.binding;
        let identity = self.runtime.identity();
        if identity != &original.compatibility.identity
            || identity.process.process_id != std::process::id()
            || identity.descriptor.build != crate::build_identity()
            || self.domain.host_id != identity.process.host_id
            || self.domain.session_id != identity.process.session_id
            || self.domain.job_name == original.job_name
        {
            return Err("Bootstrap loaded worker/domain differs from original Active".into());
        }
        match &self.mode.active.resident.keeper {
            LifetimeKeeper::Native(keeper) => {
                if keeper.identity() != &original.keeper {
                    return Err("Bootstrap keeper pin identity changed".into());
                }
                keeper.require_live().map_err(|e| e.to_string())?;
                keeper
                    .require_outside_job(&original.job_name)
                    .map_err(|e| e.to_string())?;
            }
            #[cfg(test)]
            LifetimeKeeper::Fixture(_) => {
                return Err("Bootstrap requires the original native keeper pin".into())
            }
        }
        self.process
            .require_job_membership(&original.job_name)
            .map_err(|e| e.to_string())?;
        self.process
            .require_outside_job(&self.domain.job_name)
            .map_err(|e| e.to_string())?;
        self.runtime.revalidate()?;
        // The fresh KeeperProbe will pin this worker for its original bounded
        // capture. This checkpoint alone must not create/refresh that capture.
        require_mode()
    }
    /// A historical nomination must agree with this exact sealed owner. The
    /// result still needs a fresh authenticated probe of the original keeper.
    pub fn nominate_keeper(
        &self,
        selection: &winbridge_update::journal::KeeperSelection,
    ) -> Result<KeeperBinding> {
        self.require_current()?;
        selection.validate().map_err(|e| e.to_string())?;
        let binding = &selection.finalization.command.binding;
        let winbridge_update::activation::finalization::ActivationFinalizationState::Confirmed {
            receipt,
        } = &selection.finalization.state
        else {
            return Err("Bootstrap nomination has no confirmed Active receipt".into());
        };
        if receipt.as_ref() != &self.mode.active.receipt
            || binding.lifetime_command != self.mode.active.resident.command
        {
            return Err(
                "Bootstrap nomination differs from the original in-memory Active decision".into(),
            );
        }
        self.runtime
            .require_installation(&binding.installation_id, &binding.scope_sha256)?;
        let b = &binding.lifetime_command.binding;
        let nomination = keeper_binding_from_receipt(
            b.update_id.clone(),
            b.launch_id.clone(),
            b.keeper.clone(),
            b.job_name.clone(),
            receipt,
            Some(selection.sha256().map_err(|e| e.to_string())?),
        );
        self.require_current()?;
        Ok(nomination)
    }
    /// Ask original live custody using this worker's sealed Active receipt.
    /// No updater SQLite schema is interpreted by this discovery exchange.
    pub async fn observe_keeper(&self) -> Result<winbridge_update::supervisor::KeeperProbeCapture> {
        self.require_current_at_keeper_probe("pre-probe")?;
        self.runtime.require_installation(
            &self.mode.active.installation.0,
            &self.mode.active.installation.1,
        )?;
        let directory = Path::new(&self.runtime.identity().image.path)
            .parent()
            .ok_or("Bootstrap runtime directory missing")?
            .join("update-state");
        let original = &self.mode.active.resident.command.binding;
        let binding = keeper_binding_from_receipt(
            original.update_id.clone(),
            original.launch_id.clone(),
            original.keeper.clone(),
            original.job_name.clone(),
            &self.mode.active.receipt,
            None,
        );
        let capture =
            winbridge_update::supervisor::discover_original_keeper(&directory, &binding).await?;
        self.require_current_at_keeper_probe("post-probe")?;
        capture.require_current()?;
        Ok(capture)
    }
}

#[cfg(test)]
#[path = "lifetime_service/bootstrap_tests.rs"]
mod tests;
