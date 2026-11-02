//! Actual local process/queue/journal test. No Windows updater proof is claimed.
use std::{
    fs,
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use winbridge_core::config::WorkerConfig;
use winbridge_protocol::*;
use winbridge_worker::Worker;

fn task(worker: &Worker, id: &str) -> Box<TaskRecord> {
    let LocalResponse::Task { task } = worker.handle(LocalRequest::GetTask { task_id: id.into() })
    else {
        panic!("Owned gate task missing")
    };
    task
}
fn set(worker: &Worker, context: &RequestContext, id: &str, mode: QueueMode) {
    let response = worker.handle_queue_control(QueueControlRequest {
        queue_control_version: 1,
        context: context.clone(),
        command: QueueControlCommand::Observe { command_id: None },
    });
    let QueueControlResult::Observed { observation, .. } = response.result else {
        panic!("Queue unavailable")
    };
    let response = worker.handle_queue_control(QueueControlRequest {
        queue_control_version: 1,
        context: context.clone(),
        command: QueueControlCommand::Set {
            command_id: id.into(),
            expected_revision: observation.revision,
            mode,
        },
    });
    assert!(matches!(
        response.result,
        QueueControlResult::Applied { .. }
    ));
}
fn until(worker: &Arc<Worker>, mut ready: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(15);
    while !ready() {
        worker.schedule().unwrap();
        assert!(
            Instant::now() < until,
            "Observe original gate task; never resubmit"
        );
        thread::sleep(Duration::from_millis(10));
    }
}
fn counter(root: &Path) -> usize {
    fs::read_to_string(root.join("runs.log"))
        .unwrap()
        .lines()
        .count()
}

#[test]
fn gate_refuses_existing_release_started_and_pending_markers_without_overwriting() {
    for marker in ["started.json", "started.json.pending", "release.json"] {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join(marker), b"preserve this marker").unwrap();
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_winbridge-fixture"))
            .args(["gate", "started.json", "release.json"])
            .current_dir(temp.path())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(
            fs::read(temp.path().join(marker)).unwrap(),
            b"preserve this marker"
        );
    }
}

#[test]
fn gate_finishes_under_user_pause_and_reopen_deduplicates_without_a_second_process() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("project");
    fs::create_dir(&root).unwrap();
    let config:WorkerConfig=serde_json::from_value(serde_json::json!({"schemaVersion":1,"instanceId":"gate-test","nodeId":"fixture","stateDirectory":temp.path().join("state"),"worker":{"keepRunningOnUiExit":true},"projects":[{"id":"gate","workspaceRoot":root,"allowDirectCommands":true,"maxConcurrentMutations":1,"recipes":[]}]})).unwrap();
    let worker = Worker::open(config.clone()).unwrap();
    let LocalResponse::Info { info } = worker.handle(LocalRequest::Info) else {
        panic!("Info")
    };
    let context = info.fenced_requests.as_ref().unwrap().context.clone();
    set(&worker, &context, "hold", QueueMode::DispatchPaused);
    let request = FencedRequest {
        request_contract_version: 2,
        context: context.clone(),
        request: LocalRequest::Submit {
            request: TaskSubmission {
                protocol_version: 1,
                request_id: "gate".into(),
                project_id: "gate".into(),
                idempotency_key: "gate-once".into(),
                timeout_ms: 90000,
                snapshot_id: None,
                command: CommandSource::Direct {
                    executable: env!("CARGO_BIN_EXE_winbridge-fixture").into(),
                    arguments: vec!["gate".into(), "started.json".into(), "release.json".into()],
                    working_directory: ".".into(),
                },
            },
        },
    };
    let accepted = worker.handle_fenced(request.clone());
    let LocalResponse::Task { task: accepted } = accepted.response else {
        panic!("Gate not accepted")
    };
    assert_eq!(accepted.status, TaskStatus::Queued);
    worker.schedule().unwrap();
    assert!(!root.join("started.json").exists());
    set(&worker, &context, "resume", QueueMode::Running);
    until(&worker, || {
        task(&worker, &accepted.task_id).status == TaskStatus::Running
            && root.join("started.json").is_file()
    });
    let running = task(&worker, &accepted.task_id);
    let pid = running.process_id.unwrap();
    assert_eq!(
        fs::read_to_string(root.join("started.json"))
            .unwrap()
            .trim(),
        pid.to_string()
    );
    set(&worker, &context, "pause", QueueMode::Paused);
    assert_eq!(task(&worker, &accepted.task_id).status, TaskStatus::Running);
    fs::write(root.join("release.json"), b"release").unwrap();
    until(&worker, || {
        task(&worker, &accepted.task_id).status == TaskStatus::Succeeded && worker.is_idle()
    });
    let done = task(&worker, &accepted.task_id);
    assert_eq!(done.exit_code, Some(0));
    assert_eq!(counter(&root), 1);
    worker.stop();
    drop(worker);
    let reopened = Worker::open(config).unwrap();
    let duplicate = reopened.handle_fenced(request);
    let LocalResponse::Task { task: duplicate } = duplicate.response else {
        panic!("Saved duplicate unavailable")
    };
    assert_eq!(duplicate.task_id, done.task_id);
    assert_eq!(duplicate.status, TaskStatus::Succeeded);
    assert_eq!(duplicate.process_id, Some(pid));
    assert_eq!(duplicate.started_at_ms, done.started_at_ms);
    assert_eq!(duplicate.finished_at_ms, done.finished_at_ms);
    reopened.schedule().unwrap();
    assert!(reopened.is_idle());
    assert_eq!(counter(&root), 1);
    reopened.stop();
}
