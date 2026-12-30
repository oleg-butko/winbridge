//! Fresh in-process continuation. It drives the existing original supervisor;
//! no saved row, external test parent or reconstructed native owner drives it.
use super::*;
#[cfg(windows)]
use std::sync::Mutex;

#[cfg(windows)]
#[derive(Default)]
pub(super) struct Actor {
    request: Option<(String, String)>,
    preparing: bool,
    continuing: bool,
    status: Option<Arc<Mutex<CoordinatorStatus>>>,
    task: Option<tokio::task::JoinHandle<()>>,
}
#[cfg(windows)]
impl Actor {
    pub(super) fn selected(&self) -> bool {
        self.request.is_some()
    }
    pub(super) fn explicit_abort_available(&self) -> bool {
        abort_allowed(
            self.status().phase,
            self.task.as_ref().is_some_and(|task| task.is_finished()),
        )
    }
    pub(super) fn desktop_reserved(&self) -> bool {
        self.selected() && self.status().phase != CoordinatorPhase::Prepared
    }
    pub(super) fn existing(&self, q: &CoordinatorRequest) -> Result<bool> {
        decision(
            self.request.as_ref(),
            self.preparing,
            self.continuing,
            self.status().phase,
            q,
        )
    }
    pub(super) fn status(&self) -> CoordinatorStatus {
        let Some(shared) = &self.status else {
            return CoordinatorStatus {
                phase: CoordinatorPhase::Historical,
                stage: None,
                error: None,
            };
        };
        let mut status = shared.lock().unwrap_or_else(|e| e.into_inner());
        if self.task.as_ref().is_some_and(|t| t.is_finished())
            && status.phase == CoordinatorPhase::Running
        {
            status.phase = CoordinatorPhase::Indeterminate;
            status.error = Some(
                "Original continuation task ended without a confirmed result; custody retained"
                    .into(),
            );
        }
        status.clone()
    }
    #[cfg(windows)]
    pub(super) fn start(
        &mut self,
        record: &SupervisorRecord,
        q: &CoordinatorRequest,
    ) -> Result<()> {
        if self.existing(q)? {
            return Err("Original operation cannot be dispatched twice".into());
        }
        let (prepare, reason) = match &q.command {
            CoordinatorCommand::PrepareCandidate { reason } => (true, reason),
            CoordinatorCommand::Continue { reason } => (false, reason),
            CoordinatorCommand::Observe => return Err("Observe cannot start work".into()),
        };
        let current = infrastructure::stamp(std::process::id()).map_err(error)?;
        if record.process.as_ref() != Some(&current) {
            return Err("Continuation requires the original supervisor process".into());
        }
        let pin = infrastructure::PinnedProcess::live(&current).map_err(error)?;
        let status = Arc::new(Mutex::new(CoordinatorStatus {
            phase: CoordinatorPhase::Running,
            stage: Some(
                if prepare {
                    "runtime-baseline"
                } else {
                    "production-drain"
                }
                .into(),
            ),
            error: None,
        }));
        let client = Client {
            record: record.clone(),
            token: q.token.clone(),
            process: pin,
            status: status.clone(),
        };
        self.request = Some((q.request_id.clone(), reason.clone()));
        self.preparing |= prepare;
        self.continuing |= !prepare;
        self.status = Some(status);
        let request_id = q.request_id.clone();
        self.task = Some(tokio::spawn(async move {
            let outcome = if prepare {
                client.prepare().await
            } else {
                client.run().await
            };
            let failure = {
                let mut status = client.status.lock().unwrap_or_else(|e| e.into_inner());
                status.phase = if outcome.is_ok() {
                    if prepare {
                        CoordinatorPhase::Prepared
                    } else {
                        CoordinatorPhase::Completed
                    }
                } else {
                    CoordinatorPhase::Indeterminate
                };
                status.error = outcome.err().map(|e| client.redact(&e));
                eprintln!(
                    "WinBridge updater coordinator {}",
                    serde_json::json!({
                        "updateId":client.record.spec.update_id,"launchId":client.record.spec.launch_id,
                        "status":*status,"automaticReplay":false
                    })
                );
                status.error.clone()
            };
            if let Some(failure) = failure.filter(|_| !prepare) {
                let record = client.record.clone();
                // Presentation is best effort. It never delays publication of
                // coordinator status or owns process/desktop admission.
                tokio::task::spawn_blocking(move || {
                    if let Err(error) = publish_interrupted_attempt(&record, request_id, &failure) {
                        eprintln!("Could not publish original coordinator warning: {error}");
                    }
                });
            }
        }));
        Ok(())
    }
    pub(super) fn response(
        &self,
        q: &CoordinatorRequest,
        error: Option<String>,
    ) -> CoordinatorResponse {
        CoordinatorResponse {
            coordinator_control_version: 1,
            update_id: q.update_id.clone(),
            launch_id: q.launch_id.clone(),
            request_id: q.request_id.clone(),
            status: self.status(),
            error,
        }
    }
}

#[cfg(windows)]
fn publish_interrupted_attempt(
    record: &SupervisorRecord,
    request_id: String,
    failure: &str,
) -> Result<()> {
    let current = infrastructure::stamp(std::process::id()).map_err(error)?;
    if record.process.as_ref() != Some(&current) {
        return Err("Original coordinator PID changed before warning publication".into());
    }
    let config = crate::preparation::configuration(record)?;
    let detail = failure
        .chars()
        .take(512)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let directory = config.runtime_directory.join("update-state");
    let attempt = UpdateJournal::publish_interrupted_desktop_attempt(
        &directory,
        &installation_scope(&config)?,
        record,
        request_id,
        detail,
    )
    .map_err(error)?;
    if let Some(attempt) = attempt.filter(|_| {
        config
            .installation
            .is_some_and(|policy| policy.notify_desktop_in_tray)
    }) {
        crate::desktop_tray::interrupted::notify(directory, attempt);
    }
    Ok(())
}

// Prepared has completed every effect and only hands the decision back to the
// parent for Desktop. A failed Desktop must not strand the source lease behind
// the continuation fence. Actual abort still uses all existing native guards.
#[cfg(any(windows, test))]
fn abort_allowed(phase: CoordinatorPhase, task_finished: bool) -> bool {
    phase == CoordinatorPhase::Prepared
        || (task_finished && phase == CoordinatorPhase::Indeterminate)
}

/// Exact duplicates observe. A preparation can progress to cutover only through
/// the SAME request after its original task has confirmed Prepared.
#[cfg(any(windows, test))]
fn decision(
    bound: Option<&(String, String)>,
    preparing: bool,
    continuing: bool,
    phase: CoordinatorPhase,
    q: &CoordinatorRequest,
) -> Result<bool> {
    let Some((id, reason)) = bound else {
        return Ok(false);
    };
    if id != &q.request_id {
        return Err("Original operation already bound; observe the same request".into());
    }
    match &q.command {
        CoordinatorCommand::Observe => Ok(true),
        CoordinatorCommand::PrepareCandidate { reason: supplied }
            if reason == supplied && preparing =>
        {
            Ok(true)
        }
        CoordinatorCommand::Continue { reason: supplied } if reason == supplied => {
            if continuing {
                Ok(true)
            } else if preparing && phase == CoordinatorPhase::Prepared {
                Ok(false)
            } else {
                Err(
                    "Original candidate preparation is not confirmed; observe without replay"
                        .into(),
                )
            }
        }
        _ => Err("Original operation payload/mode changed; no new execution".into()),
    }
}

#[cfg(windows)]
pub(super) fn authorize_parent(
    r: &SupervisorRecord,
    q: &CoordinatorRequest,
    peer: &infrastructure::PinnedProcess,
) -> Result<()> {
    peer.require_live().map_err(error)?;
    if !q.valid()
        || q.update_id != r.spec.update_id
        || q.launch_id != r.spec.launch_id
        || q.expected_revision != r.revision
        || sha256(q.token.as_bytes()) != r.spec.token_sha256
        || peer.identity() != &r.spec.parent
        || r.phase != SupervisorPhase::Active
    {
        return Err("Continuation requires the SAME original Active parent/nonce/revision".into());
    }
    Ok(())
}

/// Once selected, only the original in-process continuation may issue effects.
/// Historical and typed readonly views remain usable by their existing callers.
pub(super) fn readonly(action: SupervisorAction) -> bool {
    matches!(
        action,
        SupervisorAction::Observe
            | SupervisorAction::ObservePreparation
            | SupervisorAction::ObserveWorkerRuntime
            | SupervisorAction::ObserveRuntimeBaseline
            | SupervisorAction::ObserveRuntimePreimages
            | SupervisorAction::ObserveWorkerCompatibility
            | SupervisorAction::ObserveCandidateHealth
            | SupervisorAction::ObserveWorkerReceipt
            | SupervisorAction::ObserveWorkerDrain
            | SupervisorAction::ObserveCandidateDrain
            | SupervisorAction::ObserveCandidateShutdown
            | SupervisorAction::ObserveStateBackup
            | SupervisorAction::ObserveRuntimeFiles
            | SupervisorAction::ObserveRuntimeReplacement
            | SupervisorAction::ObserveCandidateSupport
            | SupervisorAction::ObserveCompatibleDrain
            | SupervisorAction::ObserveActivationPreparation
            | SupervisorAction::ObserveActivationFiles
            | SupervisorAction::ObserveActivationProcess
            | SupervisorAction::ObserveActivationState
            | SupervisorAction::ObserveJournalWriter
            | SupervisorAction::ObserveLocalService
            | SupervisorAction::ObserveActivationController
            | SupervisorAction::ObserveActivationLifetime
            | SupervisorAction::ObserveResidentConnection
            | SupervisorAction::ObserveActivationFinalization
    )
}

/// The coordinator and the actor are in one authenticated process. The
/// coordinator consumes only the current phase/custody predicates. Sending the
/// entire cumulative readback to itself can exceed the bounded reply frame.
/// Independent native readers still receive the full versioned evidence.
pub(super) fn compact_activation_reply(response: &mut SupervisorResponse, peer_pid: u32) {
    let version = response.contract_version;
    if peer_pid != std::process::id() || !(26..=29).contains(&version) {
        return;
    }
    let Some(mut view) = response.preparation.take() else {
        return;
    };
    // These are materialized only after the actor's existing custody and
    // journal validation. No phase or Boolean is inferred from saved data here.
    if let Some(controller) = &mut view.activation_controller {
        controller.saved_receipt = None;
        controller.observed_projection = None;
        controller.observed_link = None;
    }
    if let Some(lifetime) = &mut view.activation_lifetime {
        lifetime.saved_receipt = None;
        lifetime.observed_receipt = None;
    }
    if let Some(resident) = &mut view.activation_resident {
        resident.observation = None;
    }
    if let Some(finalization) = &mut view.activation_finalization {
        finalization.observation = None;
        finalization.interrupted_reply_prefix = None;
        finalization.stdout_tail.clear();
        finalization.stderr_tail.clear();
    }
    response.preparation = Some(UpdatePreparationView {
        schema_version: view.schema_version,
        observed_at_ms: view.observed_at_ms,
        update: view.update,
        driver_active: view.driver_active,
        driver_error: view.driver_error,
        source: None,
        source_applied_files: view.source_applied_files,
        build: None,
        runtime_baseline: None,
        runtime_preimages: None,
        candidate_health: None,
        candidate_drain: None,
        candidate_shutdown: None,
        candidate_state_backup: None,
        runtime_preparation: None,
        runtime_replacement: None,
        candidate_support: None,
        compatible_drain: None,
        activation_preparation: None,
        activation_files: None,
        activation_process: None,
        activation_state: None,
        activation_writer: None,
        activation_service: None,
        activation_controller: view.activation_controller.filter(|_| version == 26),
        activation_lifetime: view.activation_lifetime.filter(|_| version == 27),
        activation_resident: view.activation_resident.filter(|_| version == 28),
        activation_finalization: view.activation_finalization.filter(|_| version == 29),
    });
}

#[cfg(windows)]
struct Client {
    record: SupervisorRecord,
    token: String,
    process: infrastructure::PinnedProcess,
    status: Arc<Mutex<CoordinatorStatus>>,
}
#[cfg(any(windows, test))]
enum Observation {
    View(Option<Box<UpdatePreparationView>>),
    Unconfirmed(String),
}
#[cfg(windows)]
impl Client {
    fn redact(&self, text: &str) -> String {
        text.replace(&self.token, "[redacted]")
            .chars()
            .take(2000)
            .collect()
    }
    fn stage(&self, name: &'static str) {
        self.status.lock().unwrap_or_else(|e| e.into_inner()).stage = Some(name.into());
        eprintln!(
            "WinBridge updater coordinator {}",
            serde_json::json!({
                "updateId":self.record.spec.update_id,"launchId":self.record.spec.launch_id,
                "stage":name,"originalProcessId":std::process::id()
            })
        );
    }
    async fn call(&self, version: u16, action: SupervisorAction) -> Result<Observation> {
        self.process.require_live().map_err(error)?;
        let request = SupervisorRequest {
            contract_version: version,
            launch_id: self.record.spec.launch_id.clone(),
            expected_revision: self.record.revision,
            action,
            token: self.token.clone(),
            worker_command: None,
        };
        let started = Instant::now();
        let reply = ipc::call_with_timeout::<_, SupervisorResponse>(
            &self.record.spec.endpoint,
            self.process.identity().process_id,
            &request,
            activation_reply_timeout(request.action),
        )
        .await;
        if started.elapsed() >= Duration::from_secs(5) || reply.is_err() {
            eprintln!(
                "WinBridge supervisor IPC {}",
                serde_json::json!({
                    "updateId": self.record.spec.update_id, "action": action,
                    "elapsedMs": started.elapsed().as_millis(), "received": reply.is_ok(),
                    "timeoutMs": activation_reply_timeout(action).as_millis()
                })
            );
        }
        let reply = match reply {
            Ok(reply) => reply,
            Err(failure) if known_transport_refusal(&failure) => return Err(error(failure)),
            Err(failure) => return Ok(Observation::Unconfirmed(error(failure))),
        };
        self.process.require_live().map_err(error)?;
        if reply.contract_version != version
            || reply.launch_id != request.launch_id
            || reply.record.is_some()
            || reply.worker_control.is_some()
            || reply
                .preparation
                .as_ref()
                .is_some_and(|v| v.update.update_id != self.record.spec.update_id)
        {
            return Err("Original continuation response scope/contract changed".into());
        }
        if let Some(message) = reply.error {
            return Err(message);
        }
        Ok(Observation::View(reply.preparation.map(Box::new)))
    }
    async fn step(&self, stage: Step) -> Result<()> {
        self.stage(stage.name);
        let mut control = self;
        drive_step(&stage, &mut control).await
    }
    async fn prepare(&self) -> Result<()> {
        self.run_steps(preparation_steps()).await
    }
    async fn run(&self) -> Result<()> {
        self.run_steps(steps()).await?;
        self.retire().await
    }
    async fn run_steps(&self, stages: Vec<Step>) -> Result<()> {
        for step in stages {
            let name = step.name;
            let started = Instant::now();
            let result = self.step(step).await;
            eprintln!(
                "WinBridge updater coordinator {}",
                serde_json::json!({
                    "updateId":self.record.spec.update_id,"launchId":self.record.spec.launch_id,
                    "stage":name,"elapsedMs":started.elapsed().as_millis(),
                    "outcome":if result.is_ok() {"confirmed"} else {"unconfirmed"}
                })
            );
            result?;
        }
        Ok(())
    }
    async fn retire(&self) -> Result<()> {
        self.stage("retiring-coordinator");
        let mut request = KeeperControlRequest {
            keeper_control_version: KEEPER_CONTROL_CONTRACT,
            update_id: self.record.spec.update_id.clone(),
            launch_id: self.record.spec.launch_id.clone(),
            request_id: uuid::Uuid::new_v4().to_string(),
            expected_coordinator_revision: self.record.revision,
            token: self.token.clone(),
            command: KeeperControlCommand::RetireCoordinator,
        };
        loop {
            self.process.require_live().map_err(error)?;
            let reply = ipc::call_with_timeout::<_, KeeperControlResponse>(
                &self.record.spec.endpoint,
                self.process.identity().process_id,
                &request,
                ipc::CONTROL_TIMEOUT,
            )
            .await;
            if let Err(failure) = &reply {
                if known_transport_refusal(failure) {
                    return Err(error(failure));
                }
            }
            if let Ok(reply) = reply {
                if reply.keeper_control_version != KEEPER_CONTROL_CONTRACT
                    || reply.update_id != request.update_id
                    || reply.launch_id != request.launch_id
                    || reply.request_id.as_ref() != Some(&request.request_id)
                {
                    return Err("Keeper reply changed the original continuation scope".into());
                }
                match reply.result {
                    KeeperControlResult::Status { status } => {
                        if status.phase == KeeperPhase::Keeper
                            && status.role_selection_known
                            && status.writer_closed
                            && status.authority_released
                            && status.original_custody_held == Some(true)
                            && status.worker_alive == Some(true)
                            && status.reason.is_none()
                        {
                            return Ok(());
                        }
                        if let (KeeperPhase::Keeper, Some(reason)) = (status.phase, &status.reason)
                        {
                            return Err(reason.clone());
                        }
                        if matches!(
                            status.phase,
                            KeeperPhase::NotSelected
                                | KeeperPhase::Unconfirmed
                                | KeeperPhase::WorkerExited
                        ) {
                            return Err(status.reason.unwrap_or_else(|| {
                                "Original keeper retirement unconfirmed".into()
                            }));
                        }
                    }
                    KeeperControlResult::Rejected { message } => return Err(message),
                    KeeperControlResult::Busy { .. } => {}
                }
            }
            request.command = KeeperControlCommand::Observe;
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
}

#[cfg(windows)]
fn known_transport_refusal(failure: &std::io::Error) -> bool {
    matches!(
        failure.kind(),
        std::io::ErrorKind::PermissionDenied
            | std::io::ErrorKind::InvalidInput
            | std::io::ErrorKind::InvalidData
    )
}

#[cfg(any(windows, test))]
trait StepControl {
    async fn call(&mut self, version: u16, action: SupervisorAction) -> Result<Observation>;
}
#[cfg(windows)]
impl StepControl for &Client {
    async fn call(&mut self, version: u16, action: SupervisorAction) -> Result<Observation> {
        Client::call(self, version, action).await
    }
}
#[cfg(any(windows, test))]
async fn drive_step(stage: &Step, control: &mut impl StepControl) -> Result<()> {
    const MAX_CONSECUTIVE_LOST_OBSERVATIONS: u8 = 3;
    // Dispatch ONCE. A missing response never grants another mutation.
    // Readonly observation follows the same actor, intent and native owner.
    let mut observed = control.call(stage.version, stage.start).await?;
    let mut consecutive_lost = 0;
    loop {
        if let Observation::View(Some(view)) = &observed {
            if view.schema_version != stage.view_schema {
                return Err(format!("{} returned a different view schema", stage.name));
            }
            if !view.driver_active {
                if let Some(message) = &view.driver_error {
                    return Err(message.clone());
                }
                if (stage.completed)(view) {
                    return Ok(());
                }
                let detail = match stage.start {
                    SupervisorAction::CaptureCandidateSupport => {
                        view.candidate_support.as_ref().map(|s| {
                            if let Some(a) =
                                s.assessment.as_ref().filter(|a| !a.blockers.is_empty())
                            {
                                format!("production compatibility blocked: {:?}", a.blockers)
                            } else {
                                s.reason.clone().unwrap_or_else(|| {
                                    format!("support {:?}, cleanup={}", s.phase, s.cleanup_verified)
                                })
                            }
                        })
                    }
                    SupervisorAction::BuildCandidate => {
                        view.build.as_ref().map(|b| b.reason.clone())
                    }
                    SupervisorAction::ValidateCandidateHealth => view
                        .candidate_health
                        .as_ref()
                        .and_then(|h| h.reason.clone()),
                    SupervisorAction::PrepareSource => {
                        view.source.as_ref().and_then(|s| s.reason.clone())
                    }
                    SupervisorAction::ObserveResidentConnection => view
                        .activation_resident
                        .as_ref()
                        .and_then(|resident| resident.reason.clone()),
                    _ => None,
                };
                return Err(format!(
                    "{} stopped without the required original result; {}; no replay",
                    stage.name,
                    detail.as_deref().unwrap_or("original result unconfirmed")
                ));
            }
        }
        // No coordinator timer refreshes the driver's startup/lease window.
        // A communication failure is observation-only, never a new attempt.
        tokio::time::sleep(Duration::from_millis(250)).await;
        // Frozen v3 has no readonly ObservePreparation route; the shared
        // schema1 preparation projection is observed through its original v2.
        let observe_version = if stage.observe == SupervisorAction::ObservePreparation {
            2
        } else {
            stage.version
        };
        observed = control.call(observe_version, stage.observe).await?;
        if let Observation::Unconfirmed(reason) = &observed {
            consecutive_lost += 1;
            if consecutive_lost == MAX_CONSECUTIVE_LOST_OBSERVATIONS {
                return Err(format!(
                    "{}: original observation failed {consecutive_lost} consecutive times: {reason}; preserve the original attempt, no replay",
                    stage.name
                ));
            }
        } else {
            consecutive_lost = 0;
        }
    }
}

#[cfg(any(windows, test))]
struct Step {
    name: &'static str,
    version: u16,
    view_schema: u16,
    start: SupervisorAction,
    observe: SupervisorAction,
    completed: fn(&UpdatePreparationView) -> bool,
}
#[cfg(any(windows, test))]
fn preparation_steps() -> Vec<Step> {
    use SupervisorAction as A;
    vec![
        Step {
            name: "runtime-baseline",
            version: 7,
            view_schema: 2,
            start: A::CaptureRuntimeBaseline,
            observe: A::ObserveRuntimeBaseline,
            completed: |v| {
                matches!(
                    v.runtime_baseline,
                    Some(RuntimeBaselineView::Verified { .. })
                )
            },
        },
        Step {
            name: "runtime-preimages",
            version: 8,
            view_schema: 3,
            start: A::ArchiveRuntimePreimages,
            observe: A::ObserveRuntimePreimages,
            completed: |v| {
                matches!(
                    v.runtime_preimages,
                    Some(RuntimePreimagesView::Verified { .. })
                )
            },
        },
        Step {
            name: "preparing-source",
            version: 2,
            view_schema: 1,
            start: A::PrepareSource,
            observe: A::ObservePreparation,
            completed: |v| {
                v.update.phase == UpdatePhase::Building
                    && v.source
                        .as_ref()
                        .is_some_and(|s| s.phase == SourceTransactionPhase::Verified)
            },
        },
        Step {
            name: "building-candidate",
            version: 3,
            view_schema: 1,
            start: A::BuildCandidate,
            observe: A::ObservePreparation,
            completed: |v| {
                v.update.phase == UpdatePhase::Building
                    && v.build.as_ref().is_some_and(|b| {
                        b.phase == UpdateBuildPhase::Completed
                            && b.outcome == Some(UpdateBuildOutcome::Succeeded)
                            && b.exit_code == Some(0)
                            && b.cleanup_verified
                    })
            },
        },
        Step {
            name: "verifying-artifacts",
            version: 5,
            view_schema: 1,
            start: A::VerifyCandidateArtifacts,
            observe: A::ObservePreparation,
            completed: |v| v.update.phase == UpdatePhase::ValidatingCandidate,
        },
        Step {
            name: "checking-candidate-health",
            version: 10,
            view_schema: 4,
            start: A::ValidateCandidateHealth,
            observe: A::ObserveCandidateHealth,
            completed: |v| {
                v.update.phase == UpdatePhase::CandidateVerified
                    && v.candidate_health.as_ref().is_some_and(|h| {
                        h.phase == CandidateHealthPhase::Verified && h.cleanup_verified
                    })
            },
        },
        Step {
            name: "checking-production-support",
            version: 18,
            view_schema: 10,
            start: A::CaptureCandidateSupport,
            observe: A::ObserveCandidateSupport,
            completed: |v| {
                v.update.phase == UpdatePhase::CandidateVerified
                    && v.candidate_support.as_ref().is_some_and(|s| {
                        s.phase == CandidateSupportViewPhase::Checked
                            && s.cleanup_verified
                            && s.assessment.as_ref().is_some_and(|a| a.blockers.is_empty())
                    })
            },
        },
    ]
}

#[cfg(any(windows, test))]
fn steps() -> Vec<Step> {
    use SupervisorAction as A;
    vec![
        Step {
            name: "production-drain",
            version: 19,
            view_schema: 11,
            start: A::DrainCompatibleCandidate,
            observe: A::ObserveCompatibleDrain,
            completed: |v| {
                v.update.phase == UpdatePhase::Quiesced
                    && v.compatible_drain
                        .as_ref()
                        .is_some_and(|s| s.phase == CompatibleDrainPhase::Quiesced)
            },
        },
        Step {
            name: "stopping-old-worker",
            version: 15,
            view_schema: 7,
            start: A::ShutdownCandidateForBackup,
            observe: A::ObserveStateBackup,
            completed: |v| {
                v.candidate_shutdown.as_ref().is_some_and(|s| {
                    s.phase == CandidateShutdownPhase::Exited && s.physical_custody_held
                })
            },
        },
        Step {
            name: "final-state-backup",
            version: 15,
            view_schema: 7,
            start: A::BackupWorkerState,
            observe: A::ObserveStateBackup,
            completed: |v| {
                v.candidate_state_backup
                    .as_ref()
                    .is_some_and(|s| s.phase == CandidateStateBackupPhase::Verified)
            },
        },
        Step {
            name: "preparing-runtime-files",
            version: 16,
            view_schema: 8,
            start: A::PrepareRuntimeFiles,
            observe: A::ObserveRuntimeFiles,
            completed: |v| {
                v.runtime_preparation
                    .as_ref()
                    .is_some_and(|s| s.phase == RuntimePreparationPhase::Prepared)
            },
        },
        Step {
            name: "replacing-runtime-files",
            version: 17,
            view_schema: 9,
            start: A::ReplaceRuntime,
            observe: A::ObserveRuntimeReplacement,
            completed: |v| {
                v.runtime_replacement.as_ref().is_some_and(|s| {
                    s.phase == RuntimeReplacementPhase::FilesMoved && s.physical_custody_held
                })
            },
        },
        Step {
            name: "preparing-activation",
            version: 20,
            view_schema: 12,
            start: A::PrepareActivation,
            observe: A::ObserveActivationPreparation,
            completed: |v| {
                v.activation_preparation
                    .as_ref()
                    .is_some_and(|s| s.phase == ActivationPreparationPhase::Prepared)
            },
        },
        Step {
            name: "binding-activation-files",
            version: 21,
            view_schema: 13,
            start: A::BindActivationFiles,
            observe: A::ObserveActivationFiles,
            completed: |v| {
                v.activation_files.as_ref().is_some_and(|s| {
                    s.phase == ActivationFilesPhase::Bound
                        && s.original_state_held
                        && s.held_files == 5
                })
            },
        },
        Step {
            name: "starting-worker",
            version: 22,
            view_schema: 14,
            start: A::LaunchActivationReceiver,
            observe: A::ObserveActivationProcess,
            completed: |v| {
                v.activation_process
                    .as_ref()
                    .is_some_and(|s| s.phase == ActivationProcessPhase::ReadyForState)
            },
        },
        Step {
            name: "handing-off-state",
            version: 23,
            view_schema: 15,
            start: A::HandoffActivationState,
            observe: A::ObserveActivationState,
            completed: |v| {
                v.activation_state
                    .as_ref()
                    .is_some_and(|s| s.phase == ActivationStatePhase::StateOwned)
            },
        },
        Step {
            name: "activating-journal-writer",
            version: 24,
            view_schema: 16,
            start: A::ActivateJournalWriter,
            observe: A::ObserveJournalWriter,
            completed: |v| {
                v.activation_writer
                    .as_ref()
                    .is_some_and(|s| s.phase == ActivationWriterPhase::Confirmed)
            },
        },
        Step {
            name: "starting-local-service",
            version: 25,
            view_schema: 17,
            start: A::ActivateLocalService,
            observe: A::ObserveLocalService,
            completed: |v| {
                v.activation_service
                    .as_ref()
                    .is_some_and(|s| s.phase == ActivationServicePhase::Confirmed)
            },
        },
        Step {
            name: "connecting-controller",
            version: 26,
            view_schema: 18,
            start: A::ConnectActivationController,
            observe: A::ObserveActivationController,
            completed: |v| {
                v.activation_controller
                    .as_ref()
                    .is_some_and(|s| s.phase == ActivationControllerPhase::Observed)
            },
        },
        Step {
            name: "entering-resident-lifetime",
            version: 27,
            view_schema: 19,
            start: A::EnterActivationLifetime,
            observe: A::ObserveActivationLifetime,
            completed: |v| {
                v.activation_lifetime.as_ref().is_some_and(|s| {
                    s.phase == ActivationLifetimePhase::Observed
                        && s.original_custody_held == Some(true)
                })
            },
        },
        Step {
            name: "confirming-resident-connection",
            version: 28,
            view_schema: 20,
            start: A::ObserveResidentConnection,
            observe: A::ObserveResidentConnection,
            completed: |v| {
                v.activation_resident.as_ref().is_some_and(|s| {
                    s.phase == ActivationResidentPhase::Observed
                        && s.original_custody_held == Some(true)
                        && s.process_alive == Some(true)
                })
            },
        },
        Step {
            name: "finalizing-update",
            version: 29,
            view_schema: 21,
            start: A::FinalizeActivation,
            observe: A::ObserveActivationFinalization,
            completed: |v| {
                v.update.phase == UpdatePhase::Committed
                    && v.activation_finalization.as_ref().is_some_and(|s| {
                        s.phase == ActivationFinalizationPhase::Confirmed
                            && s.verification_pins_retired == Some(true)
                            && s.original_custody_held == Some(true)
                    })
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    #[test]
    fn held_activation_replies_cover_slow_driver_and_view_without_extending_dispatch() {
        use SupervisorAction::*;
        for action in [
            ObserveActivationLifetime,
            ObserveResidentConnection,
            FinalizeActivation,
            ObserveActivationFinalization,
        ] {
            assert_eq!(activation_reply_timeout(action), Duration::from_secs(300));
        }
        for action in [
            EnterActivationLifetime,
            ObserveActivationController,
            Handoff,
        ] {
            assert_eq!(activation_reply_timeout(action), ipc::CONTROL_TIMEOUT);
        }
    }

    struct Control {
        replies: VecDeque<Result<Observation>>,
        calls: Vec<(u16, SupervisorAction)>,
    }
    impl StepControl for Control {
        async fn call(&mut self, version: u16, action: SupervisorAction) -> Result<Observation> {
            self.calls.push((version, action));
            self.replies.pop_front().expect("Unexpected command/replay")
        }
    }
    // Serialized data only: this fixture creates no native custody or permit.
    fn ready() -> Box<UpdatePreparationView> {
        Box::new(serde_json::from_value(serde_json::json!({
            "schemaVersion":11,"observedAtMs":1,"sourceAppliedFiles":0,
            "driverActive":false,"driverError":null,
            "compatibleDrain":{"phase":"quiesced"},
            "update":{"updateId":"ab234567-89ab-4cde-8f01-23456789abcd","revision":2,
                "phase":"quiesced","acceptedAtMs":1,"updatedAtMs":1,
                "request":{"contractVersion":1,"idempotencyKey":"fixture",
                    "source":{"archiveName":"fixture.zip","archiveSha256":"a".repeat(64),
                        "manifestSha256":"b".repeat(64),"sourceCommit":"c".repeat(40)},
                    "expected":{"installationId":"ab234567-89ab-4cde-8f01-23456789abcd",
                        "scopeSha256":"d".repeat(64),"workerBuildId":"fixture",
                        "workerConfigSha256":"e".repeat(64),"baselineManifestSha256":"f".repeat(64)}}}
        })).unwrap())
    }
    fn request(command: CoordinatorCommand) -> CoordinatorRequest {
        CoordinatorRequest {
            coordinator_control_version: 1,
            update_id: "ab234567-89ab-4cde-8f01-23456789abcd".into(),
            launch_id: "bb234567-89ab-4cde-8f01-23456789abcd".into(),
            request_id: "cb234567-89ab-4cde-8f01-23456789abcd".into(),
            expected_revision: 2,
            token: "a".repeat(64),
            command,
        }
    }
    #[test]
    fn late_replies_fit_the_frame_and_keep_only_the_current_coordinator_predicate() {
        use serde_json::{json, to_value, to_vec};
        let pid = std::process::id();
        let other_pid = pid.wrapping_add(1);
        for step in steps()
            .into_iter()
            .filter(|s| (26..=29).contains(&s.version))
        {
            let mut root = to_value(ready()).unwrap();
            root["schemaVersion"] = json!(step.view_schema);
            root["update"]["phase"] = json!(if step.version == 29 {
                "committed"
            } else {
                "awaiting_controller"
            });
            // Synthetic cumulative evidence over the frame bound. Only the
            // full reply to an independent reader needs this diagnostic data.
            root["activationController"] = json!({"phase":"observed","reason":"connected"});
            if step.version >= 27 {
                root["activationLifetime"] = json!({"phase":"observed","originalCustodyHeld":true});
            }
            if step.version >= 28 {
                root["activationResident"] =
                    json!({"phase":"observed","originalCustodyHeld":true,"processAlive":true});
            }
            if step.version == 29 {
                root["activationFinalization"] = json!({"phase":"confirmed","originalCustodyHeld":true,
                    "verificationPinsRetired":true,"stdoutTail":"","stderrTail":""});
            }
            root["activationService"] = json!({"phase":"confirmed","reason":"x".repeat(64 * 1024)});
            let view: UpdatePreparationView = serde_json::from_value(root).unwrap();
            assert!((step.completed)(&view));
            let mut reply = SupervisorResponse {
                contract_version: step.version,
                launch_id: "ab234567-89ab-4cde-8f01-23456789abcd".into(),
                record: None,
                preparation: Some(view),
                worker_control: None,
                error: None,
            };
            let full = to_vec(&reply).unwrap();
            assert!(full.len() > 64 * 1024);
            compact_activation_reply(&mut reply, other_pid);
            assert_eq!(to_vec(&reply).unwrap(), full);
            compact_activation_reply(&mut reply, pid);
            let wire = to_vec(&reply).unwrap();
            assert!(wire.len() < 4096, "v{}: {} bytes", step.version, wire.len());
            let reply: SupervisorResponse = serde_json::from_slice(&wire).unwrap();
            let view = reply.preparation.unwrap();
            assert_eq!(view.schema_version, step.view_schema);
            assert!(view.activation_service.is_none() && (step.completed)(&view));
        }
    }
    #[test]
    fn desktop_failure_after_preparation_can_abort_without_interleaving_a_running_continuation() {
        assert!(abort_allowed(CoordinatorPhase::Prepared, false));
        assert!(abort_allowed(CoordinatorPhase::Prepared, true));
        assert!(!abort_allowed(CoordinatorPhase::Indeterminate, false));
        assert!(abort_allowed(CoordinatorPhase::Indeterminate, true));
        for phase in [
            CoordinatorPhase::Historical,
            CoordinatorPhase::Running,
            CoordinatorPhase::Completed,
        ] {
            assert!(!abort_allowed(phase, true));
        }
    }
    #[test]
    fn preparation_can_continue_once_only_after_original_prepared_result() {
        let prepare = request(CoordinatorCommand::PrepareCandidate {
            reason: "update".into(),
        });
        let bound = (prepare.request_id.clone(), "update".into());
        let continue_ = request(CoordinatorCommand::Continue {
            reason: "update".into(),
        });
        for phase in [CoordinatorPhase::Running, CoordinatorPhase::Indeterminate] {
            assert!(decision(Some(&bound), true, false, phase, &prepare).unwrap());
            assert!(decision(Some(&bound), true, false, phase, &continue_).is_err());
        }
        assert!(!decision(
            Some(&bound),
            true,
            false,
            CoordinatorPhase::Prepared,
            &continue_
        )
        .unwrap());
        // Every exact duplicate remains observation after continuation starts.
        for phase in [
            CoordinatorPhase::Running,
            CoordinatorPhase::Indeterminate,
            CoordinatorPhase::Completed,
        ] {
            assert!(decision(Some(&bound), true, true, phase, &continue_).unwrap());
            assert!(decision(Some(&bound), true, true, phase, &prepare).unwrap());
        }
        let different = request(CoordinatorCommand::Continue {
            reason: "another".into(),
        });
        assert!(decision(
            Some(&bound),
            true,
            false,
            CoordinatorPhase::Prepared,
            &different
        )
        .is_err());
        let mut other = continue_.clone();
        other.request_id = uuid::Uuid::new_v4().to_string();
        assert!(decision(
            Some(&bound),
            true,
            false,
            CoordinatorPhase::Prepared,
            &other
        )
        .is_err());
        // Direct continuation cannot later switch back to preparation.
        assert!(decision(
            Some(&bound),
            false,
            true,
            CoordinatorPhase::Completed,
            &prepare
        )
        .is_err());
    }
    #[test]
    fn automatic_preparation_stops_before_desktop_drain_or_replacement() {
        let steps = preparation_steps();
        assert_eq!(
            steps.iter().map(|s| s.start).collect::<Vec<_>>(),
            vec![
                SupervisorAction::CaptureRuntimeBaseline,
                SupervisorAction::ArchiveRuntimePreimages,
                SupervisorAction::PrepareSource,
                SupervisorAction::BuildCandidate,
                SupervisorAction::VerifyCandidateArtifacts,
                SupervisorAction::ValidateCandidateHealth,
                SupervisorAction::CaptureCandidateSupport,
            ]
        );
        assert!(steps.iter().all(|s| readonly(s.observe)));
        let mut view = ready();
        view.update.phase = UpdatePhase::CandidateVerified;
        let step = steps.last().unwrap();
        assert!(!(step.completed)(&view));
        view.candidate_support = Some(CandidateSupportView {
            phase: CandidateSupportViewPhase::Checked,
            cleanup_verified: true,
            assessment: Some(UpdaterCompatibilityAssessment {
                schema_version: 1,
                policy: UpdaterCompatibilityPolicy::SameSchemaInstallV1,
                expected_updater_journal_schema: 27,
                blockers: vec![],
            }),
            revision: None,
            attempt_id: None,
            command: None,
            process: None,
            report: None,
            reason: None,
        });
        assert!((step.completed)(&view));
        view.candidate_support
            .as_mut()
            .unwrap()
            .assessment
            .as_mut()
            .unwrap()
            .blockers
            .push(UpdaterCompatibilityBlocker::ValidationExecutor {});
        assert!(!(step.completed)(&view));
        view.candidate_support
            .as_mut()
            .unwrap()
            .assessment
            .as_mut()
            .unwrap()
            .blockers
            .clear();
        view.candidate_support.as_mut().unwrap().cleanup_verified = false;
        assert!(!(step.completed)(&view));
    }
    #[tokio::test]
    async fn compiler_dispatch_is_once_and_readonly_projection_uses_legacy_v2() {
        let mut active = ready();
        active.schema_version = 1;
        active.driver_active = true;
        let mut stopped = active.clone();
        stopped.driver_active = false;
        stopped.driver_error = Some("compiler failed; retain original attempt".into());
        let mut control = Control {
            calls: vec![],
            replies: VecDeque::from([
                Ok(Observation::Unconfirmed("lost dispatch".into())),
                Ok(Observation::View(Some(active))),
                Ok(Observation::View(Some(stopped))),
            ]),
        };
        assert!(drive_step(&preparation_steps().remove(3), &mut control)
            .await
            .is_err());
        assert_eq!(
            control.calls,
            vec![
                (3, SupervisorAction::BuildCandidate),
                (2, SupervisorAction::ObservePreparation),
                (2, SupervisorAction::ObservePreparation)
            ]
        );
    }
    #[tokio::test]
    async fn lost_backup_ack_only_observes_the_original_attempt_until_verified() {
        use crate::state_backup::{
            tests::{cleanup, report, running},
            view,
        };
        use SupervisorAction::{BackupWorkerState, ObserveStateBackup};
        let step = steps()
            .into_iter()
            .find(|step| step.start == BackupWorkerState)
            .unwrap();
        let run = running();
        let mut active = ready();
        active.schema_version = 7;
        active.update.update_id = run.intent.update_id().into();
        active.driver_active = true;
        active.candidate_state_backup = Some(view(Some(&run), true, false));
        let clean = run.finished(cleanup(&run), 406).unwrap();
        let verified = clean.verify(report(&clean), 410).unwrap();
        let mut done = active.clone();
        done.driver_active = false;
        done.candidate_state_backup = Some(view(Some(&verified), false, false));
        let mut control = Control {
            replies: VecDeque::from([
                Ok(Observation::Unconfirmed("lost backup ACK".into())),
                Ok(Observation::View(Some(active))),
                Ok(Observation::Unconfirmed("lost observation".into())),
                Ok(Observation::View(Some(done))),
            ]),
            calls: vec![],
        };
        drive_step(&step, &mut control).await.unwrap();
        assert_eq!(control.calls[0], (15, BackupWorkerState));
        assert_eq!(control.calls[1..], [(15, ObserveStateBackup); 3]);
        assert!(control.replies.is_empty());
    }
    #[tokio::test]
    async fn lost_dispatch_ack_and_lost_observations_never_repeat_the_mutation() {
        let mut control = Control {
            replies: VecDeque::from([
                Ok(Observation::Unconfirmed("lost dispatch".into())),
                Ok(Observation::View(None)),
                Ok(Observation::Unconfirmed("lost observation".into())),
                Ok(Observation::View(Some(ready()))),
            ]),
            calls: vec![],
        };
        drive_step(&steps().remove(0), &mut control).await.unwrap();
        assert_eq!(
            control.calls,
            vec![
                (19, SupervisorAction::DrainCompatibleCandidate),
                (19, SupervisorAction::ObserveCompatibleDrain),
                (19, SupervisorAction::ObserveCompatibleDrain),
                (19, SupervisorAction::ObserveCompatibleDrain),
            ]
        );
        assert!(control.replies.is_empty());
    }
    #[tokio::test]
    async fn repeated_missing_observations_stop_without_replaying_dispatch() {
        use SupervisorAction::{EnterActivationLifetime, ObserveActivationLifetime};
        let step = steps()
            .into_iter()
            .find(|stage| stage.start == EnterActivationLifetime)
            .unwrap();
        let mut control = Control {
            replies: VecDeque::from([
                Ok(Observation::View(None)),
                Ok(Observation::Unconfirmed("temporary interruption".into())),
                Ok(Observation::Unconfirmed("temporary interruption".into())),
                Ok(Observation::View(None)),
                Ok(Observation::Unconfirmed("early EOF".into())),
                Ok(Observation::Unconfirmed("early EOF".into())),
                Ok(Observation::Unconfirmed("early EOF".into())),
            ]),
            calls: vec![],
        };
        let failure = drive_step(&step, &mut control).await.unwrap_err();
        assert!(failure.contains("entering-resident-lifetime"));
        assert!(failure.contains("3 consecutive times: early EOF"));
        assert_eq!(control.calls[0], (27, EnterActivationLifetime));
        assert_eq!(control.calls[1..], [(27, ObserveActivationLifetime); 6]);
        assert!(control.replies.is_empty());
    }
    #[tokio::test]
    async fn unconfirmed_resident_preserves_the_actual_reason_without_replay() {
        let step = steps()
            .into_iter()
            .find(|stage| stage.start == SupervisorAction::ObserveResidentConnection)
            .unwrap();
        let reason = "Resident readonly observation timed out; no startup grant renewed";
        let mut view = ready();
        view.schema_version = 20;
        view.activation_resident = Some(ActivationResidentView {
            phase: ActivationResidentPhase::Unconfirmed,
            lifetime_command_id: None,
            resident_process: None,
            process_alive: Some(true),
            original_custody_held: Some(true),
            observation: None,
            reason: Some(reason.into()),
        });
        let mut control = Control {
            replies: VecDeque::from([Ok(Observation::View(Some(view)))]),
            calls: vec![],
        };
        let failure = drive_step(&step, &mut control).await.unwrap_err();
        assert!(failure.contains(reason), "{failure}");
        assert!(failure.contains("no replay"), "{failure}");
        assert_eq!(
            control.calls,
            vec![(28, SupervisorAction::ObserveResidentConnection)]
        );
        assert!(control.replies.is_empty());
    }
    #[tokio::test]
    async fn wrong_contract_and_confirmed_looking_failure_cannot_advance_or_replay() {
        for mode in 0..3 {
            let mut view = ready();
            let response = match mode {
                0 => {
                    view.schema_version += 1;
                    Ok(Observation::View(Some(view)))
                }
                1 => {
                    view.driver_error = Some("original late verification failed".into());
                    Ok(Observation::View(Some(view)))
                }
                _ => Err("Original actor rejected admission".into()),
            };
            let mut control = Control {
                replies: VecDeque::from([response]),
                calls: vec![],
            };
            assert!(drive_step(&steps().remove(0), &mut control).await.is_err());
            assert_eq!(
                control.calls,
                vec![(19, SupervisorAction::DrainCompatibleCandidate)]
            );
        }
    }
    #[tokio::test]
    async fn active_driver_is_observed_to_completion_without_refreshing_its_attempt() {
        let mut active = ready();
        active.driver_active = true;
        active.driver_error = Some("earlier observation unavailable".into());
        let mut control = Control {
            replies: VecDeque::from([
                Ok(Observation::View(Some(active))),
                Ok(Observation::View(Some(ready()))),
            ]),
            calls: vec![],
        };
        drive_step(&steps().remove(0), &mut control).await.unwrap();
        assert_eq!(
            control.calls,
            vec![
                (19, SupervisorAction::DrainCompatibleCandidate),
                (19, SupervisorAction::ObserveCompatibleDrain)
            ]
        );
    }
    #[test]
    fn original_continuation_keeps_the_production_drain_and_never_starts_legacy_v13() {
        let stages = steps();
        assert_eq!(
            stages.first().unwrap().start,
            SupervisorAction::DrainCompatibleCandidate
        );
        assert!(stages
            .iter()
            .all(|s| s.start != SupervisorAction::DrainCandidate && readonly(s.observe)));
        assert_eq!(
            stages.last().unwrap().start,
            SupervisorAction::FinalizeActivation
        );
        assert!(!readonly(SupervisorAction::WorkerControl));
        assert!(!readonly(SupervisorAction::Stop));
        assert!(!readonly(SupervisorAction::Handoff));
    }
}
