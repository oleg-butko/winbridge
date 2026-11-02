//! The fixture parent acts as the user of its own queue. The updater never
//! resumes a user's pause or cancels accepted work to make cutover succeed.
use super::*;

enum Phase {
    Waiting,
    Resumed,
    Paused,
}
pub(super) struct QueueCase {
    phase: Phase,
    service: WorkerServiceActivationCommand,
    context: RequestContext,
    request: FencedRequest,
    accepted: FencedResponse,
    queued: Box<TaskRecord>,
    running: Option<Box<TaskRecord>>,
    done: Option<Box<TaskRecord>>,
    output: Option<Vec<OutputChunk>>,
    held: QueueControlResponse,
    resumed: Option<QueueControlResponse>,
    paused: Option<QueueControlResponse>,
    waiting: Option<UpdatePreparationView>,
    started: PathBuf,
    release: PathBuf,
    counter: PathBuf,
    initial_runs: Vec<String>,
}
fn change(
    rt: &tokio::runtime::Runtime,
    service: &WorkerServiceActivationCommand,
    context: &RequestContext,
    key: String,
    mode: QueueMode,
) -> QueueControlResponse {
    let q: QueueControlResponse = activation_writer::service::normal(
        rt,
        service,
        &QueueControlRequest {
            queue_control_version: 1,
            context: context.clone(),
            command: QueueControlCommand::Observe { command_id: None },
        },
    );
    assert_eq!(q.queue_control_version, 1);
    assert_eq!(q.context.as_ref(), Some(context));
    let QueueControlResult::Observed { observation, .. } = q.result else {
        panic!("Fixture user queue unavailable")
    };
    assert!(!observation.read_only);
    let result: QueueControlResponse = activation_writer::service::normal(
        rt,
        service,
        &QueueControlRequest {
            queue_control_version: 1,
            context: context.clone(),
            command: QueueControlCommand::Set {
                command_id: key,
                expected_revision: observation.revision,
                mode,
            },
        },
    );
    assert_eq!(result.queue_control_version, 1);
    assert_eq!(result.context.as_ref(), Some(context));
    let QueueControlResult::Applied { observation, .. } = &result.result else {
        panic!("Fixture user queue change rejected")
    };
    assert_eq!(observation.mode, mode);
    result
}
fn read_task(
    rt: &tokio::runtime::Runtime,
    service: &WorkerServiceActivationCommand,
    id: &str,
) -> Box<TaskRecord> {
    let LocalResponse::Task { task } = activation_writer::service::normal(
        rt,
        service,
        &LocalRequest::GetTask { task_id: id.into() },
    ) else {
        panic!("Original queued task unavailable")
    };
    task
}
fn runs(path: &Path) -> Vec<String> {
    match fs::read_to_string(path) {
        Ok(s) => s.lines().map(str::to_owned).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
        Err(e) => panic!("Fixture counter unavailable: {e}"),
    }
}
fn read_output(
    rt: &tokio::runtime::Runtime,
    service: &WorkerServiceActivationCommand,
    id: &str,
) -> Vec<OutputChunk> {
    let LocalResponse::Output { chunks } = activation_writer::service::normal(
        rt,
        service,
        &LocalRequest::ReadOutput {
            task_id: id.into(),
            after_sequence: 0,
        },
    ) else {
        panic!("Original gate output unavailable")
    };
    chunks
}
impl QueueCase {
    pub(super) fn begin(
        root: &FixtureLayout,
        sup: &Generation,
        rt: &tokio::runtime::Runtime,
        service: &WorkerServiceActivationCommand,
        context: RequestContext,
    ) -> Self {
        let held = change(
            rt,
            service,
            &context,
            sup.effect_key("main33-hold"),
            QueueMode::DispatchPaused,
        );
        write(&sup.report_path(root, "queue-held.json"), &held);
        let started_name = sup.effect_file("main33-gate-started.ready");
        let release_name = sup.effect_file("main33-gate-release.ready");
        let project = root.join("bootstrap-fixture");
        let started = project.join(&started_name);
        let release = project.join(&release_name);
        assert!(!started.try_exists().unwrap() && !release.try_exists().unwrap());
        let counter = project.join("runs.log");
        let initial_runs = runs(&counter);
        let request = FencedRequest {
            request_contract_version: 2,
            context: context.clone(),
            request: LocalRequest::Submit {
                request: TaskSubmission {
                    protocol_version: 1,
                    request_id: uuid::Uuid::new_v4().to_string(),
                    project_id: "bootstrap-fixture".into(),
                    idempotency_key: sup.effect_key("main33-queued-once"),
                    timeout_ms: 90000,
                    snapshot_id: None,
                    command: CommandSource::Direct {
                        executable: root
                            .runtime()
                            .join("winbridge-fixture.exe")
                            .to_str()
                            .unwrap()
                            .into(),
                        arguments: vec!["gate".into(), started_name, release_name],
                        working_directory: ".".into(),
                    },
                },
            },
        };
        write(
            &sup.report_path(root, "queue-request-before-submit.json"),
            &request,
        );
        let accepted: FencedResponse = activation_writer::service::normal(rt, service, &request);
        write(&sup.report_path(root, "queue-accepted.json"), &accepted);
        assert_eq!(accepted.request_contract_version, 2);
        assert_eq!(accepted.outcome, FencedReplyOutcome::Responded);
        assert_eq!(accepted.context.as_ref(), Some(&context));
        let LocalResponse::Task { task: queued } = &accepted.response else {
            panic!("Fixture task not accepted")
        };
        assert_eq!(queued.status, TaskStatus::Queued);
        assert!(queued.process_id.is_none());
        let queued = queued.clone();
        Self {
            phase: Phase::Waiting,
            service: service.clone(),
            context,
            request,
            accepted,
            queued,
            running: None,
            done: None,
            output: None,
            held,
            resumed: None,
            paused: None,
            waiting: None,
            started,
            release,
            counter,
            initial_runs,
        }
    }
    pub(super) fn observe(
        &mut self,
        root: &FixtureLayout,
        sup: &Generation,
        rt: &tokio::runtime::Runtime,
        view: &UpdatePreparationView,
    ) {
        match self.phase {
            Phase::Waiting => {
                let Some(d) = &view.candidate_drain else {
                    return;
                };
                if d.phase != CandidateDrainPhase::WaitingAccepted {
                    return;
                }
                // The selected native v13 observer already contains the live
                // sample; do not add a second IPC call for every queue poll.
                assert_eq!(view.schema_version, 5);
                let Some(o) = d.worker_observation.as_ref() else {
                    return;
                };
                assert_eq!(o.context, self.context);
                assert_eq!(o.accepted_operations, 1);
                assert_eq!(o.queue_mode, QueueMode::DispatchPaused);
                let task = read_task(rt, &self.service, &self.queued.task_id);
                assert_eq!(task.status, TaskStatus::Queued);
                assert!(task.process_id.is_none());
                assert!(!self.started.exists());
                self.waiting = Some(view.clone());
                write(&sup.report_path(root, "queue-waiting.json"), &self.waiting);
                self.resumed = Some(change(
                    rt,
                    &self.service,
                    &self.context,
                    sup.effect_key("main33-resume"),
                    QueueMode::Running,
                ));
                write(
                    &sup.report_path(root, "queue-user-resumed.json"),
                    &self.resumed,
                );
                self.phase = Phase::Resumed;
            }
            Phase::Resumed => {
                let task = read_task(rt, &self.service, &self.queued.task_id);
                assert!(
                    matches!(task.status, TaskStatus::Queued | TaskStatus::Running),
                    "Gate must not finish before explicit release"
                );
                if task.status != TaskStatus::Running || !self.started.is_file() {
                    return;
                }
                assert_eq!(
                    fs::read_to_string(&self.started).unwrap().trim(),
                    task.process_id.unwrap().to_string()
                );
                let pause = change(
                    rt,
                    &self.service,
                    &self.context,
                    sup.effect_key("main25-user-pause"),
                    QueueMode::Paused,
                );
                write(&sup.report_path(root, "seed-user-pause.json"), &pause);
                self.paused = Some(pause);
                self.running = Some(task);
                write(
                    &sup.report_path(root, "queue-running-before-release.json"),
                    &self.running,
                );
                use std::io::Write;
                let mut release = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&self.release)
                    .unwrap();
                release
                    .write_all(b"release")
                    .and_then(|_| release.sync_all())
                    .unwrap();
                self.phase = Phase::Paused;
            }
            Phase::Paused => {}
        }
    }
    pub(super) fn before_shutdown(
        &mut self,
        root: &FixtureLayout,
        sup: &Generation,
        rt: &tokio::runtime::Runtime,
    ) {
        assert!(matches!(self.phase, Phase::Paused));
        let done = read_task(rt, &self.service, &self.queued.task_id);
        assert_eq!(done.status, TaskStatus::Succeeded);
        assert_eq!(done.exit_code, Some(0));
        assert_eq!(done.process_id, self.running.as_ref().unwrap().process_id);
        let mut expected = self.initial_runs.clone();
        expected.push(format!("{} gate", done.process_id.unwrap()));
        assert_eq!(runs(&self.counter), expected);
        self.output = Some(read_output(rt, &self.service, &done.task_id));
        assert!(!self.output.as_ref().unwrap().is_empty());
        write(
            &sup.report_path(root, "queue-output-before-shutdown.json"),
            &self.output,
        );
        self.done = Some(done);
        write(
            &sup.report_path(root, "queue-done-before-shutdown.json"),
            &self.done,
        );
    }
    pub(super) fn after_activation(
        &self,
        rt: &tokio::runtime::Runtime,
        service: &WorkerServiceActivationCommand,
    ) -> serde_json::Value {
        let duplicate: FencedResponse =
            activation_writer::service::normal(rt, service, &self.request);
        assert_eq!(duplicate.request_contract_version, 2);
        assert_eq!(duplicate.outcome, FencedReplyOutcome::Responded);
        assert_eq!(duplicate.context.as_ref(), Some(&self.context));
        let LocalResponse::Task { task } = &duplicate.response else {
            panic!("Saved duplicate unavailable through W2")
        };
        assert_eq!(
            serde_json::to_value(task).unwrap(),
            serde_json::to_value(self.done.as_ref().unwrap()).unwrap()
        );
        let mut expected = self.initial_runs.clone();
        expected.push(format!("{} gate", task.process_id.unwrap()));
        assert_eq!(runs(&self.counter), expected);
        let output_after = read_output(rt, service, &task.task_id);
        assert_eq!(
            serde_json::to_value(&output_after).unwrap(),
            serde_json::to_value(self.output.as_ref().unwrap()).unwrap()
        );
        json!({"request":self.request,"accepted":self.accepted,"queued":self.queued,"running":self.running,"doneBeforeCutover":self.done,"held":self.held,"resumed":self.resumed,"paused":self.paused,"waiting":self.waiting,"duplicateAfterW2":duplicate,"outputBeforeCutover":self.output,"outputAfterW2":output_after,"runsBefore":self.initial_runs,"runsAfter":expected,"completedBeforeCutover":true,"singleExternalEffect":true,"updaterResumedUserQueue":false})
    }
}
