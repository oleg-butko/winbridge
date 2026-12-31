// Windows execution authority. The Unix runner is a development/test adapter.
pub mod activation;
mod artifacts;
mod attention;
pub mod compatibility;
mod controller_links;
mod domain;
mod extensions;
mod history;
mod imports;
mod network;
mod projection;
mod queue_control;
mod recovery;
mod recovery_pair;
pub use recovery::RECOVERY_MARKER;
pub use recovery_pair::{
    activate_recovery, prepare_recovery, PreparationStage, RecoveryActivation, RecoveryPreparation,
};
mod local_service;
pub mod rehearsal;
mod retention;
pub mod runtime_guard;
mod scheduler_diagnostics;
mod startup;
pub mod test_launcher;
#[cfg(windows)]
pub use local_service::ActiveWorkerBootstrap;
pub use local_service::{LocalService, LocalServiceFailure, RunningLocalService};
mod settings;
pub mod shutdown_inspection;
pub mod state_backup_export;
pub mod store;
mod update;
mod update_control;
#[cfg(feature = "update-validation")]
pub use update_control::validation as update_validation;
pub use update_control::WorkerSupervisorLaunch;
#[cfg(windows)]
pub use update_control::{DesktopExitOrigin, DesktopExitSession};
#[cfg(windows)]
pub use update_control::{
    OriginalUpdaterSession, WorkerBootstrap, WorkerBootstrapFailure, WorkerBootstrapPreparation,
    WorkerReentrySession, WorkerUpdateBridge, WorkerUpdateBridgeFailure,
};
mod workflows;
use fs2::FileExt;
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::Read,
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use store::Store;
#[cfg(windows)]
pub use update::reconcile_installed_restart;
pub use update::UPDATE_STARTUP_GUARD;
#[cfg(windows)]
pub use update::{
    inspect_partial_replacement, rollback_interrupted, rollback_released_test, rollback_unfinalized,
};
use winbridge_core::config::WorkerConfig;
use winbridge_core::task::TaskEffect;
use winbridge_platform::{trace_process, ManagedChild};
use winbridge_protocol::{
    FencedRequest, FencedRequestInfo, FencedResponse, LocalRequest, LocalResponse,
    OperationCreator, OutputStream, RequestContext, TaskRecord, TaskStatus, WireRequest,
    WireResponse, WorkerInfo, FENCED_REQUEST_CONTRACT, PROTOCOL_VERSION,
};

pub type Result<T> = std::result::Result<T, String>;
/// The receipt survives early errors. Only this OS owner can prove tree cleanup.
struct ProcessOwner {
    child: ManagedChild,
    receipt: Arc<Mutex<Option<store::CleanupProof>>>,
    readers: Vec<thread::JoinHandle<()>>,
    cleaned: bool,
}
impl std::ops::Deref for ProcessOwner {
    type Target = ManagedChild;
    fn deref(&self) -> &Self::Target {
        &self.child
    }
}
impl std::ops::DerefMut for ProcessOwner {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.child
    }
}
impl ProcessOwner {
    fn cleanup(&mut self) -> Result<()> {
        if self.cleaned {
            return Ok(());
        }
        trace_process("cleanup.terminate.begin", Some(self.child.id()));
        self.child
            .terminate_tree()
            .map_err(|e| format!("process tree termination failed: {e}"))?;
        let deadline = Instant::now() + Duration::from_secs(5);
        trace_process("cleanup.terminate.complete", Some(self.child.id()));
        loop {
            let parent_reaped = self.child.try_wait().map_err(|e| e.to_string())?.is_some();
            let tree_empty = self.child.tree_is_empty().map_err(|e| e.to_string())?;
            if parent_reaped && tree_empty {
                break;
            }
            if Instant::now() >= deadline {
                return Err(format!("process tree cleanup was not confirmed within 5 seconds (PID {}, parent_reaped={parent_reaped}, tree_empty={tree_empty}); project remains reserved", self.child.id()));
            }
            thread::sleep(Duration::from_millis(20));
        }
        trace_process("cleanup.confirmed", Some(self.child.id()));
        self.cleaned = true;
        Ok(())
    }
    fn drain_readers(&mut self) -> bool {
        trace_process("readers-drain.begin", Some(self.child.id()));
        let mut failed = false;
        for reader in self.readers.drain(..) {
            failed |= reader.join().is_err();
        }
        trace_process("readers-drain.complete", Some(self.child.id()));
        failed
    }
}
impl Drop for ProcessOwner {
    fn drop(&mut self) {
        if self.cleanup().is_ok() {
            self.drain_readers();
            if let Ok(mut receipt) = self.receipt.lock() {
                *receipt = Some(store::CleanupProof::ProcessTreeEmpty);
            }
        }
    }
}
pub struct Worker {
    runtime_guard: Mutex<Option<Arc<runtime_guard::RuntimeGuard>>>,
    config_path: Mutex<Option<std::path::PathBuf>>,
    maintenance: Mutex<(u64, Option<String>)>,
    maintenance_running: AtomicBool,
    pub config: WorkerConfig,
    pub generation: String,
    store: Mutex<Store>,
    active_projects: Mutex<HashMap<String, String>>,
    active_jobs: AtomicUsize,
    readiness_scans: Mutex<HashMap<String, (u64, Vec<u8>)>>,
    recovery_scan: Mutex<Instant>,
    scheduler_diagnostics: Mutex<scheduler_diagnostics::Diagnostics>,
    active_diagnostics: scheduler_diagnostics::ActiveDiagnostics,
    scheduler_wakeup: tokio::sync::Notify,
    checks: Mutex<HashMap<String, Option<Result<workflows::CheckResult>>>>,
    stop: AtomicBool,
    controllers: Option<Arc<Mutex<controller_links::Links>>>,
    unreconciled_tasks: Mutex<HashMap<String, String>>,
    inspection: bool,
    local_activation: Option<local_service::LocalServiceScope>,
    // Startup installs this physical owner once, before dispatch. Readers may
    // retain it across process creation without blocking updater checkpoints.
    execution_domain: OnceLock<Option<winbridge_platform::execution_domain::ExecutionDomain>>,
    update_control: Mutex<Option<Arc<update_control::Registration>>>,
    coverage: Mutex<Option<winbridge_protocol::RecoveryCoverageInfo>>,
    _instance_lock: startup::InstanceCustody,
}
impl Worker {
    pub fn open(config: WorkerConfig) -> Result<Arc<Self>> {
        Self::open_inner(config, None, false)
    }
    pub fn open_recovery(config: WorkerConfig) -> Result<Arc<Self>> {
        Self::open_inner(config, None, true)
    }
    fn store(&self) -> Result<std::sync::MutexGuard<'_, Store>> {
        if self.local_activation.is_some() {
            self.active_diagnostics
                .measure(scheduler_diagnostics::ActiveCheck::StatePins, || {
                    self._instance_lock.revalidate()
                })?;
        }
        let store = self
            .store
            .lock()
            .map_err(|_| "journal lock was poisoned; restart worker and reconcile tasks")?;
        store.check_authority()?;
        Ok(store)
    }
    pub fn handle(&self, request: LocalRequest) -> LocalResponse {
        self.handle_from(request, &self.local_creator())
    }
    fn local_creator(&self) -> OperationCreator {
        OperationCreator::Local {
            worker_generation: self.generation.clone(),
        }
    }
    fn handle_from(&self, request: LocalRequest, creator: &OperationCreator) -> LocalResponse {
        match self.dispatch(request, false, creator) {
            Ok(response) => response,
            Err(message) => LocalResponse::Error { message },
        }
    }
    pub fn request_context(&self) -> Result<RequestContext> {
        Ok(RequestContext {
            instance_id: self.config.instance_id.clone(),
            journal_incarnation: self.store()?.journal_authority().incarnation.clone(),
        })
    }
    pub fn handle_fenced(&self, request: FencedRequest) -> FencedResponse {
        self.handle_fenced_from(request, &self.local_creator())
    }
    fn handle_fenced_from(
        &self,
        request: FencedRequest,
        creator: &OperationCreator,
    ) -> FencedResponse {
        let context = self.request_context();
        let mut dispatched = false;
        let result = (|| {
            if request.request_contract_version != FENCED_REQUEST_CONTRACT {
                return Err("Unsupported request contract; no automatic v1 fallback".into());
            }
            if context.as_ref().map_err(Clone::clone)? != &request.context {
                return Err("Request belongs to another instance/journal incarnation; create a new explicit request after reconnecting. The original logical request was not replayed".into());
            }
            dispatched = true;
            self.dispatch(request.request, true, creator)
        })();
        FencedResponse {
            request_contract_version: FENCED_REQUEST_CONTRACT,
            outcome: if result.is_ok() {
                winbridge_protocol::FencedReplyOutcome::Responded
            } else if dispatched {
                winbridge_protocol::FencedReplyOutcome::Unconfirmed
            } else {
                winbridge_protocol::FencedReplyOutcome::RejectedBeforeDispatch
            },
            context: context.ok(),
            response: result.unwrap_or_else(|message| LocalResponse::Error { message }),
        }
    }
    pub fn handle_wire(&self, request: WireRequest) -> WireResponse {
        self.handle_wire_from(request, &self.local_creator())
    }
    pub(crate) fn handle_wire_from(
        &self,
        request: WireRequest,
        creator: &OperationCreator,
    ) -> WireResponse {
        match request {
            WireRequest::Legacy(request) => {
                WireResponse::Legacy(Box::new(self.handle_from(request, creator)))
            }
            WireRequest::Fenced(request) => {
                WireResponse::Fenced(Box::new(self.handle_fenced_from(*request, creator)))
            }
        }
    }
    fn admission_reply(
        &self,
        result: store::AdmissionResult<LocalResponse>,
    ) -> Result<LocalResponse> {
        match result {
            Ok(response) => {
                self.wake_scheduler();
                Ok(response)
            }
            Err(store::AdmissionError::Refused(message)) => Ok(LocalResponse::Error { message }),
            Err(store::AdmissionError::Unconfirmed(message)) => Err(message),
        }
    }
    fn dispatch(
        &self,
        request: LocalRequest,
        fenced: bool,
        creator: &OperationCreator,
    ) -> Result<LocalResponse> {
        // Only after existing_* returned None under the store lock, and strictly
        // before accept_*, can validation prove a negative business result.
        // Keep lookup failures, conflicting keys and write errors on the Err
        // path: they cannot settle a previous submission whose ACK was lost.
        let refused = |message: String| Ok(LocalResponse::Error { message });
        if self.activation_read_only() && !request.is_observation() {
            return Err(local_service::READ_ONLY_REASON.into());
        }
        let requires_fenced = self.store()?.requires_fenced_requests()?;
        if !fenced && !request.is_observation() && requires_fenced {
            return Err("This recovered instance requires request contract 2 with a caller-pinned journal incarnation. Legacy mutation was rejected; do not automatically retry in a new scope".into());
        }
        // An allowlist keeps future protocol additions disabled until their
        // read-only behavior is deliberately reviewed. SQLite is read-only too.
        if self.inspection
            && !matches!(
                &request,
                LocalRequest::Info
                    | LocalRequest::GetRuntimeSettings
                    | LocalRequest::ListTasks
                    | LocalRequest::GetTask { .. }
                    | LocalRequest::ReadOutput { .. }
                    | LocalRequest::History { .. }
                    | LocalRequest::StorageUsage
                    | LocalRequest::PreviewOutputCleanup { .. }
                    | LocalRequest::ListImports
                    | LocalRequest::GetImport { .. }
                    | LocalRequest::ListWorkflows
                    | LocalRequest::GetWorkflow { .. }
                    | LocalRequest::ListApplications
                    | LocalRequest::GetApplication { .. }
                    | LocalRequest::ReadApplicationLog { .. }
                    | LocalRequest::ListAttention { .. }
                    | LocalRequest::ListAttentionEvents { .. }
                    | LocalRequest::ListSnapshots { .. }
                    | LocalRequest::PreviewSnapshot { .. }
            )
        {
            return Err(recovery::INSPECTION_REASON.into());
        }
        if matches!(
            request,
            LocalRequest::Submit { .. }
                | LocalRequest::SubmitWorkflow { .. }
                | LocalRequest::ImportSnapshot { .. }
                | LocalRequest::ImportDeltaSnapshot { .. }
        ) {
            if let Some(reason) = self.journal_recovery_required()? {
                return Err(reason);
            }
        }
        match request {
            LocalRequest::GetRuntimeSettings => Ok(LocalResponse::RuntimeSettings {
                settings: self.runtime_settings()?,
            }),
            LocalRequest::SaveRuntimeSettings { request } => Ok(LocalResponse::SettingsSaved {
                saved: self.save_runtime_settings(&request)?,
            }),
            LocalRequest::PreviewOutputCleanup { query } => {
                let store = self.store()?;
                self.require_live_or_inspection()?;
                Ok(LocalResponse::OutputCleanupPreview {
                    preview: store.preview_output_cleanup(&query)?,
                })
            }
            LocalRequest::ApplyOutputCleanup { request } => {
                let mut store = self.store()?;
                if let Some(reason) = self.journal_recovery_required()? {
                    return Err(reason);
                }
                Ok(LocalResponse::OutputCleanupResult {
                    result: store.apply_output_cleanup(&request)?,
                })
            }
            LocalRequest::History { query } => {
                let store = self.store()?;
                self.require_live_or_inspection()?;
                Ok(LocalResponse::History {
                    page: store.history(&query)?,
                })
            }
            LocalRequest::PrepareTaskDiagnostic { request } => {
                let mut store = self.store()?;
                self.require_committed_result(&request.task_id)?;
                Ok(LocalResponse::Diagnostic {
                    preview: store.diagnostic(&request)?,
                })
            }
            LocalRequest::StorageUsage => {
                let store = self.store()?;
                self.require_live_or_inspection()?;
                let mut usage = store.storage_usage()?;
                for (name, destination) in [
                    ("journal.sqlite", &mut usage.journal_bytes),
                    ("journal.sqlite-wal", &mut usage.wal_bytes),
                ] {
                    let path = self.config.state_directory.join(name);
                    winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
                    *destination = match std::fs::metadata(path) {
                        Ok(m) => m.len(),
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
                        Err(e) => return Err(e.to_string()),
                    };
                }
                usage.output_limit_bytes_per_task = self.config.max_output_bytes_per_task;
                Ok(LocalResponse::StorageUsage { usage })
            }
            LocalRequest::ListAttentionEvents {
                after_sequence,
                pending_only,
            } => Ok(LocalResponse::AttentionEvents {
                page: self
                    .store()?
                    .list_attention_events(after_sequence, pending_only)?,
            }),
            LocalRequest::AcknowledgeAttentionEvent { attention_id } => {
                Ok(LocalResponse::AttentionEvent {
                    event: self.store()?.acknowledge_attention_event(&attention_id)?,
                })
            }
            LocalRequest::RequestAttention { request } => {
                if self.stop.load(Ordering::Acquire) {
                    return Err("Worker stopping; attention not accepted".into());
                }
                Ok(LocalResponse::Attention {
                    attention: self.store()?.request_attention(&request)?,
                })
            }
            LocalRequest::ListAttention {
                after_sequence,
                pending_only,
            } => Ok(LocalResponse::AttentionList {
                page: self.store()?.list_attention(after_sequence, pending_only)?,
            }),
            LocalRequest::AcknowledgeAttention { attention_id } => Ok(LocalResponse::Attention {
                attention: self.store()?.acknowledge_attention(&attention_id)?,
            }),
            LocalRequest::SubmitWorkflow { request } => {
                if self.stop.load(Ordering::Acquire) {
                    return Err("Worker stopping; workflow not accepted".into());
                }
                let mut store = self.store()?;
                if let Some(reason) = self.journal_recovery_required()? {
                    return Err(reason);
                }
                if let Some(record) = store.existing_workflow(&request)? {
                    return Ok(LocalResponse::Workflow {
                        workflow: Box::new(record),
                    });
                }
                if let Err(message) = winbridge_core::workflow::validate(&self.config, &request) {
                    return refused(message);
                }
                if store
                    .applications(false)?
                    .iter()
                    .any(|a| a.project_id == request.project_id)
                {
                    return refused("An owned application is already active for this project; explicitly stop it before another startup workflow".into());
                }
                if store.workflows(false)?.len() >= 128 {
                    return refused("Workflow queue limit reached (128)".into());
                }
                let pins = match winbridge_core::workflow::recipe_pins(&self.config, &request) {
                    Ok(pins) => pins,
                    Err(message) => return refused(message),
                };
                let result = store.accept_workflow_attributed(*request, Some(pins), Some(creator));
                drop(store);
                self.admission_reply(result.map(|workflow| LocalResponse::Workflow {
                    workflow: Box::new(workflow),
                }))
            }
            LocalRequest::ListWorkflows => {
                let store = self.store()?;
                self.require_live_or_inspection()?;
                Ok(LocalResponse::Workflows {
                    workflows: store.workflows(true)?,
                })
            }
            LocalRequest::GetWorkflow { workflow_id } => {
                let store = self.store()?;
                let workflow = store.workflow(&workflow_id)?;
                self.require_workflow_result(&workflow)?;
                Ok(LocalResponse::Workflow {
                    workflow: Box::new(workflow),
                })
            }
            LocalRequest::CancelWorkflow { workflow_id } => {
                let mut store = self.store()?;
                self.require_workflow_result(&store.workflow(&workflow_id)?)?;
                Ok(LocalResponse::Workflow {
                    workflow: Box::new(
                        store.cancel_workflow_attributed(&workflow_id, Some(creator))?,
                    ),
                })
            }
            LocalRequest::ListApplications => {
                let store = self.store()?;
                self.require_live_or_inspection()?;
                Ok(LocalResponse::Applications {
                    applications: store.applications(true)?,
                })
            }
            LocalRequest::GetApplication { application_id } => {
                let store = self.store()?;
                let application = store.application(&application_id)?;
                self.require_application_result(&application)?;
                Ok(LocalResponse::Application { application })
            }
            LocalRequest::StopApplication { application_id } => {
                let mut store = self.store()?;
                self.require_application_result(&store.application(&application_id)?)?;
                Ok(LocalResponse::Application {
                    application: store.stop_application_attributed(
                        &application_id,
                        Some(creator),
                        None,
                    )?,
                })
            }
            LocalRequest::ReadApplicationLog {
                application_id,
                cursor,
                max_bytes,
            } => {
                let app = self.store()?.application(&application_id)?;
                let project = self
                    .config
                    .projects
                    .iter()
                    .find(|p| p.id == app.project_id)
                    .ok_or("Application project not registered")?;
                Ok(LocalResponse::Log {
                    page: winbridge_log_reader::read(
                        &project.workspace_root,
                        &app.log_path,
                        &application_id,
                        cursor.as_ref(),
                        max_bytes,
                    )?,
                })
            }
            LocalRequest::ListSnapshots { project_id, offset } => {
                // Reuse registration checks before any discovery filesystem access.
                self.import_paths(&project_id, "listing")?;
                Ok(LocalResponse::Snapshots {
                    page: winbridge_workspace_sync::list_snapshots(
                        self.config.delivery.as_ref().unwrap(),
                        &project_id,
                        offset,
                    )?,
                })
            }
            LocalRequest::Info => {
                #[cfg(windows)]
                let installed_management = self.installed_update_management_available();
                #[cfg(not(windows))]
                let installed_management = false;
                let store = self.store()?;
                let recovery = self.journal_recovery_required()?;
                let active_task_count = if recovery.is_some() {
                    None
                } else {
                    Some(store.active_task_count()?)
                };
                Ok(LocalResponse::Info {
                    info: Box::new(WorkerInfo {
                        contract_schemas: Some({
                            let mut schemas = winbridge_protocol::implemented_contract_schemas(crate::build_identity());
                            if installed_management {
                                schemas.schemas.push(winbridge_protocol::ContractSchemaFingerprint {
                                    contract: winbridge_protocol::update::agent_update_contract(),
                                    sha256: winbridge_protocol::update::agent_update_schema_sha256(),
                                });
                            }
                            serde_json::to_value(schemas).map_err(|e| e.to_string())?
                        }),
                        project_policies: Some(
                            serde_json::to_value(
                                winbridge_core::readiness::project_policy_catalog(
                                    &self.config,
                                    crate::build_identity(),
                                )?,
                            )
                            .map_err(|e| e.to_string())?,
                        ),
                        contract_catalog: Some({
                            let context = RequestContext {
                                instance_id: self.config.instance_id.clone(),
                                journal_incarnation: store.journal_authority().incarnation.clone(),
                            };
                            let mut catalog = self.projection_catalog(&context)?;
                            if installed_management {
                                catalog.supported.push(winbridge_protocol::update::agent_update_contract());
                            }
                            let mut observation = store.work_scheduling_observation(context.clone())?;
                            observation.read_only |= self.activation_read_only();
                            catalog.work_scheduling = Some(serde_json::to_value(observation).map_err(|e| e.to_string())?);
                            let mut observation = store.queue_observation(context.clone())?;
                            observation.read_only |= self.activation_read_only();
                            catalog.queue_control = Some(serde_json::to_value(observation).map_err(|e| e.to_string())?);
                            let mut observation = store.resource_scheduling_observation(context.clone())?;
                            observation.read_only |= self.activation_read_only();
                            catalog.resource_scheduling = Some(serde_json::to_value(observation).map_err(|e| e.to_string())?);
                            serde_json::to_value(catalog).map_err(|e| e.to_string())?
                        }),
                        recovery_coverage: self
                            .coverage
                            .lock()
                            .map_err(|_| "execution coverage lock poisoned")?
                            .clone(),
                        fenced_requests: Some(FencedRequestInfo {
                            request_contract_version: FENCED_REQUEST_CONTRACT,
                            context: RequestContext {
                                instance_id: self.config.instance_id.clone(),
                                journal_incarnation: store.journal_authority().incarnation.clone(),
                            },
                            legacy_mutations_allowed: !self.inspection && !self.activation_read_only()
                                && !store.requires_fenced_requests()?,
                        }),
                        resource_recovery: if self.inspection {
                            store.inspection_resource_summary()?
                        } else {
                            store.resource_recovery_summary()?
                        },
                        journal_inspection: self.inspection.then(|| {
                            winbridge_protocol::JournalInspection {
                                schema_version: store::JOURNAL_SCHEMA_VERSION,
                                reason: recovery::INSPECTION_REASON.into(),
                            }
                        }),
                        build: Some(crate::build_identity()),
                        update_coordination: store.active_worker_update()?.map(|lease|serde_json::json!({"schemaVersion":1,"lease":lease,"readOnly":self.inspection || self.activation_read_only(),"observedAtMs":store::now_ms()})),
                        workflow_features: vec!["artifacts".into(), "netwatch_health".into()],
                        attention_available: true,
                        attention_targets_available: true,
                        history_available: true,
                        maintenance_available: !self.inspection && !self.activation_read_only(),
                        maintenance_error: self
                            .maintenance
                            .lock()
                            .map_err(|_| "Maintenance state lock poisoned")?
                            .1
                            .clone(),
                        journal_recovery_required: recovery,
                        active_task_count,
                        protocol_version: PROTOCOL_VERSION,
                        instance_id: self.config.instance_id.clone(),
                        node_id: self.config.node_id.clone(),
                        generation: self.generation.clone(),
                        platform: std::env::consts::OS.into(),
                        runtime_validation: if self.activation_read_only() {
                            local_service::READ_ONLY_REASON
                        } else if cfg!(windows) {
                            "Локальное выполнение, отмена и восстановление проверены на Windows"
                        } else {
                            "Локальное выполнение через Unix adapter разработки"
                        }
                        .into(),
                        projects: self.config.public_projects()?,
                        command_handlers: Some(winbridge_runner::metadata()),
                        snapshot_import_available: !self.inspection && !self.activation_read_only()
                            && self.config.delivery.is_some(),
                        snapshot_delta_available: !self.inspection && !self.activation_read_only()
                            && self.config.delivery.is_some(),
                        snapshot_resume_available: !self.inspection && !self.activation_read_only()
                            && self.config.delivery.is_some(),
                        workflow_available: !self.inspection && !self.activation_read_only() && self.config.delivery.is_some(),
                        controller_connection: self.controllers.as_ref().map(|c|c.lock()
                            .map_err(|_| "Controller state lock poisoned")
                            .map(|c|c.primary_connection())).transpose()?.flatten(),
                    }),
                })
            }
            LocalRequest::ImportSnapshot { request }
            | LocalRequest::ImportDeltaSnapshot { request } => {
                if self.stop.load(Ordering::Acquire) {
                    return Err("Worker stopping; import not accepted".into());
                }
                let mut store = self.store()?;
                if let Some(reason) = self.journal_recovery_required()? {
                    return Err(reason);
                }
                if let Some(import) = store.existing_import(&request)? {
                    return Ok(LocalResponse::Import {
                        import: Box::new(import),
                    });
                }
                let paths = winbridge_workspace_sync::validate_submission(&request)
                    .and_then(|_| self.import_paths(&request.project_id, &request.snapshot_id));
                let (shared, local) = match paths {
                    Ok(paths) => paths,
                    Err(message) => return refused(message),
                };
                let result = store.accept_import_attributed(
                    request,
                    shared.to_string_lossy().into(),
                    local.to_string_lossy().into(),
                    Some(creator),
                );
                drop(store);
                self.admission_reply(result.map(|import| LocalResponse::Import {
                    import: Box::new(import),
                }))
            }
            LocalRequest::ListImports => {
                let store = self.store()?;
                self.require_live_or_inspection()?;
                Ok(LocalResponse::Imports {
                    imports: store.imports(true)?,
                })
            }
            LocalRequest::GetImport { import_id } => {
                let store = self.store()?;
                self.require_committed_result(&import_id)?;
                Ok(LocalResponse::Import {
                    import: Box::new(store.get_import(&import_id)?),
                })
            }
            LocalRequest::CancelImport { import_id } => {
                let mut store = self.store()?;
                self.require_committed_result(&import_id)?;
                Ok(LocalResponse::Import {
                    import: Box::new(store.cancel_import_attributed(
                        &import_id,
                        Some(creator),
                        None,
                    )?),
                })
            }
            LocalRequest::PreviewSnapshot {
                project_id,
                snapshot_id,
                offset,
            } => Ok(LocalResponse::SnapshotPreview {
                preview: self.preview_snapshot(&project_id, &snapshot_id, offset)?,
            }),
            LocalRequest::ControllerStatus => Err(
                "controller_status is available through the Debian controller, not worker IPC"
                    .into(),
            ),
            LocalRequest::Submit { request } => {
                if self.stop.load(Ordering::Acquire) {
                    return Err("worker is stopping; new tasks are not accepted".into());
                }
                let mut store = self.store()?;
                if let Some(reason) = self.journal_recovery_required()? {
                    return Err(reason);
                }
                if let Some(task) = store.existing(&request)? {
                    return Ok(LocalResponse::Task {
                        task: Box::new(task),
                    });
                }
                let validated = (|| -> Result<_> {
                    let command = self.resolve_task(&request)?;
                    let origin = winbridge_runner::recipe_origin(&self.config, &request)?;
                    let snapshot = self.snapshot_reference(&request)?;
                    Ok((command, origin, snapshot))
                })();
                let (command, origin, snapshot) = match validated {
                    Ok(details) => details,
                    Err(message) => return refused(message),
                };
                let result =
                    store.accept_attributed(request, command, snapshot, origin, Some(creator));
                drop(store);
                self.admission_reply(result.map(|task| LocalResponse::Task {
                    task: Box::new(task),
                }))
            }
            LocalRequest::GetTask { task_id } => {
                let store = self.store()?;
                self.require_committed_result(&task_id)?;
                Ok(LocalResponse::Task {
                    task: Box::new(store.get(&task_id)?),
                })
            }
            LocalRequest::ListTasks => {
                let tasks = self
                    .store()?
                    .recent()?
                    .into_iter()
                    .map(Into::into)
                    .collect();
                Ok(LocalResponse::Tasks { tasks })
            }
            LocalRequest::ReadOutput {
                task_id,
                after_sequence,
            } => Ok(LocalResponse::Output {
                chunks: self.store()?.output(&task_id, after_sequence)?,
            }),
            LocalRequest::Cancel { task_id } => {
                let mut store = self.store()?;
                self.require_committed_result(&task_id)?;
                Ok(LocalResponse::Task {
                    task: Box::new(store.cancel_attributed(&task_id, Some(creator), None)?),
                })
            }
        }
    }
    pub fn schedule(self: &Arc<Self>) -> Result<()> {
        self.schedule_poll().map(|_| ())
    }

    /// Returns true only after an authoritative scheduler pass saw an empty queue.
    fn schedule_poll(self: &Arc<Self>) -> Result<bool> {
        if self.activation_read_only() {
            return Ok(false);
        }
        let mut timing = scheduler_diagnostics::Tick::new(&self.scheduler_diagnostics);
        if self.stop.load(Ordering::Acquire) || self.journal_recovery_required()?.is_some() {
            return Ok(false);
        }
        self.automatic_output_cleanup()?;
        timing.phase(scheduler_diagnostics::Phase::Recovery);
        {
            let mut last = self
                .recovery_scan
                .lock()
                .map_err(|_| "recovery scan lock poisoned")?;
            if last.elapsed()
                >= Duration::from_millis(winbridge_platform::polling::current().resource_scan_ms)
            {
                let mut store = self.store()?;
                if store.update_frozen()? {
                    return Ok(false);
                }
                if !self.inspection {
                    store.ensure_lease_index()?;
                }
                let result = store.reconcile_process_resources();
                if let Err(error) = result {
                    self.record_journal_fault(
                        "physical-reconciliation",
                        "physical cleanup result was not committed",
                        &error,
                    );
                    return Ok(false);
                }
                *last = Instant::now();
            }
        }
        timing.phase(scheduler_diagnostics::Phase::Admission);
        let mut active = self
            .active_projects
            .lock()
            .map_err(|_| "process registry lock poisoned")?;
        // Journal and project admission are inspected while holding both locks.
        let mut store = self.store()?;
        if store.update_frozen()? {
            return Ok(false);
        }
        if self.journal_recovery_required()?.is_some() {
            return Ok(false);
        }
        timing.phase(scheduler_diagnostics::Phase::Workflows);
        let workflows = self.advance_workflows(&mut store, &mut active)?;
        timing.phase(scheduler_diagnostics::Phase::QueueRead);
        let tasks = store.pending_tasks()?;
        let imports = store.pending_imports()?;
        timing.pending(tasks.len(), imports.len(), workflows.len());
        timing.phase(scheduler_diagnostics::Phase::Dispatch);
        if tasks.is_empty() && imports.is_empty() && workflows.is_empty() {
            return Ok(true);
        }
        if !tasks.iter().any(|t| t.status == TaskStatus::Queued)
            && !imports.iter().any(|i| i.status == TaskStatus::Queued)
        {
            return Ok(false);
        }
        let projects =
            if self.config.work_scheduling.is_some() || self.config.resource_scheduling.is_some() {
                // Retained queued work from a removed project still needs its normal
                // policy failure/cleanup. Fair selection must not hide it forever.
                let candidates = self
                    .config
                    .projects
                    .iter()
                    .map(|p| p.id.clone())
                    .chain(
                        tasks
                            .iter()
                            .filter(|t| t.status == TaskStatus::Queued)
                            .map(|t| t.submission.project_id.clone()),
                    )
                    .chain(
                        imports
                            .iter()
                            .filter(|i| i.status == TaskStatus::Queued)
                            .map(|i| i.submission.project_id.clone()),
                    )
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>();
                store
                    .fair_projects(&candidates)?
                    .into_iter()
                    .map(Some)
                    .collect::<Vec<_>>()
            } else {
                vec![None]
            };
        for selected_project in projects {
            for import in imports
                .iter()
                .filter(|r| r.status == TaskStatus::Queued)
                .filter(|r| {
                    selected_project
                        .as_ref()
                        .is_none_or(|p| p == &r.submission.project_id)
                })
                .cloned()
            {
                let import = store.import_snapshot(&import.import_id)?;
                let project = import.submission.project_id.clone();
                if active.contains_key(&project)
                    || workflows::reserved_for_other(&workflows, &project, &import.import_id)
                    || tasks.iter().any(|t| {
                        t.status == TaskStatus::Queued
                            && !workflows::reserved_for_other(&workflows, &project, &t.task_id)
                            && t.submission.project_id == project
                            && t.accepted_at_ms <= import.accepted_at_ms
                    })
                {
                    continue;
                }
                let (import, token) = match store.claim_import(&import.import_id) {
                    Ok(claim) => claim,
                    Err(reason) if reason.starts_with("resource busy:") => {
                        store.note_resource_wait(
                            store::OperationKind::Import,
                            &import.import_id,
                            &reason,
                        )?;
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                active.insert(project.clone(), import.import_id.clone());
                self.active_jobs.fetch_add(1, Ordering::AcqRel);
                let worker = Arc::clone(self);
                thread::spawn(move || {
                    if let Err(error) = worker.execute_import(import.clone(), token.clone()) {
                        match worker.store() {
                            Ok(mut store) => {
                                if let Err(recovery) = store.with_execution(&token, |store| {
                                    store.finish_import_execution(
                                        &token,
                                        TaskStatus::Indeterminate,
                                        &error,
                                    )
                                }) {
                                    worker.record_journal_fault(
                                        &import.import_id,
                                        &error,
                                        &recovery,
                                    );
                                }
                            }
                            Err(recovery) => {
                                worker.record_journal_fault(&import.import_id, &error, &recovery)
                            }
                        }
                    }
                    let unreconciled = worker
                        .unreconciled_tasks
                        .lock()
                        .map_or(true, |faults| faults.contains_key(&import.import_id));
                    if let Ok(mut projects) = worker.active_projects.lock() {
                        if !unreconciled && projects.get(&project) == Some(&import.import_id) {
                            projects.remove(&project);
                        }
                    }
                    worker.active_jobs.fetch_sub(1, Ordering::AcqRel);
                });
            }
            // This Store lock excludes local completions for the entire project pass.
            // Inspect the pool once rather than rescanning the queue for each task.
            let capacity_wait = match store.dispatch_wait()? {
                Some(reason) => Some(reason),
                None => store.work_capacity_wait()?,
            };
            for task in tasks
                .iter()
                .filter(|t| {
                    t.status == TaskStatus::Queued
                        && selected_project
                            .as_ref()
                            .is_none_or(|p| p == &t.submission.project_id)
                })
                .cloned()
            {
                let project = task.submission.project_id.clone();
                if task.status != TaskStatus::Queued
                    || active.contains_key(&project)
                    || workflows::reserved_for_other(&workflows, &project, &task.task_id)
                    || imports.iter().any(|r| {
                        r.status == TaskStatus::Queued
                            && !workflows::reserved_for_other(&workflows, &project, &r.import_id)
                            && r.submission.project_id == project
                            && r.accepted_at_ms < task.accepted_at_ms
                    })
                {
                    continue;
                }
                // A blocked operation is not ready to launch. Windows path validation
                // is expensive; repeating it for every queued task can starve IPC.
                // This is only a preflight: claim_task still checks atomically.
                if let Some(reason) = capacity_wait.as_deref() {
                    if task.reason.as_deref()
                        != Some(reason.strip_prefix("resource busy:").unwrap().trim())
                    {
                        store.note_resource_wait(
                            store::OperationKind::Task,
                            &task.task_id,
                            reason,
                        )?;
                    }
                    continue;
                }
                if let Some(reason) =
                    store.named_resource_wait(store::OperationKind::Task, &task.task_id)?
                {
                    store.note_resource_wait(store::OperationKind::Task, &task.task_id, &reason)?;
                    continue;
                }
                // Revalidate real paths at launch; never run against a silently changed root/cwd.
                match self.resolve_task(&task.submission) {
                    Ok(command) if command == task.resolved_command => {}
                    result => {
                        let reason = result.err().unwrap_or_else(|| "resolved command changed since acceptance; submit a new task after checking project paths".into());
                        store.finish(&task.task_id, TaskStatus::Failed, None, &reason)?;
                        continue;
                    }
                }
                let (decision, token) = match store.claim_task(&task.task_id) {
                    Ok(claim) => claim,
                    Err(reason) if reason.starts_with("resource busy:") => {
                        store.note_resource_wait(
                            store::OperationKind::Task,
                            &task.task_id,
                            &reason,
                        )?;
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                if decision.effect != TaskEffect::ExecuteAcceptedCommand {
                    return Err("Task launch did not produce a committed execution decision".into());
                }
                let task = decision.record;
                active.insert(project.clone(), task.task_id.clone());
                self.active_jobs.fetch_add(1, Ordering::AcqRel);
                let worker = Arc::clone(self);
                thread::spawn(move || {
                    let id = task.task_id.clone();
                    let project = task.submission.project_id.clone();
                    let cleanup = Arc::new(Mutex::new(Some(store::CleanupProof::NoProcessCreated)));
                    if let Err(error) = worker.execute(task, token.clone(), cleanup.clone()) {
                        eprintln!("task {id}: {error}; outcome requires reconciliation");
                        // Publish the fault before releasing the journal lock. Admission
                        // rechecks while holding it, so it cannot race the failed commit.
                        match worker.store() {
                            Ok(mut store) => {
                                if let Err(recovery_error) = store.with_execution(&token, |store| {
                                    if let Some(proof) = cleanup
                                        .lock()
                                        .map_err(|_| "process cleanup receipt poisoned")?
                                        .as_ref()
                                        .copied()
                                    {
                                        // Persist the receipt independently if the outcome writer failed.
                                        // The lease stays held until a terminal result is committed.
                                        store.record_execution_cleanup(&token, proof)?;
                                    }
                                    store.finish(&id, TaskStatus::Indeterminate, None, &error)
                                }) {
                                    worker.record_journal_fault(&id, &error, &recovery_error);
                                }
                            }
                            Err(recovery_error) => {
                                worker.record_journal_fault(&id, &error, &recovery_error)
                            }
                        }
                    }
                    let unreconciled = worker
                        .unreconciled_tasks
                        .lock()
                        .map_or(true, |faults| faults.contains_key(&id));
                    if let Ok(mut projects) = worker.active_projects.lock() {
                        if !unreconciled && projects.get(&project) == Some(&id) {
                            projects.remove(&project);
                        }
                    }
                    worker.active_jobs.fetch_sub(1, Ordering::AcqRel);
                });
            }
        }
        Ok(false)
    }
    fn journal_recovery_required(&self) -> Result<Option<String>> {
        if self.inspection {
            return Ok(Some(recovery::INSPECTION_REASON.into()));
        }
        let faults = self
            .unreconciled_tasks
            .lock()
            .map_err(|_| "journal fault state lock poisoned")?;
        Ok(faults.iter().next().map(|(id,reason)|format!("Journal consistency could not be confirmed ({id}): {reason}. New launches are suspended; repair journal storage and restart worker to reconcile. No command is automatically resubmitted")))
    }
    fn require_live_or_inspection(&self) -> Result<()> {
        if !self.inspection {
            if let Some(reason) = self.journal_recovery_required()? {
                return Err(reason);
            }
        }
        Ok(())
    }
    fn require_committed_result(&self, id: &str) -> Result<()> {
        if let Some(reason) = self
            .unreconciled_tasks
            .lock()
            .map_err(|_| "journal fault state lock poisoned")?
            .get(id)
        {
            return Err(format!("Operation {id}: result could not be committed; journal status is stale. {reason}. Repair journal storage and restart worker to reconcile; do not resubmit the command"));
        }
        Ok(())
    }
    fn require_workflow_result(&self, workflow: &winbridge_protocol::WorkflowRecord) -> Result<()> {
        self.require_committed_result(&workflow.workflow_id)?;
        if !workflow.status.is_terminal() {
            for id in workflow
                .steps
                .iter()
                .filter_map(|s| s.operation_id.as_deref())
            {
                self.require_committed_result(id)?;
            }
        }
        Ok(())
    }
    fn require_application_result(
        &self,
        app: &winbridge_protocol::ApplicationRecord,
    ) -> Result<()> {
        self.require_committed_result(&app.application_id)?;
        self.require_committed_result(&app.task_id)
    }
    fn record_journal_fault(&self, id: &str, error: &str, recovery_error: &str) {
        let reason = format!("Journal consistency failure: {error}; reconciliation was not committed: {recovery_error}");
        eprintln!("operation {id}: {reason}; new launches suspended until journal recovery");
        if let Ok(mut faults) = self.unreconciled_tasks.lock() {
            faults.insert(id.into(), reason);
        }
    }
    fn execution_store<T>(
        &self,
        token: &store::ExecutionToken,
        callback: impl FnOnce(&mut Store) -> Result<T>,
    ) -> Result<T> {
        self.store()?.with_execution(token, callback)
    }
    fn execute(
        self: &Arc<Self>,
        task: TaskRecord,
        token: store::ExecutionToken,
        cleanup: Arc<Mutex<Option<store::CleanupProof>>>,
    ) -> Result<()> {
        let id = task.task_id.clone();
        trace_process(&format!("task={id} execution.begin"), None);
        if self.stop.load(Ordering::Acquire)
            || self
                .execution_store(&token, |store| store.get(&id))?
                .cancel_requested
        {
            self.execution_store(&token, |store| {
                store.finish_task_execution(
                    &token,
                    TaskStatus::Cancelled,
                    None,
                    "Cancelled before process creation",
                    store::CleanupProof::NoProcessCreated,
                )
            })?;
            return Ok(());
        }
        if let Some(snapshot) = &task.submission.snapshot_id {
            if task
                .snapshot
                .as_ref()
                .is_none_or(|r| r.snapshot_id != *snapshot)
            {
                self.execution_store(&token, |store| {
                    store.finish_task_execution(
                        &token,
                        TaskStatus::Failed,
                        None,
                        "Task lacks a bound accepted snapshot manifest; submit a new explicit task",
                        store::CleanupProof::NoProcessCreated,
                    )
                })?;
                return Ok(());
            }
            let project = self
                .config
                .projects
                .iter()
                .find(|p| p.id == task.submission.project_id)
                .ok_or("Snapshot project removed")?;
            let result = winbridge_workspace_sync::verified_generation(
                &project.workspace_root,
                &project.id,
                snapshot,
                task.snapshot.as_ref().map(|r| r.manifest_sha256.as_str()),
                |_, _, _| {
                    if self.stop.load(Ordering::Acquire)
                        || self
                            .execution_store(&token, |store| store.get(&id))?
                            .cancel_requested
                    {
                        return Err("Cancelled during snapshot source verification".into());
                    }
                    Ok(())
                },
            );
            if let Err(reason) = result {
                let cancelled = self.stop.load(Ordering::Acquire)
                    || self
                        .execution_store(&token, |store| store.get(&id))?
                        .cancel_requested;
                self.execution_store(&token, |store| {
                    store.finish_task_execution(
                        &token,
                        if cancelled {
                            TaskStatus::Cancelled
                        } else {
                            TaskStatus::Failed
                        },
                        None,
                        &reason,
                        store::CleanupProof::NoProcessCreated,
                    )
                })?;
                return Ok(());
            }
        }
        self.execution_store(&token, |store| {
            store.require_update_resume(&task.submission.project_id)
        })?;
        *cleanup
            .lock()
            .map_err(|_| "process cleanup receipt poisoned")? = None;
        let job_name = Store::execution_job_name(&token)?;
        trace_process(&format!("task={id} prepare.begin"), None);
        let (child, stdout, stderr) = match ManagedChild::prepare_in_domain(
            &task.resolved_command,
            Some(&job_name),
            self.execution_domain.get().and_then(Option::as_ref),
        ) {
            Ok(child) => child,
            Err(error) => {
                if !error.no_process_created {
                    // A partially initialized OS process has no cleanup receipt.
                    // Fallback records indeterminate and retains the project lease.
                    return Err(format!("Process initialization failed after OS creation; cleanup requires reconciliation: {error}"));
                }
                *cleanup
                    .lock()
                    .map_err(|_| "process cleanup receipt poisoned")? =
                    Some(store::CleanupProof::NoProcessCreated);
                self.execution_store(&token, |store| {
                    store.finish_task_execution(
                        &token,
                        TaskStatus::Failed,
                        None,
                        &format!(
                            "Could not launch executable {:?}: {error}",
                            task.resolved_command.executable
                        ),
                        store::CleanupProof::NoProcessCreated,
                    )
                })?;
                return Ok(());
            }
        };
        let mut child = ProcessOwner {
            child,
            receipt: cleanup,
            readers: vec![],
            cleaned: false,
        };
        trace_process(&format!("task={id} bind.begin"), Some(child.id()));
        {
            let mut store = self.store()?;
            store.with_execution(&token, |store| {
                store.bind_task_process(&token, child.id(), child.identity())
            })?;
        }
        trace_process(&format!("task={id} bind.complete"), Some(child.id()));
        let fault = Arc::new(AtomicBool::new(false));
        child.readers = [
            (stdout, OutputStream::Stdout),
            (stderr, OutputStream::Stderr),
        ]
        .into_iter()
        .map(|(mut reader, stream)| {
            let worker = Arc::clone(self);
            let id = id.clone();
            let fault = Arc::clone(&fault);
            let token = token.clone();
            thread::spawn(move || {
                let mut bytes = [0u8; 8192];
                let mut offset = 0;
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) => break,
                        Ok(length) => {
                            if !fault.load(Ordering::Acquire) {
                                let result = worker.execution_store(&token, |store| {
                                    store.append_output(
                                        &id,
                                        stream,
                                        offset,
                                        &bytes[..length],
                                        worker.config.max_output_bytes_per_task,
                                    )
                                });
                                if let Err(error) = result {
                                    eprintln!("task {id}: output persistence failed: {error}");
                                    fault.store(true, Ordering::Release);
                                }
                            }
                            offset += length as u64;
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(error) => {
                            eprintln!("task {id}: {stream:?} read failed: {error}");
                            fault.store(true, Ordering::Release);
                            break;
                        }
                    }
                }
            })
        })
        .collect();
        // Recheck fencing immediately before resuming. A failed binding or owner
        // check drops ProcessOwner and kills the still-suspended managed tree.
        let current = self.execution_store(&token, |store| {
            store.require_update_resume(&task.submission.project_id)?;
            store.get(&id)
        })?;
        if self.stop.load(Ordering::Acquire) || current.cancel_requested {
            child.cleanup()?;
            child.drain_readers();
            self.execution_store(&token, |store| {
                store.finish_task_execution(
                    &token,
                    TaskStatus::Cancelled,
                    None,
                    "Command cancelled before resuming journal-bound process",
                    store::CleanupProof::ProcessTreeEmpty,
                )
            })?;
            return Ok(());
        }
        trace_process(&format!("task={id} resume.begin"), Some(child.id()));
        child
            .resume()
            .map_err(|error| format!("Could not resume journal-bound process: {error}"))?;
        trace_process(&format!("task={id} resume.complete"), Some(child.id()));
        let deadline = if self.store()?.application_for_task(&id)?.is_some() {
            None
        } else {
            Some(Instant::now() + Duration::from_millis(task.resolved_command.timeout_ms))
        };
        let (status, exit_code, reason) = loop {
            if let Some(exit) = child.try_wait().map_err(|e| e.to_string())? {
                trace_process(
                    &format!("task={id} parent-exit code={:?}", exit.code()),
                    Some(child.id()),
                );
                break (
                    if exit.success() {
                        TaskStatus::Succeeded
                    } else {
                        TaskStatus::Failed
                    },
                    exit.code(),
                    exit.code().map_or_else(
                        || "Процесс завершился без числового exit code".into(),
                        |code| format!("Команда завершилась с кодом {code}"),
                    ),
                );
            }
            let current = self.execution_store(&token, |store| store.get(&id))?;
            let stop = self.stop.load(Ordering::Acquire);
            let error = fault.load(Ordering::Acquire);
            if stop
                || current.cancel_requested
                || error
                || deadline.is_some_and(|d| Instant::now() >= d)
            {
                let (status, reason) = if error {
                    (
                        TaskStatus::Indeterminate,
                        "Output persistence/read failed; terminating managed process tree",
                    )
                } else if stop {
                    (
                        TaskStatus::Interrupted,
                        "Worker stopping; managed process tree terminated",
                    )
                } else if current.cancel_requested {
                    (TaskStatus::Cancelled, "Managed process tree cancelled")
                } else {
                    (
                        TaskStatus::Failed,
                        "Command timeout; managed process tree terminated",
                    )
                };
                break (status, None, reason.into());
            }
            thread::sleep(Duration::from_millis(20));
        };
        trace_process(
            &format!("task={id} cleanup.begin status={status:?}"),
            Some(child.id()),
        );
        // Also reap descendants which outlive a one-shot parent; they must not hold pipes open.
        child.cleanup()?;
        if child.drain_readers() {
            fault.store(true, Ordering::Release);
        }
        let (status, reason) = if fault.load(Ordering::Acquire) {
            (
                TaskStatus::Indeterminate,
                "Output could not be fully persisted; command outcome requires inspection".into(),
            )
        } else {
            (status, reason)
        };
        trace_process(&format!("task={id} outcome-commit.begin"), Some(child.id()));
        self.execution_store(&token, |store| {
            store.finish_task_execution(
                &token,
                status,
                exit_code,
                &reason,
                store::CleanupProof::ProcessTreeEmpty,
            )
        })?;
        trace_process(
            &format!("task={id} outcome-commit.complete"),
            Some(child.id()),
        );
        Ok(())
    }
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        self.wake_scheduler();
    }
    fn wake_scheduler(&self) {
        self.scheduler_wakeup.notify_one();
    }
    pub fn is_idle(&self) -> bool {
        self.active_jobs.load(Ordering::Acquire) == 0
    }
}

fn reject_symlink(path: &Path) -> Result<()> {
    winbridge_workspace_sync::safe_path(path).map_err(|reason| {
        format!(
            "state file {} must be a real path without links: {reason}",
            path.display()
        )
    })
}
// Unix UID without another platform-specific dependency in the worker package.
#[cfg(unix)]
unsafe fn libc_uid() -> u32 {
    unsafe extern "C" {
        fn getuid() -> u32;
    }
    unsafe { getuid() }
}
fn ensure_local_state(path: &Path) -> Result<()> {
    winbridge_platform::require_local_path_prefix(path).map_err(|e| e.to_string())?;
    winbridge_workspace_sync::safe_path(path)?;
    #[cfg(unix)]
    {
        let mut parent = path;
        while !parent.exists() {
            parent = parent
                .parent()
                .ok_or("stateDirectory has no existing parent")?;
        }
        let actual = fs::canonicalize(parent).map_err(|e| e.to_string())?;
        let mounts = fs::read_to_string("/proc/mounts").map_err(|e| e.to_string())?;
        for line in mounts.lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() > 2 && fields[2].contains("vmhgfs") && actual.starts_with(fields[1]) {
                return Err(
                    "stateDirectory cannot be in VMware Shared Folders; select a local disk".into(),
                );
            }
        }
    }
    Ok(())
}

pub async fn serve(worker: Arc<Worker>) -> Result<()> {
    serve_inner(worker, ReadinessOutput::Console).await
}

#[cfg(windows)]
pub fn test_launcher_config(config: &WorkerConfig) -> bool {
    test_launcher::TestSlot::ALL
        .into_iter()
        .any(|slot| slot.matches(config))
}

#[cfg(windows)]
pub fn ensure_test_worker_idle(config: &WorkerConfig) -> Result<()> {
    if !test_launcher_config(config) {
        return Err("Expected the designated 1144 test worker".into());
    }
    let journal = config.state_directory.join("journal.sqlite");
    reject_symlink(&journal)?;
    Store::open_read_only(&journal)?.require_test_worker_idle()
}

/// Test-only abandonment preserves the matching update lease in the archive.
/// It never clears a barrier or authorizes production execution.
#[cfg(windows)]
pub fn ensure_test_worker_recovery_idle(config: &WorkerConfig, update_id: &str) -> Result<()> {
    if !test_launcher_config(config) {
        return Err("Expected the designated 1144 test worker".into());
    }
    let journal = config.state_directory.join("journal.sqlite");
    reject_symlink(&journal)?;
    Store::open_read_only(&journal)?.require_test_worker_quiescent(Some(update_id))
}

#[cfg(windows)]
pub async fn serve_test_launcher(worker: Arc<Worker>) -> Result<()> {
    serve_inner(worker, ReadinessOutput::TestLauncher).await
}

enum ReadinessOutput {
    Console,
    Report,
    Local(tokio::sync::oneshot::Sender<()>),
    #[cfg(windows)]
    TestLauncher,
}

async fn serve_inner(worker: Arc<Worker>, readiness: ReadinessOutput) -> Result<()> {
    #[cfg(windows)]
    let mut test_shutdown = matches!(readiness, ReadinessOutput::TestLauncher)
        .then(tokio::signal::windows::ctrl_break)
        .transpose()
        .map_err(|e| e.to_string())?;
    let address =
        winbridge_transport::endpoint(&worker.config.state_directory, &worker.config.instance_id)
            .map_err(|e| e.to_string())?;
    #[cfg(unix)]
    let mut listener = {
        use std::os::unix::fs::{FileTypeExt, PermissionsExt};
        // The endpoint itself is an expected Unix socket. Validate its ancestors
        // separately; the regular-file guard intentionally rejects special files.
        reject_symlink(
            Path::new(&address)
                .parent()
                .ok_or("IPC path has no parent")?,
        )?;
        if Path::new(&address).exists() {
            if !fs::symlink_metadata(&address)
                .map_err(|e| e.to_string())?
                .file_type()
                .is_socket()
            {
                return Err(format!(
                    "IPC path {address} is not a socket; refusing to remove an existing file"
                ));
            }
            match tokio::net::UnixStream::connect(&address).await {
                Ok(_) => return Err(format!("IPC endpoint {address} is already in use")),
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => {}
                Err(error) => return Err(format!("cannot verify stale IPC endpoint: {error}")),
            }
            fs::remove_file(&address).map_err(|e| e.to_string())?;
        }
        let listener = tokio::net::UnixListener::bind(&address).map_err(|e| e.to_string())?;
        fs::set_permissions(&address, fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
        listener
    };
    #[cfg(windows)]
    let mut listener =
        winbridge_transport::create_pipe(&address, true).map_err(|e| e.to_string())?;
    let console = matches!(readiness, ReadinessOutput::Console);
    #[cfg(windows)]
    let console = console || matches!(readiness, ReadinessOutput::TestLauncher);
    if console {
        let build = crate::build_identity();
        eprintln!(
            "WinBridge worker ready: {address}; generation {}; pid {}; version {}; source {}; dirty {}",
            worker.generation, std::process::id(), env!("CARGO_PKG_VERSION"),
            build.source_commit.as_deref().unwrap_or("unknown"), build.source_dirty
        );
        eprintln!("WinBridge scheduler diagnostics: 30s windows; automatic slow-window reports; set WINBRIDGE_SCHEDULER_DIAGNOSTICS=1 for all windows (wall timings include lock waits; not process CPU)");
    }
    let permits = Arc::new(tokio::sync::Semaphore::new(32));
    let control = if worker.local_activation.is_some() {
        None
    } else {
        update_control::start(Arc::clone(&worker))?
    };
    let network = if worker.local_activation.is_none() {
        worker
            .controllers
            .as_ref()
            .map(|_| network::start(Arc::clone(&worker)))
    } else {
        None
    };
    if let ReadinessOutput::Local(ready) = readiness {
        ready
            .send(())
            .map_err(|_| "Local-service readiness observer closed")?;
    }
    let polling = winbridge_platform::polling::current();
    let mut interval = tokio::time::interval(Duration::from_millis(polling.busy_scheduler_ms));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let shutdown = async {
        if worker.local_activation.is_some() {
            std::future::pending::<()>().await;
        }
        #[cfg(windows)]
        if let Some(signal) = &mut test_shutdown {
            tokio::select! {
                _ = signal.recv() => return Ok(()),
                result = tokio::signal::ctrl_c() => return result,
            }
        }
        tokio::signal::ctrl_c().await
    };
    tokio::pin!(shutdown);
    let mut scheduler_idle = false;
    loop {
        let schedule_tick = async {
            tokio::select! {
                _ = interval.tick() => {}
                _ = worker.scheduler_wakeup.notified(), if scheduler_idle => {
                    interval.reset();
                }
            }
        };
        tokio::select! {
            _ = &mut shutdown => break,
            _ = schedule_tick => {
                if worker.stop.load(Ordering::Acquire) { break; }
                scheduler_idle = match worker.active_diagnostics.measure(
                    scheduler_diagnostics::ActiveCheck::Scheduler,
                    || worker.schedule_poll(),
                ) {
                    Ok(idle) => idle,
                    Err(error) => {
                        worker.record_journal_fault("scheduler", &error, "scheduling failed; new launches suspended");
                        eprintln!("WinBridge scheduling paused; IPC and accepted process owners remain active: {error}");
                        false
                    }
                };
                if scheduler_idle {
                    // New work wakes the idle loop after its journal commit.
                    // The periodic pass still reconciles state without a submit.
                    interval.reset_after(Duration::from_millis(polling.idle_scheduler_ms));
                }
            },
            result = accept_local(&mut listener, &address) => {
                let stream = result.map_err(|e| e.to_string())?;
                accept_connection(stream, Arc::clone(&worker), Arc::clone(&permits));
            },
        }
    }
    if let Some(network) = network {
        // Stop and join every endpoint before reporting service shutdown.
        network.close().await;
    }
    if let Some(control) = control {
        control.close().await;
    }
    worker.stop();
    while !worker.is_idle() {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    #[cfg(unix)]
    {
        fs::remove_file(address).map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[cfg(unix)]
async fn accept_local(
    listener: &mut tokio::net::UnixListener,
    _address: &str,
) -> std::io::Result<tokio::net::UnixStream> {
    listener.accept().await.map(|(stream, _)| stream)
}
#[cfg(windows)]
async fn accept_local(
    listener: &mut tokio::net::windows::named_pipe::NamedPipeServer,
    address: &str,
) -> std::io::Result<tokio::net::windows::named_pipe::NamedPipeServer> {
    listener.connect().await?;
    let replacement = winbridge_transport::create_pipe(address, false)?;
    Ok(std::mem::replace(listener, replacement))
}
fn activation_observation_wait(envelope: &serde_json::Value) -> Option<Duration> {
    [
        "residentObservationVersion",
        "finalizationObservationVersion",
        "lifetimeObservationVersion",
        "controllerObservationVersion",
        "serviceObservationVersion",
    ]
    .iter()
    .any(|key| envelope.get(*key).is_some())
    .then(|| {
        Duration::from_millis(winbridge_protocol::update::ACTIVATION_OBSERVATION_REPLY_WAIT_MS)
    })
}

fn accept_connection<S>(mut stream: S, worker: Arc<Worker>, permits: Arc<tokio::sync::Semaphore>)
where
    S: tokio::io::AsyncRead
        + tokio::io::AsyncWrite
        + winbridge_transport::local_peer::LocalPeerStream
        + Unpin
        + Send
        + 'static,
{
    let Ok(permit) = permits.try_acquire_owned() else {
        return;
    };
    tokio::spawn(async move {
        let _permit = permit;
        let original_deadline = tokio::time::Instant::now() + winbridge_transport::IPC_TIMEOUT;
        let bytes = match tokio::time::timeout_at(
            original_deadline,
            winbridge_transport::read_frame(&mut stream),
        )
        .await
        {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(error)) => {
                eprintln!("IPC frame read failed: {error}");
                return;
            }
            Err(error) => {
                eprintln!("IPC connection deadline: {error}");
                return;
            }
        };
        let envelope = serde_json::from_slice::<serde_json::Value>(&bytes).ok();
        let finalization_delivery = envelope
            .as_ref()
            .is_some_and(|v| v.get("finalizationVersion").is_some());
        // A complete activation frame can require slow journal checks. Only
        // reply time changes; the same typed handlers validate the peer and
        // request. Ordinary traffic retains the original framing deadline.
        let reply_deadline = if finalization_delivery {
            tokio::time::Instant::now()
                + Duration::from_millis(
                    winbridge_protocol::update::ACTIVATION_FINALIZATION_REPLY_WAIT_MS,
                )
        } else if let Some(wait) = envelope.as_ref().and_then(activation_observation_wait) {
            tokio::time::Instant::now() + wait
        } else {
            original_deadline
        };
        drop(envelope);
        let operation = async {
            if finalization_delivery {
                let response = match (
                    serde_json::from_slice::<
                        winbridge_protocol::update::ActivationFinalizationRequest,
                    >(&bytes),
                    stream.local_peer(),
                ) {
                    (Ok(request), Ok(peer)) => {
                        worker.handle_finalization_request(request, peer).await
                    }
                    (Ok(request), Err(_)) => local_service::rejected_finalization(
                        Some(request.command.command_id),
                        "Finalization peer authentication failed".into(),
                    ),
                    (Err(_), _) => local_service::rejected_finalization(
                        None,
                        "Invalid finalization envelope; no fallback".into(),
                    ),
                };
                return winbridge_transport::write_frame(
                    &mut stream,
                    &serde_json::to_vec(&response)?,
                )
                .await;
            }
            if serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .is_some_and(|v| v.get("finalizationObservationVersion").is_some())
            {
                let response = match (
                    serde_json::from_slice::<winbridge_protocol::update::ActivationFinalizationQuery>(
                        &bytes,
                    ),
                    stream.local_peer(),
                ) {
                    (Ok(query), Ok(peer)) => tokio::task::spawn_blocking(move || {
                        worker.handle_finalization_observation(query, peer)
                    })
                    .await
                    .map_err(std::io::Error::other)?,
                    (Ok(query), Err(_)) => local_service::rejected_finalization_observation(
                        Some(query.request_id),
                        "Finalization observer peer authentication failed".into(),
                    ),
                    (Err(_), _) => local_service::rejected_finalization_observation(
                        None,
                        "Invalid finalization observation envelope".into(),
                    ),
                };
                return winbridge_transport::write_frame(
                    &mut stream,
                    &serde_json::to_vec(&response)?,
                )
                .await;
            }
            if serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .is_some_and(|v| v.get("residentObservationVersion").is_some())
            {
                let response = match (
                    serde_json::from_slice::<winbridge_protocol::update::ActivationResidentQuery>(
                        &bytes,
                    ),
                    stream.local_peer(),
                ) {
                    (Ok(query), Ok(peer)) => tokio::task::spawn_blocking(move || {
                        worker.handle_resident_observation(query, peer)
                    })
                    .await
                    .map_err(std::io::Error::other)?,
                    (Ok(query), Err(_)) => local_service::rejected_resident(
                        Some(query.request_id),
                        "Resident observation peer could not be authenticated".into(),
                    ),
                    (Err(_), _) => local_service::rejected_resident(
                        None,
                        "Invalid resident observation envelope".into(),
                    ),
                };
                return winbridge_transport::write_frame(
                    &mut stream,
                    &serde_json::to_vec(&response)?,
                )
                .await;
            }
            if serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .is_some_and(|v| v.get("lifetimeObservationVersion").is_some())
            {
                let response = match serde_json::from_slice(&bytes) {
                    Ok(query) => tokio::task::spawn_blocking(move || {
                        worker.handle_lifetime_observation(query)
                    })
                    .await
                    .map_err(std::io::Error::other)?,
                    Err(_) => local_service::rejected_lifetime(
                        "Invalid lifetime observation envelope".into(),
                    ),
                };
                return winbridge_transport::write_frame(
                    &mut stream,
                    &serde_json::to_vec(&response)?,
                )
                .await;
            }
            if serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .is_some_and(|v| v.get("controllerObservationVersion").is_some())
            {
                let response=match serde_json::from_slice(&bytes) {
                    Ok(query)=>tokio::task::spawn_blocking(move||worker.handle_controller_observation(query)).await.map_err(std::io::Error::other)?,
                    Err(_)=>winbridge_protocol::update::ActivationControllerObservation { controller_observation_version:1,result:winbridge_protocol::update::ActivationControllerObservationResult::Rejected {message:"Invalid controller observation envelope".into()}},
                };
                return winbridge_transport::write_frame(
                    &mut stream,
                    &serde_json::to_vec(&response)?,
                )
                .await;
            }
            if serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .is_some_and(|v| v.get("serviceObservationVersion").is_some())
            {
                let response = match serde_json::from_slice(&bytes) {
                    Ok(request) => tokio::task::spawn_blocking(move || {
                        worker.handle_service_observation(request)
                    })
                    .await
                    .map_err(std::io::Error::other)?,
                    Err(_) => local_service::rejected_observation(
                        "Invalid service observation envelope".into(),
                    ),
                };
                return winbridge_transport::write_frame(
                    &mut stream,
                    &serde_json::to_vec(&response)?,
                )
                .await;
            }
            if serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .is_some_and(|v| v.get("queueControlVersion").is_some())
            {
                let response = match serde_json::from_slice(&bytes) {
                    Ok(request) => {
                        tokio::task::spawn_blocking(move || worker.handle_queue_control(request))
                            .await
                            .map_err(std::io::Error::other)?
                    }
                    Err(_) => winbridge_protocol::QueueControlResponse {
                        queue_control_version: 1,
                        context: None,
                        result: winbridge_protocol::QueueControlResult::Rejected {
                            code: winbridge_protocol::QueueControlError::InvalidRequest,
                            message: "Invalid local queue control envelope; no dispatch".into(),
                        },
                    },
                };
                let bytes = serde_json::to_vec(&response)?;
                return winbridge_transport::write_frame(&mut stream, &bytes).await;
            }
            if serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .is_some_and(|v| v.get("extensionVersion").is_some())
            {
                let response = match serde_json::from_slice(&bytes) {
                    Ok(request) => {
                        tokio::task::spawn_blocking(move || worker.handle_extension(request))
                            .await
                            .map_err(std::io::Error::other)?
                    }
                    Err(_) => winbridge_protocol::ExtensionResponse::rejected(
                        winbridge_protocol::operation_contract(),
                        winbridge_protocol::ExtensionError::InvalidRequest,
                        "Invalid extension envelope; no dispatch".into(),
                    ),
                };
                let mut bytes = serde_json::to_vec(&response)?;
                if bytes.len() > winbridge_transport::MAX_FRAME_BYTES {
                    bytes = serde_json::to_vec(&winbridge_protocol::ExtensionResponse::rejected(
                        response.contract,
                        winbridge_protocol::ExtensionError::QueryFailed,
                        "Operation page exceeds frame budget; reduce limit".into(),
                    ))?;
                }
                return winbridge_transport::write_frame(&mut stream, &bytes).await;
            }
            let request = serde_json::from_slice::<WireRequest>(&bytes);
            let response = match request {
                Ok(request) => tokio::task::spawn_blocking(move || worker.handle_wire(request))
                    .await
                    .map_err(std::io::Error::other)?,
                Err(error) => WireResponse::Legacy(Box::new(LocalResponse::Error {
                    message: format!("invalid IPC request: {error}"),
                })),
            };
            let mut bytes = serde_json::to_vec(&response)?;
            if bytes.len() > winbridge_transport::MAX_FRAME_BYTES {
                bytes = serde_json::to_vec(&match &response {
                    WireResponse::Legacy(_) => {
                        WireResponse::Legacy(Box::new(LocalResponse::Error {
                            message: "Response exceeds 1 MiB; query an individual task".into(),
                        }))
                    }
                    WireResponse::Fenced(_) => {
                        WireResponse::Fenced(Box::new(FencedResponse::rejected(
                            "Response exceeds 1 MiB; query an individual task".into(),
                        )))
                    }
                })?;
            }
            winbridge_transport::write_frame(&mut stream, &bytes).await
        };
        match tokio::time::timeout_at(reply_deadline, operation).await {
            Err(error) => eprintln!("IPC connection deadline: {error}"),
            Ok(Err(error)) => eprintln!("IPC response failed: {error}"),
            Ok(Ok(())) => {}
        }
    });
}

/// Runtime identity is supplied by the owning executable. Unit harnesses bind
/// their own compiled test identity; production libraries contain no snapshot metadata.
pub fn build_identity() -> winbridge_protocol::BuildIdentity {
    #[cfg(test)]
    {
        winbridge_build_identity::build_identity()
    }
    #[cfg(not(test))]
    {
        winbridge_protocol::build_identity()
    }
}
pub fn artifact_descriptor(
    role: winbridge_protocol::ArtifactRole,
) -> winbridge_protocol::ArtifactDescriptor {
    build_identity();
    winbridge_protocol::artifact_descriptor(role)
}
