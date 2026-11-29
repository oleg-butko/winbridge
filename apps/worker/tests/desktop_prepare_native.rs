//! Explicit actual GUI gate. Local IPC only; never installed runtime/Main33.
#![cfg(all(windows, feature = "update-validation"))]
use serde::Deserialize;
use serde_json::json;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use winbridge_platform::ManagedChild;
use winbridge_protocol::{update::*, ArtifactRole, ResolvedCommand};
use winbridge_update::{
    artifact::query_image,
    installed_set::{InstalledArtifact, InstalledSetManifest, MANIFEST_NAME},
    journal::UpdateJournal,
};
use winbridge_worker::update_validation::{BackupFault, Fault, Input};

#[path = "desktop_prepare_native/idle_cpu.rs"]
mod idle_cpu;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Gate {
    root: PathBuf,
    source: PathBuf,
    archive: PathBuf,
    target: UpdateSourcePin,
    images: PathBuf,
    powershell: PathBuf,
    validation_cache: PathBuf,
    #[serde(default)]
    late_exit: bool,
    #[serde(default)]
    lost_reservation_ack: bool,
}
fn write(path: &Path, value: &impl serde::Serialize) {
    use std::io::Write;
    let mut file = fs::File::create_new(path).unwrap();
    file.write_all(&serde_json::to_vec_pretty(value).unwrap())
        .unwrap();
    file.sync_all().unwrap();
}
fn adapter(gate: &Gate) -> PathBuf {
    use std::os::windows::process::CommandExt;
    let source = gate.root.join("build-adapter.rs");
    let image = gate.root.join("build-adapter.exe");
    fs::write(&source,format!(r#"fn main(){{use std::os::windows::process::CommandExt;let s=std::process::Command::new({:?}).creation_flags(0x08000000).args(std::env::args_os().skip(1)).arg("-ValidationCacheDirectory").arg({:?}).arg("-ValidationWorkerBootstrap").status().expect("private desktop build adapter");std::process::exit(s.code().unwrap_or(1));}}"#,gate.powershell,gate.validation_cache)).unwrap();
    let output = std::process::Command::new("rustc.exe")
        .creation_flags(0x08000000)
        .arg("--edition=2021")
        .arg(source)
        .arg("-o")
        .arg(&image)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    image
}
fn capture(mut reader: winbridge_platform::OutputReader) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut result = Vec::new();
        let mut buf = [0; 16384];
        loop {
            let n = reader.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            let keep = n.min((4 * 1024 * 1024usize).saturating_sub(result.len()));
            result.extend_from_slice(&buf[..keep]);
        }
        result
    })
}
#[test]
#[ignore = "explicit owned Windows GUI fixture, no installed runtime/network"]
fn desktop_prepare_save_exit_reopen() {
    let input = PathBuf::from(
        std::env::var_os("WINBRIDGE_DESKTOP_GATE_INPUT").expect("explicit desktop gate input"),
    );
    let gate: Gate = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    assert_eq!(gate.root.file_name().unwrap(), "desktop-case");
    assert_eq!(gate.source, gate.root.parent().unwrap().join("source"));
    assert!(
        !gate.root.exists(),
        "Preserve previous attempt; no replay/slot reuse"
    );
    for path in [
        &gate.root,
        &gate.source,
        &gate.archive,
        &gate.images,
        &gate.validation_cache,
    ] {
        winbridge_platform::require_safe_path(path).unwrap();
        winbridge_platform::require_local_disk(path).unwrap();
    }
    assert_eq!(
        winbridge_update::sha256(&fs::read(&gate.archive).unwrap()),
        gate.target.archive_sha256
    );
    fs::create_dir(&gate.root).unwrap();
    if gate.late_exit {
        fs::File::create_new(gate.root.join("desktop-delay-exit")).unwrap();
    }
    let runtime = gate.root.join("runtime");
    fs::create_dir(&runtime).unwrap();
    for name in ["state", "packages", "secondary-доставка-🧪", "shared"] {
        fs::create_dir(gate.root.join(name)).unwrap();
    }
    fs::copy(
        &gate.archive,
        gate.root.join("packages").join(&gate.target.archive_name),
    )
    .unwrap();
    let worker_config = runtime.join("winbridge-worker.local.json");
    write(
        &worker_config,
        &json!({"schemaVersion":1,"instanceId":format!("desktop-gate-205-{}",uuid::Uuid::new_v4()),"nodeId":"desktop-validation","stateDirectory":gate.root.join("state"),"worker":{"keepRunningOnUiExit":true},"delivery":{"adapter":"shared-folder","root":gate.root.join("shared"),"namespace":"WinBridge"},"projects":[{"id":"source","workspaceRoot":gate.source,"allowDirectCommands":true,"maxConcurrentMutations":1,"recipes":[]},{"id":"secondary","workspaceRoot":gate.root.join("secondary-доставка-🧪"),"allowDirectCommands":true,"maxConcurrentMutations":1,"recipes":[]}]}),
    );
    let config = runtime.join("winbridge-update.local.json");
    write(
        &config,
        &json!({"schemaVersion":3,"sourceDirectory":gate.source,"runtimeDirectory":runtime,"workerConfigPath":worker_config,"sourcePackagesDirectory":gate.root.join("packages"),"build":{"powershellExecutable":adapter(&gate),"timeoutMs":600000}}),
    );
    write(
        &runtime.join("winbridge-desktop.local.json"),
        &json!({"schemaVersion":1,"workerConfigPath":"winbridge-worker.local.json","reportDirectory":gate.root.join("diagnostics")}),
    );
    let cfg = winbridge_update::load_config(&config).unwrap();
    let scope = winbridge_update::installation_scope(&cfg).unwrap();
    let info = UpdateJournal::open(&runtime.join("update-state"), &scope)
        .unwrap()
        .info()
        .unwrap();
    let mut artifacts = Vec::new();
    for (name, role) in [
        ("winbridge-worker.exe", ArtifactRole::Worker),
        ("winbridge-fixture.exe", ArtifactRole::Fixture),
        ("winbridge-desktop.exe", ArtifactRole::Desktop),
        ("winbridge-update.exe", ArtifactRole::Updater),
    ] {
        let path = runtime.join(name);
        fs::copy(gate.images.join(name), &path).unwrap();
        let query = query_image(&path, role).unwrap();
        assert!(!query.descriptor.build.source_dirty);
        assert_eq!(
            query.descriptor.build.source_commit.as_ref(),
            Some(&gate.target.source_commit)
        );
        assert_eq!(
            query.descriptor.build.source_manifest_sha256.as_ref(),
            Some(&gate.target.manifest_sha256)
        );
        artifacts.push(InstalledArtifact {
            name: name.into(),
            bytes: query.image.bytes,
            sha256: query.image.sha256,
            descriptor: query.descriptor,
        });
    }
    let manifest = InstalledSetManifest {
        schema_version: 1,
        kind: "winbridge_installed_set".into(),
        set_id: uuid::Uuid::new_v4().to_string(),
        installation_id: info.installation_id.clone(),
        scope_sha256: scope.clone(),
        artifacts,
    };
    write(&runtime.join(MANIFEST_NAME), &manifest);
    let config_sha = winbridge_update::sha256(&fs::read(&worker_config).unwrap());
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: format!("desktop-native-{}", uuid::Uuid::new_v4()),
        source: gate.target.clone(),
        expected: UpdateInstallationPin {
            installation_id: info.installation_id,
            scope_sha256: scope,
            worker_build_id: manifest.artifacts[0].descriptor.build.build_id.clone(),
            worker_config_sha256: config_sha.clone(),
            baseline_manifest_sha256: gate.target.manifest_sha256.clone(),
        },
    };
    let input = gate.root.join("desktop-input.json");
    write(
        &input,
        &Input {
            schema_version: 1,
            kind: "winbridge_desktop_main_validation".into(),
            root: gate.root.clone(),
            worker_config_sha256: config_sha,
            request,
            fault: if gate.lost_reservation_ack {
                Fault::DesktopReservationLostAck
            } else {
                Fault::None
            },
            final_backup: false,
            backup_fault: BackupFault::None,
            candidate_support: false,
            desktop_preparation: false,
            headless_preparation: false,
            compatible_drain: false,
            runtime: None,
            controller_url: None,
        },
    );
    // Only this test process sets its child's fixture namespace. Never mutate
    // any persisted tool/system/runtime configuration or expose the nonce.
    std::env::set_var("WINBRIDGE_DESKTOP_MAIN_INPUT", &input);
    std::env::set_var(
        "WINBRIDGE_DESKTOP_MAIN_INPUT_SHA256",
        winbridge_update::sha256(&fs::read(&input).unwrap()),
    );
    let command = ResolvedCommand {
        executable: runtime
            .join("winbridge-worker.exe")
            .to_string_lossy()
            .into(),
        arguments: vec![
            "--config".into(),
            worker_config.to_string_lossy().into(),
            "serve".into(),
        ],
        working_directory: runtime.to_string_lossy().into(),
        timeout_ms: 1500000,
    };
    let job = format!("WinBridge-desktop-root-{}", uuid::Uuid::new_v4());
    let (mut child, out, err) =
        ManagedChild::prepare_atomic_executable(&command, Some(&job), None).unwrap();
    std::env::remove_var("WINBRIDGE_DESKTOP_MAIN_INPUT");
    std::env::remove_var("WINBRIDGE_DESKTOP_MAIN_INPUT_SHA256");
    write(
        &gate.root.join("worker-process.json"),
        &json!({"pid":child.id(),"identity":child.identity(),"jobName":job,"image":winbridge_update::artifact::inspect_image(Path::new(&command.executable)).unwrap()}),
    );
    let out = capture(out);
    let err = capture(err);
    child.resume().unwrap();
    let until = Instant::now() + Duration::from_secs(1500);
    let mut status = None;
    while Instant::now() < until {
        status = child.try_wait().unwrap();
        if status.is_some() && child.tree_is_empty().unwrap() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if status.is_none() || !child.tree_is_empty().unwrap() {
        child.terminate_tree().unwrap();
    }
    let cleanup = Instant::now() + Duration::from_secs(15);
    while Instant::now() < cleanup
        && (child.try_wait().unwrap().is_none() || !child.tree_is_empty().unwrap())
    {
        std::thread::sleep(Duration::from_millis(25));
    }
    let confirmed = child.try_wait().unwrap().is_some() && child.tree_is_empty().unwrap();
    write(
        &gate.root.join("worker-cleanup.json"),
        &json!({"confirmed":confirmed,"status":status.as_ref().and_then(|s|s.code()),"originalJob":job}),
    );
    if !confirmed {
        child.close_unconfirmed();
        panic!("Owned GUI fixture Job cleanup unconfirmed; preserve original context and do not reuse slot");
    }
    fs::write(gate.root.join("worker-stdout.log"), out.join().unwrap()).unwrap();
    fs::write(gate.root.join("worker-stderr.log"), err.join().unwrap()).unwrap();
    assert!(
        status.is_some_and(|s| s.success()),
        "Inspect preserved worker-stderr.log and desktop-validation-error.json"
    );
    let proof: serde_json::Value =
        serde_json::from_slice(&fs::read(gate.root.join("desktop-validation.json")).unwrap())
            .unwrap();
    assert_eq!(proof["passed"], true);
    assert_eq!(proof["runtimeApplied"], false);
}
