//! Real named-pipe peer and retained Job proof; no updater DB or TCP listener.
use super::*;
use std::io::{Read, Write};
use winbridge_platform::ManagedChild;

const HELPER: &str = "supervisor::keeper_probe::discovery::tests::native::discovery_worker_helper";

#[tokio::test]
#[ignore = "Owned helper, launched only by the original discovery test"]
async fn discovery_worker_helper() {
    let (directory, binding): (PathBuf, KeeperBinding) =
        serde_json::from_slice(&fs::read("discovery-input.json").unwrap()).unwrap();
    let mut nomination = binding.clone();
    nomination.selection_sha256 = None;
    let capture = discover_original_keeper(&directory, &nomination)
        .await
        .unwrap();
    assert_eq!(capture.binding(), &binding);
    capture.require_current().unwrap();
    // Preserve and exercise the frozen legacy full-binding probe separately.
    let legacy = observe_original_keeper(&directory, &binding).await.unwrap();
    assert_eq!(legacy.binding(), &binding);
    let endpoint = ipc::endpoint(&directory, &binding.launch_id).unwrap();
    let mut q = KeeperDiscoveryRequest {
        keeper_discovery_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: nomination,
    };
    q.binding.worker.birth.push('1');
    let rejected: KeeperDiscoveryResponse =
        ipc::call(&endpoint, binding.coordinator.process_id, &q)
            .await
            .unwrap();
    assert!(matches!(
        rejected.result,
        KeeperProbeResult::Rejected { .. }
    ));
    // No SQL store exists at all. The retained handles must outlive the IPC
    // exchange but the capture deadline must still expire without renewal.
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    let short_window = ipc::TIMEOUT + Duration::from_millis(50);
    tokio::time::sleep(short_window).await;
    capture.require_current().unwrap();
    tokio::time::sleep(CAPTURE_TIMEOUT.saturating_sub(short_window) + Duration::from_millis(100))
        .await;
    assert!(capture.require_current().is_err());
    capture.require_original_processes().unwrap();
    eprintln!(
        "WINBRIDGE_DISCOVERY_CLIENT={}",
        serde_json::json!({
            "worker":binding.worker,"keeper":binding.coordinator,"selectionDiscovered":true,
            "legacyProbePreserved":true,"changedBindingRejected":true,"noJournalCreated":true,
            "captureOutlivesIpcTimeout":true,"captureExpired":true
        })
    );
}

#[tokio::test]
#[ignore = "Real Windows original-peer/Job discovery; isolated OS check, no network"]
async fn original_child_discovers_live_keeper_without_opening_updater_journal() {
    let proof = PathBuf::from(
        std::env::var_os("WINBRIDGE_KEEPER_DISCOVERY_NATIVE_PROOF")
            .expect("Explicit proof path required"),
    );
    let directory = tempfile::tempdir().unwrap();
    let keeper = infrastructure::stamp(std::process::id()).unwrap();
    let job = format!("Local\\WinBridge-Discovery-{}", uuid::Uuid::new_v4());
    let command = winbridge_protocol::ResolvedCommand {
        executable: std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned(),
        arguments: vec![
            "--exact".into(),
            HELPER.into(),
            "--ignored".into(),
            "--test-threads=1".into(),
            "--nocapture".into(),
        ],
        working_directory: directory.path().to_string_lossy().into_owned(),
        timeout_ms: 15000,
    };
    let (mut child, mut stdout, mut stderr) = ManagedChild::prepare(&command, Some(&job)).unwrap();
    let worker = infrastructure::stamp(child.id()).unwrap();
    let mut binding = query().0;
    binding.launch_id = uuid::Uuid::new_v4().to_string();
    binding.worker = worker.clone();
    binding.coordinator = keeper.clone();
    binding.job_name = job;
    let endpoint = ipc::endpoint(directory.path(), &binding.launch_id).unwrap();
    let mut listener = ipc::Listener::bind(&endpoint).unwrap();
    fs::write(
        directory.path().join("discovery-input.json"),
        serde_json::to_vec(&(directory.path(), &binding)).unwrap(),
    )
    .unwrap();
    let out = std::thread::spawn(move || {
        let mut b = Vec::new();
        stdout.read_to_end(&mut b).unwrap();
        b
    });
    let err = std::thread::spawn(move || {
        let mut b = Vec::new();
        stderr.read_to_end(&mut b).unwrap();
        b
    });
    eprintln!(
        "WINBRIDGE_DISCOVERY_SERVER={}",
        serde_json::json!({"keeper":keeper,"worker":worker})
    );
    child.resume().unwrap();
    let custody =
        crate::activation::ActivationKeeperCustody::probe_test_custody(child, binding.clone())
            .unwrap();
    let server = tokio::spawn(async move {
        let mut discovered = 0;
        let mut legacy = 0;
        for _ in 0..4 {
            let (mut stream, pid) =
                tokio::time::timeout(Duration::from_secs(10), listener.accept())
                    .await
                    .unwrap()
                    .unwrap();
            let bytes = ipc::read_bytes(&mut stream).await.unwrap();
            let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            if value.get("keeperDiscoveryVersion").is_some() {
                let q = serde_json::from_slice(&bytes).ok();
                let r = respond(
                    Some(custody.bootstrap_binding()),
                    q.as_ref(),
                    pid,
                    |pid, b| custody.require_bootstrap_peer(pid, b),
                );
                discovered += usize::from(matches!(r.result, KeeperProbeResult::Observed { .. }));
                ipc::write(&mut stream, &r).await.unwrap();
            } else {
                let q = serde_json::from_slice(&bytes).ok();
                let r = super::super::super::respond(
                    Some(custody.bootstrap_binding()),
                    q.as_ref(),
                    pid,
                    |pid, b| custody.require_bootstrap_peer(pid, b),
                );
                legacy += usize::from(matches!(r.result, KeeperProbeResult::Observed { .. }));
                ipc::write(&mut stream, &r).await.unwrap();
            }
        }
        (custody, discovered, legacy)
    });
    let mut nomination = binding.clone();
    nomination.selection_sha256 = None;
    let q = KeeperDiscoveryRequest {
        keeper_discovery_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: nomination,
    };
    let rejected: KeeperDiscoveryResponse =
        ipc::call(&endpoint, keeper.process_id, &q).await.unwrap();
    assert!(matches!(
        rejected.result,
        KeeperProbeResult::Rejected { .. }
    ));
    let (mut custody, discovered, legacy) = server.await.unwrap();
    assert_eq!((discovered, legacy), (1, 1));
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(v) = custody.physical_test_child().try_wait().unwrap() {
            break v;
        }
        assert!(
            Instant::now() < deadline,
            "Original discovery helper did not exit"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    let stdout = String::from_utf8_lossy(&out.join().unwrap()).into_owned();
    let stderr = String::from_utf8_lossy(&err.join().unwrap()).into_owned();
    assert!(status.success(), "stdout={stdout}; stderr={stderr}");
    while !custody.physical_test_child().tree_is_empty().unwrap() {
        assert!(
            Instant::now() < deadline,
            "Original discovery Job did not empty"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let marker = "WINBRIDGE_DISCOVERY_CLIENT=";
    let start = stderr.find(marker).expect("Missing exact-child evidence") + marker.len();
    let client: serde_json::Value =
        serde_json::from_str(stderr[start..].lines().next().unwrap()).unwrap();
    assert_eq!(client["worker"], serde_json::to_value(&worker).unwrap());
    assert_eq!(client["keeper"], serde_json::to_value(&keeper).unwrap());
    let report = serde_json::json!({"schemaVersion":1,"kind":"keeper_discovery_native_unit_proof","platform":"windows","passed":true,
        "build":crate::build_identity(),"scope":"real OS peer/Job/discovery; synthetic role history, no updater workflow",
        "syntheticRoleHistory":true,"keeper":keeper,"worker":worker,"client":client,"wrongPeerRejected":true,
        "discoveredResponses":discovered,"legacyResponses":legacy,"childExitCode":status.code(),"originalJobEmpty":true,
        "readersFinished":true,"runtimeApplied":false,"installedRuntimeApplied":false,"windowsOpened":false,"networkUsed":false});
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(proof)
        .unwrap()
        .write_all(&serde_json::to_vec_pretty(&report).unwrap())
        .unwrap();
}
