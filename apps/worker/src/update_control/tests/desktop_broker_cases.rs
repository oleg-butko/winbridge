//! Actual local IPC refusal, not a positive installed-session/admission proof.
use super::*;
use winbridge_transport::desktop_broker as wire;

async fn stop_worker_only(fixture: &mut Fixture) {
    // These two cases intentionally never launch a supervisor. Do not use the
    // shared stop(), whose original-process cleanup requires a launch handle.
    assert!(fixture.supervisor.is_none());
    fixture.worker.stop();
    (&mut fixture.server).await.unwrap().unwrap();
}

#[tokio::test]
async fn desktop_broker_uses_configured_normal_worker_and_refuses_payload_supervisor_pid() {
    let mut fixture = Fixture::new(None).await;
    let reg = fixture.worker.control_registration().unwrap();
    let server =
        crate::update_control::desktop_broker::Server::start(fixture.worker.clone(), reg.clone())
            .unwrap();
    let normal = winbridge_transport::endpoint(
        &fixture.worker.config.state_directory,
        &fixture.worker.config.instance_id,
    )
    .unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    let mut process = infrastructure::stamp(std::process::id()).unwrap();
    process.process_id = 1;
    let request = DesktopExitBrokerRequest {
        contract_version: 1,
        command: DesktopExitBrokerCommand::Reserve {
            spec: Box::new(DesktopExitReserveSpec {
                request_id: id.clone(),
                deadline_at_ms: crate::store::now_ms() + 115_000,
                origin: WorkerUpdateControlRequest {
                    control_version: 1,
                    binding: reg.binding.clone(),
                    update_id: id.clone(),
                    launch_id: id.clone(),
                    supervisor: process,
                    updater_owner_id: id,
                    updater_epoch: 1,
                    command: WorkerUpdateControlCommand::Observe,
                },
            }),
        },
    };
    // Hold the real IPC callback past the old 45-second reply timeout. Even
    // under a slow reply, the broker must reject this untrusted binding.
    let (entered, wait) = tokio::sync::oneshot::channel();
    let (release, resume) = std::sync::mpsc::channel();
    *reg.test_gate.lock().unwrap() = Some(Arc::new(ControlTestGate {
        entered: std::sync::Mutex::new(Some(entered)),
        release: std::sync::Mutex::new(resume),
    }));
    let slow_reply = tokio::spawn(async move {
        wait.await.unwrap();
        tokio::time::sleep(Duration::from_secs(50)).await;
        release.send(()).unwrap();
    });
    let observation = wire::observe_configured(&normal, &reg.binding, &request)
        .await
        .unwrap();
    slow_reply.await.unwrap();
    observation.require_worker_live().unwrap();
    let DesktopExitBrokerOutcome::Error { message } = &observation.reply().outcome else {
        panic!("Forged PID was admitted")
    };
    assert!(message.contains("OS peer"), "{message}");
    assert_eq!(reg.in_flight.load(Ordering::Acquire), 0);
    drop(observation);
    let DesktopExitBrokerCommand::Reserve { spec } = request.command else {
        unreachable!()
    };
    let lookup = wire::observe_configured(
        &normal,
        &reg.binding,
        &DesktopExitBrokerRequest {
            contract_version: 1,
            command: DesktopExitBrokerCommand::Observe { spec },
        },
    )
    .await
    .unwrap();
    let DesktopExitBrokerOutcome::Error { message } = &lookup.reply().outcome else {
        panic!("Missing reservation was created by observation")
    };
    assert!(message.contains("observation never creates"), "{message}");
    drop(lookup);
    server.close().await;
    stop_worker_only(&mut fixture).await;
}

#[tokio::test]
async fn closing_control_waits_for_original_broker_callback_after_observer_abort() {
    let mut fixture = Fixture::new(None).await;
    let reg = fixture.worker.control_registration().unwrap();
    let server =
        crate::update_control::desktop_broker::Server::start(fixture.worker.clone(), reg.clone())
            .unwrap();
    let (entered, wait) = tokio::sync::oneshot::channel();
    let (release, resume) = std::sync::mpsc::channel();
    *reg.test_gate.lock().unwrap() = Some(Arc::new(ControlTestGate {
        entered: std::sync::Mutex::new(Some(entered)),
        release: std::sync::Mutex::new(resume),
    }));
    let normal = winbridge_transport::endpoint(
        &fixture.worker.config.state_directory,
        &fixture.worker.config.instance_id,
    )
    .unwrap();
    let binding = reg.binding.clone();
    let id = uuid::Uuid::new_v4().to_string();
    let client = tokio::spawn(async move {
        wire::observe_configured(
            &normal,
            &binding,
            &DesktopExitBrokerRequest {
                contract_version: 1,
                command: DesktopExitBrokerCommand::Inspect {
                    request_id: id.clone(),
                    correlation: id.clone(),
                    session_id: id,
                },
            },
        )
        .await
    });
    tokio::time::timeout(Duration::from_secs(5), wait)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reg.in_flight.load(Ordering::Acquire), 1);
    // This joins the cancelled actor, but its spawn_blocking callback still owns
    // the original Worker. Global control close must not claim retirement yet.
    server.close().await;
    fixture.worker.stop();
    assert!(
        tokio::time::timeout(Duration::from_millis(150), &mut fixture.server)
            .await
            .is_err()
    );
    assert_eq!(reg.in_flight.load(Ordering::Acquire), 1);
    release.send(()).unwrap();
    assert!(client.await.unwrap().is_err());
    stop_worker_only(&mut fixture).await;
    assert_eq!(reg.in_flight.load(Ordering::Acquire), 0);
}
