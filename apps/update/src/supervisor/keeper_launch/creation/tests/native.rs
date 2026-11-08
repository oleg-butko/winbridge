//! Real IPC peer/retained child/Jobs; synthetic role and original Start history.
//! Does not execute production bridge Start, migration, Ready or Handoff.
use super::*;
use serde::Serialize;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use winbridge_platform::{
    infrastructure::{self, PinnedProcess},
    ManagedChild,
};
use winbridge_transport::supervisor as ipc;

#[path = "native/closing.rs"]
mod closing_fixture;
use self::closing_fixture::exercise_closing_worker;

const WORKER: &str = "supervisor::keeper_launch::creation::tests::native::original_worker_helper";
const CREATED: &str = "supervisor::keeper_launch::creation::tests::native::created_receiver_helper";
const ROGUE: &str = "supervisor::keeper_launch::creation::tests::native::unrecorded_child_helper";
const TOKEN: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
async fn exercise_abort_intent(
    root: &Path,
    input: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    authorization_stream: &mut ipc::Stream,
) -> serde_json::Value {
    let endpoint = ipc::endpoint(
        &root.join("runtime/update-state"),
        &updater_bridge_abort_endpoint_id(&input.launch_id),
    )
    .unwrap();
    let q = UpdaterBridgeAbortRequest {
        bridge_abort_version: UPDATER_BRIDGE_ABORT_CONTRACT,
        binding: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: input.session_id.clone(),
            launch_id: input.launch_id.clone(),
            envelope_sha256: creation.envelope_sha256.clone(),
        },
        token: TOKEN.into(),
        command: UpdaterBridgeAbortCommand::Request {},
    };
    publish(
        &root.join("abort-peer-request.json"),
        &(endpoint.clone(), creation.process.process_id, q.clone()),
    );
    marker(&root.join("abort-rogue-checked.json")).await;
    let foreign: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("abort-rogue-checked.json")).unwrap()).unwrap();
    let mut negatives = Vec::new();
    for case in ["observe_before_request", "foreign_token", "foreign_input"] {
        let mut bad = q.clone();
        match case {
            "observe_before_request" => bad.command = UpdaterBridgeAbortCommand::Observe {},
            "foreign_token" => bad.token = "0".repeat(64),
            _ => bad.binding.envelope_sha256 = "0".repeat(64),
        }
        let r: UpdaterBridgeAbortResponse = ipc::call(&endpoint, creation.process.process_id, &bad)
            .await
            .unwrap();
        assert!(matches!(
            r.result,
            UpdaterBridgeAbortResult::Rejected { .. }
        ));
        assert!(
            tokio::time::timeout(
                Duration::from_millis(30),
                ipc::read::<serde_json::Value>(authorization_stream)
            )
            .await
            .is_err(),
            "Invalid abort cancelled the same pending authorization RPC"
        );
        negatives.push(serde_json::json!({"case":case,"rejected":true,"originalAuthorizationStillPending":true}));
    }
    // Write once and deliberately lose the ACK. No second Request is sent.
    let mut lost = ipc::connect(&endpoint, creation.process.process_id)
        .await
        .unwrap();
    winbridge_transport::write_frame(&mut lost, &serde_json::to_vec(&q).unwrap())
        .await
        .unwrap();
    drop(lost);
    let mut observe = q.clone();
    observe.command = UpdaterBridgeAbortCommand::Observe {};
    let deadline = Instant::now() + Duration::from_secs(5);
    let pending = loop {
        let r: UpdaterBridgeAbortResponse =
            ipc::call(&endpoint, creation.process.process_id, &observe)
                .await
                .unwrap();
        if r.result
            == (UpdaterBridgeAbortResult::Pending {
                binding: q.binding.clone(),
            })
        {
            break r;
        }
        assert!(
            Instant::now() < deadline,
            "Original abort latch not observed after lost ACK"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(pending.request_id.as_ref(), Some(&q.binding.request_id));
    let mut changed = q.clone();
    changed.binding.request_id = uuid::Uuid::new_v4().to_string();
    let r: UpdaterBridgeAbortResponse = ipc::call(&endpoint, creation.process.process_id, &changed)
        .await
        .unwrap();
    assert!(matches!(
        r.result,
        UpdaterBridgeAbortResult::Rejected { .. }
    ));
    let repeated: UpdaterBridgeAbortResponse =
        ipc::call(&endpoint, creation.process.process_id, &observe)
            .await
            .unwrap();
    assert_eq!(pending, repeated);
    assert!(
        tokio::time::timeout(
            Duration::from_secs(2),
            ipc::read::<serde_json::Value>(authorization_stream)
        )
        .await
        .unwrap()
        .is_err(),
        "Original pending authorization was not interrupted by valid abort"
    );
    serde_json::json!({"binding":q.binding,"requestWrites":1,"firstAckObserved":false,
        "pending":pending,"repeated":repeated,"foreignPeer":foreign,"negatives":negatives,
        "changedCorrelationRejected":true,"originalAuthorizationInterrupted":true,
        "cleanupConfirmed":false,"leaseReleaseConfirmed":false,"closingOwnerFenceProved":false})
}
fn args(name: &str) -> Vec<String> {
    vec![
        "--exact".into(),
        name.into(),
        "--ignored".into(),
        "--test-threads=1".into(),
        "--nocapture".into(),
    ]
}
fn publish(path: &Path, value: &impl Serialize) {
    let bytes = serde_json::to_vec(value).unwrap();
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    f.write_all(&bytes).unwrap();
    f.sync_all().unwrap();
}
async fn marker(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "Missing owned fixture marker {}",
            path.display()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
#[tokio::test]
#[ignore = "Owned actual worker peer, launched only by creation origin fixture"]
async fn original_worker_helper() {
    let root = std::env::current_dir().unwrap();
    let (runtime, q): (PathBuf, KeeperCreationRequest) =
        serde_json::from_slice(&fs::read(root.join("request.json")).unwrap()).unwrap();
    assert_eq!(
        q.binding.worker,
        infrastructure::stamp(std::process::id()).unwrap()
    );
    let endpoint = ipc::endpoint(&runtime.join("update-state"), &q.binding.launch_id).unwrap();
    let probe = KeeperCreationRequest {
        request_id: uuid::Uuid::new_v4().to_string(),
        command: KeeperCreationCommand::Probe {},
        ..q.clone()
    };
    let r: KeeperCreationResponse = ipc::call(&endpoint, q.binding.coordinator.process_id, &probe)
        .await
        .unwrap();
    assert!(matches!(r.result, KeeperCreationResult::Available {}));
    let r: KeeperCreationResponse = ipc::call(&endpoint, q.binding.coordinator.process_id, &q)
        .await
        .unwrap();
    assert!(matches!(r.result, KeeperCreationResult::Rejected { .. }));
    // Optional client test: actual pipe server/PID, synthetic authorization
    // role/history. This is not the real OriginalUpdaterSession server factory.
    let auth_input = root.join("authorization-input.json");
    let mut auth = if auth_input.exists() {
        let (input, creation): (UpdaterBridgeBootstrap, KeeperCreationEvidence) =
            serde_json::from_slice(&fs::read(&auth_input).unwrap()).unwrap();
        assert_eq!(
            input.worker.process,
            infrastructure::stamp(std::process::id()).unwrap()
        );
        let endpoint = ipc::endpoint(&runtime.join("update-state"), &input.session_id).unwrap();
        Some((ipc::Listener::bind(&endpoint).unwrap(), input, creation))
    } else {
        None
    };
    publish(
        &root.join("worker-checked.json"),
        &serde_json::json!({"worker":q.binding.worker,"probeAvailable":true,"cannotAttestCreatedChild":true}),
    );
    if let Some((listener, input, creation)) = &mut auth {
        let mut original = None;
        let mut observations = Vec::new();
        let entry = root.join("entry-mode.json").exists();
        for step in 0..if entry { 1 } else { 6 } {
            let (mut stream, pid) = listener.accept().await.unwrap();
            let q: WorkerBridgeAuthorizationRequest = ipc::read(&mut stream).await.unwrap();
            let evidence = crate::bootstrap::validate_worker_bridge_authorization(
                input,
                creation,
                &q,
                pid,
                now().unwrap(),
            )
            .unwrap();
            if let Some(first) = &original {
                assert_eq!(first, &q);
            } else {
                original = Some(q.clone());
            }
            observations
                .push(serde_json::json!({"peerPid":pid,"requestId":q.request_id,"step":step}));
            if root.join("abort-mode.json").exists() {
                let proof = exercise_abort_intent(&root, input, creation, &mut stream).await;
                publish(&root.join("abort-intent-checked.json"), &proof);
                if root.join("closing-mode.json").exists() {
                    closing_fixture::wait_for_proceed(&root).await;
                    exercise_closing_worker(&root, input, creation).await;
                }
                break;
            }
            if step == 0 || step == 4 {
                drop(stream);
                continue;
            } // Grant observed, ACK lost.
            let mut response = evidence;
            if step == 2 || step == 5 {
                response.keeper_owner_epoch += 1;
            } // Wrong reply, not a new input.
            ipc::write(
                &mut stream,
                &WorkerBridgeAuthorizationResponse {
                    worker_bridge_authorization_version: 1,
                    request_id: Some(q.request_id),
                    result: WorkerBridgeAuthorizationResult::Authorized {
                        evidence: Box::new(response),
                    },
                },
            )
            .await
            .unwrap();
        }
        let mut server = serde_json::json!({"observations":observations,"sameNonce":true,"syntheticAuthorizationServer":true});
        if entry {
            assert!(
                tokio::time::timeout(Duration::from_millis(600), listener.accept())
                    .await
                    .is_err(),
                "Owner entry repeated its original authorization after unknown ACK"
            );
            server["noRepeatObserved"] = true.into();
        }
        publish(&root.join("authorization-server-checked.json"), &server);
    }
    marker(&root.join("stop-worker")).await;
}
#[tokio::test]
#[ignore = "Unrecorded child of the same actual creator, launched only by origin fixture"]
async fn unrecorded_child_helper() {
    let root = std::env::current_dir().unwrap();
    let (runtime, q): (PathBuf, KeeperCreationRequest) =
        serde_json::from_slice(&fs::read(root.join("request.json")).unwrap()).unwrap();
    let endpoint = ipc::endpoint(&runtime.join("update-state"), &q.binding.launch_id).unwrap();
    let r: KeeperCreationResponse = ipc::call(&endpoint, q.binding.coordinator.process_id, &q)
        .await
        .unwrap();
    assert!(matches!(r.result, KeeperCreationResult::Rejected { .. }));
    publish(
        &root.join("rogue-checked.json"),
        &serde_json::json!({"process":infrastructure::stamp(std::process::id()).unwrap(),"sameCreatorRejected":true}),
    );
    if root.join("abort-mode.json").exists() {
        marker(&root.join("abort-peer-request.json")).await;
        let (endpoint, pid, request): (String, u32, UpdaterBridgeAbortRequest) =
            serde_json::from_slice(&fs::read(root.join("abort-peer-request.json")).unwrap())
                .unwrap();
        let response: UpdaterBridgeAbortResponse =
            ipc::call(&endpoint, pid, &request).await.unwrap();
        assert!(matches!(
            response.result,
            UpdaterBridgeAbortResult::Rejected { .. }
        ));
        publish(
            &root.join("abort-rogue-checked.json"),
            &serde_json::json!({
                "process":infrastructure::stamp(std::process::id()).unwrap(),"rejected":true
            }),
        );
    }
    if root.join("closing-mode.json").exists() {
        closing_fixture::exercise_closing_rogue(&root).await;
    }
}

#[tokio::test]
#[ignore = "Actual fixed-path receiver; only the original creation fixture may invoke it"]
async fn created_receiver_helper() {
    let helper = std::env::current_dir().unwrap();
    let runtime = helper.parent().unwrap().parent().unwrap().parent().unwrap();
    let path = helper.join("bootstrap.json");
    let bytes = fs::read(&path).unwrap();
    let e: UpdaterBridgeBootstrap = serde_json::from_slice(&bytes).unwrap();
    if runtime.parent().unwrap().join("entry-mode.json").exists() {
        marker(&runtime.parent().unwrap().join("worker-checked.json")).await;
        crate::bootstrap::run_bridge_internal(
            &runtime.join("winbridge-update.local.json"),
            &e.session_id,
            &e.launch_id,
            TOKEN,
        )
        .unwrap();
        panic!("Entry must retain its original actor after unknown admission");
    }
    let original = crate::bootstrap::attest_current_bridge_creation(
        runtime,
        &e,
        &crate::sha256(&bytes),
        TOKEN,
    )
    .await
    .unwrap();
    original.require_current().unwrap();
    assert_eq!(
        original.evidence().process,
        infrastructure::stamp(std::process::id()).unwrap()
    );
    publish(
        &runtime.parent().unwrap().join("created-checked.json"),
        &serde_json::json!({
            "evidence":original.evidence(),"actualProcess":infrastructure::stamp(std::process::id()).unwrap(),
            "originObjectCurrent":true,"updaterJournalRead":false
        }),
    );
    let root = runtime.parent().unwrap();
    if root.join("authorization-input.json").exists() {
        marker(&root.join("worker-checked.json")).await;
        let mut attempt = original.begin_worker_authorization().unwrap();
        assert!(attempt.require_authorized_current().is_err());
        assert!(attempt.refresh().await.is_err());
        assert!(attempt.require_authorized_current().is_err());
        attempt.refresh().await.unwrap();
        attempt.require_authorized_current().unwrap();
        let first = attempt.evidence().unwrap().clone();
        assert!(attempt.refresh().await.is_err());
        assert!(attempt.require_authorized_current().is_err());
        attempt.refresh().await.unwrap();
        attempt.require_authorized_current().unwrap();
        assert_eq!(attempt.evidence(), Some(&first));
        let mut client = serde_json::json!({
            "diagnostics":attempt.diagnostics(),"evidence":attempt.evidence(),"lostAckRefused":true,
            "changedOwnerReplyRefused":true,"sameOriginalObservation":true,"noUpdaterSql":true,
        });
        // Move the real original object before awaiting fresh-side admission.
        // Lost/foreign refreshes must never inspect the sentinel SQLite file.
        let mut admission = attempt.begin_bridge_admission();
        admission.bind_ready_endpoint().unwrap();
        assert!(admission.new_commit_current().is_err());
        assert!(admission.serve_ready_once().await.is_err());
        assert!(admission.serve_handoff_once().await.is_err());
        assert!(admission.serve_control_once().await.is_err());
        assert!(admission.serve_next().await.is_err());
        assert!(admission.admit().await.is_err());
        let lost = admission.diagnostics();
        assert_eq!(lost["sqlAttempted"], false);
        assert!(admission.admit().await.is_err());
        let changed = admission.diagnostics();
        assert_eq!(changed["sqlAttempted"], false);
        assert!(admission.new_commit_current().is_err());
        assert!(!runtime.join("update-state/owner.lock").exists());
        client["admissionPreflight"] = serde_json::json!({
            "lostReply":lost,"changedReply":changed,"newCommitUnavailable":true,
            "ownerLockAbsent":true,"sameOriginalObject":true,
            "noReadyFromCachedAuthorization":true,
            "noHandoffFromCachedAuthorization":true,
            "noControlFromCachedAuthorization":true,
            "noDispatchFromCachedAuthorization":true,
        });
        publish(&root.join("authorization-client-checked.json"), &client);
    }
}
fn command(exe: &Path, cwd: &Path, role: &str) -> winbridge_protocol::ResolvedCommand {
    winbridge_protocol::ResolvedCommand {
        executable: exe.to_string_lossy().into_owned(),
        arguments: args(role),
        working_directory: cwd.to_string_lossy().into_owned(),
        timeout_ms: 20000,
    }
}
fn readers(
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
#[tokio::test]
#[ignore = "Real Windows creation-peer/Job origin check; explicit proof path, no network"]
async fn only_the_retained_created_child_can_attest_before_sql() {
    let proof = PathBuf::from(
        std::env::var_os("WINBRIDGE_KEEPER_CREATION_NATIVE_PROOF")
            .expect("Explicit native proof required"),
    );
    origin_fixture(proof, OriginMode::Creation).await;
}
#[tokio::test]
#[ignore = "Actual pipe/client/pins; synthetic worker authorization server, no network or SQL"]
async fn original_worker_authorization_preserves_nonce_pins_after_lost_or_changed_reply() {
    let proof = PathBuf::from(
        std::env::var_os("WINBRIDGE_WORKER_AUTHORIZATION_NATIVE_PROOF")
            .expect("Explicit authorization proof required"),
    );
    origin_fixture(proof, OriginMode::Authorization).await;
}
#[tokio::test]
#[ignore = "Owned actual entry thread; synthetic authorization/role/Start, forced fixture cleanup only"]
async fn bridge_owner_entry_retains_original_pins_after_unknown_authorization_without_replay() {
    let proof = PathBuf::from(
        std::env::var_os("WINBRIDGE_BRIDGE_ENTRY_NATIVE_PROOF")
            .expect("Explicit native entry retention proof required"),
    );
    origin_fixture(proof, OriginMode::EntryRetention).await;
}
#[tokio::test]
#[ignore = "Actual abort intent interrupts pending authorization; synthetic role/Start, no cleanup grant"]
async fn bridge_abort_intent_latches_only_original_peer_before_sql_without_replaying_authorization()
{
    let proof = PathBuf::from(
        std::env::var_os("WINBRIDGE_BRIDGE_ABORT_NATIVE_PROOF")
            .expect("Explicit native abort intent proof required"),
    );
    origin_fixture(proof, OriginMode::AbortIntent).await;
}
#[tokio::test]
#[ignore = "Actual CLI/closing ACK/normal exit; synthetic worker server/role/Start, no updater SQL"]
async fn bridge_abort_closing_reports_once_and_releases_entry_pins_on_normal_exit() {
    let proof = PathBuf::from(
        std::env::var_os("WINBRIDGE_BRIDGE_CLOSING_NATIVE_PROOF")
            .expect("Explicit native closing proof required"),
    );
    origin_fixture(proof, OriginMode::AbortClosing).await;
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum OriginMode {
    Creation,
    Authorization,
    EntryRetention,
    AbortIntent,
    AbortClosing,
}
async fn origin_fixture(proof: PathBuf, mode: OriginMode) {
    let authorization = mode != OriginMode::Creation;
    let entry = matches!(
        mode,
        OriginMode::EntryRetention | OriginMode::AbortIntent | OriginMode::AbortClosing
    );
    let abort = matches!(mode, OriginMode::AbortIntent | OriginMode::AbortClosing);
    let closing = mode == OriginMode::AbortClosing;

    assert!(
        !crate::build_identity().source_dirty,
        "Clean native source required"
    );
    let root = tempfile::tempdir().unwrap().keep();
    println!("WINBRIDGE_CREATION_ROOT={}", root.display());
    if entry {
        publish(&root.join("entry-mode.json"), &true);
    }
    if abort {
        publish(&root.join("abort-mode.json"), &true);
    }
    if closing {
        publish(&root.join("closing-mode.json"), &true);
    }
    let runtime = root.as_path().join("runtime");
    let source = root.as_path().join("source");
    fs::create_dir(&runtime).unwrap();
    fs::create_dir(&source).unwrap();
    fs::create_dir(runtime.join("update-state")).unwrap();
    let sentinel = b"future unsupported SQLite sentinel; origin must not open";
    fs::write(runtime.join("update-state/updates.sqlite"), sentinel).unwrap();
    let exe = std::env::current_exe().unwrap();
    let original_job = format!("Local\\WinBridge-Creation-{}", uuid::Uuid::new_v4());
    let domain_job = format!("Local\\WinBridge-CreationDomain-{}", uuid::Uuid::new_v4());
    let (mut worker, wout, werr) =
        ManagedChild::prepare(&command(&exe, root.as_path(), WORKER), Some(&original_job)).unwrap();
    let worker_stamp = infrastructure::stamp(worker.id()).unwrap();
    let (mut domain, dout, derr) =
        ManagedChild::prepare(&command(&exe, root.as_path(), WORKER), Some(&domain_job)).unwrap();
    println!(
        "WINBRIDGE_CREATION_PREPARED={}",
        serde_json::json!({"worker":worker_stamp,"domainHolder":infrastructure::stamp(domain.id()).unwrap(),"originalJob":original_job,"domainJob":domain_job})
    );
    drop(dout);
    drop(derr); // Suspended domain holder never executes helper code.
    let keeper = infrastructure::stamp(std::process::id()).unwrap();
    let parent = PinnedProcess::live(&keeper).unwrap();
    let (mut binding, _, mut ticket) = crate::supervisor::keeper_launch::bridge::tests::fixture();
    binding.update_id = uuid::Uuid::new_v4().to_string();
    binding.launch_id = uuid::Uuid::new_v4().to_string();
    binding.generation = uuid::Uuid::new_v4().to_string();
    binding.context.journal_incarnation = uuid::Uuid::new_v4().to_string();
    binding.coordinator = keeper.clone();
    binding.worker = worker_stamp.clone();
    binding.job_name = original_job.clone();
    ticket.excluded_job = domain_job.clone();
    ticket.session_id = uuid::Uuid::new_v4().to_string();
    ticket.launch_id = uuid::Uuid::new_v4().to_string();
    ticket.token = TOKEN.into();
    let helper = runtime
        .join("update-bridge")
        .join(&ticket.session_id)
        .join("supervisor");
    fs::create_dir_all(&helper).unwrap();
    let image = helper.join("winbridge-update.exe");
    let closing_image = closing.then(|| {
        PathBuf::from(
            std::env::var_os("WINBRIDGE_BRIDGE_CLOSING_IMAGE")
                .expect("Explicit built updater CLI required"),
        )
    });
    fs::copy(closing_image.as_deref().unwrap_or(&exe), &image).unwrap();
    let worker_config = runtime.join("worker.local.json");
    fs::write(&worker_config, b"{}").unwrap();
    let config = runtime.join("winbridge-update.local.json");
    publish(
        &config,
        &serde_json::json!({"schemaVersion":1,"sourceDirectory":source,"runtimeDirectory":runtime,"workerConfigPath":worker_config}),
    );
    let pin = |path: &Path| {
        let p = crate::artifact::pin(path).unwrap();
        KeeperLaunchFile {
            sha256: p.evidence.sha256,
            bytes: p.evidence.bytes,
            file_identity: p.evidence.file_identity,
        }
    };
    ticket.image = pin(&image);
    ticket.config = pin(&config);
    let descriptor = if closing {
        let query = crate::artifact::query_image(&image, winbridge_protocol::ArtifactRole::Updater)
            .unwrap();
        assert!(query.cleanup_verified && !query.descriptor.build.source_dirty);
        assert_eq!(
            query.descriptor.build.source_commit,
            crate::build_identity().source_commit
        );
        assert_eq!(
            query.descriptor.build.source_manifest_sha256,
            crate::build_identity().source_manifest_sha256
        );
        query.descriptor
    } else {
        crate::artifact_descriptor(winbridge_protocol::ArtifactRole::Updater)
    };
    let build = descriptor.build.clone();
    let at = now().unwrap();
    ticket.prepared_at_ms = at;
    ticket.startup_deadline_at_ms = at + KEEPER_BRIDGE_LAUNCH_STARTUP_MS;
    let e = UpdaterBridgeBootstrap {
        contract_version: 1,
        session_id: ticket.session_id.clone(),
        launch_id: ticket.launch_id.clone(),
        request: UpdateRequest {
            contract_version: 1,
            idempotency_key: "origin-native-model".into(),
            expected: UpdateInstallationPin {
                installation_id: uuid::Uuid::new_v4().to_string(),
                scope_sha256: crate::installation_scope(&crate::load_config(&config).unwrap())
                    .unwrap(),
                worker_build_id: build.build_id.clone(),
                worker_config_sha256: crate::sha256(b"{}"),
                baseline_manifest_sha256: build.source_manifest_sha256.clone().unwrap(),
            },
            source: UpdateSourcePin {
                archive_name: "source.zip".into(),
                archive_sha256: "a".repeat(64),
                manifest_sha256: build.source_manifest_sha256.clone().unwrap(),
                source_commit: build.source_commit.clone().unwrap(),
            },
        },
        worker: SupervisorWorkerBinding {
            process: worker_stamp.clone(),
            context: binding.context.clone(),
            generation: binding.generation.clone(),
            build: build.clone(),
            config_sha256: crate::sha256(b"{}"),
            endpoint: ipc::endpoint(Path::new("."), &binding.generation).unwrap(),
        },
        keeper: binding.clone(),
        keeper_owner_id: uuid::Uuid::new_v4().to_string(),
        keeper_owner_epoch: 3,
        predecessor: None,
        original_journal_schema: crate::journal::UPDATE_SCHEMA_VERSION,
        updater_journal_schema: crate::journal::UPDATE_SCHEMA_VERSION,
        updater_descriptor: descriptor,
        updater_build_flavor: crate::bootstrap_support::current().unwrap().build_flavor,
        image: ticket.image.clone(),
        updater_config: ticket.config.clone(),
        worker_config: pin(&worker_config),
        excluded_job: domain_job.clone(),
        token_sha256: sha256(TOKEN.as_bytes()),
        prepared_at_ms: at,
        startup_deadline_at_ms: ticket.startup_deadline_at_ms,
    };
    crate::bootstrap::validate_bridge_bootstrap(&e).unwrap();
    publish(&helper.join("bootstrap.json"), &e);
    ticket.envelope = pin(&helper.join("bootstrap.json"));
    let outputs = [
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(helper.join("stdout.log"))
            .unwrap(),
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(helper.join("stderr.log"))
            .unwrap(),
    ];
    ticket.stdout_identity = winbridge_platform::file_identity(&outputs[0]).unwrap();
    ticket.stderr_identity = winbridge_platform::file_identity(&outputs[1]).unwrap();
    let q = KeeperCreationRequest {
        keeper_creation_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: binding.clone(),
        command: KeeperCreationCommand::Attest {
            session_id: ticket.session_id.clone(),
            launch_id: ticket.launch_id.clone(),
            envelope_sha256: ticket.envelope.sha256.clone(),
            token_sha256: e.token_sha256.clone(),
        },
    };
    publish(
        &root.as_path().join("request.json"),
        &(runtime.clone(), q.clone()),
    );
    let endpoint = ipc::endpoint(&runtime.join("update-state"), &binding.launch_id).unwrap();
    let mut listener = ipc::Listener::bind(&endpoint).unwrap();
    let mut created = InfrastructureChild::spawn_excluding_jobs(
        &parent,
        [&original_job, &domain_job],
        &image,
        &if closing {
            vec![
                "--config".into(),
                config.to_string_lossy().into_owned(),
                "bridge-internal".into(),
                e.session_id.clone(),
                e.launch_id.clone(),
                TOKEN.into(),
            ]
        } else {
            args(CREATED)
        },
        &helper,
        outputs,
    )
    .unwrap();
    if !entry {
        created.detached();
    }
    let created_stamp = created.identity.clone();
    println!(
        "WINBRIDGE_CREATION_OWNED={}",
        serde_json::json!({"keeper":keeper,"worker":worker_stamp,"created":created_stamp})
    );
    let ticket_sha = bridge::ticket_sha(&ticket).unwrap();
    let status = KeeperLaunchStatus {
        launch_id: ticket.launch_id.clone(),
        ticket_sha256: bridge::ticket_sha(&ticket).unwrap(),
        phase: KeeperLaunchPhase::Created,
        process: Some(created_stamp.clone()),
        expires_at_ms: ticket.startup_deadline_at_ms,
        reason: None,
    };
    if authorization {
        let creation = KeeperCreationEvidence {
            session_id: ticket.session_id.clone(),
            launch_id: ticket.launch_id.clone(),
            ticket_sha256: status.ticket_sha256.clone(),
            envelope_sha256: ticket.envelope.sha256.clone(),
            process: created_stamp.clone(),
            expires_at_ms: ticket.startup_deadline_at_ms,
            image: ticket.image.clone(),
            config: ticket.config.clone(),
            excluded_job: ticket.excluded_job.clone(),
            predecessor: ticket.predecessor.clone(),
        };
        publish(
            &root.join("authorization-input.json"),
            &(e.clone(), creation),
        );
    }
    // Real child and OS custody, synthetic role/Start history only.
    let actor = Actor {
        machine: Machine {
            slot: Some(status),
            slot_contract: Some(LaunchProtocol::Bridge(1)),
            successor_confirmed: false,
            closing: None,
            closing_v2: None,
            reentry: Default::default(),
        },
        child: Some(created),
        excluded_job: Some(domain_job.clone()),
        bridge_ticket: Some(Box::new(ticket)),
        retired_children: Vec::new(),
    };
    let wr = readers(wout, werr);
    worker.resume().unwrap();
    let custody =
        crate::activation::ActivationKeeperCustody::probe_test_custody(worker, binding.clone())
            .unwrap();
    let created_pid = created_stamp.process_id;
    let worker_ready = root.join("worker-checked.json");
    let server = tokio::spawn(async move {
        let mut pending_created = None;
        let mut replies = Vec::new();
        for _ in 0..5 {
            let (mut stream, pid) =
                tokio::time::timeout(Duration::from_secs(12), listener.accept())
                    .await
                    .unwrap()
                    .unwrap();
            let bytes = ipc::read_bytes(&mut stream).await.unwrap();
            let request: KeeperCreationRequest = serde_json::from_slice(&bytes).unwrap();
            let reply = actor.handle_creation(&custody, &request, pid);
            replies.push(
                serde_json::json!({"peerPid":pid,"command":request.command,"result":reply.result}),
            );
            if closing && pid == created_pid {
                pending_created = Some((stream, reply));
            } else {
                ipc::write(&mut stream, &reply).await.unwrap();
            }
        }
        if let Some((mut stream, reply)) = pending_created {
            marker(&worker_ready).await; // Real CLI cannot pass creation before its actual worker listener exists.
            ipc::write(&mut stream, &reply).await.unwrap();
        }
        (actor, custody, replies, listener)
    });
    let rejected: KeeperCreationResponse =
        ipc::call(&endpoint, keeper.process_id, &q).await.unwrap();
    assert!(matches!(
        rejected.result,
        KeeperCreationResult::Rejected { .. }
    ));
    let rogue_outputs = [
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.as_path().join("rogue.stdout"))
            .unwrap(),
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.as_path().join("rogue.stderr"))
            .unwrap(),
    ];
    let mut rogue = InfrastructureChild::spawn_excluding_jobs(
        &parent,
        [&original_job, &domain_job],
        &exe,
        &args(ROGUE),
        root.as_path(),
        rogue_outputs,
    )
    .unwrap();
    let rogue_stamp = rogue.identity.clone();
    println!(
        "WINBRIDGE_CREATION_SERVER={}",
        serde_json::json!({"keeper":keeper,"worker":worker_stamp,"created":created_stamp,"rogue":rogue_stamp,"bootstrap":e,"command":q.command.clone(),"ticketSha256":ticket_sha})
    );
    let (mut actor, mut custody, replies, mut listener) = server.await.unwrap();
    let mut closing_proof = None;
    let deadline = Instant::now() + Duration::from_secs(10);
    let entry_observation = if entry {
        let observed = loop {
            let lines = fs::read_to_string(helper.join("stderr.log")).unwrap();
            assert!(
                !lines.contains(TOKEN),
                "Private token leaked to entry diagnostics"
            );
            if let Some(value) = lines
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .find(|value| {
                    value["kind"] == "winbridge_bridge_owner"
                        && value["phase"]
                            == if abort {
                                "abort_pending"
                            } else {
                                "admission_unconfirmed"
                            }
                })
            {
                break value;
            }
            assert!(Instant::now() < deadline, "Entry retention not observed");
            assert!(
                !actor.child.as_mut().unwrap().exited().unwrap(),
                "Entry lost its original resources"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        assert_eq!(observed["ownerThreadName"], "winbridge-bridge-owner");
        assert_eq!(observed["state"]["sqlAttempted"], false);
        assert_eq!(observed["state"]["ownerRetained"], false);
        for path in [&config, &helper.join("bootstrap.json")] {
            assert!(OpenOptions::new().write(true).open(path).is_err());
            assert!(fs::remove_file(path).is_err());
        }
        if closing {
            closing_proof = Some(
                closing_fixture::Parent {
                    root: &root,
                    runtime: &runtime,
                    helper: &helper,
                    config: &config,
                    input: &e,
                    binding: &binding,
                    actor: &mut actor,
                    custody: &custody,
                    listener: &mut listener,
                }
                .run()
                .await,
            );
        }
        marker(&root.join("authorization-server-checked.json")).await;
        let pin = if closing {
            None
        } else {
            Some(PinnedProcess::live(&created_stamp).unwrap())
        };
        if let Some(pin) = pin {
            pin.require_live().unwrap();
            // Only this isolated no-SQL fixture: owned root Drop kills/waits. This
            // is NOT application abort cleanup or permission to release a workflow.
            drop(actor.child.take());
            pin.wait_for_exit().unwrap();
        }
        Some(observed)
    } else {
        None
    };
    // Only the new closing fixture intentionally crossed startup; its OWNED
    // teardown gets a fresh test budget, never an updater startup extension.
    let deadline = if closing {
        Instant::now() + Duration::from_secs(10)
    } else {
        deadline
    };
    while (!entry && !actor.child.as_mut().unwrap().exited().unwrap()) || !rogue.exited().unwrap() {
        assert!(
            Instant::now() < deadline,
            "Original created/rogue child exit unknown"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    if !entry {
        marker(&root.as_path().join("created-checked.json")).await;
    }
    marker(&root.as_path().join("worker-checked.json")).await;
    marker(&root.as_path().join("rogue-checked.json")).await;
    let created_stdout = fs::read_to_string(helper.join("stdout.log")).unwrap();
    let rogue_stdout = fs::read_to_string(root.as_path().join("rogue.stdout")).unwrap();
    if !entry {
        assert!(
            created_stdout.contains("test result: ok. 1 passed; 0 failed; 0 ignored;"),
            "{created_stdout}"
        );
    }
    assert!(
        rogue_stdout.contains("test result: ok. 1 passed; 0 failed; 0 ignored;"),
        "{rogue_stdout}"
    );
    publish(&root.as_path().join("stop-worker"), &true);
    let worker_exit = loop {
        if let Some(s) = custody.physical_test_child().try_wait().unwrap() {
            break s;
        }
        assert!(Instant::now() < deadline, "Original worker exit unknown");
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert!(worker_exit.success());
    // A signalled root process can precede the Job's active-process accounting.
    // Observe this same owned Job until it is empty; exit alone is insufficient.
    while !custody.physical_test_child().tree_is_empty().unwrap() {
        assert!(
            Instant::now() < deadline,
            "Original worker Job drain unknown"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for reader in wr {
        let _ = reader.join().unwrap();
    }
    domain.terminate_tree().unwrap();
    while domain.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "Domain holder exit unknown");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    while !domain.tree_is_empty().unwrap() {
        assert!(
            Instant::now() < deadline,
            "Original domain Job drain unknown"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        fs::read(runtime.join("update-state/updates.sqlite")).unwrap(),
        sentinel
    );
    assert!(!runtime.join("update-state/owner.lock").exists());
    let client: serde_json::Value = if closing {
        serde_json::json!({"actualProcess":created_stamp,"entryState":entry_observation.unwrap(),
            "liveBeforeClosing":true,"inputPinsDenyWriteDelete":true,"termination":"normal_cli_exit_after_direct_keeper_ack"})
    } else if let Some(observation) = entry_observation {
        serde_json::json!({"actualProcess":created_stamp,"entryState":observation,
            "liveBeforeFixtureTermination":true,"inputPinsDenyWriteDelete":true,
            "termination":"owned_fixture_drop_only_not_application_abort"})
    } else {
        serde_json::from_slice(&fs::read(root.as_path().join("created-checked.json")).unwrap())
            .unwrap()
    };
    assert_eq!(
        client["actualProcess"],
        serde_json::to_value(&created_stamp).unwrap()
    );
    let mut proof_value = serde_json::json!({"schemaVersion":1,"kind":"keeper_creation_native_unit_proof","platform":"windows","passed":true,"build":crate::build_identity(),
        "syntheticRoleHistory":true,"actualBridgeStartProved":false,"mixedSdkWorkflowProved":false,"keeper":keeper,"worker":worker_stamp,"created":created_stamp,"rogue":rogue_stamp,
        "client":client,"replies":replies,"workerExitCode":worker_exit.code(),"createdExited":true,"rogueExited":true,"originalJobEmpty":true,"domainJobEmpty":true,
        "noUpdaterSql":true,"windowsOpened":false,"networkStarted":false,"runtimeApplied":false,"installedRuntimeApplied":false});
    if entry {
        proof_value["kind"] = if abort {
            "bridge_abort_intent_native_unit_proof"
        } else {
            "bridge_owner_entry_retention_native_unit_proof"
        }
        .into();
        if abort {
            proof_value["abortIntent"] =
                serde_json::from_slice(&fs::read(root.join("abort-intent-checked.json")).unwrap())
                    .unwrap();
        }
        proof_value["syntheticAuthorizationServer"] = true.into();
        proof_value["actualOriginalWorkerSessionAuthorized"] = false.into();
        proof_value["applicationAbortProved"] = false.into();
        proof_value["actualCliBinaryLaunched"] = false.into();
        proof_value["authorizationServer"] = serde_json::from_slice(
            &fs::read(root.join("authorization-server-checked.json")).unwrap(),
        )
        .unwrap();
    } else if authorization {
        proof_value["kind"] = "worker_bridge_authorization_client_native_unit_proof".into();
        proof_value["syntheticAuthorizationServer"] = true.into();
        proof_value["actualOriginalWorkerSessionAuthorized"] = false.into();
        for (key, name) in [
            ("authorizationClient", "authorization-client-checked.json"),
            ("authorizationServer", "authorization-server-checked.json"),
        ] {
            proof_value[key] = serde_json::from_slice(&fs::read(root.join(name)).unwrap()).unwrap();
        }
    }
    if closing {
        proof_value["kind"] = "bridge_abort_closing_native_unit_proof".into();
        proof_value["closing"] = closing_proof.unwrap();
        let raw = fs::read(helper.join("stderr.log")).unwrap();
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(proof.with_file_name("bridge-closing-entry-stderr.log"))
            .unwrap();
        output.write_all(&raw).unwrap();
        output.sync_all().unwrap();
        proof_value["actualCliBinaryLaunched"] = true.into();
        proof_value["updaterDescriptor"] = serde_json::to_value(&e.updater_descriptor).unwrap();
    }
    publish(&proof, &proof_value);
}
