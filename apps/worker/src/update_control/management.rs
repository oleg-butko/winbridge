//! Explicit installed-management entry. The same worker retains each original
//! launch across an unknown reply; persisted requests are observation-only.
use super::management_files::write_new;
use super::management_status;
use super::*;
use std::{
    collections::BTreeMap,
    fs,
    sync::Weak,
    time::{Duration, Instant},
};
use winbridge_update::bootstrap::BootstrapConfigPins;
mod build;
mod presentation;

#[derive(Default)]
struct Resources {
    supervisor: Option<Box<SupervisorHandle>>,
    bootstrap: Option<Box<WorkerBootstrap>>,
    original: Option<OriginalUpdaterSession>,
    configs: Option<BootstrapConfigPins>,
    native_attempted: bool,
    // Same invocation observed no compiler, or confirmed its complete exit.
    // Valid only while the untouched original worker session is retained.
    helper_failure_settled: bool,
    helper_fence: Option<winbridge_platform::runtime_files::OwnedRuntimeFile>,
    desktop_disposition_unconfirmed: bool,
    // Retire this reservation only after original child/owner custody settles.
    initial_launch: Option<LaunchGuard>,
}
// Headless explicitly has no GUI Exit receipt. The original supervisor must
// still independently verify its retained physical disposition before drain.
fn disposition_ready(mode: UpdateDesktopMode, reply: &DesktopSupervisorReply) -> bool {
    if reply.driver_active || reply.error.is_some() {
        return false;
    }
    match (mode, reply.phase) {
        (UpdateDesktopMode::Headless, DesktopSupervisorPhase::Headless) => {
            !reply.exit_custody_held && reply.outbox.is_none()
        }
        (UpdateDesktopMode::SaveAndExit, DesktopSupervisorPhase::Exited) => {
            management_status::exit_confirmed(reply)
        }
        _ => false,
    }
}

impl management_status::DesktopExitObserver for SupervisorHandle {
    async fn exchange(
        &mut self,
        command: DesktopSupervisorCommand,
    ) -> Result<DesktopSupervisorReply> {
        self.desktop_control(command).await
    }
}

struct Entry {
    input: ManagedUpdate,
    request_id: String,
    directory: PathBuf,
    started: Instant,
    view: std::sync::Mutex<ManagedUpdateView>,
    resources: tokio::sync::Mutex<Resources>,
    running: AtomicBool,
    abort_sent: AtomicBool,
}
impl Entry {
    fn phase(&self, phase: ManagedUpdatePhase) {
        management_status::enter_phase(
            &mut self.view.lock().unwrap_or_else(|e| e.into_inner()),
            phase,
        );
        eprintln!(
            "WinBridge managed update {}",
            serde_json::json!({
                "key":self.input.request.idempotency_key,"phase":phase,
                "elapsedMs":self.started.elapsed().as_millis(),"automaticReplay":false
            })
        );
    }
    fn snapshot(&self, directory: &Path) -> Result<ManagedUpdateView> {
        let mut view = self
            .view
            .lock()
            .map_err(|_| "Management status lock poisoned")?
            .clone();
        view.update = UpdateJournal::find_request(directory, &self.input.request)
            .map_err(|e| e.to_string())?;
        view.elapsed_ms = self.started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        Ok(view)
    }
    fn finish(&self, outcome: Result<()>) -> Option<String> {
        if let Err(error) = outcome {
            let mut view = self.view.lock().unwrap_or_else(|e| e.into_inner());
            management_status::record_failure(&mut view, self.input.desktop, error);
        }
        let name = if self.abort_sent.load(Ordering::Acquire) {
            "abort-result.json"
        } else {
            "attempt-result.json"
        };
        let mut result = self.view.lock().unwrap_or_else(|e| e.into_inner()).clone();
        result.elapsed_ms = self.started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        let error = match write_new(&self.directory.join(name), &result) {
            Ok(()) => result.error,
            Err(error) => {
                eprintln!("Original management result could not be persisted: {error}; keep the same key and journal");
                None
            }
        };
        self.running.store(false, Ordering::Release);
        error
    }
}
pub(super) struct State {
    worker: Weak<Worker>,
    reg: Arc<Registration>,
    root: PathBuf,
    entries: std::sync::Mutex<BTreeMap<String, Arc<Entry>>>,
    command: std::sync::Mutex<()>,
}
impl State {
    fn dispatch(self: &Arc<Self>, request: UpdateManagementRequest) -> UpdateManagementReply {
        match self.command.lock() {
            Ok(_command) => {
                if !self.reg.ready.load(Ordering::Acquire) {
                    return UpdateManagementReply {
                        management_version: 1,
                        worker: self.reg.binding.clone(),
                        installation: None,
                        operation: None,
                        error: Some(
                            "Installed management is not serving; queued request not dispatched"
                                .into(),
                        ),
                    };
                }
                self.dispatch_inner(request)
            }
            Err(_) => UpdateManagementReply {
                management_version: 1,
                worker: self.reg.binding.clone(),
                installation: None,
                operation: None,
                error: Some("Management dispatcher poisoned".into()),
            },
        }
    }
    // Caller holds command: history must not see another partially admitted key.
    fn dispatch_inner(self: &Arc<Self>, request: UpdateManagementRequest) -> UpdateManagementReply {
        let mut reply = UpdateManagementReply {
            management_version: 1,
            worker: self.reg.binding.clone(),
            installation: None,
            operation: None,
            error: None,
        };
        let result = (|| -> Result<()> {
            if request.management_version != 1 || request.worker != self.reg.binding {
                return Err("Installed management scope/generation changed; no rebind".into());
            }
            match request.command {
                UpdateManagementCommand::Inspect => reply.installation = Some(self.installation()?),
                UpdateManagementCommand::Start { update } => {
                    reply.operation = match self.existing(&update)? {
                        Some(view) => Some(view),
                        None => Some(self.start(*update)?.snapshot(&self.reg.directory)?),
                    };
                }
                UpdateManagementCommand::Observe { key } => reply.operation = self.observe(&key)?,
                UpdateManagementCommand::AbortBeforeCutover { key } => {
                    reply.operation = Some(self.abort(&key)?.snapshot(&self.reg.directory)?)
                }
            }
            Ok(())
        })();
        reply.error = result.err();
        reply
    }
    fn existing(&self, input: &ManagedUpdate) -> Result<Option<ManagedUpdateView>> {
        let key = &input.request.idempotency_key;
        let entry = self
            .entries
            .lock()
            .map_err(|_| "Management registry poisoned")?
            .get(key)
            .cloned();
        if let Some(entry) = entry {
            if entry.input != *input {
                return Err(
                    "Management key already uses another request/mode; observe original".into(),
                );
            }
            return entry.snapshot(&self.reg.directory).map(Some);
        }
        let Some(view) = self.historical(key)? else {
            return Ok(None);
        };
        let old: ManagedUpdate = serde_json::from_slice(&winbridge_workspace_sync::read_bounded(
            &self.record_directory(key).join("request.json"),
            32768,
        )?)
        .map_err(|e| e.to_string())?;
        if old != *input {
            return Err("Persisted key has another payload; no replay".into());
        }
        Ok(Some(view))
    }

    fn dispatch_agent(self: &Arc<Self>, request: AgentUpdateRequest) -> AgentUpdateReply {
        let result = (|| -> Result<UpdateManagementReply> {
            let _command = self
                .command
                .lock()
                .map_err(|_| "Management dispatcher poisoned")?;
            // The caller can have waited behind another command since the
            // initial installed_manager lookup. Closing serving invalidates
            // that queued admission, even if the weak State still upgrades.
            if !self.reg.ready.load(Ordering::Acquire) {
                return Err(
                    "Installed management is not serving; queued request not dispatched".into(),
                );
            }
            if request.management_version != AGENT_UPDATE_VERSION
                || request.context != self.reg.binding.context
            {
                return Err("Installed-update version/journal context changed; no dispatch".into());
            }
            let worker = self.worker.upgrade().ok_or("Serving worker unavailable")?;
            if worker.request_context()? != request.context {
                return Err("Installed-update journal incarnation changed; no dispatch".into());
            }
            let command = match request.command {
                AgentUpdateCommand::Inspect => {
                    if request.expected_worker_generation != self.reg.binding.generation {
                        return Err(
                            "Worker generation changed; inspect the current worker explicitly"
                                .into(),
                        );
                    }
                    UpdateManagementCommand::Inspect
                }
                AgentUpdateCommand::Observe { key } => UpdateManagementCommand::Observe { key },
                AgentUpdateCommand::Start { update } => {
                    if request.expected_worker_generation != self.reg.binding.generation {
                        // An exact previously accepted key remains observation-only.
                        // An unaccepted Start cannot acquire a new generation.
                        let view = self
                            .existing(&update)?
                            .ok_or("Worker generation changed before admission; no new Start")?;
                        return Ok(UpdateManagementReply {
                            management_version: 1,
                            worker: self.reg.binding.clone(),
                            installation: None,
                            operation: Some(view),
                            error: None,
                        });
                    }
                    UpdateManagementCommand::Start { update }
                }
            };
            Ok(self.dispatch_inner(UpdateManagementRequest {
                management_version: 1,
                worker: self.reg.binding.clone(),
                command,
            }))
        })();
        match result {
            Ok(reply) => AgentUpdateReply {
                management_version: AGENT_UPDATE_VERSION,
                outcome: AgentUpdateOutcome::Responded,
                context: Some(self.reg.binding.context.clone()),
                worker_generation: Some(self.reg.binding.generation.clone()),
                installation: reply.installation,
                operation: reply.operation,
                error: reply.error,
            },
            Err(error) => AgentUpdateReply::rejected(error),
        }
    }

    fn installation(&self) -> Result<UpdateInstallationPin> {
        let info = UpdateJournal::inspect(&self.reg.directory).map_err(|e| e.to_string())?;
        if info.scope_sha256 != self.reg.scope {
            return Err("Management installation scope changed".into());
        }
        Ok(UpdateInstallationPin {
            installation_id: info.installation_id,
            scope_sha256: self.reg.scope.clone(),
            worker_build_id: self.reg.binding.build.build_id.clone(),
            worker_config_sha256: self.reg.binding.config_sha256.clone(),
            baseline_manifest_sha256: winbridge_workspace_sync::source_tree::read_manifest(
                &self.reg.source,
            )?
            .1,
        })
    }
    fn record_directory(&self, key: &str) -> PathBuf {
        self.root.join(winbridge_update::sha256(key.as_bytes()))
    }
    fn historical(&self, key: &str) -> Result<Option<ManagedUpdateView>> {
        let file = self.record_directory(key).join("request.json");
        winbridge_platform::require_safe_path(&file).map_err(|e| e.to_string())?;
        if !file.try_exists().map_err(|e| e.to_string())? {
            return Ok(None);
        }
        let input: ManagedUpdate =
            serde_json::from_slice(&winbridge_workspace_sync::read_bounded(&file, 32768)?)
                .map_err(|e| e.to_string())?;
        if input.request.idempotency_key != key {
            return Err("Management history key mismatch; no adoption".into());
        }
        let update = UpdateJournal::find_request(&self.reg.directory, &input.request)
            .map_err(|e| e.to_string())?;
        let error = if let Some(update) = update
            .as_ref()
            .filter(|u| u.phase == UpdatePhase::Committed)
        {
            let outcome = UpdateJournal::inspect_desktop_status(
                &self.reg.directory,
                &self.reg.scope,
                &update.update_id,
            )
            .map_err(|e| e.to_string())?;
            match outcome.state {
                DesktopUpdateState::WorkerConfirmed => None,
                DesktopUpdateState::AwaitingWorkerConfirmation => {
                    Some("Runtime committed; waiting for confirmation of the new worker".into())
                }
                DesktopUpdateState::ActivationUnknown => {
                    Some("Runtime committed; new worker outcome is unknown. Preserve the original attempt for recovery".into())
                }
                _ => return Err("Committed update returned an inconsistent finalization state".into()),
            }
        } else {
            let result_path = self.record_directory(key).join("attempt-result.json");
            winbridge_platform::require_safe_path(&result_path).map_err(|e| e.to_string())?;
            let saved = if result_path.try_exists().map_err(|e| e.to_string())? {
                let value: ManagedUpdateView = serde_json::from_slice(
                    &winbridge_workspace_sync::read_bounded(&result_path, 32768)?,
                )
                .map_err(|e| e.to_string())?;
                if value.key != key {
                    return Err("Historical diagnostic belongs to another request".into());
                }
                value.error
            } else {
                None
            };
            management_status::historical_error(
                update.as_ref().map(|record| record.phase),
                update.as_ref().and_then(|record| record.reason.clone()),
                saved,
            )
            .or_else(|| Some("Historical request only; original live management session is unavailable, no replay".into()))
        };
        Ok(Some(ManagedUpdateView {
            key: key.into(),
            phase: ManagedUpdatePhase::Historical,
            update,
            coordinator: None,
            elapsed_ms: 0,
            error,
        }))
    }
    fn observe(&self, key: &str) -> Result<Option<ManagedUpdateView>> {
        winbridge_core::update::validate_update_key(key)?;
        let entry = self
            .entries
            .lock()
            .map_err(|_| "Management registry poisoned")?
            .get(key)
            .cloned();
        match entry {
            Some(entry) => entry.snapshot(&self.reg.directory).map(Some),
            None => self.historical(key),
        }
    }
    fn require_resolved_history(&self, key: &str) -> Result<()> {
        for directory in fs::read_dir(&self.root).map_err(|e| e.to_string())? {
            let path = directory.map_err(|e| e.to_string())?.path();
            winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
            let request = path.join("request.json");
            if !request.try_exists().map_err(|e| e.to_string())? {
                continue;
            }
            let input: ManagedUpdate =
                serde_json::from_slice(&winbridge_workspace_sync::read_bounded(&request, 32768)?)
                    .map_err(|e| e.to_string())?;
            if input.request.idempotency_key == key {
                continue;
            }
            let root = UpdateJournal::find_request(&self.reg.directory, &input.request)
                .map_err(|e| e.to_string())?;
            if root
                .as_ref()
                .is_some_and(|r| !winbridge_core::update::update_blocks_installation(r.phase))
            {
                continue;
            }
            if root.is_some()
                || path
                    .join("helper-start.json")
                    .try_exists()
                    .map_err(|e| e.to_string())?
            {
                return Err(format!("Previous management attempt {} still requires original cleanup/recovery; no new helper, owner or cache reuse", input.request.idempotency_key));
            }
        }
        Ok(())
    }
    fn start(self: &Arc<Self>, input: ManagedUpdate) -> Result<Arc<Entry>> {
        winbridge_core::update::validate_update_request(&input.request)?;
        if input.reason.is_empty()
            || input.reason.len() > 2048
            || input.reason.chars().any(char::is_control)
        {
            return Err("Update reason requires 1–2048 bytes without control characters".into());
        }
        let key = &input.request.idempotency_key;
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| "Management registry poisoned")?;
        if let Some(entry) = entries.get(key) {
            if entry.input != input {
                return Err(
                    "Management key already uses another request/mode; observe original".into(),
                );
            }
            return Ok(entry.clone());
        }
        // A prior persistent request cannot recreate an original handle, even
        // if the initial root COMMIT or helper creation was never acknowledged.
        if self
            .record_directory(key)
            .try_exists()
            .map_err(|e| e.to_string())?
        {
            return Err("Management request already persisted; observe history, no replay".into());
        }
        if entries.len() >= 64
            || entries.values().any(|e| {
                e.view
                    .lock()
                    .map_or(true, |v| v.phase != ManagedUpdatePhase::Aborted)
            })
        {
            return Err("Original management attempt still owns this slot; observe it".into());
        }
        self.require_resolved_history(key)?;
        if let Some(active) = UpdateJournal::inspect(&self.reg.directory)
            .map_err(|e| e.to_string())?
            .active_update_id
        {
            return Err(format!("Original update {active} still requires completion or recovery; no new helper started"));
        }
        if cfg!(feature = "update-validation") {
            return Err("Validation worker cannot start ordinary installed updates".into());
        }
        let worker = self.worker.upgrade().ok_or("Original worker exited")?;
        worker.require_control_current(&self.reg)?;
        if worker.activation_read_only() {
            return Err("Worker has not entered Active; no management request accepted".into());
        }
        if worker.local_activation.is_some() {
            worker.require_unused_standard_keeper(&self.reg.directory)?;
        }
        if worker.local_activation.is_none()
            && infrastructure::job_observation(&self.reg.binding.process)
                .map_err(|e| e.to_string())?
                == Some(true)
        {
            return Err("Cold worker belongs to an unverified external Job; no ordinary updater breakaway permitted".into());
        }
        if input.request.expected != self.installation()? {
            return Err("Installed update preconditions changed; no launch".into());
        }
        // A pre-cutover abort can leave the candidate sources on disk. The
        // resident keeper still admits updates from the loaded worker's source.
        if worker.local_activation.is_some()
            && self.reg.binding.build.source_manifest_sha256.as_deref()
                != Some(input.request.expected.baseline_manifest_sha256.as_str())
        {
            let commit = self
                .reg
                .binding
                .build
                .source_commit
                .as_deref()
                .unwrap_or("unknown");
            return Err(format!(
                "Updater sources differ from the running worker (commit {commit}). Restore the verified sources for this worker before requesting another update; no helper started"
            ));
        }
        let guard = worker
            .runtime_guard
            .lock()
            .map_err(|_| "Runtime guard lock poisoned")?
            .clone()
            .ok_or("Known installed set missing")?;
        guard.revalidate()?;
        guard.require_installation(&input.request.expected.installation_id, &self.reg.scope)?;
        // Known cache/configuration refusals occur before a durable proposal or
        // an original bootstrap session is reserved. No source/runtime process
        // exists yet; the caller can correct the configuration without replay.
        let config = winbridge_update::load_config(&self.reg.config_path)?;
        let policy = config
            .installation
            .as_ref()
            .ok_or("Explicit installation policy missing")?;
        winbridge_update::build_cache::initialize_runtime_compiler_cache(
            &policy.compiler_cache_directory,
        )?;
        let cache = winbridge_update::build_cache::RuntimeCompilerLease::acquire(
            &policy.compiler_cache_directory,
        )?;
        let available =
            fs2::available_space(&policy.compiler_cache_directory).map_err(|e| e.to_string())?;
        if available < 6 * 1024 * 1024 * 1024 {
            return Err(format!(
                "Installed update requires 6 GiB free; available={available}; no build started"
            ));
        }
        drop(cache);
        worker.require_control_current(&self.reg)?;
        let directory = self.record_directory(key);
        winbridge_platform::require_safe_path(&directory).map_err(|e| e.to_string())?;
        fs::create_dir(&directory).map_err(|e| e.to_string())?;
        write_new(&directory.join("request.json"), &input)?;
        let request_id = uuid::Uuid::new_v4().to_string();
        write_new(
            &directory.join("origin.json"),
            &serde_json::json!({
                "managementVersion":1,"worker":self.reg.binding,"coordinatorRequestId":request_id,
                "originalProcessId":std::process::id(),"authorityReconstructible":false
            }),
        )?;
        let entry = Arc::new(Entry {
            input: input.clone(),
            request_id,
            directory,
            started: Instant::now(),
            resources: tokio::sync::Mutex::new(Resources::default()),
            running: AtomicBool::new(true),
            abort_sent: AtomicBool::new(false),
            view: std::sync::Mutex::new(ManagedUpdateView {
                key: key.clone(),
                phase: ManagedUpdatePhase::Admitting,
                update: None,
                coordinator: None,
                elapsed_ms: 0,
                error: None,
            }),
        });
        entries.insert(key.clone(), entry.clone());
        let (state, running) = (self.clone(), entry.clone());
        tokio::spawn(async move {
            let task = tokio::spawn({
                let (state, running) = (state.clone(), running.clone());
                async move { state.run(&running).await }
            });
            let result = task.await.unwrap_or_else(|e| {
                Err(format!(
                    "Original management task failed; retained attempt: {e}"
                ))
            });
            if result.is_err() {
                let resources = running.resources.lock().await;
                if let Some(bootstrap) = resources.bootstrap.as_ref() {
                    let diagnostic = serde_json::json!({
                        "phase": bootstrap.phase(),
                        "startAttempted": bootstrap.start_attempted(),
                        "diagnostics": bootstrap.admission_diagnostics(),
                        "authorityEvidence": false,
                    });
                    if let Err(error) = write_new(
                        &running.directory.join("bootstrap-failure.json"),
                        &diagnostic,
                    ) {
                        eprintln!("Bootstrap diagnostic could not be saved: {error}");
                    }
                }
            }
            let persisted_error = running.finish(result);
            // UI startup must not delay the recorded result or recovery.
            tokio::task::spawn_blocking(move || state.present_failure(&running, persisted_error));
        });
        Ok(entry)
    }

    async fn launch_original(original: &mut WorkerBootstrap) -> Result<()> {
        original
            .admit()
            .await
            .map_err(|error| format!("Original bootstrap admission: {error}"))?;
        // Exactly one Start. Unknown outcome leaves this original object.
        let mut status = match original.send_start().await {
            Ok(status) => status,
            Err(start_error) => original.observe_launch().await.map_err(|observe_error| {
                format!("Original Start unconfirmed: {start_error}; readonly observation: {observe_error}")
            })?,
        };
        while status.phase == KeeperLaunchPhase::Preparing {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_millis();
            if now >= u128::from(status.expires_at_ms) {
                return Err("Original keeper startup grant expired; no renewal/replay".into());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
            status = original.observe_launch().await?;
        }
        if status.phase != KeeperLaunchPhase::Created {
            return Err(status
                .reason
                .unwrap_or("Original keeper creation was not confirmed".into()));
        }
        original
            .publish_spawned()
            .map_err(|error| format!("Original bootstrap publish-spawned: {error}"))?;
        original
            .release_owner()
            .map_err(|error| format!("Original bootstrap release-owner: {error}"))?;
        if let Err(initial) = original.wait_ready_and_confirm().await {
            let status = original.observe_launch().await.map_err(|observation| {
                format!("Ready confirmation unconfirmed: {initial}; observation: {observation}")
            })?;
            if status.phase != KeeperLaunchPhase::ReadyConfirmed {
                return Err(initial);
            }
        }
        if let Err(initial) = original.handoff().await {
            let status = original.observe_handoff().await.map_err(|observation| {
                format!("Handoff unconfirmed: {initial}; observation: {observation}")
            })?;
            if status.phase != SupervisorPhase::Active {
                return Err(initial);
            }
        }
        Ok(())
    }

    async fn run(&self, entry: &Entry) -> Result<()> {
        let mut resources = entry.resources.lock().await;
        let worker = self
            .worker
            .upgrade()
            .ok_or("Original worker exited before launch")?;
        worker.require_control_current(&self.reg)?;
        let config = winbridge_update::load_config(&self.reg.config_path)?;
        let worker_path = worker
            .config_path
            .lock()
            .map_err(|_| "Config lock poisoned")?
            .clone()
            .ok_or("Worker config missing")?;
        resources.configs = Some(BootstrapConfigPins::acquire(
            &self.reg.config_path,
            &self.reg.config_sha256,
            &worker_path,
            &self.reg.binding.config_sha256,
        )?);
        entry.phase(ManagedUpdatePhase::StartingSupervisor);
        if worker.local_activation.is_some() {
            let original_worker = worker.clone();
            let request = entry.input.request.clone();
            resources.original = Some(
                tokio::task::spawn_blocking(move || {
                    original_worker.original_updater_session(&request)
                })
                .await
                .map_err(|e| format!("Original updater session preparation failed: {e}"))??,
            );
            entry.phase(ManagedUpdatePhase::BuildingFreshUpdater);
            let (builder, reg, input, directory) = (
                worker.clone(),
                self.reg.clone(),
                entry.input.clone(),
                entry.directory.clone(),
            );
            resources.native_attempted = true;
            let completion = tokio::task::spawn_blocking(move || {
                build::prepare(builder, reg, config, input, directory)
            })
            .await
            .map_err(|e| format!("Original helper build failed; inspect retained cleanup: {e}"))?;
            resources.helper_failure_settled = completion.result.is_err() && completion.quiescent;
            resources.helper_fence = completion.fence;
            let fresh = completion.result?;
            let context = resources
                .original
                .take()
                .ok_or("Original worker session missing")?;
            let original_worker = worker.clone();
            let preparation = tokio::task::spawn_blocking(move || {
                original_worker.prepare_update_from_original_session(context, fresh)
            })
            .await
            .map_err(|e| format!("Original updater staging failed: {e}"))?;
            match preparation {
                Ok(WorkerBootstrapPreparation::Prepared(original)) => {
                    resources.bootstrap = Some(original)
                }
                Ok(WorkerBootstrapPreparation::Existing { .. }) => {
                    return Err("Existing bootstrap is history, not launch authority".into())
                }
                Err(failure) => {
                    let reason = failure.reason().to_owned();
                    resources.bootstrap = failure.into_original();
                    return Err(reason);
                }
            }
            let original = resources
                .bootstrap
                .as_mut()
                .ok_or("Original bootstrap unavailable")?;
            super::drive_bootstrap(Self::launch_original(original)).await?;
            let original = resources
                .bootstrap
                .take()
                .ok_or("Original bootstrap unavailable")?;
            let diagnostics = original.admission_diagnostics();
            match original.finish() {
                Ok(handle) => {
                    let handle = resources.supervisor.insert(Box::new(handle));
                    // Handoff is settled. Neither a missing snapshot nor a write
                    // error can turn the original launch into a failed attempt.
                    if let Some(snapshot) = diagnostics {
                        let spec = &handle.record.spec;
                        if let Err(error) = super::dispatch_management(|| {
                            super::management_files::save_handoff_timings(
                                &entry.directory,
                                &spec.update_id,
                                &spec.launch_id,
                                &snapshot,
                            )
                        }) {
                            eprintln!("Bootstrap handoff timings unavailable: {error}");
                        }
                    }
                }
                Err(original) => {
                    resources.bootstrap = Some(original);
                    return Err("Original bootstrap Handoff unconfirmed".into());
                }
            }
        } else {
            resources.native_attempted = true;
            let original = worker.spawn_supervisor_inner(&entry.input.request, false)?;
            resources.initial_launch = original.reservation;
            match original.launch {
                WorkerSupervisorLaunch::Started(handle) => resources.supervisor = Some(handle),
                WorkerSupervisorLaunch::Existing { .. } => {
                    return Err("Existing supervisor is history; no automatic resume".into())
                }
            }
            let handle = resources
                .supervisor
                .as_mut()
                .ok_or("Original supervisor missing")?;
            handle.wait_ready().await?;
            // The handle is retained even when Handoff's ACK disappears.
            if let Err(initial) = handle.command(SupervisorAction::Handoff).await {
                let status =
                    handle
                        .command(SupervisorAction::Observe)
                        .await
                        .map_err(|observation| {
                            format!("Handoff unconfirmed: {initial}; observation: {observation}")
                        })?;
                if status.phase != SupervisorPhase::Active {
                    return Err(initial);
                }
            }
        }
        resources.initial_launch.take(); // SAME child is known Active; startup epoch is settled.
        resources.helper_fence.take(); // The durable updater root now owns this attempt.
        drop(worker); // No management Arc may keep the old instance lock after cutover.
        let Resources {
            supervisor,
            configs,
            desktop_disposition_unconfirmed,
            ..
        } = &mut *resources;
        let handle = supervisor.as_mut().ok_or("Original supervisor missing")?;
        entry.phase(ManagedUpdatePhase::PreparingCandidate);
        let dispatch = handle
            .prepare_update_candidate(&entry.request_id, &entry.input.reason)
            .await;
        self.await_prepared(entry, handle, dispatch.err()).await?;
        configs
            .as_ref()
            .ok_or("Original config pins missing")?
            .require_current()?;
        entry.phase(ManagedUpdatePhase::PreparingDesktop);
        *desktop_disposition_unconfirmed = true;
        // Two dispatch replies plus the existing GUI window. This bounds only
        // management's observation, with no new deadline on the original driver.
        let desktop_observation_budget = winbridge_transport::supervisor::CONTROL_TIMEOUT * 2
            + Duration::from_millis(winbridge_update::desktop_exit::MAX_EXIT_WINDOW_MS);
        management_status::wait_for_desktop_disposition(
            desktop_observation_budget,
            self.desktop(entry, handle),
        )
        .await?;
        *desktop_disposition_unconfirmed = false;
        entry.phase(ManagedUpdatePhase::Continuing);
        let initial = handle
            .continue_verified_update(&entry.request_id, &entry.input.reason)
            .await;
        let mut status = match initial {
            Ok(status) => status,
            Err(initial) => {
                let status = handle
                    .observe_continuation(&entry.request_id)
                    .await
                    .map_err(|observation| format!("{initial}; observation: {observation}"))?;
                if !matches!(
                    status.phase,
                    CoordinatorPhase::Running | CoordinatorPhase::Completed
                ) {
                    return Err(initial);
                }
                status
            }
        };
        loop {
            {
                let mut view = entry
                    .view
                    .lock()
                    .map_err(|_| "Management status lock poisoned")?;
                view.coordinator = Some(status.clone());
                view.error = None;
            }
            match status.phase {
                CoordinatorPhase::Completed => return Ok(()),
                CoordinatorPhase::Running => {}
                _ => {
                    return Err(status
                        .error
                        .unwrap_or("Original continuation was not confirmed".into()))
                }
            }
            // Read-only monitoring must remain available while old-worker exit
            // is pending. It holds no Worker Arc and cannot delay that exit.
            loop {
                tokio::time::sleep(Duration::from_millis(500)).await;
                match handle.observe_continuation(&entry.request_id).await {
                    Ok(observed) => {
                        status = observed;
                        break;
                    }
                    Err(error) => {
                        if handle.original_process_exited()? {
                            return Err(error);
                        }
                        entry
                            .view
                            .lock()
                            .map_err(|_| "Management status lock poisoned")?
                            .error = Some(format!(
                            "Original continuation observation unavailable: {error}; no replay"
                        ));
                    }
                }
            }
        }
    }
    async fn await_prepared(
        &self,
        entry: &Entry,
        handle: &SupervisorHandle,
        initial_error: Option<String>,
    ) -> Result<()> {
        loop {
            match handle.observe_continuation(&entry.request_id).await {
                Ok(status) => {
                    entry
                        .view
                        .lock()
                        .map_err(|_| "Management status lock poisoned")?
                        .coordinator = Some(status.clone());
                    match status.phase {
                        CoordinatorPhase::Prepared => return Ok(()),
                        CoordinatorPhase::Running => {}
                        _ => {
                            return Err(status.error.or_else(|| initial_error.clone()).unwrap_or(
                                "Original candidate preparation was not confirmed".into(),
                            ))
                        }
                    }
                }
                Err(error) => {
                    if !winbridge_platform::infrastructure::matches(
                        handle
                            .record
                            .process
                            .as_ref()
                            .ok_or("Supervisor process missing")?,
                    )
                    .map_err(|e| e.to_string())?
                    {
                        return Err(error);
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    async fn desktop(&self, entry: &Entry, handle: &mut SupervisorHandle) -> Result<()> {
        let id = &entry.request_id;
        let mode = entry.input.desktop;
        let command = match mode {
            UpdateDesktopMode::Headless => DesktopSupervisorCommand::PrepareHeadless {
                request_id: id.clone(),
                reason: entry.input.reason.clone(),
            },
            UpdateDesktopMode::SaveAndExit => DesktopSupervisorCommand::StartSave {
                request_id: id.clone(),
                reason: entry.input.reason.clone(),
            },
        };
        // The first command is sent once; only typed observations follow it.
        let dispatched = handle.desktop_control(command).await;
        if let Ok(reply) = &dispatched {
            if let Some(error) = &reply.error {
                return Err(error.clone());
            }
        }
        let mut exit_sent = false;
        loop {
            // RequestExit already runs the physical wait on the original
            // handle. Poll its view without starting a second observation
            // callback while the first still owns the journal.
            let observation = DesktopSupervisorCommand::Observe {
                request_id: id.clone(),
            };
            if let Ok(reply) = handle.desktop_control(observation).await {
                if let Some(error) = &reply.error {
                    return Err(error.clone());
                }
                if !reply.driver_active {
                    if disposition_ready(mode, &reply) {
                        return Ok(());
                    }
                    match (mode, reply.phase) {
                        (UpdateDesktopMode::SaveAndExit, DesktopSupervisorPhase::Saved)
                            if !exit_sent =>
                        {
                            exit_sent = true;
                            if let Ok(reply) = handle
                                .desktop_control(DesktopSupervisorCommand::RequestExit {
                                    request_id: id.clone(),
                                })
                                .await
                            {
                                if let Some(error) = reply.error {
                                    return Err(error);
                                }
                            }
                        }
                        _ => {
                            return Err(
                                "Desktop disposition stopped without original custody; no replay"
                                    .into(),
                            )
                        }
                    }
                }
            } else if !winbridge_platform::infrastructure::matches(
                handle
                    .record
                    .process
                    .as_ref()
                    .ok_or("Supervisor process missing")?,
            )
            .map_err(|e| e.to_string())?
            {
                return Err("Original supervisor exited while preparing Desktop".into());
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    fn abort(self: &Arc<Self>, key: &str) -> Result<Arc<Entry>> {
        let entry = self
            .entries
            .lock()
            .map_err(|_| "Management registry poisoned")?
            .get(key)
            .cloned()
            .ok_or("No original live management attempt; history cannot abort")?;
        if entry.abort_sent.load(Ordering::Acquire) {
            return Ok(entry);
        }
        if entry.view.lock().map_err(|_| "Status lock poisoned")?.phase
            != ManagedUpdatePhase::Indeterminate
            || entry
                .running
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_err()
        {
            return Err(
                "Abort requires a stopped, unresolved original attempt; observe first".into(),
            );
        }
        // A preceding abort can finish between the first check and acquiring
        // the entry. An issued abort remains observation-only.
        if entry.abort_sent.load(Ordering::Acquire) {
            entry.running.store(false, Ordering::Release);
            return Ok(entry);
        }
        let (state, running) = (self.clone(), entry.clone());
        tokio::spawn(async move {
            let mut resources = running.resources.lock().await;
            let result = async {
                if !resources.native_attempted
                    && resources.bootstrap.is_none()
                    && resources.supervisor.is_none()
                {
                    running.abort_sent.store(true, Ordering::Release);
                    resources.original.take();
                } else if resources.helper_failure_settled
                    && resources.original.is_some()
                    && resources.bootstrap.is_none()
                    && resources.supervisor.is_none()
                    && resources.initial_launch.is_none()
                {
                    let worker = state.worker.upgrade().ok_or("Original worker exited")?;
                    worker.require_control_current(&state.reg)?;
                    resources
                        .configs
                        .as_ref()
                        .ok_or("Original config pins missing")?
                        .require_current()?;
                    resources
                        .original
                        .as_ref()
                        .ok_or("Original session missing")?
                        .require_current()?;
                    if UpdateJournal::find_request(&state.reg.directory, &running.input.request)
                        .map_err(|e| e.to_string())?
                        .is_some()
                        || UpdateJournal::inspect(&state.reg.directory)
                            .map_err(|e| e.to_string())?
                            .active_update_id
                            .is_some()
                    {
                        return Err(
                            "Helper-only abort requires no updater root or active update".into(),
                        );
                    }
                    running.abort_sent.store(true, Ordering::Release);
                    resources.original.take();
                    resources.helper_failure_settled = false;
                } else if let Some(bootstrap) = resources
                    .bootstrap
                    .as_mut()
                    .filter(|bootstrap| bootstrap.can_abort_staged())
                {
                    running.abort_sent.store(true, Ordering::Release);
                    bootstrap.abort_staged()?;
                    resources.bootstrap.take();
                } else {
                    let desktop_disposition_unconfirmed = resources.desktop_disposition_unconfirmed;
                    let handle = resources.supervisor.as_mut().ok_or(
                        "No acknowledged original supervisor; preserve bootstrap/helper custody",
                    )?;
                    if running.input.desktop == UpdateDesktopMode::SaveAndExit
                        && management_status::has_pending_desktop_exit(
                            &state.reg.directory,
                            &handle.record.spec.update_id,
                        )?
                    {
                        management_status::reconcile_desktop_exit_before_abort(
                            handle.as_mut(),
                            &running.request_id,
                        )
                        .await?;
                    }
                    if desktop_disposition_unconfirmed
                        && handle.preparation(false).await?.driver_active
                    {
                        return Err(
                            "Original Desktop preparation is still active; retain custody".into(),
                        );
                    }
                    running.abort_sent.store(true, Ordering::Release);
                    handle.abort_before_cutover().await?;
                    while !handle.original_process_exited()? {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                }
                if let Some(fence) = resources.helper_fence.as_mut() {
                    let directory = winbridge_platform::source_files::PinnedDirectory::acquire(
                        &running.directory,
                        None,
                    )
                    .map_err(|e| e.to_string())?;
                    fence
                        .move_new(
                            &running.directory.join("helper-start.aborted.json"),
                            directory.identity(),
                        )
                        .map_err(|e| e.to_string())?;
                    resources.helper_fence.take();
                }
                resources.configs.take();
                resources.initial_launch.take();
                running.phase(ManagedUpdatePhase::Aborted);
                Ok(())
            }
            .await;
            if !running.abort_sent.load(Ordering::Acquire) {
                let error = result
                    .err()
                    .unwrap_or_else(|| "Abort preflight did not complete".into());
                let error = format!("Отмена ещё не отправлена. {error}");
                {
                    let mut view = running.view.lock().unwrap_or_else(|e| e.into_inner());
                    management_status::record_failure(
                        &mut view,
                        running.input.desktop,
                        error.clone(),
                    );
                }
                eprintln!(
                    "WinBridge managed update abort preflight: {}: {error}",
                    running.input.request.idempotency_key
                );
                running.running.store(false, Ordering::Release);
                return;
            }
            let aborted = result.is_ok();
            running.finish(result);
            if aborted {
                state.clear_early_attempt(&running);
            }
        });
        Ok(entry)
    }
}

pub(super) struct Server {
    task: tokio::task::JoinHandle<()>,
}
impl Server {
    pub(super) fn start(worker: Arc<Worker>, reg: Arc<Registration>) -> Result<Option<Self>> {
        if !reg.installation_enabled {
            return Ok(None);
        }
        let guard = worker
            .runtime_guard
            .lock()
            .map_err(|_| "Runtime guard poisoned")?
            .clone()
            .ok_or("Explicit installation requires known runtime")?;
        guard.revalidate()?;
        let root = reg.directory.join("management");
        winbridge_platform::require_safe_path(&root).map_err(|e| e.to_string())?;
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let normal = winbridge_transport::endpoint(
            &worker.config.state_directory,
            &worker.config.instance_id,
        )
        .map_err(|e| e.to_string())?;
        let address =
            winbridge_transport::update_management::endpoint(&normal).map_err(|e| e.to_string())?;
        let mut listener = ipc::Listener::bind(&address).map_err(|e| e.to_string())?;
        let state = Arc::new(State {
            worker: Arc::downgrade(&worker),
            reg,
            root,
            entries: std::sync::Mutex::new(BTreeMap::new()),
            command: std::sync::Mutex::new(()),
        });
        *state
            .reg
            .management
            .lock()
            .map_err(|_| "Management registration poisoned")? = Arc::downgrade(&state);
        eprintln!(
            "WinBridge installed update management bound: {address}; contract 1; worker PID {}",
            state.reg.binding.process.process_id
        );
        let task = tokio::spawn(async move {
            loop {
                let (mut stream, _) = match listener.accept().await {
                    Ok(value) => value,
                    Err(e) if e.kind() == std::io::ErrorKind::ConnectionAborted => continue,
                    Err(e) => {
                        eprintln!("Installed update management listener stopped: {e}");
                        return;
                    }
                };
                let request: UpdateManagementRequest = match ipc::read(&mut stream).await {
                    Ok(value) => value,
                    Err(_) => continue,
                };
                let Some(worker) = state.worker.upgrade() else {
                    return;
                };
                let reply = super::dispatch_management(|| worker.manage_installed_update(request))
                    .unwrap_or_else(|error| UpdateManagementReply {
                        management_version: 1,
                        worker: state.reg.binding.clone(),
                        installation: None,
                        operation: None,
                        error: Some(error),
                    });
                let _ = ipc::write(&mut stream, &reply).await;
            }
        });
        Ok(Some(Self { task }))
    }
    pub(super) fn abort(&self) {
        self.task.abort();
    }
    pub(super) async fn close(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

struct ManagementCall(Arc<Registration>);
impl Drop for ManagementCall {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::AcqRel);
    }
}
impl Worker {
    pub(crate) fn installed_update_management_available(&self) -> bool {
        let Ok(Some(reg)) = self.update_control.lock().map(|slot| slot.clone()) else {
            return false;
        };
        reg.installation_enabled
            && reg.ready.load(Ordering::Acquire)
            && reg
                .management
                .lock()
                .is_ok_and(|state| state.upgrade().is_some())
    }
    fn installed_manager(&self) -> Result<(Arc<State>, ManagementCall)> {
        let reg = self.control_registration()?;
        reg.in_flight.fetch_add(1, Ordering::AcqRel);
        let _call = ManagementCall(reg.clone());
        if !reg.ready.load(Ordering::Acquire) {
            return Err("Installed management is not serving; no new dispatch".into());
        }
        let manager = reg
            .management
            .lock()
            .map_err(|_| "Management registration poisoned")?
            .upgrade()
            .ok_or("Installed management is unavailable; no adoption")?;
        Ok((manager, _call))
    }
    pub fn manage_installed_update_agent(&self, request: AgentUpdateRequest) -> AgentUpdateReply {
        match self.installed_manager() {
            Ok((manager, _call)) => manager.dispatch_agent(request),
            Err(error) => AgentUpdateReply::rejected(error),
        }
    }
    /// One installed manager for local IPC and typed agent adapters. Call outside
    /// Store locks: admission inspects the store itself. Request binding must be
    /// the actual registered Windows worker, not a client-supplied caller PID.
    pub fn manage_installed_update(
        &self,
        request: UpdateManagementRequest,
    ) -> Result<UpdateManagementReply> {
        let (manager, _call) = self.installed_manager()?;
        Ok(manager.dispatch(request))
    }
    /// Called by normal serve only. No policy or image hash comes from a request.
    pub fn enable_installed_update_management(&self) -> Result<bool> {
        let guard = self
            .runtime_guard
            .lock()
            .map_err(|_| "Runtime guard poisoned")?
            .clone();
        let Some(guard) = guard else {
            return Ok(false);
        };
        guard.revalidate()?;
        let (config, sha) = guard.resident_updater_source()?;
        let policy = winbridge_update::load_config(&config)?;
        if policy.installation.is_none() {
            return Ok(false);
        }
        self.enable_update_control(&config, &sha)?;
        if self.local_activation.is_none() {
            let registration = self.control_registration()?;
            match infrastructure::job_observation(&registration.binding.process) {
                Ok(Some(true)) => eprintln!(
                    "WinBridge self-update blocked for this cold start: the worker belongs to an external Windows Job (terminal/runner). Start the runtime independently through Windows Run/Explorer."
                ),
                Err(error) => eprintln!(
                    "WinBridge cold-start Job observation unavailable: {error}; update Start will validate the original process again"
                ),
                _ => {}
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Only journals and serialized proposals. No native capability is forged,
    // no installed manifest is adopted, and no process is created by these cases.
    fn live_fixture() -> (tempfile::TempDir, Arc<State>, ManagedUpdate, Arc<Worker>) {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let runtime = root.path().join("runtime");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&runtime).unwrap();
        let config = runtime.join("worker.json");
        fs::write(
            &config,
            serde_json::to_vec(&serde_json::json!({
                "schemaVersion":1,"instanceId":uuid::Uuid::new_v4().to_string(),"nodeId":"fixture",
                "stateDirectory":runtime.join("state"),"worker":{"keepRunningOnUiExit":true},
                "projects":[{"id":"fixture","workspaceRoot":source,"allowDirectCommands":true,
                    "maxConcurrentMutations":1,"recipes":[]}]
            }))
            .unwrap(),
        )
        .unwrap();
        let update_config = runtime.join("winbridge-update.local.json");
        fs::write(&update_config, serde_json::to_vec(&serde_json::json!({
            "schemaVersion":1,"sourceDirectory":source,"runtimeDirectory":runtime,"workerConfigPath":config
        })).unwrap()).unwrap();
        let worker = Worker::open_file(&config).unwrap();
        worker
            .enable_update_control(&update_config, &"a".repeat(64))
            .unwrap();
        let reg = worker.control_registration().unwrap();
        reg.ready.store(true, Ordering::Release);
        let requests = reg.directory.join("management");
        fs::create_dir(&requests).unwrap();
        let state = Arc::new(State {
            worker: Arc::downgrade(&worker),
            reg: reg.clone(),
            root: requests,
            entries: std::sync::Mutex::new(BTreeMap::new()),
            command: std::sync::Mutex::new(()),
        });
        let input: ManagedUpdate = serde_json::from_value(serde_json::json!({
            "request":{"contractVersion":1,"idempotencyKey":"original-key",
                "source":{"archiveName":"source.zip","archiveSha256":"b".repeat(64),"manifestSha256":"c".repeat(64),"sourceCommit":"d".repeat(40)},
                "expected":{"installationId":"fixture","scopeSha256":reg.scope,"workerBuildId":"fixture",
                    "workerConfigSha256":"e".repeat(64),"baselineManifestSha256":"f".repeat(64)}},
            "desktop":"headless","reason":"Сохранить исходную попытку"
        })).unwrap();
        (root, state, input, worker)
    }
    fn fixture() -> (tempfile::TempDir, Arc<State>, ManagedUpdate) {
        let (root, state, input, worker) = live_fixture();
        drop(worker); // A duplicate must not recreate a worker or native session.
        (root, state, input)
    }
    #[test]
    fn queued_adapter_request_cannot_dispatch_after_serving_closes() {
        let (_root, state, input, worker) = live_fixture();
        *state.reg.management.lock().unwrap() = Arc::downgrade(&state);
        // Lookup succeeded while serving. Model close occurring while this
        // adapter waits for dispatch, retaining the original callback lease.
        let (manager, call) = worker.installed_manager().unwrap();
        assert_eq!(state.reg.in_flight.load(Ordering::Acquire), 1);
        state.reg.ready.store(false, Ordering::Release);
        let reply = manager.dispatch_agent(AgentUpdateRequest {
            management_version: 1,
            context: state.reg.binding.context.clone(),
            expected_worker_generation: state.reg.binding.generation.clone(),
            command: AgentUpdateCommand::Start {
                update: Box::new(input.clone()),
            },
        });
        assert_eq!(reply.outcome, AgentUpdateOutcome::RejectedBeforeDispatch);
        assert!(reply.error.unwrap().contains("not serving"));
        let reply = manager.dispatch(UpdateManagementRequest {
            management_version: 1,
            worker: state.reg.binding.clone(),
            command: UpdateManagementCommand::Start {
                update: Box::new(input),
            },
        });
        assert!(reply.error.unwrap().contains("not serving"));
        assert!(state.entries.lock().unwrap().is_empty());
        assert_eq!(fs::read_dir(&state.root).unwrap().count(), 0);
        drop(call);
        assert_eq!(state.reg.in_flight.load(Ordering::Acquire), 0);
    }

    #[test]
    fn agent_stale_unaccepted_start_does_not_rebind_but_exact_history_remains_observable() {
        let (_root, state, input, _worker) = live_fixture();
        let request = |input: ManagedUpdate| AgentUpdateRequest {
            management_version: 1,
            context: state.reg.binding.context.clone(),
            expected_worker_generation: "previous-worker-generation".into(),
            command: AgentUpdateCommand::Start {
                update: Box::new(input),
            },
        };
        let reply = state.dispatch_agent(request(input.clone()));
        assert_eq!(reply.outcome, AgentUpdateOutcome::RejectedBeforeDispatch);
        assert!(reply.error.unwrap().contains("before admission"));
        assert_eq!(fs::read_dir(&state.root).unwrap().count(), 0);
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        write_new(&directory.join("request.json"), &input).unwrap();
        let reply = state.dispatch_agent(request(input.clone()));
        assert_eq!(reply.outcome, AgentUpdateOutcome::Responded);
        assert_eq!(
            reply.worker_generation.as_deref(),
            Some(state.reg.binding.generation.as_str())
        );
        assert_eq!(
            reply.operation.unwrap().phase,
            ManagedUpdatePhase::Historical
        );
        let mut changed = input;
        changed.desktop = UpdateDesktopMode::SaveAndExit;
        let reply = state.dispatch_agent(request(changed));
        assert_eq!(reply.outcome, AgentUpdateOutcome::RejectedBeforeDispatch);
        assert!(reply.error.unwrap().contains("another payload"));
        assert!(state.entries.lock().unwrap().is_empty());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    }

    #[test]
    fn agent_observation_refuses_another_journal_without_reading_partial_history() {
        let (_root, state, input, _worker) = live_fixture();
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("request.json"), b"{").unwrap();
        let mut context = state.reg.binding.context.clone();
        context.journal_incarnation = "another-incarnation".into();
        let reply = state.dispatch_agent(AgentUpdateRequest {
            management_version: 1,
            context,
            expected_worker_generation: state.reg.binding.generation.clone(),
            command: AgentUpdateCommand::Observe {
                key: input.request.idempotency_key,
            },
        });
        assert_eq!(reply.outcome, AgentUpdateOutcome::RejectedBeforeDispatch);
        assert!(reply.error.unwrap().contains("journal context changed"));
        assert!(reply.operation.is_none());
    }

    #[test]
    fn dispatcher_rejects_wrong_binding_and_version_before_history_access() {
        let (_root, state, input) = fixture();
        // If dispatch reached history parsing this deliberately incomplete file
        // would report malformed JSON rather than the scope/version error.
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("request.json"), b"{").unwrap();
        for wrong_version in [true, false] {
            let mut request = UpdateManagementRequest {
                management_version: 1,
                worker: state.reg.binding.clone(),
                command: UpdateManagementCommand::Start {
                    update: Box::new(input.clone()),
                },
            };
            if wrong_version {
                request.management_version = 2;
            } else {
                request.worker.generation = uuid::Uuid::new_v4().to_string();
            }
            let reply = state.dispatch(request);
            assert!(reply.error.unwrap().contains("scope/generation changed"));
            assert!(reply.operation.is_none());
        }
        assert!(state.entries.lock().unwrap().is_empty());
    }

    #[test]
    fn dispatcher_observes_persisted_start_without_relaunch_and_rejects_changed_payload() {
        let (_root, state, input) = fixture();
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        write_new(&directory.join("request.json"), &input).unwrap();
        let request = |input| UpdateManagementRequest {
            management_version: 1,
            worker: state.reg.binding.clone(),
            command: UpdateManagementCommand::Start {
                update: Box::new(input),
            },
        };
        let reply = state.dispatch(request(input.clone()));
        assert!(reply.error.is_none(), "{:?}", reply.error);
        assert_eq!(
            reply.operation.unwrap().phase,
            ManagedUpdatePhase::Historical
        );
        let mut changed = input;
        changed.reason.push_str(" changed");
        let reply = state.dispatch(request(changed));
        assert!(reply.error.unwrap().contains("another payload"));
        assert!(state.entries.lock().unwrap().is_empty());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    }

    #[test]
    fn headless_has_no_gui_exit_receipt_and_cannot_satisfy_gui_mode() {
        let mut reply = DesktopSupervisorReply {
            desktop_supervisor_version: 1,
            launch_id: uuid::Uuid::new_v4().to_string(),
            request_id: uuid::Uuid::new_v4().to_string(),
            phase: DesktopSupervisorPhase::Headless,
            driver_active: false,
            exit_custody_held: false,
            outbox: None,
            error: None,
        };
        assert!(disposition_ready(UpdateDesktopMode::Headless, &reply));
        assert!(!disposition_ready(UpdateDesktopMode::SaveAndExit, &reply));
        reply.exit_custody_held = true;
        assert!(!disposition_ready(UpdateDesktopMode::Headless, &reply));
        reply.phase = DesktopSupervisorPhase::Exited;
        reply.outbox = Some(serde_json::json!({"historicalDataOnly":true}));
        assert!(!disposition_ready(UpdateDesktopMode::SaveAndExit, &reply));
        reply.outbox = Some(serde_json::json!({"delivery":{"state":"exited"}}));
        assert!(disposition_ready(UpdateDesktopMode::SaveAndExit, &reply));
        assert!(!disposition_ready(UpdateDesktopMode::Headless, &reply));
        reply.driver_active = true;
        assert!(!disposition_ready(UpdateDesktopMode::SaveAndExit, &reply));
    }
    #[test]
    fn duplicate_and_changed_payload_never_recreate_the_original_attempt() {
        let (_root, state, input) = fixture();
        let entry = Arc::new(Entry {
            input: input.clone(),
            request_id: uuid::Uuid::new_v4().to_string(),
            directory: state.record_directory(&input.request.idempotency_key),
            started: Instant::now(),
            view: std::sync::Mutex::new(ManagedUpdateView {
                key: input.request.idempotency_key.clone(),
                phase: ManagedUpdatePhase::Indeterminate,
                update: None,
                coordinator: None,
                elapsed_ms: 0,
                error: Some("Lost original ACK".into()),
            }),
            resources: tokio::sync::Mutex::new(Resources::default()),
            running: AtomicBool::new(false),
            abort_sent: AtomicBool::new(false),
        });
        state
            .entries
            .lock()
            .unwrap()
            .insert(input.request.idempotency_key.clone(), entry.clone());
        assert!(Arc::ptr_eq(&state.start(input.clone()).unwrap(), &entry));
        let mut other = input.clone();
        other.desktop = UpdateDesktopMode::SaveAndExit;
        assert!(state.start(other).is_err());
        let mut other = input;
        other.request.idempotency_key = "different-key".into();
        assert!(state.start(other).is_err());
        assert_eq!(fs::read_dir(&state.root).unwrap().count(), 0);
    }
    #[tokio::test]
    async fn refused_abort_preflight_leaves_the_same_key_available() {
        let (_root, state, input) = fixture();
        let key = input.request.idempotency_key.clone();
        let entry = Arc::new(Entry {
            input,
            request_id: uuid::Uuid::new_v4().to_string(),
            directory: state.record_directory(&key),
            started: Instant::now(),
            view: std::sync::Mutex::new(ManagedUpdateView {
                key: key.clone(),
                phase: ManagedUpdatePhase::Indeterminate,
                update: None,
                coordinator: None,
                elapsed_ms: 0,
                error: Some("Original supervisor ACK unavailable".into()),
            }),
            resources: tokio::sync::Mutex::new(Resources {
                native_attempted: true,
                ..Resources::default()
            }),
            running: AtomicBool::new(false),
            abort_sent: AtomicBool::new(false),
        });
        fs::create_dir(&entry.directory).unwrap();
        state
            .entries
            .lock()
            .unwrap()
            .insert(key.clone(), entry.clone());

        for _ in 0..2 {
            assert!(Arc::ptr_eq(&state.abort(&key).unwrap(), &entry));
            tokio::time::timeout(Duration::from_secs(2), async {
                while entry.running.load(Ordering::Acquire) {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .unwrap();
            assert!(!entry.abort_sent.load(Ordering::Acquire));
            assert!(!entry.directory.join("abort-result.json").exists());
            let view = entry.view.lock().unwrap();
            assert_eq!(view.phase, ManagedUpdatePhase::Indeterminate);
            assert!(view
                .error
                .as_deref()
                .unwrap()
                .starts_with("Отмена ещё не отправлена."));
        }
    }
    #[test]
    fn another_key_cannot_reuse_cache_after_an_unknown_historical_helper_creation() {
        let (_root, state, input) = fixture();
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        write_new(&directory.join("request.json"), &input).unwrap();
        write_new(
            &directory.join("helper-start.json"),
            &serde_json::json!({"historicalLocatorOnly":true}),
        )
        .unwrap();
        let mut next = input;
        next.request.idempotency_key = "new-key".into();
        let error = state.start(next).err().unwrap();
        assert!(error.contains("original cleanup/recovery"));
        assert_eq!(fs::read_dir(&state.root).unwrap().count(), 1);
    }
    #[test]
    fn saved_abort_receipt_does_not_resolve_a_helper_without_the_resident_attempt() {
        let (_root, state, input) = fixture();
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        write_new(&directory.join("request.json"), &input).unwrap();
        write_new(&directory.join("helper-start.json"), &serde_json::json!({})).unwrap();
        write_new(
            &directory.join("abort-result.json"),
            &serde_json::json!({"phase":"aborted"}),
        )
        .unwrap();
        assert!(state.require_resolved_history("next-key").is_err());
        assert!(directory.join("helper-start.json").exists());
    }

    #[test]
    fn archived_helper_fence_allows_fresh_admission_without_replaying_the_old_key() {
        let (_root, state, input) = fixture();
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        write_new(&directory.join("request.json"), &input).unwrap();
        write_new(
            &directory.join("helper-start.json"),
            &serde_json::json!({"original":true}),
        )
        .unwrap();
        assert!(state.require_resolved_history("next-key").is_err());
        // Admission-only fixture: the native integration test exercises the
        // actual live owner's handle-based move after compiler/Job exit.
        fs::rename(
            directory.join("helper-start.json"),
            directory.join("helper-start.aborted.json"),
        )
        .unwrap();
        assert!(state.require_resolved_history("next-key").is_ok());
        assert!(state.start(input).is_err());
        assert!(directory.join("request.json").exists());
        assert!(directory.join("helper-start.aborted.json").exists());
    }
    #[test]
    fn persistent_request_without_root_is_history_and_cannot_restart_a_helper() {
        let (_root, state, input) = fixture();
        let directory = state.record_directory(&input.request.idempotency_key);
        fs::create_dir(&directory).unwrap();
        write_new(&directory.join("request.json"), &input).unwrap();
        let before = fs::read(directory.join("request.json")).unwrap();
        assert!(state.start(input.clone()).is_err());
        let view = state
            .observe(&input.request.idempotency_key)
            .unwrap()
            .unwrap();
        assert_eq!(view.phase, ManagedUpdatePhase::Historical);
        assert!(view.update.is_none() && view.coordinator.is_none() && view.error.is_some());
        assert_eq!(fs::read(directory.join("request.json")).unwrap(), before);
        assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
    }
}
