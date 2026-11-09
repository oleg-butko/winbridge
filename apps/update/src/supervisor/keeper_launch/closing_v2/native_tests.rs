//! Real named-pipe peers/held child/Jobs. Synthetic role/SQL/worker receipts;
//! this does NOT prove original worker authorization or SQL retirement.
use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    fs::{File, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use winbridge_platform::{
    infrastructure::{self, PinnedProcess},
    ManagedChild,
};
use winbridge_transport::supervisor as ipc;
const WORKER: &str = "supervisor::keeper_launch::closing_v2::native_tests::worker_helper";
const CHILD: &str = "supervisor::keeper_launch::closing_v2::native_tests::child_helper";
#[derive(Serialize, Deserialize)]
struct Input {
    endpoint: String,
    keeper_pid: u32,
    report: KeeperBridgeClosingV2Request,
}
fn publish(path: &Path, value: &impl Serialize) {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    serde_json::to_writer(&mut f, value).unwrap();
    f.sync_all().unwrap();
}
async fn marker(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "Fixture marker timed out: {}",
            path.display()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
fn input() -> Input {
    serde_json::from_slice(&fs::read("input.json").unwrap()).unwrap()
}
fn args(role: &str) -> Vec<String> {
    vec![
        "--exact".into(),
        role.into(),
        "--ignored".into(),
        "--nocapture".into(),
    ]
}
fn observe(q: &KeeperBridgeClosingV2Request) -> KeeperBridgeClosingV2Request {
    let KeeperBridgeClosingV2Command::Report { report } = &q.command else {
        panic!()
    };
    KeeperBridgeClosingV2Request {
        command: KeeperBridgeClosingV2Command::Observe {
            closing: report.binding(),
            report_sha256: Some(keeper_bridge_closing_v2_report_sha256(report).unwrap()),
        },
        request_id: uuid::Uuid::new_v4().to_string(),
        ..q.clone()
    }
}
#[tokio::test]
#[ignore = "Only launched as the owned native V2 closing worker helper"]
async fn worker_helper() {
    let i = input();
    let mut relay = i.report.clone();
    relay.request_id = uuid::Uuid::new_v4().to_string();
    let reply: KeeperBridgeClosingV2Response =
        ipc::call(&i.endpoint, i.keeper_pid, &relay).await.unwrap();
    assert!(matches!(
        reply.result,
        KeeperBridgeClosingV2Result::Rejected { .. }
    ));
    assert_eq!(reply.request_id.as_ref(), Some(&relay.request_id));
    publish(Path::new("worker-relay-rejected.json"), &reply);
    marker(Path::new("child-ack.json")).await;
    let q = observe(&i.report);
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let r: KeeperBridgeClosingV2Response =
            ipc::call(&i.endpoint, i.keeper_pid, &q).await.unwrap();
        assert_eq!(r.request_id.as_ref(), Some(&q.request_id));
        let KeeperBridgeClosingV2Result::Status {
            observation: Some(o),
        } = &r.result
        else {
            panic!("V2 observe refused: {r:?}")
        };
        assert!(o.reason.is_none());
        if o.normal_exit_observed {
            publish(Path::new("worker-normal.json"), &r);
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Same original child exit remains unknown"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    marker(Path::new("stop-worker.json")).await;
}
#[tokio::test]
#[ignore = "Only launched as the owned native V2 closing created-child helper"]
async fn child_helper() {
    marker(Path::new("input-ready.json")).await;
    let i = input();
    marker(Path::new("worker-relay-rejected.json")).await;
    let first: std::result::Result<KeeperBridgeClosingV2Response, _> =
        ipc::call(&i.endpoint, i.keeper_pid, &i.report).await;
    assert!(
        first.is_err(),
        "Fixture must lose the actual first Report ACK"
    );
    let q = observe(&i.report);
    let r: KeeperBridgeClosingV2Response = ipc::call(&i.endpoint, i.keeper_pid, &q).await.unwrap();
    assert_eq!(r.request_id.as_ref(), Some(&q.request_id));
    let KeeperBridgeClosingV2Command::Report { report } = &i.report.command else {
        panic!()
    };
    let KeeperBridgeClosingV2Result::Status {
        observation: Some(o),
    } = &r.result
    else {
        panic!("V2 original report not observed: {r:?}")
    };
    assert_eq!(&o.report, report.as_ref());
    assert_eq!(
        o.report_sha256,
        keeper_bridge_closing_v2_report_sha256(report).unwrap()
    );
    assert!(!o.normal_exit_observed && o.reason.is_none());
    publish(Path::new("child-ack.json"), &r);
    // This helper owns no SQL. Its normal exit is an actual handle fact only.
}
fn command(exe: &Path, root: &Path, role: &str) -> winbridge_protocol::ResolvedCommand {
    winbridge_protocol::ResolvedCommand {
        executable: exe.to_string_lossy().into_owned(),
        arguments: args(role),
        working_directory: root.to_string_lossy().into_owned(),
        timeout_ms: 20000,
    }
}
fn drain(
    mut out: impl Read + Send + 'static,
    mut err: impl Read + Send + 'static,
) -> [std::thread::JoinHandle<Vec<u8>>; 2] {
    [
        std::thread::spawn(move || {
            let mut b = Vec::new();
            out.read_to_end(&mut b).unwrap();
            b
        }),
        std::thread::spawn(move || {
            let mut b = Vec::new();
            err.read_to_end(&mut b).unwrap();
            b
        }),
    ]
}
fn file(path: &Path) -> File {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap()
}
fn pin(path: &Path) -> KeeperLaunchFile {
    let p = crate::artifact::pin(path).unwrap();
    KeeperLaunchFile {
        sha256: p.evidence.sha256,
        bytes: p.evidence.bytes,
        file_identity: p.evidence.file_identity,
    }
}
#[tokio::test]
#[ignore = "Explicit Windows V2 direct-peer/normal-exit proof; no network or SQL authority"]
async fn direct_created_peer_report_survives_lost_ack_and_observes_normal_exit() {
    assert!(
        !crate::build_identity().source_dirty,
        "Clean frozen native source required"
    );
    // Reject stale cross-SDK build cache BEFORE creating any process or Job.
    assert_eq!(crate::journal::UPDATE_SCHEMA_VERSION, 25);
    let proof = PathBuf::from(
        std::env::var_os("WINBRIDGE_CLOSING_V2_NATIVE_PROOF")
            .expect("Explicit proof path required"),
    );
    let root = tempfile::tempdir().unwrap().keep();
    println!("WINBRIDGE_CLOSING_V2_ROOT={}", root.display());
    let exe = std::env::current_exe().unwrap();
    let image = root.join("closing-helper.exe");
    fs::copy(&exe, &image).unwrap();
    let job = format!("Local\\WinBridge-ClosingV2-{}", uuid::Uuid::new_v4());
    let excluded = format!("Local\\WinBridge-ClosingV2Domain-{}", uuid::Uuid::new_v4());
    let (mut worker, out, err) =
        ManagedChild::prepare(&command(&exe, &root, WORKER), Some(&job)).unwrap();
    let (mut domain, dout, derr) =
        ManagedChild::prepare(&command(&exe, &root, WORKER), Some(&excluded)).unwrap();
    drop(dout);
    drop(derr);
    let worker_stamp = infrastructure::stamp(worker.id()).unwrap();
    let keeper = infrastructure::stamp(std::process::id()).unwrap();
    let parent = PinnedProcess::live(&keeper).unwrap();
    let (mut binding, _, mut ticket) = super::super::bridge::tests::fixture();
    binding.update_id = uuid::Uuid::new_v4().to_string();
    binding.launch_id = uuid::Uuid::new_v4().to_string();
    binding.generation = uuid::Uuid::new_v4().to_string();
    binding.context.journal_incarnation = uuid::Uuid::new_v4().to_string();
    ticket.session_id = uuid::Uuid::new_v4().to_string();
    ticket.launch_id = uuid::Uuid::new_v4().to_string();
    binding.worker = worker_stamp.clone();
    binding.coordinator = keeper.clone();
    binding.job_name = job.clone();
    ticket.excluded_job = excluded.clone();
    ticket.image = pin(&image);
    let config = root.join("config.json");
    fs::write(&config, b"{}").unwrap();
    ticket.config = pin(&config);
    let envelope = root.join("envelope.json");
    fs::write(&envelope, b"{} fixture input, not authority").unwrap();
    ticket.envelope = pin(&envelope);
    let stdout = root.join("child.stdout");
    let stderr = root.join("child.stderr");
    let outputs = [file(&stdout), file(&stderr)];
    ticket.stdout_identity = winbridge_platform::file_identity(&outputs[0]).unwrap();
    ticket.stderr_identity = winbridge_platform::file_identity(&outputs[1]).unwrap();
    let sentinel = root.join("updates.sqlite");
    fs::write(&sentinel, b"V2 keeper receiver must never open future SQL").unwrap();
    let endpoint = ipc::endpoint(&root, &binding.launch_id).unwrap();
    let mut listener = ipc::Listener::bind(&endpoint).unwrap();
    let created = InfrastructureChild::spawn_excluding_jobs(
        &parent,
        [&job, &excluded],
        &image,
        &args(CHILD),
        &root,
        outputs,
    )
    .unwrap();
    let child = created.identity.clone();
    println!(
        "WINBRIDGE_CLOSING_V2_OWNED={}",
        serde_json::json!({"keeper":keeper,"worker":worker_stamp,"created":child,"workerJob":job,"excludedJob":excluded})
    );
    let mut machine = Machine::default();
    machine
        .start_bridge(&binding, &ticket, ticket.prepared_at_ms, || {
            Ok(child.clone())
        })
        .unwrap();
    let owner = uuid::Uuid::new_v4().to_string();
    let ctx = machine
        .closing_v2_context(
            &binding,
            Some(&ticket),
            &child,
            (&owner, 3, crate::journal::UPDATE_SCHEMA_VERSION),
            &uuid::Uuid::new_v4().to_string(),
        )
        .unwrap();
    let report = KeeperBridgeClosingV2Report {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation: ctx.creation.clone(),
        origin: ctx.origin.clone(),
        original_owner: ctx.original.clone(),
        updater_journal_schema: 26,
        abort: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: ticket.session_id.clone(),
            launch_id: ticket.launch_id.clone(),
            envelope_sha256: ticket.envelope.sha256.clone(),
        },
        token_sha256: ctx.token_sha256.clone(),
        subject: KeeperBridgeClosingV2Subject::OpenedWithoutAdmission {
            opening: KeeperBridgeOpeningReceiptV2 {
                installation_id: uuid::Uuid::new_v4().to_string(),
                scope_sha256: "a".repeat(64),
                before: ctx.before.clone(),
                current: KeeperBridgeOwnerStampV2 {
                    owner_id: uuid::Uuid::new_v4().to_string(),
                    owner_epoch: 5,
                    journal_schema: 26,
                },
                phase: KeeperBridgeOpeningPhaseV2::Claimed,
                before_history_sha256: "b".repeat(64),
                current_history_sha256: "b".repeat(64),
            },
            worker_confirmation_sha256: "c".repeat(64),
        },
    };
    let q = KeeperBridgeClosingV2Request {
        keeper_bridge_closing_v2_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: binding.clone(),
        command: KeeperBridgeClosingV2Command::Report {
            report: Box::new(report.clone()),
        },
    };
    publish(
        &root.join("input.json"),
        &Input {
            endpoint: endpoint.clone(),
            keeper_pid: keeper.process_id,
            report: q,
        },
    );
    publish(&root.join("input-ready.json"), &true);
    let wr = drain(out, err);
    worker.resume().unwrap();
    let mut custody =
        crate::activation::ActivationKeeperCustody::probe_test_custody(worker, binding.clone())
            .unwrap();
    // Synthetic Ready history exercises the separate keeper-retirement barrier.
    machine.successor_confirmed = true;
    let mut actor = Actor {
        machine,
        child: Some(created),
        excluded_job: Some(excluded),
        bridge_ticket: Some(Box::new(ticket)),
        retired_children: Vec::new(),
    };
    let record = SupervisorRecord {
        schema_version: 1,
        spec: SupervisorSpec {
            launch_id: binding.launch_id.clone(),
            update_id: binding.update_id.clone(),
            parent: worker_stamp.clone(),
            parent_owner_id: owner.clone(),
            parent_epoch: 3,
            token_sha256: ctx.token_sha256.clone(),
            config_path: config.to_string_lossy().into_owned(),
            config_sha256: ctx.creation.config.sha256.clone(),
            runtime_directory: root.to_string_lossy().into_owned(),
            image_path: image.to_string_lossy().into_owned(),
            image_sha256: ctx.creation.image.sha256.clone(),
            image_identity: ctx.creation.image.file_identity.clone(),
            excluded_domain: Some(ctx.creation.excluded_job.clone()),
            endpoint: endpoint.clone(),
            accepted_at_ms: 0,
            startup_deadline_at_ms: None,
            worker: None,
        },
        phase: SupervisorPhase::Keeper,
        revision: 1,
        process: Some(keeper.clone()),
        owner_id: Some(owner),
        owner_epoch: Some(3),
        updated_at_ms: 0,
        reason: "Synthetic role; actual created peer/Jobs only".into(),
    };
    let mut trace = Vec::new();
    let mut lost = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    loop {
        let accepted = tokio::select! {
            a=listener.accept()=>Some(a.unwrap()),
            _=async{while !root.join("worker-normal.json").exists(){tokio::time::sleep(Duration::from_millis(20)).await;}}=>None,
            _=tokio::time::sleep_until(deadline)=>panic!("V2 same-child native observation timed out"),
        };
        let Some((mut stream, pid)) = accepted else {
            break;
        };
        let request: KeeperBridgeClosingV2Request =
            tokio::time::timeout(ipc::TIMEOUT, ipc::read(&mut stream))
                .await
                .unwrap()
                .unwrap();
        let reply = actor.handle_closing_v2(&record, &custody, &request, pid);
        let lose = pid == child.process_id
            && matches!(request.command, KeeperBridgeClosingV2Command::Report { .. });
        let row =
            serde_json::json!({"peerPid":pid,"request":request,"response":reply,"ackLost":lose});
        println!("WINBRIDGE_CLOSING_V2_SERVER={row}");
        trace.push(row);
        if lose {
            assert!(!lost, "No replacement Report after lost ACK");
            lost = true;
            assert!(matches!(
                reply.result,
                KeeperBridgeClosingV2Result::Status {
                    observation: Some(_)
                }
            ));
        } else {
            ipc::write(&mut stream, &reply).await.unwrap();
        }
    }
    assert!(lost);
    assert_eq!(
        actor
            .child
            .as_mut()
            .unwrap()
            .try_wait()
            .unwrap()
            .unwrap()
            .code(),
        Some(0)
    );
    assert!(!actor.successor_confirmed());
    publish(&root.join("stop-worker.json"), &true);
    while custody.physical_test_child().try_wait().unwrap().is_none() {
        assert!(tokio::time::Instant::now() < deadline);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    while !custody.physical_test_child().tree_is_empty().unwrap() {
        assert!(tokio::time::Instant::now() < deadline);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        custody
            .physical_test_child()
            .try_wait()
            .unwrap()
            .unwrap()
            .code(),
        Some(0)
    );
    let [worker_out, worker_err] = wr;
    let out = worker_out.join().unwrap();
    let err = worker_err.join().unwrap();
    fs::write(root.join("worker.stdout"), &out).unwrap();
    fs::write(root.join("worker.stderr"), &err).unwrap();
    assert!(String::from_utf8_lossy(&out).contains("test result: ok. 1 passed;"));
    domain.terminate_tree().unwrap();
    while domain.try_wait().unwrap().is_none() || !domain.tree_is_empty().unwrap() {
        assert!(tokio::time::Instant::now() < deadline);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        fs::read(&sentinel).unwrap(),
        b"V2 keeper receiver must never open future SQL"
    );
    assert!(fs::read_to_string(&stdout)
        .unwrap()
        .contains("test result: ok. 1 passed;"));
    publish(
        &proof,
        &serde_json::json!({"schemaVersion":1,"kind":"native_v2_closing_receiver_fixture","passed":true,"compiledUpdaterSchema":crate::journal::UPDATE_SCHEMA_VERSION,"build":crate::build_identity(),"root":root,"worker":worker_stamp,"created":child,"keeper":keeper,"report":report,"trace":trace,"originalChildExitCode":0,"workerJobEmpty":true,"domainJobEmpty":true,"sqlSentinelUnchanged":true,"directReportAckLost":true,"workerRelayRejected":true,"actualOriginalWorkerAuthority":false,"sqlRetirementProved":false,"mixedSdkWorkflowProved":false,"runtimeApplied":false,"networkStarted":false,"windowsOpened":false}),
    );
}
