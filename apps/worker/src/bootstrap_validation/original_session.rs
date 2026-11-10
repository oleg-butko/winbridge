//! SDK25-only resident native fixture. No public route, SQL reader or custody
//! reconstruction. Metadata/barriers request observations; original objects grant them.
use super::*;
use winbridge_protocol::update::{KeeperBridgeClosingV2Subject, KeeperLaunchPhase};
use winbridge_update::bootstrap::{ForwardReentryUpdater, ForwardUpdater};

const ENV: &str = "WINBRIDGE_ORIGINAL_SESSION_VALIDATE";
#[path = "original_session/input.rs"]
mod input;
use input::{FirstMode, Input, ReentryMode};
#[path = "original_session/dispatch.rs"]
mod dispatch;
#[path = "original_session/publication.rs"]
mod publication;

fn publish_original(path: &Path, value: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    winbridge_platform::require_safe_path(path).map_err(|error| error.to_string())?;
    if path.try_exists().map_err(|error| error.to_string())? {
        if winbridge_workspace_sync::read_bounded(path, 262144)? == bytes {
            return Ok(());
        }
        return Err("Existing original-session evidence differs; preserve it".into());
    }
    publication::publish_new(path, &bytes).map_err(|error| error.to_string())
}

#[derive(Clone, Copy, Default, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Step {
    #[default]
    Waiting,
    BindV1,
    StartV1,
    ObserveStartV1,
    WaitGuardianV1,
    ParkV1,
    AuthorizeV1,
    WaitAdmissionV1,
    AbortV1,
    ObserveAbortV1,
    PrepareCleanupV1,
    ObservePreparationV1,
    ConfirmCleanupV1,
    ObserveCleanupV1,
    ClosingV1,
    PrepareV2,
    StartV2,
    ObserveStartV2,
    WaitGuardianV2,
    WaitPreSqlReceiverV2,
    AuthorizeV2,
    WaitSqlFailureSignal,
    AbortV2,
    ObserveAbortV2,
    PrepareCleanupV2,
    ObservePreparationV2,
    ConfirmCleanupV2,
    ClosingV2,
    PreparePreSqlV2,
    ObservePreSqlPreparationV2,
    ConfirmPreSqlV2,
    ClosingPreSqlV2,
    Complete,
    Blocked,
}

#[derive(Default)]
pub(super) struct Driver {
    step: Step,
    input: Option<Input>,
    path: Option<PathBuf>,
    input_sha256: Option<String>,
    v1: Option<Box<crate::WorkerUpdateBridge>>,
    v2: Option<Box<crate::WorkerReentrySession>>,
    phases: Vec<serde_json::Value>,
    error: Option<String>,
    consumed: bool,
    report_written: bool,
    published_phase_count: Option<usize>,
}
impl Driver {
    pub(super) fn owns_worker(&self) -> bool {
        self.path.is_some()
    }
    pub(super) async fn poll(&mut self, worker: &Arc<Worker>) {
        if self.report_written || worker.activation_read_only() {
            return;
        }
        if !self.consumed {
            let Some(path) = std::env::var_os(ENV).map(PathBuf::from) else {
                return;
            };
            if !path.with_extension("ready").is_file() {
                return;
            }
            self.consumed = true;
            if let Err(error) = self.begin(worker, path) {
                let bounded: String = error.chars().take(2000).collect();
                eprintln!("Original session fixture begin rejected: {bounded}; SAME attempt retained, no retry");
                self.error = Some(bounded);
                self.step = Step::Blocked;
            }
        }
        if self.step == Step::Waiting {
            return;
        }
        // A recognized target keeps its SAME owners on Blocked, but publishes
        // one bounded phase so the parent can terminate its owned test promptly.
        if !matches!(self.step, Step::Complete | Step::Blocked) {
            let before = self.step;
            let started = Instant::now();
            let mut outcome = "responded";
            match self.advance(worker).await {
                Ok(()) => {
                    self.error = None;
                }
                Err(error) => {
                    outcome = "unconfirmed";
                    self.error = Some(error.chars().take(2000).collect());
                    // Only observations may continue after a lost result. A
                    // partial capture/preparation/authorization is never retried.
                    if !matches!(
                        self.step,
                        Step::ObserveStartV1
                            | Step::ObserveStartV2
                            | Step::ObserveAbortV1
                            | Step::ObserveAbortV2
                            | Step::ObserveCleanupV1
                            | Step::ObservePreparationV1
                            | Step::ObservePreparationV2
                            | Step::ClosingV1
                            | Step::ClosingV2
                            | Step::ObservePreSqlPreparationV2
                            | Step::ClosingPreSqlV2
                    ) {
                        self.step = Step::Blocked;
                    }
                    eprintln!(
                        "Original session fixture {:?}: {:?}; SAME owners retained",
                        self.step, self.error
                    );
                }
            }
            if self.step != before {
                self.phases
                    .push(serde_json::json!({"step":before,"next":self.step,
                    "elapsedMs":started.elapsed().as_millis(),"outcome":outcome}));
            }
        }
        // One immutable output per transition. The parent observes the selected
        // child's diagnostic barrier before requesting its original abort.
        if let Some(path) = self
            .path
            .as_ref()
            .filter(|_| self.published_phase_count != Some(self.phases.len()))
        {
            let file = path.with_extension(format!("phase-{:02}.json", self.phases.len()));
            let result = publish_original(
                &file,
                &serde_json::json!({"kind":"original_session_phase",
                "step":self.step,"phases":self.phases,"error":self.error,"discoveryStubbed":true,
                "v1":self.v1.as_ref().map(|a|a.diagnostics()),"v2":self.v2.as_ref().map(|a|a.diagnostics()),
                "publicInstallEnabled":false,"fullWorkflowProved":false}),
            );
            if let Err(error) = result {
                self.error = Some(error);
                self.step = Step::Blocked;
                return;
            }
            self.published_phase_count = Some(self.phases.len());
        }
        if self.step == Step::Complete {
            if let Err(error) = self.report(worker) {
                self.error = Some(error);
            }
        }
    }

    fn begin(&mut self, worker: &Arc<Worker>, path: PathBuf) -> Result<()> {
        let build = crate::build_identity();
        if winbridge_update::journal::UPDATE_SCHEMA_VERSION != 25
            || build.source_dirty
            || build.source_manifest_sha256.is_none()
        {
            return Err("Original-session fixture requires clean SDK25 validation worker".into());
        }
        project_path(worker, &path)?;
        project_path(worker, &path.with_extension("ready"))?;
        let bytes = winbridge_workspace_sync::read_bounded(&path, 65536)?;
        let sha = winbridge_update::sha256(&bytes);
        if winbridge_workspace_sync::read_bounded(&path.with_extension("ready"), 128)?
            != sha.as_bytes()
        {
            return Err("Original-session trigger SHA changed".into());
        }
        let input: Input = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let actual = winbridge_platform::infrastructure::stamp(std::process::id())
            .map_err(|e| e.to_string())?;
        if input.worker != actual || input.generation != worker.generation {
            return Ok(());
        }
        input.validate()?;
        // Inherited legacy metadata may target an already retired worker B.
        // Never allow both selectors for this actual worker/generation C.
        self.path = Some(path.clone());
        self.input_sha256 = Some(sha.clone());
        if let Some(legacy) = std::env::var_os(super::ENV)
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
        {
            if legacy
                .with_extension("ready")
                .try_exists()
                .map_err(|e| e.to_string())?
            {
                project_path(worker, &legacy)?;
                project_path(worker, &legacy.with_extension("ready"))?;
                let bytes = winbridge_workspace_sync::read_bounded(&legacy, 65536)?;
                if winbridge_workspace_sync::read_bounded(&legacy.with_extension("ready"), 128)?
                    != winbridge_update::sha256(&bytes).as_bytes()
                {
                    return Err("Legacy fixture target SHA changed".into());
                }
                if dispatch::conflicts(&actual, &worker.generation, &bytes)? {
                    return Err("Both fixture selectors target this SAME worker/generation".into());
                }
            }
        }
        let project = worker
            .config
            .projects
            .iter()
            .find(|p| p.id == input.project_id)
            .ok_or("Fixture project missing")?;
        let image = project.workspace_root.join(&input.image);
        project_path(worker, &image)?;
        let fresh = ForwardUpdater::from_managed_build(
            &project.workspace_root,
            &image,
            &input.first_request.source,
        )?;
        let session = worker.original_updater_session(&input.first_request)?;
        self.path = Some(path);
        self.input_sha256 = Some(sha);
        self.input = Some(input);
        match worker.prepare_bridge_from_original_session(session, fresh) {
            Ok(original) => self.v1 = Some(original),
            Err(failure) => {
                let reason = failure.reason().to_owned();
                self.v1 = failure.into_original();
                return Err(reason);
            }
        }
        self.step = Step::BindV1;
        Ok(())
    }

    async fn advance(&mut self, worker: &Arc<Worker>) -> Result<()> {
        match self.step {
            Step::BindV1 => {
                self.v1.as_mut().unwrap().bind_original_keeper().await?;
                self.step = Step::StartV1;
            }
            Step::StartV1 => {
                self.step = Step::ObserveStartV1; // before the first possible Start await
                self.v1.as_mut().unwrap().send_start().await?;
            }
            Step::ObserveStartV1 => {
                if self.v1.as_mut().unwrap().observe_launch().await?.phase
                    == KeeperLaunchPhase::Created
                {
                    self.step = Step::WaitGuardianV1;
                }
            }
            Step::WaitGuardianV1 => {
                if self.barrier(worker, "v1-child-pinned.ready")? {
                    self.step = match self.input.as_ref().unwrap().first_mode {
                        FirstMode::NoSqlAttempt => Step::ParkV1,
                        FirstMode::AdmittedBeforeSource => Step::AuthorizeV1,
                    };
                }
            }
            Step::ParkV1 => {
                self.v1
                    .as_mut()
                    .unwrap()
                    .park_original_authorization_for_fixture()
                    .await?;
                self.step = Step::AbortV1;
            }
            Step::AuthorizeV1 => {
                // Before the first grant write/await: never accept a replacement
                // authorization after uncertainty. The parent observes actual SQL.
                self.step = Step::WaitAdmissionV1;
                self.v1
                    .as_mut()
                    .unwrap()
                    .accept_original_worker_authorization()
                    .await?;
            }
            Step::WaitAdmissionV1 => {
                if self.barrier(worker, "v1-admitted.ready")? {
                    self.step = Step::AbortV1;
                }
            }
            Step::AbortV1 => {
                self.step = Step::ObserveAbortV1;
                self.v1.as_mut().unwrap().request_abort().await?;
            }
            Step::ObserveAbortV1 => {
                self.v1.as_mut().unwrap().observe_abort().await?;
                self.step = Step::PrepareCleanupV1;
            }
            Step::PrepareCleanupV1 => {
                self.step = Step::ObservePreparationV1; // BEFORE the Prepare IPC await
                self.v1.as_mut().unwrap().prepare_abort_cleanup().await?;
            }
            Step::ObservePreparationV1 => {
                let first = self.v1.as_mut().unwrap();
                first.observe_abort_cleanup().await?;
                if matches!(
                    first.cleanup_observation(),
                    Some(UpdaterBridgeAbortResult::CleanupPrepared { .. })
                ) {
                    self.step = Step::ConfirmCleanupV1;
                }
            }
            Step::ConfirmCleanupV1 => {
                self.step = Step::ObserveCleanupV1;
                self.v1
                    .as_mut()
                    .unwrap()
                    .drive_abort_worker_confirmation()
                    .await?;
            }
            Step::ObserveCleanupV1 => {
                let first = self.v1.as_mut().unwrap();
                // Confirm may already have completed and the child exited
                // before its reply was validated. Observe the SAME keeper's
                // closing witness, never poll/reconfirm through the dead child.
                first.observe_abort_closing().await?;
                if first.original_closing_witness().is_ok() {
                    self.step = Step::ClosingV1;
                }
            }
            Step::ClosingV1 => {
                let first = self.v1.as_mut().unwrap();
                first.observe_abort_closing().await?;
                if let Ok(witness) = first.original_closing_witness() {
                    witness.require_current()?;
                    if witness.input().keeper_owner_epoch != 5
                        || !self
                            .input
                            .as_ref()
                            .unwrap()
                            .first_mode
                            .matches_first_subject(
                                &witness.observation().report.subject,
                                &witness.observation().report.original_owner_id,
                            )
                    {
                        return Err(
                            "First child closing does not match its explicit keeper5 scenario"
                                .into(),
                        );
                    }
                    self.step = Step::PrepareV2;
                }
            }
            Step::PrepareV2 => {
                let input = self.input.as_ref().unwrap();
                if self.v2.is_none() {
                    match self
                        .v1
                        .take()
                        .unwrap()
                        .into_reentry_session(input.reentry_request.clone())
                    {
                        Ok(original) => self.v2 = Some(original),
                        Err(failure) => {
                            let reason = failure.reason().to_owned();
                            self.v1 = failure.into_original();
                            return Err(reason);
                        }
                    }
                }
                let project = worker
                    .config
                    .projects
                    .iter()
                    .find(|p| p.id == input.project_id)
                    .ok_or("Fixture project disappeared")?;
                let fresh = ForwardReentryUpdater::from_managed_build(
                    &project.workspace_root,
                    &project.workspace_root.join(&input.image),
                    &input.reentry_request.source,
                )?;
                let second = self.v2.as_mut().unwrap();
                second.prepare_files(fresh)?;
                second.bind_input()?;
                self.step = Step::StartV2;
            }
            Step::StartV2 => {
                self.step = Step::ObserveStartV2;
                self.v2.as_mut().unwrap().send_start().await?;
            }
            Step::ObserveStartV2 => {
                if self
                    .v2
                    .as_mut()
                    .unwrap()
                    .observe_start()
                    .await?
                    .launch
                    .phase
                    == KeeperLaunchPhase::Created
                {
                    self.step = Step::WaitGuardianV2;
                }
            }
            Step::WaitGuardianV2 => {
                if self.barrier(worker, "v2-child-pinned.ready")? {
                    self.step = match self.input.as_ref().unwrap().reentry_mode {
                        ReentryMode::OpeningConflict => Step::AuthorizeV2,
                        ReentryMode::PreSqlAbort => Step::WaitPreSqlReceiverV2,
                    };
                }
            }
            Step::WaitPreSqlReceiverV2 => {
                // Deliberately leave the original worker authorization unread.
                // The child must have attested creation and bound its receivers
                // before the one abort request can be issued.
                if self.barrier(worker, "v2-pre-sql-receiver.ready")? {
                    self.step = Step::AbortV2;
                }
            }
            Step::AuthorizeV2 => {
                self.v2
                    .as_mut()
                    .unwrap()
                    .accept_original_worker_authorization()
                    .await?;
                self.step = Step::WaitSqlFailureSignal;
            }
            Step::WaitSqlFailureSignal => {
                if self.barrier(worker, "v2-abort.ready")? {
                    self.step = Step::AbortV2;
                }
            }
            Step::AbortV2 => {
                self.step = Step::ObserveAbortV2;
                self.v2.as_mut().unwrap().request_abort().await?;
            }
            Step::ObserveAbortV2 => {
                self.v2.as_mut().unwrap().observe_abort().await?;
                self.step = match self.input.as_ref().unwrap().reentry_mode {
                    ReentryMode::OpeningConflict => Step::PrepareCleanupV2,
                    ReentryMode::PreSqlAbort => Step::PreparePreSqlV2,
                };
            }
            Step::PrepareCleanupV2 => {
                self.step = Step::ObservePreparationV2; // preserve SAME client after a lost Prepare reply
                self.v2.as_mut().unwrap().prepare_opening_cleanup().await?;
            }
            Step::ObservePreparationV2 => {
                // The retained client's subsequent calls send Observe, never a
                // second Prepare; success requires a validated actual challenge.
                self.v2.as_mut().unwrap().prepare_opening_cleanup().await?;
                self.step = Step::ConfirmCleanupV2;
            }
            Step::ConfirmCleanupV2 => {
                self.step = Step::ClosingV2;
                self.v2
                    .as_mut()
                    .unwrap()
                    .drive_opening_worker_confirmation()
                    .await?;
            }
            Step::ClosingV2 => {
                let second = self.v2.as_mut().unwrap();
                second.observe_opening_closing().await?;
                if let Some(observation) = second
                    .opening_closing_observation()
                    .filter(|o| o.normal_exit_observed)
                {
                    let KeeperBridgeClosingV2Subject::OpenedWithoutAdmission { opening, .. } =
                        &observation.report.subject
                    else {
                        return Err("V2 closing has no actual opening receipt".into());
                    };
                    if !self
                        .input
                        .as_ref()
                        .unwrap()
                        .first_mode
                        .matches_opening(opening)
                    {
                        return Err(
                            "V2 did not prove the exact original scenario owner/schema transition"
                                .into(),
                        );
                    }
                    self.step = Step::Complete;
                }
            }
            Step::PreparePreSqlV2 => {
                self.step = Step::ObservePreSqlPreparationV2;
                self.v2.as_mut().unwrap().prepare_pre_sql_cleanup().await?;
            }
            Step::ObservePreSqlPreparationV2 => {
                self.v2.as_mut().unwrap().prepare_pre_sql_cleanup().await?;
                self.step = Step::ConfirmPreSqlV2;
            }
            Step::ConfirmPreSqlV2 => {
                self.step = Step::ClosingPreSqlV2;
                self.v2
                    .as_mut()
                    .unwrap()
                    .drive_pre_sql_worker_confirmation()
                    .await?;
            }
            Step::ClosingPreSqlV2 => {
                let second = self.v2.as_mut().unwrap();
                second.observe_pre_sql_closing().await?;
                if let Some(observation) = second
                    .pre_sql_closing_observation()
                    .filter(|observation| observation.normal_exit_observed)
                {
                    if !matches!(
                        observation.report.subject,
                        KeeperBridgeClosingV2Subject::NoOwnerWrite {
                            sql_attempted: false,
                            ..
                        }
                    ) {
                        return Err("V2 closing did not confirm the original no-SQL result".into());
                    }
                    self.step = Step::Complete;
                }
            }
            Step::Waiting | Step::Complete | Step::Blocked => {}
        }
        Ok(())
    }

    fn barrier(&self, worker: &Worker, extension: &str) -> Result<bool> {
        let path = self.path.as_ref().unwrap().with_extension(extension);
        if !path.try_exists().map_err(|e| e.to_string())? {
            return Ok(false);
        }
        project_path(worker, &path)?;
        if winbridge_workspace_sync::read_bounded(&path, 128)?
            != self.input_sha256.as_ref().unwrap().as_bytes()
        {
            return Err("Parent observation barrier differs from original trigger".into());
        }
        Ok(true)
    }

    fn report(&mut self, worker: &Worker) -> Result<()> {
        let path = self.path.as_ref().unwrap();
        let mut value = serde_json::json!({"schemaVersion":1,"kind":"winbridge_original_session_validation",
            "passed":true,"firstMode":self.input.as_ref().unwrap().first_mode,"worker":winbridge_platform::infrastructure::stamp(std::process::id()).map_err(|e|e.to_string())?,
            "generation":worker.generation,"build":crate::build_identity(),"triggerSha256":self.input_sha256,
            "phases":self.phases,"v2":self.v2.as_ref().unwrap().diagnostics(),"sameOriginalSession":true,
            "discoveryStubbed":true,"fullWorkflowProved":false,"publicInstallEnabled":false,"windowsOpened":false});
        self.input
            .as_ref()
            .unwrap()
            .reentry_mode
            .add_to_record(&mut value)?;
        let result = path.with_extension("result.json");
        publish_original(&result, &value)?;
        let sha =
            winbridge_update::sha256(&winbridge_workspace_sync::read_bounded(&result, 262144)?);
        publish_original(
            &path.with_extension("result.ready.json"),
            &serde_json::json!({"schemaVersion":1,"sha256":sha}),
        )?;
        self.report_written = true;
        Ok(())
    }
}
