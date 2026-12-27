//! Actual feature-gated product Main and an independent updater supervisor.
//! All four old roles and candidate helpers are real executables. No installed update.
#![cfg(all(windows, feature = "update-validation"))]
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use winbridge_protocol::{update::*, ArtifactRole, ResolvedCommand};
use winbridge_update::{
    artifact::{inspect_image, query_image},
    installed_set::{InstalledArtifact, InstalledSetManifest, MANIFEST_NAME},
    journal::UpdateJournal,
    shutdown::{ShutdownDeliveryState, ShutdownInspectionRequest},
};
use winbridge_worker::update_validation::{
    BackupFault, Fault, FixtureLayout, FixtureRuntimePin, Input,
};
#[path = "support/generation.rs"]
mod generation;
use generation::Generation;
#[path = "update_shutdown/activation_files.rs"]
mod activation_files;
#[path = "update_shutdown/activation_preparation.rs"]
mod activation_preparation;
#[path = "update_shutdown/activation_process.rs"]
mod activation_process;
#[path = "update_shutdown/activation_state.rs"]
mod activation_state;
#[path = "update_shutdown/activation_writer.rs"]
mod activation_writer;
#[path = "update_shutdown/bootstrap_helper.rs"]
mod bootstrap_helper;
#[path = "support/bootstrap_retirement.rs"]
mod bootstrap_retirement;
#[path = "update_shutdown/candidate_support.rs"]
mod candidate_support;
#[path = "update_shutdown/next_bootstrap.rs"]
mod next_bootstrap;
#[path = "update_shutdown/replacement.rs"]
mod replacement;
#[path = "update_shutdown/second_workflow.rs"]
mod second_workflow;
#[path = "update_shutdown/sentinel.rs"]
mod sentinel;
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GateInput {
    root: PathBuf,
    target: UpdateSourcePin,
    archive: PathBuf,
    old_images: PathBuf,
    powershell: PathBuf,
    validation_cache: PathBuf,
    #[serde(default)]
    supplemental: bool,
    #[serde(default)]
    final_backup: bool,
    #[serde(default)]
    backup_faults: bool,
    #[serde(default)]
    runtime_preparation: bool,
    #[serde(default)]
    runtime_replacement: bool,
    #[serde(default)]
    replacement_faults: bool,
    #[serde(default)]
    preparation_faults: bool,
    #[serde(default)]
    validation_updater: Option<PathBuf>,
    #[serde(default)]
    candidate_support: bool,
    #[serde(default)]
    desktop_preparation: bool,
    #[serde(default)]
    headless_preparation: bool,
    #[serde(default)]
    compatible_drain: bool,
    #[serde(default)]
    activation_preparation: bool,
    #[serde(default)]
    activation_files: bool,
    #[serde(default)]
    activation_process: bool,
    #[serde(default)]
    activation_state: bool,
    #[serde(default)]
    activation_writer: bool,
    #[serde(default)]
    activation_service: bool,
    #[serde(default)]
    activation_controller: bool,
    #[serde(default)]
    activation_lifetime: bool,
    #[serde(default)]
    lifetime_ready_loss: bool,
    #[serde(default)]
    resident_connection: bool,
    #[serde(default)]
    activation_finalization: bool,
    #[serde(default)]
    keeper_retirement: bool,
    #[serde(default)]
    next_bootstrap: bool,
    #[serde(default)]
    rollback_baseline: Option<SecondTarget>,
    #[serde(default)]
    standard_rollback: bool,
    #[serde(default)]
    unfinalized_rollback: bool,
    #[serde(default)]
    second_target: Option<SecondTarget>,
    #[serde(default)]
    main33_startup_timeouts: Option<[u64; 2]>,
    #[serde(default)]
    runtime: Option<FixtureRuntimePin>,
    #[serde(default)]
    controller_url: Option<String>,
    #[serde(default)]
    instance_id: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SecondTarget {
    source: UpdateSourcePin,
    archive: PathBuf,
}
/// Chosen by the exact test entry, never inferred from untrusted gate JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativeGenerationMode {
    Single,
    Two,
    UnfinalizedRollback,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum PreparationFault {
    #[default]
    None,
    ExistingDirectory,
    ChangedCandidate,
    HoldBeforeReceipt,
}
fn activation_trace_root(root: &FixtureLayout, id: &str) -> PathBuf {
    if root.runtime() == root.join("runtime") {
        root.to_path_buf()
    } else {
        root.runtime().join("update").join(id)
    }
}
// Cargo may hard-link debug/<bin> to deps/<bin-hash>. This is only a
// reproducible input under the script build-cache lease, never the runtime
// authority. FixtureLayout and RuntimeGuard still require single-link images.
fn cached_build_sha256(path: &Path) -> String {
    let file = fs::File::open(path).unwrap();
    assert!(file.metadata().unwrap().is_file());
    let mut bytes = Vec::new();
    file.take(256 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .unwrap();
    assert!(
        bytes.len() <= 256 * 1024 * 1024,
        "Bounded Cargo build artifact required"
    );
    winbridge_update::sha256(&bytes)
}
#[test]
fn cached_build_links_are_not_runtime_image_permissions() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("cargo-artifact.exe");
    let linked = temp.path().join("cargo-deps.exe");
    fs::write(&source, b"generated cache input").unwrap();
    fs::hard_link(&source, &linked).unwrap();
    assert_eq!(cached_build_sha256(&source), cached_build_sha256(&linked));
    assert!(winbridge_update::supervisor::image_sha256(&source)
        .unwrap_err()
        .contains("Hard-linked"));
    let runtime = temp.path().join("runtime-worker.exe");
    fs::copy(&source, &runtime).unwrap();
    assert_eq!(
        winbridge_update::supervisor::image_sha256(&runtime).unwrap(),
        cached_build_sha256(&source)
    );
}
fn write(path: &Path, value: &impl serde::Serialize) {
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(value).unwrap())
        .unwrap();
    file.sync_all().unwrap();
}
fn observe_after_owned_exit<T>(
    mut read: impl FnMut() -> Result<T, winbridge_update::journal::JournalError>,
) -> Result<(T, u32), winbridge_update::journal::JournalError> {
    let until = Instant::now() + Duration::from_secs(5);
    let mut retries = 0;
    loop {
        match read() {
            Ok(value) => return Ok((value, retries)),
            Err(error)
                if error.code == winbridge_update::journal::JournalErrorCode::Storage
                    && error.message.contains("disk I/O error")
                    && Instant::now() < until =>
            {
                retries += 1;
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(error) => return Err(error),
        }
    }
}
#[test]
fn post_crash_observation_retries_only_transient_read_io() {
    use winbridge_update::journal::{JournalError, JournalErrorCode};
    let mut calls = 0;
    let (value, retries) = observe_after_owned_exit(|| {
        calls += 1;
        if calls < 3 {
            Err(JournalError {
                code: JournalErrorCode::Storage,
                message: "disk I/O error".into(),
            })
        } else {
            Ok("same readonly observation")
        }
    })
    .unwrap();
    assert_eq!((value, retries, calls), ("same readonly observation", 2, 3));
    let mut calls = 0;
    let result: Result<((), u32), _> = observe_after_owned_exit(|| {
        calls += 1;
        Err(JournalError {
            code: JournalErrorCode::Corrupt,
            message: "disk I/O error in rejected typed data".into(),
        })
    });
    assert_eq!(result.unwrap_err().code, JournalErrorCode::Corrupt);
    assert_eq!(calls, 1);
}
fn adapter(input: &GateInput) -> PathBuf {
    if input.standard_rollback {
        return input.powershell.clone();
    }
    use std::os::windows::process::CommandExt;
    let source = input.root.join("build-adapter.rs");
    let image = input.root.join("build-adapter.exe");
    let bootstrap = if input.next_bootstrap {
        ".arg(\"-ValidationWorkerBootstrap\")"
    } else {
        ""
    };
    fs::write(&source, format!(r#"fn main(){{use std::os::windows::process::CommandExt;let s=std::process::Command::new({:?}).creation_flags(0x08000000).args(std::env::args_os().skip(1)).arg("-ValidationCacheDirectory").arg({:?}){bootstrap}.status().expect("private build adapter");std::process::exit(s.code().unwrap_or(1));}}"#, input.powershell, input.validation_cache)).unwrap();
    let output = std::process::Command::new("rustc.exe")
        .creation_flags(0x08000000)
        .args(["--edition=2021"])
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
fn setup(
    input: &GateInput,
    fault: Fault,
    adapter: &Path,
    backup_fault: BackupFault,
    preparation_fault: PreparationFault,
    replacement_fault: replacement::ReplacementFault,
) -> (FixtureLayout, PathBuf, InstalledSetManifest) {
    let label = if replacement_fault != replacement::ReplacementFault::None {
        format!("{fault:?}-Replacement{replacement_fault:?}")
    } else if preparation_fault != PreparationFault::None {
        format!("{fault:?}-Preparation{preparation_fault:?}")
    } else if backup_fault == BackupFault::None {
        format!("{fault:?}")
    } else {
        format!("{fault:?}-{backup_fault:?}")
    };
    let root = input.root.join(label);
    fs::create_dir(&root).unwrap();
    let runtime = input
        .runtime
        .as_ref()
        .map(|r| r.directory.clone())
        .unwrap_or_else(|| root.join("runtime"));
    if input.runtime.is_none() {
        fs::create_dir(&runtime).unwrap();
    } else {
        assert!(
            input.activation_writer
                && fault == Fault::None
                && backup_fault == BackupFault::None
                && preparation_fault == PreparationFault::None
                && replacement_fault == replacement::ReplacementFault::None,
            "One clean activation case may reserve the stable runtime"
        );
    }
    let root = FixtureLayout::bind(
        &root,
        input.runtime.as_ref(),
        &winbridge_build_identity::build_identity(),
    )
    .unwrap();
    let runtime = root.runtime();
    if input.runtime.is_some() {
        assert_eq!(
            cached_build_sha256(Path::new(env!("CARGO_BIN_EXE_winbridge-worker"))),
            root.initial_worker_sha256().unwrap(),
            "Build the exact validation worker before reserving its stable runtime"
        );
        let allowed = [
            "winbridge-worker.exe",
            "winbridge-test-runtime.json",
            ".winbridge-test-runtime.lock",
            "winbridge-activation-runtime.json",
        ];
        for entry in fs::read_dir(runtime).unwrap() {
            let entry = entry.unwrap();
            assert!(
                entry.file_type().unwrap().is_file()
                    && allowed.contains(&entry.file_name().to_str().unwrap()),
                "Pre-existing stable runtime content preserved; explicit archive required"
            );
        }
    }
    fs::create_dir(root.join("state")).unwrap();
    fs::create_dir(root.join("packages")).unwrap();
    fs::copy(
        &input.archive,
        root.join("packages").join(&input.target.archive_name),
    )
    .unwrap();
    if let Some(next) = &input.second_target {
        let name = &next.source.archive_name;
        assert!(
            name.starts_with("winbridge-")
                && name.ends_with(".zip")
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        );
        assert_ne!(name, &input.target.archive_name);
        assert_ne!(next.source.source_commit, input.target.source_commit);
        assert_ne!(
            Some(&next.source.source_commit),
            winbridge_build_identity::build_identity()
                .source_commit
                .as_ref()
        );
        assert_eq!(
            cached_build_sha256(&next.archive),
            next.source.archive_sha256
        );
        fs::copy(&next.archive, root.join("packages").join(name)).unwrap();
    }
    if input.desktop_preparation || input.headless_preparation {
        assert!(!(input.desktop_preparation && input.headless_preparation));
        assert_eq!(winbridge_update::journal::UPDATE_SCHEMA_VERSION, 27);
        assert!(input.runtime.is_some() && input.second_target.is_some());
        write(
            &runtime.join("winbridge-desktop.local.json"),
            &json!({
                "schemaVersion":1, "workerConfigPath":"winbridge-worker.local.json",
                "reportDirectory":root.join("desktop-diagnostics")
            }),
        );
    }
    let worker_config = runtime.join("winbridge-worker.local.json");
    let mut worker_settings = json!({"schemaVersion":1,"instanceId":input.instance_id.clone().unwrap_or_else(||format!("shutdown-{}",uuid::Uuid::new_v4())),"nodeId":"shutdown-main-test","stateDirectory":root.join("state"),"worker":{"keepRunningOnUiExit":true},"projects":[{"id":"source","workspaceRoot":input.root.join("source"),"allowDirectCommands":true,"maxConcurrentMutations":1,"recipes":[]}]});
    if input.next_bootstrap {
        fs::create_dir(root.join("bootstrap-fixture")).unwrap();
        worker_settings["projects"].as_array_mut().unwrap().push(json!({"id":"bootstrap-fixture","workspaceRoot":root.join("bootstrap-fixture"),"allowDirectCommands":true,"maxConcurrentMutations":1,"recipes":[]}));
    }
    if let Some(url) = &input.controller_url {
        worker_settings["worker"]["controllerUrl"] = json!(url);
    }
    write(&worker_config, &worker_settings);
    let config = runtime.join("winbridge-update.local.json");
    let mut update_settings = json!({"schemaVersion":3,"sourceDirectory":input.root.join("source"),"runtimeDirectory":runtime,"workerConfigPath":worker_config,"sourcePackagesDirectory":root.join("packages"),"build":{"powershellExecutable":adapter,"timeoutMs":300000}});
    if input.standard_rollback {
        assert!(input.rollback_baseline.is_some());
        let cache = input.validation_cache.join("standard-rollback-runtime");
        fs::create_dir_all(&cache).unwrap();
        update_settings["schemaVersion"] = json!(4);
        update_settings["installation"] = json!({"schemaVersion":1,"cargoExecutable":env!("CARGO"),"compilerCacheDirectory":cache});
    }
    write(&config, &update_settings);
    let cfg = winbridge_update::load_config(&config).unwrap();
    let scope = winbridge_update::installation_scope(&cfg).unwrap();
    let info = UpdateJournal::open(&runtime.join("update-state"), &scope)
        .unwrap()
        .info()
        .unwrap();
    if let Some(baseline) = input
        .rollback_baseline
        .as_ref()
        .filter(|_| !input.standard_rollback)
    {
        assert!(info.active_update_id.is_none());
        let directory = root.join("rollback-updater-before");
        fs::create_dir(&directory).unwrap();
        let snapshot = directory.join("updates.sqlite");
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&snapshot)
            .unwrap();
        {
            let original = rusqlite::Connection::open_with_flags(
                runtime.join("update-state/updates.sqlite"),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            let mut saved = rusqlite::Connection::open_with_flags(
                &snapshot,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
            )
            .unwrap();
            rusqlite::backup::Backup::new(&original, &mut saved)
                .unwrap()
                .run_to_completion(128, Duration::from_millis(10), None)
                .unwrap();
        }
        file.sync_all().unwrap();
        assert_eq!(UpdateJournal::inspect(&directory).unwrap(), info);
        write(
            &directory.join("snapshot.json"),
            &json!({
                "journal": info,
                "databaseSha256": cached_build_sha256(&snapshot),
                "baselineManifestSha256": baseline.source.manifest_sha256,
            }),
        );
    }
    let mut artifacts = Vec::new();
    for (name, role) in [
        ("winbridge-worker.exe", ArtifactRole::Worker),
        ("winbridge-fixture.exe", ArtifactRole::Fixture),
        ("winbridge-desktop.exe", ArtifactRole::Desktop),
        ("winbridge-update.exe", ArtifactRole::Updater),
    ] {
        let original = if role == ArtifactRole::Updater
            && (input.preparation_faults || input.replacement_faults || input.activation_files)
        {
            input
                .validation_updater
                .as_ref()
                .expect("Explicit validation updater")
                .clone()
        } else if role == ArtifactRole::Worker {
            PathBuf::from(env!("CARGO_BIN_EXE_winbridge-worker"))
        } else {
            input.old_images.join(name)
        };
        let path = runtime.join(name);
        fs::copy(original, &path).unwrap();
        let query = query_image(&path, role).unwrap();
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
    if input.final_backup {
        seed_history(&worker_config, runtime, &root, input.activation_service);
    }
    let config_sha = winbridge_update::sha256(&fs::read(&worker_config).unwrap());
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: format!("main-shutdown-{fault:?}"),
        source: input.target.clone(),
        expected: UpdateInstallationPin {
            installation_id: info.installation_id,
            scope_sha256: scope,
            worker_build_id: manifest.artifacts[0].descriptor.build.build_id.clone(),
            worker_config_sha256: config_sha.clone(),
            baseline_manifest_sha256: input
                .rollback_baseline
                .as_ref()
                .map_or(&input.target, |baseline| &baseline.source)
                .manifest_sha256
                .clone(),
        },
    };
    if input.standard_rollback {
        let baseline = input.rollback_baseline.as_ref().unwrap();
        winbridge_update::runtime_replacement::prepare_rollback_checkpoint(
            &cfg,
            &request.idempotency_key,
            &baseline.archive,
            &baseline.source.archive_sha256,
            &root.join("rollback-updater-before"),
        )
        .unwrap();
    }
    write(
        &root.join("input.json"),
        &Input {
            schema_version: if input.runtime.is_some() { 2 } else { 1 },
            kind: "winbridge_shutdown_main_validation".into(),
            root: root.to_path_buf(),
            worker_config_sha256: config_sha,
            request,
            fault,
            final_backup: input.final_backup,
            backup_fault,
            candidate_support: input.candidate_support,
            desktop_preparation: input.desktop_preparation,
            headless_preparation: input.headless_preparation,
            compatible_drain: input.compatible_drain,
            runtime: input.runtime.clone(),
            controller_url: input.controller_url.clone(),
        },
    );
    (root, worker_config, manifest)
}
fn capture(mut reader: winbridge_platform::OutputReader) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut result = Vec::new();
        let mut buffer = [0u8; 16384];
        loop {
            let n = reader.read(&mut buffer).unwrap();
            if n == 0 {
                break;
            }
            let keep = n.min((2 * 1024 * 1024usize).saturating_sub(result.len()));
            result.extend_from_slice(&buffer[..keep]);
        }
        result
    })
}
struct LockHolder {
    child: winbridge_platform::ManagedChild,
    output: (
        std::thread::JoinHandle<Vec<u8>>,
        std::thread::JoinHandle<Vec<u8>>,
    ),
}
impl LockHolder {
    fn start(root: &FixtureLayout) -> Self {
        let command = ResolvedCommand {
            executable: std::env::current_exe().unwrap().to_string_lossy().into(),
            arguments: vec![
                "--exact".into(),
                "instance_lock_holder_process".into(),
                "--ignored".into(),
                "--nocapture".into(),
                "--skip".into(),
                format!("lock-root={}", root.display()),
            ],
            working_directory: root.to_string_lossy().into(),
            timeout_ms: 900000,
        };
        let (mut child, out, err) = winbridge_platform::ManagedChild::prepare_atomic_executable(
            &command,
            Some(&format!(
                "WinBridge-shutdown-lock-holder-{}",
                uuid::Uuid::new_v4()
            )),
            None,
        )
        .unwrap();
        let output = (capture(out), capture(err));
        child.resume().unwrap();
        Self { child, output }
    }
    fn released(&mut self) {
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                assert!(s.success());
                break;
            }
            assert!(Instant::now() < until, "Owned lock helper did not release");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(self.child.tree_is_empty().unwrap());
    }
    fn finish(mut self, root: &FixtureLayout) {
        self.child.terminate_tree().unwrap();
        fs::write(
            root.join("lock-helper-stdout.log"),
            self.output.0.join().unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("lock-helper-stderr.log"),
            self.output.1.join().unwrap(),
        )
        .unwrap();
    }
}
#[test]
#[ignore = "Owned lock helper; invoked only by the supplemental native parent"]
fn instance_lock_holder_process() {
    let root = PathBuf::from(
        std::env::args()
            .find_map(|s| s.strip_prefix("lock-root=").map(str::to_owned))
            .expect("Explicit owned lock root"),
    );
    let input: Input = serde_json::from_slice(&fs::read(root.join("input.json")).unwrap()).unwrap();
    assert_eq!(
        input.root.canonicalize().unwrap(),
        root.canonicalize().unwrap()
    );
    assert_eq!(input.fault, Fault::DelayedInstanceLock);
    let root = input.fixture_layout().unwrap();
    let until = Instant::now() + Duration::from_secs(900);
    while !root.join("request-instance-lock.json").is_file() {
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(20));
    }
    let sup: SupervisorRecord =
        serde_json::from_slice(&fs::read(root.join("supervisor.json")).unwrap()).unwrap();
    let saved =
        UpdateJournal::inspect_shutdown(&root.runtime().join("update-state"), &sup.spec.update_id)
            .unwrap()
            .unwrap();
    assert!(matches!(
        saved.delivery,
        ShutdownDeliveryState::Acknowledged { .. }
    ));
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(root.join("state/worker.lock"))
        .unwrap();
    assert_eq!(
        winbridge_platform::file_identity(&file).unwrap(),
        saved.intent.binding.worker_state.lock_identity
    );
    // Weak::upgrade stops succeeding before the final Arc destructor has
    // necessarily closed every field. Wait for the actual byte lock, retaining
    // the same already-opened original file; never create/rebind a lock.
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        match fs2::FileExt::try_lock_exclusive(&file) {
            Ok(()) => break,
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.raw_os_error() == fs2::lock_contended_error().raw_os_error() =>
            {
                assert!(
                    Instant::now() < until,
                    "Original instance lock did not retire: {e}"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("Original lock acquisition failed: {e}"),
        }
    }
    assert_eq!(
        winbridge_platform::file_identity(&file).unwrap(),
        saved.intent.binding.worker_state.lock_identity
    );
    write(
        &root.join("instance-lock-holder.json"),
        &json!({"process":winbridge_platform::infrastructure::stamp(std::process::id()).unwrap(),"state":saved.intent.binding.worker_state,"attemptId":saved.intent.attempt_id}),
    );
    write(
        &root.join("instance-lock-held.json"),
        &json!({"proofPublished":true}),
    );
    let until = Instant::now() + Duration::from_secs(60);
    while !root.join("release-instance-lock.json").is_file() {
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(file);
}
fn before_exit_crash(root: &FixtureLayout, directory: &Path) -> serde_json::Value {
    let before: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("worker-proof.json")).unwrap()).unwrap();
    assert_eq!(before["requestShutdownCount"], 1);
    let sup: SupervisorRecord = serde_json::from_value(before["supervisor"].clone()).unwrap();
    let shutdown = UpdateJournal::inspect_shutdown(directory, &sup.spec.update_id)
        .unwrap()
        .unwrap();
    assert!(matches!(
        shutdown.delivery,
        ShutdownDeliveryState::Acknowledged { .. }
    ));
    assert!(
        winbridge_platform::infrastructure::matches(&shutdown.intent.binding.worker.process)
            .unwrap()
    );
    assert!(winbridge_platform::infrastructure::matches(sup.process.as_ref().unwrap()).unwrap());
    let (_, state) = UpdateJournal::read_snapshot(directory, Some(&sup.spec.update_id)).unwrap();
    let state = state.unwrap();
    assert_eq!(state.phase, UpdatePhase::Stopping);
    json!({"fault":Fault::SupervisorCrashBeforeExit,"beforeMainExit":before,"shutdown":shutdown,"root":state,"mainAndSupervisorAliveBeforeCrash":true,"physicalCustodyAfterExit":false})
}

fn restart_refused(worker: &Path, config: &Path, root: &FixtureLayout, update_id: &str) {
    let command = ResolvedCommand {
        executable: worker.to_string_lossy().into(),
        arguments: vec![
            "--config".into(),
            config.to_string_lossy().into(),
            "serve".into(),
        ],
        working_directory: root.to_string_lossy().into(),
        timeout_ms: 30000,
    };
    let (mut child, stdout, stderr) = winbridge_platform::ManagedChild::prepare_atomic_executable(
        &command,
        Some(&format!(
            "WinBridge-shutdown-restart-denied-{}",
            uuid::Uuid::new_v4()
        )),
        None,
    )
    .unwrap();
    let capture = (capture(stdout), capture(stderr));
    child.resume().unwrap();
    let until = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break Some(s);
        }
        if Instant::now() >= until {
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    child.terminate_tree().unwrap();
    let stdout = capture.0.join().unwrap();
    let stderr = capture.1.join().unwrap();
    assert!(!status
        .expect("Ordinary Main restart did not refuse pending update")
        .success());
    assert!(stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&stderr).contains(update_id)
            && !String::from_utf8_lossy(&stderr).contains("WinBridge worker ready:"),
        "{}",
        String::from_utf8_lossy(&stderr)
    );
}

fn seed_history(config: &Path, runtime: &Path, root: &FixtureLayout, pause: bool) {
    use winbridge_protocol::{
        CommandSource, LocalRequest, LocalResponse, TaskStatus, TaskSubmission,
    };
    let worker = winbridge_worker::Worker::open_file(config).unwrap();
    // fixture writes runs.log in cwd. Keep that generated side effect in the
    // explicitly preserved build cache, outside verified source inputs.
    fs::create_dir_all(root.parent().unwrap().join("source/target/history-seed")).unwrap();
    let submission = TaskSubmission {
        protocol_version: 1,
        request_id: "backup-history".into(),
        project_id: "source".into(),
        idempotency_key: "backup-history".into(),
        timeout_ms: 10000,
        snapshot_id: None,
        command: CommandSource::Direct {
            executable: runtime
                .join("winbridge-fixture.exe")
                .to_string_lossy()
                .into(),
            arguments: vec!["success".into()],
            working_directory: "target/history-seed".into(),
        },
    };
    let LocalResponse::Task { task } = worker.handle(LocalRequest::Submit {
        request: submission.clone(),
    }) else {
        panic!("History task rejected")
    };
    let id = task.task_id.clone();
    let until = Instant::now() + Duration::from_secs(15);
    loop {
        worker.schedule().unwrap();
        let LocalResponse::Task { task } = worker.handle(LocalRequest::GetTask {
            task_id: id.clone(),
        }) else {
            panic!("History task missing")
        };
        if task.status.is_terminal() && worker.is_idle() {
            assert_eq!(task.status, TaskStatus::Succeeded);
            break;
        }
        assert!(Instant::now() < until, "History seed task did not finish");
        std::thread::sleep(Duration::from_millis(10));
    }
    let LocalResponse::Task { task } = worker.handle(LocalRequest::Submit {
        request: submission,
    }) else {
        panic!("History duplicate rejected")
    };
    assert_eq!(task.task_id, id);
    if pause {
        use winbridge_protocol::{
            QueueControlCommand, QueueControlRequest, QueueControlResult, QueueMode,
        };
        let response = worker.handle_queue_control(QueueControlRequest {
            queue_control_version: 1,
            context: worker.request_context().unwrap(),
            command: QueueControlCommand::Set {
                command_id: "main25-user-pause".into(),
                expected_revision: "0".into(),
                mode: QueueMode::Paused,
            },
        });
        assert!(matches!(
            response.result,
            QueueControlResult::Applied { .. }
        ));
        write(&root.join("seed-user-pause.json"), &response);
    }
    worker.stop();
    drop(worker);
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(root.join("state/worker.lock"))
        .unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        match fs2::FileExt::try_lock_exclusive(&lock) {
            Ok(()) => {
                fs2::FileExt::unlock(&lock).unwrap();
                break;
            }
            Err(_) => {
                assert!(
                    Instant::now() < until,
                    "History seed retained instance lock"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}
fn journal_rows(path: &Path) -> (String, usize, usize) {
    journal_rows_except(path, &[])
}
fn journal_rows_except(path: &Path, skip: &[&str]) -> (String, usize, usize) {
    let c = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap();
    let mut q = c
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .unwrap();
    let names: Vec<String> = q
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut data = Vec::new();
    for name in names {
        if skip.contains(&name.as_str()) {
            continue;
        }
        assert!(name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
        let mut q = c
            .prepare(&format!("SELECT * FROM {name} ORDER BY rowid"))
            .unwrap();
        let count = q.column_count();
        let rows = q
            .query_map([], |r| {
                (0..count)
                    .map(|i| r.get::<_, rusqlite::types::Value>(i))
                    .collect::<Result<Vec<_>, _>>()
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        data.push((name, format!("{rows:?}")));
    }
    let tasks: i64 = c
        .query_row("SELECT count(*) FROM tasks", [], |r| r.get(0))
        .unwrap();
    let output: i64 = c
        .query_row("SELECT count(*) FROM output", [], |r| r.get(0))
        .unwrap();
    (
        winbridge_update::sha256(&serde_json::to_vec(&data).unwrap()),
        usize::try_from(tasks).unwrap(),
        usize::try_from(output).unwrap(),
    )
}
fn journal_bytes(root: &Path) -> serde_json::Value {
    let mut files = Vec::new();
    for name in ["journal.sqlite", "journal.sqlite-wal"] {
        let p = root.join("state").join(name);
        // A readonly SQLite connection can create an empty WAL coordination
        // file. Only that absent/empty distinction is ignored; every frame and
        // every byte of the main journal remains covered by its exact digest.
        let digest = p.is_file().then(|| fs::read(&p).unwrap()).and_then(|b| {
            if name.ends_with("-wal") && b.is_empty() {
                None
            } else {
                Some(winbridge_update::sha256(&b))
            }
        });
        files.push((name, digest));
    }
    serde_json::to_value(files).unwrap()
}
#[test]
fn journal_fingerprint_allows_only_empty_wal_creation_and_detects_data_changes() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("state")).unwrap();
    let main = root.path().join("state/journal.sqlite");
    let wal = root.path().join("state/journal.sqlite-wal");
    fs::write(&main, b"main bytes").unwrap();
    let before = journal_bytes(root.path());
    fs::write(&wal, []).unwrap();
    assert_eq!(journal_bytes(root.path()), before);
    fs::write(&wal, b"committed frame").unwrap();
    let framed = journal_bytes(root.path());
    assert_ne!(framed, before);
    fs::write(&wal, b"changed frame").unwrap();
    assert_ne!(journal_bytes(root.path()), framed);
    fs::write(&wal, []).unwrap();
    fs::write(&main, b"changed main").unwrap();
    assert_ne!(journal_bytes(root.path()), before);
}
fn prepare_runtime(
    root: &FixtureLayout,
    sup: &Generation,
    fault: PreparationFault,
) -> serde_json::Value {
    let mut request: SupervisorRequest = sup
        .request(15, SupervisorAction::ObserveStateBackup)
        .unwrap();
    assert_eq!(
        winbridge_update::sha256(request.token.as_bytes()),
        sup.spec.token_sha256
    );
    request.contract_version = 16;
    request.action = SupervisorAction::ObserveRuntimeFiles;
    let rt = tokio::runtime::Runtime::new().unwrap();
    let call = |q: &SupervisorRequest| -> UpdatePreparationView {
        let response: SupervisorResponse = rt
            .block_on(winbridge_transport::supervisor::call_with_timeout(
                &sup.spec.endpoint,
                sup.process.as_ref().unwrap().process_id,
                q,
                winbridge_transport::supervisor::CONTROL_TIMEOUT,
            ))
            .unwrap();
        assert_eq!(response.contract_version, 16);
        assert!(response.error.is_none(), "{:?}", response.error);
        let view = response.preparation.unwrap();
        assert_eq!(view.schema_version, 8);
        view
    };
    let until = Instant::now() + Duration::from_secs(65);
    let before = loop {
        let view = call(&request);
        assert!(view.driver_error.is_none(), "{:?}", view.driver_error);
        assert_eq!(
            view.candidate_state_backup.as_ref().unwrap().phase,
            CandidateStateBackupPhase::Verified
        );
        if !view.driver_active
            && view
                .candidate_shutdown
                .as_ref()
                .unwrap()
                .physical_custody_held
        {
            break view;
        }
        assert!(
            Instant::now() < until,
            "Backup driver did not retire into original custody"
        );
        std::thread::sleep(Duration::from_millis(25));
    };
    assert!(before
        .runtime_preparation
        .as_ref()
        .unwrap()
        .attempt_id
        .is_none());
    if fault != PreparationFault::None {
        return prepare_runtime_fault(root, sup, request, &call, before, fault);
    }
    let directory = root.runtime().join("update-state");
    let id = &sup.spec.update_id;
    let source_bytes = journal_bytes(root);
    let baseline = UpdateJournal::inspect_runtime_baseline(&directory, id)
        .unwrap()
        .receipt
        .unwrap();
    let mut old_images = baseline.installed.images.clone();
    old_images.push(baseline.installed.manifest_file.clone());
    let source_files = UpdateJournal::inspect_candidate_artifacts(&directory, id)
        .unwrap()
        .inspection
        .artifacts
        .into_iter()
        .map(|a| a.image)
        .collect::<Vec<_>>();
    let preimages = UpdateJournal::inspect_runtime_preimages(&directory, id)
        .unwrap()
        .receipt
        .unwrap();
    // A new action cannot acquire a new meaning through a frozen v15 request.
    let mut invalid = request.clone();
    invalid.contract_version = 15;
    invalid.action = SupervisorAction::PrepareRuntimeFiles;
    let refused: SupervisorResponse = rt
        .block_on(winbridge_transport::supervisor::call_with_timeout(
            &sup.spec.endpoint,
            sup.process.as_ref().unwrap().process_id,
            &invalid,
            winbridge_transport::supervisor::CONTROL_TIMEOUT,
        ))
        .unwrap();
    assert!(refused.error.is_some());
    assert!(UpdateJournal::inspect_runtime_preparation(&directory, id)
        .unwrap()
        .is_none());
    request.action = SupervisorAction::PrepareRuntimeFiles;
    let admitted = call(&request);
    let attempt = admitted
        .runtime_preparation
        .as_ref()
        .unwrap()
        .attempt_id
        .clone()
        .unwrap();
    request.action = SupervisorAction::ObserveRuntimeFiles;
    let until = Instant::now() + Duration::from_secs(600);
    let mut progress = None;
    let done = loop {
        let view = call(&request);
        let state = view.runtime_preparation.as_ref().unwrap();
        assert!(
            view.driver_error.is_none(),
            "Preparation failed: {:?}",
            view.driver_error
        );
        assert_eq!(state.attempt_id.as_deref(), Some(attempt.as_str()));
        if progress != state.revision {
            eprintln!(
                "Runtime preparation revision {:?}, phase {:?}, files {}/{}",
                state.revision, state.phase, state.prepared_files, state.total_files
            );
            progress = state.revision;
        }
        if !view.driver_active && state.phase == RuntimePreparationPhase::Prepared {
            break view;
        }
        assert!(
            Instant::now() < until,
            "Preparation deadline; preserve original attempt"
        );
        std::thread::sleep(Duration::from_millis(25));
    };
    let record = UpdateJournal::inspect_runtime_preparation(&directory, id)
        .unwrap()
        .unwrap();
    assert_eq!(
        record.phase,
        winbridge_update::runtime_preparation::PreparationPhase::Prepared
    );
    assert_eq!(record.revision, 12);
    record.exchange_batch().unwrap().validate().unwrap();
    let actual = record
        .plan
        .files
        .iter()
        .map(|f| inspect_image(Path::new(&f.destination)).unwrap())
        .collect::<Vec<_>>();
    for (index, image) in actual.iter().enumerate() {
        let winbridge_update::runtime_preparation::PreparationFileState::Verified { image: saved } =
            &record.files[index]
        else {
            panic!("No prepared receipt");
        };
        assert_eq!(saved, image);
    }
    for image in old_images
        .iter()
        .chain(&source_files)
        .chain(&preimages.files)
    {
        assert_eq!(inspect_image(Path::new(&image.path)).unwrap(), *image);
    }
    let manifest: InstalledSetManifest =
        serde_json::from_slice(&fs::read(record.plan.directory().join(MANIFEST_NAME)).unwrap())
            .unwrap();
    assert_eq!(manifest, record.plan.manifest);
    assert_eq!(journal_bytes(root), source_bytes);
    request.action = SupervisorAction::PrepareRuntimeFiles;
    let duplicate = call(&request);
    assert_eq!(duplicate.runtime_preparation, done.runtime_preparation);
    assert_eq!(
        UpdateJournal::inspect_runtime_preparation(&directory, id)
            .unwrap()
            .unwrap(),
        record
    );
    for image in &actual {
        assert_eq!(inspect_image(Path::new(&image.path)).unwrap(), *image);
    }
    let mut old_view = request.clone();
    old_view.contract_version = 15;
    old_view.action = SupervisorAction::ObserveStateBackup;
    let legacy: serde_json::Value = rt
        .block_on(winbridge_transport::supervisor::call_with_timeout(
            &sup.spec.endpoint,
            sup.process.as_ref().unwrap().process_id,
            &old_view,
            winbridge_transport::supervisor::CONTROL_TIMEOUT,
        ))
        .unwrap();
    assert!(legacy["error"].is_null());
    assert!(legacy["preparation"].get("runtimePreparation").is_none());
    json!({"beforeAdmission":before,"admitted":admitted,"view":done,"duplicate":duplicate,"record":record,"actualFiles":actual,"oldImagesBefore":old_images,"sourceFiles":source_files,"sourceBytesUnchanged":true,"oldRuntimeUnchanged":true,"preimagesUnchanged":true,"allCopiesIndependent":true,"duplicateNoNewAttempt":true,"privateAuthorityNotExported":true,"oldViewsOmitPreparation":true,"retainedGraphMatches":true})
}
fn prepare_runtime_fault(
    root: &FixtureLayout,
    sup: &Generation,
    mut request: SupervisorRequest,
    call: &impl Fn(&SupervisorRequest) -> UpdatePreparationView,
    before: UpdatePreparationView,
    fault: PreparationFault,
) -> serde_json::Value {
    use winbridge_update::runtime_preparation::{PreparationFileState, PreparationPhase};
    let directory = root.runtime().join("update-state");
    let id = &sup.spec.update_id;
    let parent = root.runtime().join("update").join(id);
    let destination = parent.join("prepared-runtime");
    let bytes = journal_bytes(root);
    let baseline = UpdateJournal::inspect_runtime_baseline(&directory, id)
        .unwrap()
        .receipt
        .unwrap();
    let mut old = baseline.installed.images.clone();
    old.push(baseline.installed.manifest_file.clone());
    let sources = UpdateJournal::inspect_candidate_artifacts(&directory, id)
        .unwrap()
        .inspection
        .artifacts
        .into_iter()
        .map(|a| a.image)
        .collect::<Vec<_>>();
    let previous = UpdateJournal::inspect_runtime_preimages(&directory, id)
        .unwrap()
        .receipt
        .unwrap();
    let backup = UpdateJournal::inspect_state_backup(&directory, id)
        .unwrap()
        .unwrap();
    let backup_file = backup.report.as_ref().unwrap().backup.clone();
    let mut changed = None;
    let mut sentinel = None;
    let mut hook_sha = None;
    match fault {
        PreparationFault::ExistingDirectory => {
            fs::create_dir(&destination).unwrap();
            fs::write(
                destination.join("sentinel"),
                b"preserve existing preparation destination",
            )
            .unwrap();
            sentinel = Some(inspect_image(&destination.join("sentinel")).unwrap());
        }
        PreparationFault::ChangedCandidate => {
            use std::io::Write;
            let mut f = fs::OpenOptions::new()
                .append(true)
                .open(&sources[0].path)
                .unwrap();
            f.write_all(b"\npreparation validation changed candidate\n")
                .unwrap();
            f.sync_all().unwrap();
            drop(f);
            changed = Some(inspect_image(Path::new(&sources[0].path)).unwrap());
            assert_ne!(changed.as_ref().unwrap().sha256, sources[0].sha256);
        }
        PreparationFault::HoldBeforeReceipt => {
            let path = parent.join("runtime-preparation-validation.json");
            write(
                &path,
                &json!({"schemaVersion":1,"kind":"winbridge_runtime_preparation_validation",
                "updateId":id,"launchId":sup.spec.launch_id,"ownerId":sup.owner_id,
                "ownerEpoch":sup.owner_epoch,"configSha256":sup.spec.config_sha256,
                "runtimeIdentity":baseline.installed.runtime_identity}),
            );
            hook_sha = Some(winbridge_update::sha256(&fs::read(path).unwrap()));
        }
        PreparationFault::None => panic!("Fault required"),
    }
    request.action = SupervisorAction::PrepareRuntimeFiles;
    let admitted = call(&request);
    let attempt = admitted
        .runtime_preparation
        .as_ref()
        .unwrap()
        .attempt_id
        .clone()
        .unwrap();
    request.action = SupervisorAction::ObserveRuntimeFiles;
    let until = Instant::now() + Duration::from_secs(90);
    let mut held = None;
    let done = loop {
        let view = call(&request);
        let state = view.runtime_preparation.as_ref().unwrap();
        assert_eq!(state.attempt_id.as_deref(), Some(attempt.as_str()));
        if fault == PreparationFault::HoldBeforeReceipt {
            let marker = parent.join("runtime-preparation-held.json");
            if marker.is_file() {
                // A file's existence precedes its write/sync. Read only after valid
                // complete JSON is published; partial marker is not failure/replay.
                if let Ok(value) =
                    serde_json::from_slice::<serde_json::Value>(&fs::read(marker).unwrap())
                {
                    assert_eq!(value["processId"], sup.process.as_ref().unwrap().process_id);
                    assert_eq!(value["inputSha256"], hook_sha.as_ref().unwrap().as_str());
                    assert!(view.driver_active);
                    assert!(view.driver_error.is_none());
                    held = Some(value);
                    break view;
                }
            }
        } else if !view.driver_active && state.phase == RuntimePreparationPhase::Indeterminate {
            assert!(view.driver_error.is_some());
            break view;
        }
        assert!(
            Instant::now() < until,
            "Preparation fault deadline: {fault:?}"
        );
        std::thread::sleep(Duration::from_millis(25));
    };
    let record = UpdateJournal::inspect_runtime_preparation(&directory, id)
        .unwrap()
        .unwrap();
    let mut actual = Vec::new();
    if fault == PreparationFault::HoldBeforeReceipt {
        assert_eq!(record.phase, PreparationPhase::Preparing);
        assert_eq!(record.revision, 3);
        assert!(matches!(record.files[0], PreparationFileState::Issued {}));
        assert!(record.files[1..]
            .iter()
            .all(|f| matches!(f, PreparationFileState::Pending {})));
        assert_eq!(
            held.as_ref().unwrap()["record"],
            serde_json::to_value(&record).unwrap()
        );
        let image = inspect_image(Path::new(&record.plan.files[0].destination)).unwrap();
        assert_eq!(
            held.as_ref().unwrap()["copiedFile"],
            serde_json::to_value(&image).unwrap()
        );
        assert_eq!(image.sha256, sources[0].sha256);
        assert_ne!(image.file_identity, sources[0].file_identity);
        actual.push(image);
    } else {
        assert_eq!(record.phase, PreparationPhase::Indeterminate);
        assert_eq!(record.revision, 1);
        assert!(record.directory_identity.is_none());
        assert!(record
            .files
            .iter()
            .all(|f| matches!(f, PreparationFileState::Pending {})));
    }
    request.action = SupervisorAction::PrepareRuntimeFiles;
    let duplicate = call(&request);
    assert_eq!(duplicate.runtime_preparation, done.runtime_preparation);
    assert_eq!(
        UpdateJournal::inspect_runtime_preparation(&directory, id)
            .unwrap()
            .unwrap(),
        record
    );
    for image in old.iter().chain(&previous.files) {
        assert_eq!(inspect_image(Path::new(&image.path)).unwrap(), *image);
    }
    for (index, image) in sources.iter().enumerate() {
        let expected = if index == 0 {
            changed.as_ref().unwrap_or(image)
        } else {
            image
        };
        assert_eq!(inspect_image(Path::new(&image.path)).unwrap(), *expected);
    }
    if let Some(image) = &sentinel {
        assert_eq!(inspect_image(Path::new(&image.path)).unwrap(), *image);
        assert_eq!(fs::read_dir(&destination).unwrap().count(), 1);
    } else if fault == PreparationFault::ChangedCandidate {
        assert!(!destination.exists());
    } else {
        assert_eq!(fs::read_dir(&destination).unwrap().count(), 1);
    }
    let saved_backup =
        winbridge_update::state_backup::pin_backup_file(Path::new(&backup_file.path)).unwrap();
    assert_eq!(saved_backup.evidence(), &backup_file);
    assert_eq!(journal_bytes(root), bytes);
    json!({"fault":fault,"beforeAdmission":before,"admitted":admitted,"view":done,"duplicate":duplicate,
        "record":record,"actualFiles":actual,"oldImagesBefore":old,"sourceFiles":sources,
        "changedCandidate":changed,"sentinel":sentinel,"held":held,"hookSha256":hook_sha,
        "preimages":previous,"backupFile":backup_file,"sourceBytesUnchanged":true,
        "oldRuntimeUnchanged":true,"preimagesUnchanged":true,"backupUnchanged":true,
        "duplicateNoNewAttempt":true,"privateAuthorityNotExported":true})
}
fn final_backup(
    root: &FixtureLayout,
    sup: &Generation,
    expected_fault: BackupFault,
) -> serde_json::Value {
    let mut request: SupervisorRequest = sup
        .request(15, SupervisorAction::ObserveStateBackup)
        .unwrap();
    assert_eq!(request.contract_version, 15);
    assert_eq!(
        winbridge_update::sha256(request.token.as_bytes()),
        sup.spec.token_sha256
    );
    assert_eq!(request.launch_id, sup.spec.launch_id);
    let rt = tokio::runtime::Runtime::new().unwrap();
    let call = |q: &SupervisorRequest| -> UpdatePreparationView {
        let response: SupervisorResponse = rt
            .block_on(winbridge_transport::supervisor::call_with_timeout(
                &sup.spec.endpoint,
                sup.process.as_ref().unwrap().process_id,
                q,
                winbridge_transport::supervisor::CONTROL_TIMEOUT,
            ))
            .unwrap();
        assert_eq!(response.contract_version, 15);
        assert!(response.error.is_none(), "{:?}", response.error);
        let view = response.preparation.unwrap();
        assert_eq!(view.schema_version, 7);
        view
    };
    // Exited commits before the blocking shutdown driver retires into the
    // mailbox. Observe idle custody before the first mutation request.
    request.action = SupervisorAction::ObserveStateBackup;
    let ready_until = Instant::now() + Duration::from_secs(65);
    let before_admission = loop {
        let view = call(&request);
        assert!(view.driver_error.is_none(), "{:?}", view.driver_error);
        assert_eq!(view.update.phase, UpdatePhase::Replacing);
        if !view.driver_active
            && view
                .candidate_shutdown
                .as_ref()
                .unwrap()
                .physical_custody_held
        {
            break view;
        }
        assert!(
            Instant::now() < ready_until,
            "Shutdown driver did not retire with original custody"
        );
        std::thread::sleep(Duration::from_millis(25));
    };
    assert!(before_admission
        .candidate_state_backup
        .as_ref()
        .unwrap()
        .attempt_id
        .is_none());
    let source_path = root.join("state/journal.sqlite");
    let bytes = journal_bytes(root);
    let rows = journal_rows(&source_path);
    assert!(
        rows.1 >= 1 && rows.2 >= 2,
        "Real task/output history missing"
    );
    request.action = SupervisorAction::BackupWorkerState;
    let admitted = call(&request);
    assert!(admitted
        .candidate_state_backup
        .as_ref()
        .unwrap()
        .attempt_id
        .is_some());
    request.action = SupervisorAction::ObserveStateBackup;
    let until = Instant::now() + Duration::from_secs(150);
    let done = loop {
        let v = call(&request);
        if expected_fault == BackupFault::HoldBeforeCopy
            && root.join("backup-helper-held.json").is_file()
        {
            let saved = UpdateJournal::inspect_state_backup(
                &root.runtime().join("update-state"),
                &sup.spec.update_id,
            )
            .unwrap()
            .unwrap();
            if saved.phase == winbridge_update::state_backup::StateBackupPhase::Running
                && v.driver_active
                && v.candidate_state_backup.as_ref().unwrap().phase
                    == CandidateStateBackupPhase::CopyingState
            {
                let marker: serde_json::Value = match fs::read(root.join("backup-helper-held.json"))
                    .ok()
                    .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                {
                    Some(marker) => marker,
                    None => {
                        assert!(Instant::now() < until, "Held helper marker did not settle");
                        std::thread::sleep(Duration::from_millis(20));
                        continue;
                    }
                };
                assert_eq!(
                    marker["process"],
                    serde_json::to_value(&saved.process).unwrap()
                );
                assert_eq!(marker["attemptId"], saved.intent.attempt_id);
                let fault_marker: serde_json::Value = serde_json::from_slice(
                    &fs::read(root.join("backup-helper-fault.json")).unwrap(),
                )
                .unwrap();
                assert_eq!(fault_marker["fault"], json!(expected_fault));
                assert_eq!(fault_marker["process"], marker["process"]);
                assert_eq!(fault_marker["attemptId"], marker["attemptId"]);
                assert!(v.candidate_shutdown.as_ref().unwrap().physical_custody_held);
                assert!(!saved.intent.backup_path().exists());
                assert_eq!(journal_bytes(root), bytes);
                return json!({"expectedFault":expected_fault,"beforeAdmission":before_admission,"faultMarker":fault_marker,"record":saved,"view":v,"sourceRowsSha256":rows.0,"sourceTaskCount":rows.1,"sourceOutputCount":rows.2,"sourceBytesUnchanged":true,"helperHeldBeforeCopy":true,"destinationAbsent":true});
            }
        }
        if !v.driver_active {
            break v;
        }
        assert!(Instant::now() < until, "Final backup did not settle");
        std::thread::sleep(Duration::from_millis(50));
    };
    if expected_fault != BackupFault::None {
        assert!(done.driver_error.is_some());
        assert_eq!(
            done.candidate_state_backup.as_ref().unwrap().phase,
            CandidateStateBackupPhase::Indeterminate
        );
        assert!(
            done.candidate_shutdown
                .as_ref()
                .unwrap()
                .physical_custody_held
        );
        let record = UpdateJournal::inspect_state_backup(
            &root.runtime().join("update-state"),
            &sup.spec.update_id,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            record.phase,
            winbridge_update::state_backup::StateBackupPhase::Indeterminate
        );
        assert!(record.report.is_none());
        assert!(record.cleanup.as_ref().unwrap().tree_empty);
        let fault_marker: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("backup-helper-fault.json")).unwrap())
                .unwrap();
        assert_eq!(fault_marker["fault"], json!(expected_fault));
        assert_eq!(fault_marker["attemptId"], record.intent.attempt_id);
        assert_eq!(fault_marker["process"], json!(record.process));
        let expected_exit = match expected_fault {
            BackupFault::ExistingDestination => 1,
            BackupFault::ExitAfterCopy => 79,
            BackupFault::WrongInputReport => {
                assert_eq!(record.reason.as_deref(), Some("Backup report differs from saved helper/input/exit scope or successful cleanup"));
                0
            }
            _ => unreachable!(),
        };
        let destination =
            winbridge_update::state_backup::pin_backup_file(&record.intent.backup_path()).unwrap();
        assert_eq!(
            record.cleanup.as_ref().unwrap().exit_code,
            Some(expected_exit)
        );
        let preserved = if expected_fault == BackupFault::ExistingDestination {
            assert_eq!(
                fs::read(record.intent.backup_path()).unwrap(),
                winbridge_worker::update_validation::BACKUP_COLLISION
            );
            true
        } else {
            assert_eq!(journal_rows(&record.intent.backup_path()), rows);
            true
        };
        request.action = SupervisorAction::BackupWorkerState;
        let duplicate = call(&request);
        assert_eq!(
            duplicate.candidate_state_backup,
            done.candidate_state_backup
        );
        assert_eq!(
            UpdateJournal::inspect_state_backup(
                &root.runtime().join("update-state"),
                &sup.spec.update_id
            )
            .unwrap()
            .unwrap(),
            record
        );
        assert_eq!(journal_bytes(root), bytes);
        return json!({"expectedFault":expected_fault,"beforeAdmission":before_admission,"faultMarker":fault_marker,"record":record,"view":done,"duplicate":duplicate,"sourceRowsSha256":rows.0,"backupRowsSha256":if expected_fault == BackupFault::ExistingDestination {None} else {Some(&rows.0)},"destinationEvidence":destination.evidence(),"sourceTaskCount":rows.1,"sourceOutputCount":rows.2,"sourceBytesUnchanged":true,"destinationPreserved":preserved,"duplicateNoNewAttempt":true});
    }
    fs::write(
        sup.report_path(root, "final-backup-observed.json"),
        serde_json::to_vec_pretty(&done).unwrap(),
    )
    .unwrap();
    assert!(
        done.driver_error.is_none(),
        "Final backup failed: {:?}",
        done.driver_error
    );
    assert_eq!(
        done.candidate_state_backup.as_ref().unwrap().phase,
        CandidateStateBackupPhase::Verified
    );
    assert!(
        done.candidate_shutdown
            .as_ref()
            .unwrap()
            .physical_custody_held
    );
    let directory = root.runtime().join("update-state");
    let record = UpdateJournal::inspect_state_backup(&directory, &sup.spec.update_id)
        .unwrap()
        .unwrap();
    let report = record.report.as_ref().unwrap();
    report.validate_envelope().unwrap();
    assert_eq!(
        winbridge_update::state_backup::pin_backup_file(Path::new(&report.backup.path))
            .unwrap()
            .evidence(),
        &report.backup
    );
    assert_eq!(journal_rows(Path::new(&report.backup.path)), rows);
    assert_eq!(journal_bytes(root), bytes);
    request.action = SupervisorAction::BackupWorkerState;
    let duplicate = call(&request);
    assert_eq!(
        duplicate.candidate_state_backup,
        done.candidate_state_backup
    );
    assert_eq!(
        UpdateJournal::inspect_state_backup(&directory, &sup.spec.update_id)
            .unwrap()
            .unwrap(),
        record
    );
    assert_eq!(journal_bytes(root), bytes);
    json!({"record":record,"view":done,"duplicate":duplicate,"sourceRowsSha256":rows.0,"backupRowsSha256":rows.0,"sourceTaskCount":rows.1,"sourceOutputCount":rows.2,"sourceBytesUnchanged":true,"allLogicalRowsPreserved":true,"duplicateNoNewAttempt":true,"privateAuthorityNotExported":true})
}
fn case(
    input: &GateInput,
    fault: Fault,
    adapter: &Path,
    backup_fault: BackupFault,
    preparation_fault: PreparationFault,
    replacement_fault: replacement::ReplacementFault,
) -> serde_json::Value {
    if let Some(timeouts) = input.main33_startup_timeouts {
        assert!(
            input.second_target.is_some(),
            "Startup budgets require Main33"
        );
        assert!(
            timeouts.into_iter().all(|timeout| matches!(
                timeout,
                240_000 | 300_000 | 480_000 | 600_000 | 1_200_000
            )),
            "Unexpected Main33 startup budget"
        );
    }
    let mut timing = winbridge_update::activation::ActivationTiming::new("main_fixture", None);
    let (root, config, manifest) = setup(
        input,
        fault,
        adapter,
        backup_fault,
        preparation_fault,
        replacement_fault,
    );
    timing.mark("setup_complete", None, None);
    let replacement_requested = input.runtime_replacement;
    let activation_requested = input.activation_preparation;
    let bind_files = input.activation_files;
    let launch_process = input.activation_process;
    let handoff_state = input.activation_state;
    let activate_writer = input.activation_writer;
    let activate_service = input.activation_service;
    let connect_controller = input.activation_controller;
    let enter_lifetime = input.activation_lifetime;
    let unfinalized_rollback = input.unfinalized_rollback;
    let startup_timeout_ms = input
        .main33_startup_timeouts
        .map_or(240_000, |timeouts| timeouts[0]);
    let ready_loss = input.lifetime_ready_loss;
    let resident_connection = input.resident_connection;
    let finalize_activation = input.activation_finalization;
    let retire_keeper = input.keeper_retirement;
    let worker = root.runtime().join("winbridge-worker.exe");
    let input_path = root.join("input.json");
    // Only the suspended creation inherits these two variables. Restore before
    // running any helper; cold inspection never initializes this fixture driver.
    let mut vars = vec![
        (
            "WINBRIDGE_SHUTDOWN_MAIN_INPUT",
            input_path.as_os_str().to_owned(),
        ),
        (
            "WINBRIDGE_SHUTDOWN_MAIN_INPUT_SHA256",
            winbridge_update::sha256(&fs::read(&input_path).unwrap()).into(),
        ),
    ];
    if input.activation_finalization {
        vars.push((
            "WINBRIDGE_FINALIZATION_READY_LOSS_VALIDATE",
            "prefix".into(),
        ));
    }
    if input.keeper_retirement {
        vars.push((
            "WINBRIDGE_KEEPER_RETIREMENT_VALIDATE",
            "hold_known_role".into(),
        ));
    }
    if input.next_bootstrap {
        vars.push((
            "WINBRIDGE_ACTIVE_BOOTSTRAP_VALIDATE",
            root.join("bootstrap-fixture/trigger.json").into_os_string(),
        ));
    }
    let previous: Vec<_> = vars
        .iter()
        .map(|(k, _)| (*k, std::env::var_os(k)))
        .collect();
    for (k, v) in &vars {
        std::env::set_var(k, v);
    }
    let command = ResolvedCommand {
        executable: worker.to_string_lossy().into(),
        arguments: vec![
            "--config".into(),
            config.to_string_lossy().into(),
            "serve".into(),
        ],
        working_directory: root.to_string_lossy().into(),
        timeout_ms: if input.second_target.is_some() {
            5400000
        } else if input.controller_url.is_some() {
            1800000
        } else {
            900000
        },
    };
    let main_job = format!(
        "WinBridge-shutdown-main-validation-{}",
        uuid::Uuid::new_v4()
    );
    let prepared = winbridge_platform::ManagedChild::prepare_atomic_executable(
        &command,
        Some(&main_job),
        None,
    );
    for (k, v) in previous {
        if let Some(v) = v {
            std::env::set_var(k, v)
        } else {
            std::env::remove_var(k)
        }
    }
    let (mut child, stdout, stderr) = prepared.unwrap();
    let capture = (capture(stdout), capture(stderr));
    let sentinel = input
        .second_target
        .as_ref()
        .map(|_| sentinel::Sentinel::start(&root, &main_job));
    let mut holder = (fault == Fault::DelayedInstanceLock).then(|| LockHolder::start(&root));
    child.resume().unwrap();
    let main_started = Instant::now();
    let until = main_started
        + Duration::from_secs(if input.second_target.is_some() {
            5400
        } else if input.controller_url.is_some() {
            1800
        } else {
            900
        });
    let mut progress = Instant::now();
    let mut last_checkpoint = None;
    let mut checkpoint_observed = main_started;
    let status = loop {
        if fault == Fault::SupervisorCrashBeforeExit
            && root.join("awaiting-owned-crash.json").is_file()
        {
            break None;
        }
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if Instant::now() >= until {
            break None;
        }
        if progress.elapsed() >= Duration::from_secs(5) {
            let last = fs::read_dir(&root)
                .unwrap()
                .flatten()
                .filter_map(|e| e.file_name().to_str().map(str::to_owned))
                .filter(|n| n.starts_with(|c: char| c.is_ascii_digit()))
                .max();
            if last != last_checkpoint {
                last_checkpoint = last;
                checkpoint_observed = Instant::now();
            }
            // These files describe completed work. In particular, 03-source
            // remains the last checkpoint throughout a slow candidate build.
            // Name the next milestone without claiming its operation completed.
            let awaiting = match last_checkpoint.as_deref() {
                None => "controller preflight / startup",
                Some("00-controller-preflight.json") => "runtime baseline",
                Some("01-baseline.json") => "runtime preimages",
                Some("02-preimages.json") => "source preparation",
                Some("03-source.json") => "candidate build",
                Some("04-build.json") => "artifact verification",
                Some("05-artifacts.json") => "candidate health",
                Some("06-health.json") => "candidate drain / support",
                Some("07-drain.json") => "shutdown admission",
                Some("08-shutdown-admitted.json") => "shutdown acceptance / worker exit",
                Some(_) => "next checkpoint / worker exit",
            };
            println!(
                "Actual Main shutdown validation {fault:?}/{backup_fault:?}: lastCompleted={}; awaiting={awaiting}; elapsedMs={}; checkpointObservedAgoMs={}",
                last_checkpoint.as_deref().unwrap_or("none"),
                main_started.elapsed().as_millis(),
                checkpoint_observed.elapsed().as_millis(),
            );
            progress = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    let directory = root.runtime().join("update-state");
    // Keep cleanup unconditional on assertions below; killing this validation
    timing.mark("old_worker_exited", None, None);
    // Job owns only the copied worker/supervisor descendants, never installed ones.
    let mut activation_child = None;
    let mut second_worker = None;
    let next_bootstrap_input = input.next_bootstrap.then_some(input);
    let desktop_exclusion = input.desktop_preparation || input.headless_preparation;
    let partial_fixture = input.standard_rollback
        && replacement_fault == replacement::ReplacementFault::HoldBeforeReceipt;
    let proof = || {
        if fault == Fault::SupervisorCrashBeforeExit {
            assert!(status.is_none());
            return before_exit_crash(&root, &directory);
        }
        let status = status.expect("Owned Main validation deadline exceeded");
        assert!(
            status.success(),
            "Main failed; inspect retained case stdout/stderr/validation-error files"
        );
        let before: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("worker-proof.json")).unwrap()).unwrap();
        assert_eq!(before["requestShutdownCount"], 1);
        assert_eq!(before["normalMain"], true);
        let record: SupervisorRecord =
            serde_json::from_value(before["supervisor"].clone()).unwrap();
        let private = input.final_backup.then(|| {
            serde_json::from_slice(&fs::read(root.join("supervisor-control.private")).unwrap())
                .unwrap()
        });
        let sup = Generation::first(record, private).unwrap();
        let id = &sup.spec.update_id;
        let process = sup.process.as_ref().unwrap();
        if let Some(holder) = &mut holder {
            let held: serde_json::Value =
                serde_json::from_slice(&fs::read(root.join("instance-lock-holder.json")).unwrap())
                    .unwrap();
            let stamp: SupervisorProcess = serde_json::from_value(held["process"].clone()).unwrap();
            let expected = holder.child.identity().unwrap();
            assert_eq!(stamp.process_id, expected.process_id);
            assert_eq!(stamp.birth, expected.creation_time.to_string());
            assert_eq!(stamp.host_id, expected.host_id);
            assert_eq!(stamp.session_id, expected.session_id);
            let until = Instant::now() + Duration::from_secs(2);
            while Instant::now() < until {
                let saved = UpdateJournal::inspect_shutdown(&directory, id)
                    .unwrap()
                    .unwrap();
                assert!(matches!(
                    saved.delivery,
                    ShutdownDeliveryState::Acknowledged { .. }
                ));
                assert_eq!(
                    serde_json::to_value(&saved.intent.binding.worker_state).unwrap(),
                    held["state"]
                );
                assert_eq!(saved.intent.attempt_id, held["attemptId"].as_str().unwrap());
                let (_, state) = UpdateJournal::read_snapshot(&directory, Some(id)).unwrap();
                assert_eq!(state.unwrap().phase, UpdatePhase::Stopping);
                assert!(winbridge_platform::infrastructure::matches(&stamp).unwrap());
                std::thread::sleep(Duration::from_millis(50));
            }
            write(
                &root.join("release-instance-lock.json"),
                &json!({"updateId":id}),
            );
            holder.released();
        }
        let until = Instant::now() + Duration::from_secs(65);
        let shutdown = loop {
            let s = UpdateJournal::inspect_shutdown(&directory, id)
                .unwrap()
                .unwrap();
            if fault == Fault::ReceiptWriteDenied
                || matches!(s.delivery, ShutdownDeliveryState::Exited { .. })
            {
                break s;
            }
            assert!(
                Instant::now() < until,
                "Supervisor did not confirm exact exit; inspect retained supervisor stderr"
            );
            std::thread::sleep(Duration::from_millis(25));
        };
        assert!(
            winbridge_platform::infrastructure::matches(process).unwrap(),
            "Supervisor did not outlive Main"
        );
        let (_, root_state) = UpdateJournal::read_snapshot(&directory, Some(id)).unwrap();
        let root_state = root_state.unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(root.join("state/worker.lock"))
            .unwrap();
        if fault == Fault::ReceiptWriteDenied {
            assert_eq!(root_state.phase, UpdatePhase::Stopping);
            assert!(matches!(
                shutdown.delivery,
                ShutdownDeliveryState::Uncertain { .. }
            ));
            fs2::FileExt::try_lock_exclusive(&lock).unwrap();
            fs2::FileExt::unlock(&lock).unwrap();
        } else {
            assert_eq!(root_state.phase, UpdatePhase::Replacing);
            let error = fs2::FileExt::try_lock_exclusive(&lock).unwrap_err();
            assert!(
                error.kind() == std::io::ErrorKind::WouldBlock
                    || error.raw_os_error() == fs2::lock_contended_error().raw_os_error()
            );
            if fault == Fault::LostAck {
                assert_eq!(
                    shutdown.revision, 4,
                    "Lost ACK must retain Uncertain edge before readonly reconciliation"
                );
                assert!(
                    root.runtime()
                        .join("update")
                        .join(id)
                        .join(format!(
                            "shutdown-receipt-{}.json",
                            shutdown.intent.attempt_id
                        ))
                        .is_file(),
                    "Closed control channel must exercise integrated cold reconciliation"
                );
            }
            if fault == Fault::DelayedReply {
                assert!(root.join("09-delayed-reply.json").is_file());
            }
        }
        let final_state_backup = input
            .final_backup
            .then(|| final_backup(&root, &sup, backup_fault));
        timing.mark("final_backup_complete", None, None);
        let runtime_preparation = input
            .runtime_preparation
            .then(|| prepare_runtime(&root, &sup, preparation_fault));
        timing.mark("runtime_preparation_complete", None, None);
        let input = ShutdownInspectionRequest {
            schema_version: 1,
            intent: shutdown.intent.clone(),
            worker_config: inspect_image(&config).unwrap(),
            helper_image: shutdown.intent.binding.loaded_worker.image.clone(),
            worker_journal_schema: winbridge_worker::store::JOURNAL_SCHEMA_VERSION,
        };
        let path = root.join("cold-after-main.json");
        write(&path, &input);
        let cold = winbridge_update::shutdown::inspect_saved_receipt(
            &path,
            &winbridge_update::sha256(&fs::read(&path).unwrap()),
            &input,
        )
        .unwrap();
        assert_eq!(cold.receipt.is_none(), fault == Fault::ReceiptWriteDenied);
        if let ShutdownDeliveryState::Exited { receipt, .. } = &shutdown.delivery {
            assert_eq!(cold.receipt.as_deref(), Some(receipt.as_ref()));
        }
        restart_refused(&worker, &config, &root, id);
        assert!(winbridge_worker::store::Store::reject_pending_update_start(
            &root.join("state/journal.sqlite")
        )
        .unwrap_err()
        .contains(id));
        assert_eq!(
            serde_json::from_slice::<InstalledSetManifest>(
                &fs::read(root.runtime().join(MANIFEST_NAME)).unwrap()
            )
            .unwrap(),
            manifest
        );
        for image in &manifest.artifacts {
            assert_eq!(
                winbridge_update::sha256(&fs::read(root.runtime().join(&image.name)).unwrap()),
                image.sha256
            );
        }
        let mut proof = json!({"fault":fault,"finalStateBackup":final_state_backup,"runtimePreparation":runtime_preparation,"beforeMainExit":before,"shutdown":shutdown,"root":root_state,"coldAfterMain":cold,"supervisorOutlivedMain":true,"physicalCustodyAfterExit":fault!=Fault::ReceiptWriteDenied,"startupStillBlocked":true,"oldRuntimeUnchanged":true});
        timing.mark("shutdown_audits_complete", None, None);
        if replacement_requested {
            proof["runtimeReplacement"] =
                if replacement_fault == replacement::ReplacementFault::None {
                    replacement::execute(&root, &sup, &proof, desktop_exclusion)
                } else {
                    replacement::execute_fault(&root, &sup, &proof, replacement_fault)
                };
            if partial_fixture {
                // An issued move is not evidence that the current owner stopped.
                let journal = UpdateJournal::inspect(&directory).unwrap();
                let state = root.join("state").canonicalize().unwrap();
                let worker = &sup.spec.worker.as_ref().unwrap().process;
                assert!(UpdateJournal::lock_partial_replacement(
                    &directory, &journal, id, &state, worker
                )
                .is_err());
            }
            timing.mark("replacement_complete", None, None);
            if launch_process {
                timing.mark("activation_entry_begin", None, None);
                let result = if activate_service {
                    activation_state::execute_service(&root, &sup, &proof["runtimeReplacement"])
                } else if activate_writer {
                    activation_state::execute_writer(&root, &sup, &proof["runtimeReplacement"])
                } else if handoff_state {
                    activation_state::execute(&root, &sup, &proof["runtimeReplacement"])
                } else {
                    activation_process::execute(&root, &sup, &proof["runtimeReplacement"])
                };
                timing.mark("activation_entry_complete", None, None);
                let actual: SupervisorProcess =
                    serde_json::from_value(result["record"]["created"]["process"].clone()).unwrap();
                activation_child =
                    Some(winbridge_platform::infrastructure::PinnedProcess::live(&actual).unwrap());
                if connect_controller {
                    timing.mark("controller_confirmation_begin", None, None);
                    proof["activationController"] =
                        activation_writer::controller::execute(&root, &sup, &result);
                    timing.mark("controller_confirmation_complete", None, None);
                    if enter_lifetime {
                        timing.mark("lifetime_begin", None, None);
                        // Recovery accepts the new Standard SDK's actual saved
                        // budget; legacy/Main33 selectors retain their exact pins.
                        let lifetime_timeout = if unfinalized_rollback {
                            UpdateJournal::inspect_activation(&directory, id)
                                .unwrap()
                                .unwrap()
                                .intent
                                .context
                                .startup_timeout_ms
                        } else {
                            startup_timeout_ms
                        };
                        proof["activationLifetime"] = activation_writer::lifetime::execute(
                            &root,
                            &sup,
                            ready_loss,
                            lifetime_timeout,
                        );
                        timing.mark("lifetime_complete", None, None);
                        if resident_connection {
                            timing.mark("resident_connection_begin", None, None);
                            proof["activationResident"] = activation_writer::resident::execute(
                                &root,
                                &sup,
                                &proof["activationLifetime"],
                            );
                            timing.mark("resident_connection_complete", None, None);
                        }
                        if finalize_activation {
                            let bootstrap_config =
                                next_bootstrap_input.map(|_| fs::read(&config).unwrap());
                            // The next bootstrap verifies the installed source manifest.
                            // Keep task markers in its separate registered fixture project.
                            timing.mark("finalization_begin", None, None);
                            proof["activationFinalization"] =
                                activation_writer::finalization::execute(
                                    &root,
                                    &sup,
                                    &proof["activationLifetime"],
                                    &config,
                                    next_bootstrap_input.map(|_| "bootstrap-fixture"),
                                );
                            if desktop_exclusion {
                                let finalized = proof["activationFinalization"].clone();
                                replacement::complete_desktop_observation(
                                    &mut proof["runtimeReplacement"],
                                    &finalized,
                                );
                            }
                            timing.mark("finalization_complete", None, None);
                            if retire_keeper {
                                timing.mark("keeper_begin", None, None);
                                proof["activationKeeper"] = activation_writer::keeper::execute(
                                    &root,
                                    &sup,
                                    &proof["activationFinalization"],
                                    next_bootstrap_input.map(|_| "bootstrap-fixture"),
                                );
                                timing.mark("keeper_complete", None, None);
                                if let Some(input) = next_bootstrap_input {
                                    // Main30 deliberately saved another nodeId
                                    // to prove pin retirement. A new update
                                    // needs the original loaded config again.
                                    fs::write(&config, bootstrap_config.as_ref().unwrap()).unwrap();
                                    timing.mark("next_generation_begin", None, None);
                                    if input.second_target.is_some() {
                                        let completed = second_workflow::execute(
                                            input,
                                            &root,
                                            &sup,
                                            &proof["activationKeeper"],
                                            &main_job,
                                            sentinel.as_ref().unwrap(),
                                        );
                                        second_worker = Some(completed.worker);
                                        proof["secondWorkflow"] = completed.proof;
                                    } else {
                                        proof["activationBootstrap"] = next_bootstrap::execute(
                                            input,
                                            &root,
                                            &proof["activationKeeper"],
                                            &main_job,
                                        );
                                    }
                                    timing.mark("next_generation_complete", None, None);
                                }
                            }
                        }
                    }
                }
                proof[if activate_writer {
                    "activationWriter"
                } else if handoff_state {
                    "activationState"
                } else {
                    "activationProcess"
                }] = result;
            } else if activation_requested {
                proof["activationPreparation"] = activation_preparation::execute(
                    &root,
                    &sup,
                    &proof["runtimeReplacement"],
                    bind_files,
                );
            }
        }
        proof
    };
    // The closure may panic; an RAII owner still closes the test Job. On success
    // explicitly verify its complete termination and the post-crash history.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(proof));
    if let Ok(proof) = &result {
        write(&root.join("pre-crash-proof.json"), proof);
    }
    child.terminate_tree().unwrap();
    if let Some(holder) = holder {
        holder.finish(&root);
    }
    let until = Instant::now() + Duration::from_secs(10);
    while !child.tree_is_empty().unwrap() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(child.tree_is_empty().unwrap());
    bootstrap_helper::require_cleanup(&root);
    fs::write(root.join("stdout.log"), capture.0.join().unwrap()).unwrap();
    fs::write(root.join("stderr.log"), capture.1.join().unwrap()).unwrap();
    let sentinel_retired = sentinel.map(|sentinel| sentinel.finish(&root, &main_job));
    if input.runtime.is_some() {
        // File archival only, including failed cases after actual Job cleanup.
        // This never supplies a new process/Store activation permit.
        retire_runtime(
            input,
            &root,
            &main_job,
            &child,
            result.is_ok(),
            sentinel_retired.as_ref(),
        );
    }
    let mut proof = match result {
        Ok(proof) => proof,
        Err(panic) => std::panic::resume_unwind(panic),
    };
    let update_id = proof["root"]["updateId"].as_str().unwrap().to_owned();
    let id = update_id.as_str();
    if input.activation_finalization {
        let keeper = proof.as_object_mut().unwrap().remove("activationKeeper");
        let bootstrap = proof.as_object_mut().unwrap().remove("activationBootstrap");
        let second = proof.as_object_mut().unwrap().remove("secondWorkflow");
        let finalization = proof
            .as_object_mut()
            .unwrap()
            .remove("activationFinalization")
            .unwrap();
        let cold = activation_writer::finalization::after_owned_exit(
            &root,
            id,
            &finalization,
            activation_child.as_ref().unwrap(),
        );
        let object = proof.as_object_mut().unwrap();
        let writer = object.remove("activationWriter").unwrap();
        let controller = object.remove("activationController").unwrap();
        let lifetime = object.remove("activationLifetime").unwrap();
        let resident = object.remove("activationResident").unwrap();
        let replacement = object.remove("runtimeReplacement").unwrap();
        let mut result = json!({"beforeReplacement":proof,"activationWriter":writer,"activationController":controller,"activationLifetime":lifetime,"activationResident":resident,"replacement":replacement,"activationFinalization":finalization,"activationKeeper":keeper,"afterOwnedExit":cold,"ownedJobEmpty":true,"normalMain":true});
        if let Some(bootstrap) = bootstrap {
            result["activationBootstrap"] = bootstrap;
        }
        if let Some(mut second) = second {
            second["sentinelRetirement"] = sentinel_retired.as_ref().unwrap().clone();
            let id = second["root"]["updateId"].as_str().unwrap();
            let cold = activation_writer::finalization::after_owned_exit(
                &root,
                id,
                &second["activationFinalization"],
                second_worker.as_ref().unwrap(),
            );
            second["afterOwnedExit"] = cold;
            second["ownedJobEmpty"] = json!(true);
            result["secondWorkflow"] = second;
        }
        return result;
    }
    let (view, mut observation_retries) = observe_after_owned_exit(|| {
        UpdateJournal::shutdown_preparation_snapshot(&directory, id, false, None)
    })
    .unwrap();
    if input.runtime_preparation {
        let (retained, retries) =
            observe_after_owned_exit(|| UpdateJournal::inspect_runtime_preparation(&directory, id))
                .unwrap();
        observation_retries += retries;
        let retained = retained.unwrap();
        assert_eq!(
            serde_json::to_value(&retained).unwrap(),
            proof["runtimePreparation"]["record"]
        );
        let (runtime_view, retries) = observe_after_owned_exit(|| {
            UpdateJournal::runtime_files_preparation_snapshot(&directory, id, false, None)
        })
        .unwrap();
        observation_retries += retries;
        assert!(
            !runtime_view
                .candidate_shutdown
                .as_ref()
                .unwrap()
                .physical_custody_held
        );
        assert_eq!(
            runtime_view.runtime_preparation.as_ref().unwrap().phase,
            if preparation_fault == PreparationFault::None {
                RuntimePreparationPhase::Prepared
            } else {
                RuntimePreparationPhase::Indeterminate
            }
        );
        proof["retainedRuntimePreparationRecord"] = serde_json::to_value(retained).unwrap();
        proof["runtimePreparationAfterOwnedExit"] = serde_json::to_value(runtime_view).unwrap();
        if preparation_fault != PreparationFault::None {
            let p = &proof["runtimePreparation"];
            let expected: Vec<winbridge_update::artifact::ImageEvidence> =
                serde_json::from_value(p["actualFiles"].clone()).unwrap();
            let mut expected = expected;
            if !p["sentinel"].is_null() {
                expected.push(serde_json::from_value(p["sentinel"].clone()).unwrap());
            }
            let target = root
                .runtime()
                .join("update")
                .join(id)
                .join("prepared-runtime");
            let after = if target.is_dir() {
                fs::read_dir(&target)
                    .unwrap()
                    .map(|e| inspect_image(&e.unwrap().path()).unwrap())
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            assert_eq!(
                after, expected,
                "Owned crash changed prepared prefix/sentinel"
            );
            let mut sources: Vec<winbridge_update::artifact::ImageEvidence> =
                serde_json::from_value(p["sourceFiles"].clone()).unwrap();
            if !p["changedCandidate"].is_null() {
                sources[0] = serde_json::from_value(p["changedCandidate"].clone()).unwrap();
            }
            for image in &sources {
                assert_eq!(inspect_image(Path::new(&image.path)).unwrap(), *image);
            }
            proof["runtimePreparationFilesAfterOwnedExit"] = serde_json::to_value(after).unwrap();
            proof["runtimePreparationSourcesAfterOwnedExit"] =
                serde_json::to_value(sources).unwrap();
        }
    }
    let phase = view.candidate_shutdown.unwrap();
    assert!(!phase.physical_custody_held);
    assert_eq!(
        phase.phase,
        if matches!(
            fault,
            Fault::ReceiptWriteDenied | Fault::SupervisorCrashBeforeExit
        ) {
            CandidateShutdownPhase::Indeterminate
        } else {
            CandidateShutdownPhase::Exited
        }
    );
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(root.join("state/worker.lock"))
        .unwrap();
    fs2::FileExt::try_lock_exclusive(&lock).unwrap();
    if fault == Fault::SupervisorCrashBeforeExit {
        let after = UpdateJournal::inspect_shutdown(&directory, id)
            .unwrap()
            .unwrap();
        assert_eq!(serde_json::to_value(&after).unwrap(), proof["shutdown"]);
        let (_, state) = UpdateJournal::read_snapshot(&directory, Some(id)).unwrap();
        assert_eq!(serde_json::to_value(state.unwrap()).unwrap(), proof["root"]);
        let input = ShutdownInspectionRequest {
            schema_version: 1,
            intent: after.intent.clone(),
            worker_config: inspect_image(&config).unwrap(),
            helper_image: after.intent.binding.loaded_worker.image.clone(),
            worker_journal_schema: winbridge_worker::store::JOURNAL_SCHEMA_VERSION,
        };
        let path = root.join("cold-after-owned-crash.json");
        write(&path, &input);
        let cold = winbridge_update::shutdown::inspect_saved_receipt(
            &path,
            &winbridge_update::sha256(&fs::read(&path).unwrap()),
            &input,
        )
        .unwrap();
        let ShutdownDeliveryState::Acknowledged { receipt, .. } = &after.delivery else {
            panic!("Crash fabricated an exit");
        };
        assert_eq!(cold.receipt.as_deref(), Some(receipt.as_ref()));
        fs2::FileExt::unlock(&lock).unwrap();
        restart_refused(&worker, &config, &root, id);
        proof["coldAfterMain"] = serde_json::to_value(cold).unwrap();
        proof["startupStillBlocked"] = json!(true);
        for image in &manifest.artifacts {
            assert_eq!(
                winbridge_update::sha256(&fs::read(root.runtime().join(&image.name)).unwrap()),
                image.sha256
            );
        }
        proof["oldRuntimeUnchanged"] = json!(true);
    }
    if fault == Fault::DelayedInstanceLock {
        proof["delayedLockHolder"] =
            serde_json::from_slice(&fs::read(root.join("instance-lock-holder.json")).unwrap())
                .unwrap();
    }
    if input.final_backup {
        let (saved, retries) =
            observe_after_owned_exit(|| UpdateJournal::inspect_state_backup(&directory, id))
                .unwrap();
        observation_retries += retries;
        let saved = saved.unwrap();
        assert_eq!(
            serde_json::to_value(&saved).unwrap(),
            proof["finalStateBackup"]["record"]
        );
        let (after, retries) = observe_after_owned_exit(|| {
            UpdateJournal::backup_preparation_snapshot(&directory, id, false, None)
        })
        .unwrap();
        observation_retries += retries;
        assert!(
            !after
                .candidate_shutdown
                .as_ref()
                .unwrap()
                .physical_custody_held
        );
        assert_eq!(
            after.candidate_state_backup.as_ref().unwrap().phase,
            if backup_fault == BackupFault::None {
                CandidateStateBackupPhase::Verified
            } else {
                CandidateStateBackupPhase::Indeterminate
            }
        );
        proof["finalStateBackup"]["afterOwnedCrash"] = serde_json::to_value(after).unwrap();
        proof["finalStateBackup"]["sameHistoryWithoutCustody"] = json!(true);
    }
    proof["delayedOriginalLockVerified"] = json!(fault == Fault::DelayedInstanceLock);
    proof["readOnlyObservationRetries"] = json!(observation_retries);
    proof["ownedSupervisorCrashRetainsHistoryWithoutCustody"] = json!(true);
    if input.runtime_replacement {
        // Refusal must be caused by maintenance, not this temporary test lock.
        fs2::FileExt::unlock(&lock).unwrap();
        let replacement = proof
            .as_object_mut()
            .unwrap()
            .remove("runtimeReplacement")
            .unwrap();
        let mut after = if input.activation_service {
            replacement::after_service_exit(
                &root,
                &config,
                &worker,
                id,
                &replacement,
                &proof["activationWriter"]["workerBytesAfter"],
            )
        } else if input.activation_writer {
            replacement::after_writer_exit(
                &root,
                &config,
                &worker,
                id,
                &replacement,
                &proof["activationWriter"]["workerBytesAfter"],
            )
        } else if replacement_fault == replacement::ReplacementFault::None {
            replacement::after_owned_exit(&root, &config, &worker, id, &replacement)
        } else {
            replacement::after_fault_owned_exit(
                &root,
                &config,
                &worker,
                id,
                &replacement,
                replacement_fault,
            )
        };
        let mut activation = proof
            .as_object_mut()
            .unwrap()
            .remove("activationPreparation");
        let cold_activation = activation
            .as_ref()
            .map(|p| activation_preparation::after_owned_exit(&root, id, p));
        let files = activation
            .as_mut()
            .and_then(|p| p.as_object_mut().unwrap().remove("activationFiles"));
        let cold_files = files
            .as_ref()
            .map(|p| activation_files::after_owned_exit(&root, id, p));
        let process = proof.as_object_mut().unwrap().remove("activationProcess");
        let cold_process = process.as_ref().map(|p| {
            activation_process::after_owned_exit(&root, id, p, activation_child.as_ref().unwrap())
        });
        let state = proof.as_object_mut().unwrap().remove("activationState");
        let cold_state = state.as_ref().map(|p| {
            activation_state::after_owned_exit(&root, id, p, activation_child.as_ref().unwrap())
        });
        let writer = proof.as_object_mut().unwrap().remove("activationWriter");
        let controller = proof
            .as_object_mut()
            .unwrap()
            .remove("activationController");
        let cold_controller = controller
            .as_ref()
            .map(|p| activation_writer::controller::after_owned_exit(&root, id, p));
        let lifetime = proof.as_object_mut().unwrap().remove("activationLifetime");
        let resident = proof.as_object_mut().unwrap().remove("activationResident");
        let cold_resident = resident
            .as_ref()
            .map(|p| activation_writer::resident::after_owned_exit(&root, id, p));
        let cold_lifetime = lifetime
            .as_ref()
            .map(|p| activation_writer::lifetime::after_owned_exit(&root, id, p));
        let cold_writer = writer.as_ref().map(|p| {
            if input.activation_service {
                activation_writer::service::after_owned_exit(
                    &root,
                    id,
                    p,
                    activation_child.as_ref().unwrap(),
                )
            } else {
                activation_writer::after_owned_exit(
                    &root,
                    id,
                    p,
                    activation_child.as_ref().unwrap(),
                )
            }
        });
        if partial_fixture {
            let idle = root.join("rollback-updater-before/updates.sqlite");
            let hash = cached_build_sha256(&idle);
            let inspect = |sha: &str| {
                std::process::Command::new(input.old_images.join("winbridge-worker.exe"))
                    .arg("--config")
                    .arg(&config)
                    .arg("inspect-partial-replacement")
                    .arg(root.runtime())
                    .arg(id)
                    .arg(&idle)
                    .arg(sha)
                    .output()
                    .unwrap()
            };
            let before = journal_bytes(&root);
            let stage = root
                .runtime()
                .join("update")
                .join(id)
                .join("rollback-files");
            let wrong = inspect(&"0".repeat(64));
            assert!(!wrong.status.success());
            let reason = String::from_utf8_lossy(&wrong.stderr);
            assert!(
                reason.contains("Idle updater archive hash differs"),
                "{reason}"
            );
            let inspect_valid = || {
                let output = inspect(&hash);
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
            };
            let report = inspect_valid();
            assert_eq!(report["kind"], "partial_replacement_inspection");
            assert_eq!(report["readOnly"], true);
            assert_eq!(report["grantsAuthority"], false);
            assert_eq!(report["updateId"], id);
            assert_eq!(report["replacementRevision"], 3);
            assert_eq!(
                report["replacementAttemptId"],
                replacement["record"]["intent"]["attemptId"]
            );
            assert_eq!(report["moveCount"], 1);
            let files = report["files"].as_array().unwrap();
            assert_eq!(files.len(), 5);
            assert_eq!(files[0]["file"], "worker");
            assert_eq!(files[0]["state"]["phase"], "retire_issued");
            assert_eq!(files[0]["live"], "missing");
            assert_eq!(files[0]["returnOriginal"], true);
            for file in &files[1..] {
                assert_eq!(file["live"], "original");
                assert_eq!(file["state"]["phase"], "prepared");
            }
            let state = root.join("state").canonicalize().unwrap();
            let journal = UpdateJournal::inspect(&directory).unwrap();
            let worker: SupervisorProcess =
                serde_json::from_value(report["originalWorker"].clone()).unwrap();
            let lock = |snapshot, predecessor| {
                UpdateJournal::lock_partial_replacement(
                    &directory,
                    snapshot,
                    id,
                    &state,
                    predecessor,
                )
            };
            let mut stale = journal.clone();
            stale.owner_epoch += 1;
            assert!(lock(&stale, &worker).is_err());
            let mut foreign = worker.clone();
            foreign.birth = "1".into();
            assert!(lock(&journal, &foreign).is_err());
            {
                let _held = lock(&journal, &worker).unwrap();
                assert!(lock(&journal, &worker).is_err());
                assert!(
                    winbridge_update::shutdown::ShutdownStatePins::capture(&state)
                        .and_then(winbridge_update::shutdown::ShutdownStatePins::try_lock)
                        .is_err()
                );
            }
            assert_eq!(inspect_valid(), report);
            after["partialReleaseLocksVerified"] = json!(true);
            assert!(!stage.try_exists().unwrap());
            assert_eq!(journal_bytes(&root), before);
            after["partialInspection"] = report;
        }
        if process.is_some() || state.is_some() || writer.is_some() {
            after["activationStarted"] = json!(true);
        }
        let mut result =
            json!({"beforeReplacement":proof,"replacement":replacement,"afterOwnedExit":after});
        if let Some(process) = process {
            result["activationProcess"] = process;
            result["coldActivationProcess"] = cold_process.unwrap();
        }
        if let Some(state) = state {
            result["activationState"] = state;
            result["coldActivationState"] = cold_state.unwrap();
        }
        if let Some(writer) = writer {
            result["activationWriter"] = writer;
            result["coldActivationWriter"] = cold_writer.unwrap();
        }
        if let Some(controller) = controller {
            result["activationController"] = controller;
            result["coldActivationController"] = cold_controller.unwrap();
        }
        if let Some(lifetime) = lifetime {
            result["activationLifetime"] = lifetime;
            result["coldActivationLifetime"] = cold_lifetime.unwrap();
        }
        if let Some(resident) = resident {
            result["activationResident"] = resident;
            result["coldActivationResident"] = cold_resident.unwrap();
        }
        if input.unfinalized_rollback {
            let cfg =
                winbridge_update::load_config(&root.runtime().join("winbridge-update.local.json"))
                    .unwrap();
            let inspection =
                winbridge_update::runtime_replacement::inspect_unfinalized_standard(&cfg, id)
                    .unwrap();
            assert_eq!(inspection["supervisorCurrentlyGone"], true);
            assert_eq!(inspection["workerCurrentlyGone"], true);
            assert_eq!(inspection["userDataMatchesFinalBackup"], true);
            // The original path must continue refusing an activated writer.
            let checkpoint = root.join("rollback-updater-before");
            let idle = checkpoint.join("updates.sqlite");
            let hash = cached_build_sha256(&idle);
            assert!(winbridge_worker::rollback_interrupted(
                &config,
                root.runtime(),
                id,
                &idle,
                &hash,
                true
            )
            .is_err());
            let database = root.join("state/journal.sqlite");
            let retained_tables = ["worker_update_leases", "worker_update_commands"];
            let data_before = journal_rows_except(&database, &retained_tables);
            // Exercise the actual Standard CLI copied by the full candidate
            // build, independently of this validation-enabled test process.
            let recovery_cli =
                std::process::Command::new(input.old_images.join("winbridge-worker.exe"))
                    .arg("--config")
                    .arg(&config)
                    .arg("rollback-unfinalized-standard")
                    .arg(root.runtime())
                    .arg(id)
                    .arg(&idle)
                    .arg(&hash)
                    .output()
                    .unwrap();
            write(
                &root.join("recovery-cli.json"),
                &json!({
                    "exitCode": recovery_cli.status.code(),
                    "stdout": String::from_utf8_lossy(&recovery_cli.stdout),
                    "stderr": String::from_utf8_lossy(&recovery_cli.stderr),
                }),
            );
            assert!(
                recovery_cli.status.success(),
                "Standard recovery CLI refused: {}",
                String::from_utf8_lossy(&recovery_cli.stderr)
            );
            let recovered: serde_json::Value =
                serde_json::from_slice(&recovery_cli.stdout).unwrap();
            assert_eq!(recovered["kind"], "unfinalized_standard_rollback_finished");
            assert_eq!(recovered["workerLeaseReleased"], true);
            assert_eq!(
                journal_rows_except(&database, &retained_tables),
                data_before
            );
            assert!(data_before.1 > 0 && data_before.2 > 0);
            let db = rusqlite::Connection::open_with_flags(
                root.join("state/journal.sqlite"),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            let actual: (String, i64, String) = db
                .query_row(
                    "SELECT incarnation,epoch,authority FROM journal_authority WHERE singleton=1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .unwrap();
            let mut bytes = b"winbridge.worker-state-authority.v1\n".to_vec();
            bytes.extend(serde_json::to_vec(&actual).unwrap());
            assert_eq!(
                winbridge_update::sha256(&bytes),
                inspection["currentAuthority"]["fingerprintSha256"]
            );
            assert_eq!(
                UpdateJournal::inspect(&directory).unwrap().active_update_id,
                None
            );
            assert!(!root.join("state/worker-update-guard.json").exists());
            drop(db);
            let reopened = winbridge_worker::Worker::open_file(&config).unwrap();
            reopened.stop();
            drop(reopened);
            result["unfinalizedRollback"] = json!({"inspection":inspection,"recovered":recovered,"currentAuthorityRetained":true,"allOtherTablesUnchanged":true,"coldOpenAccepted":true,"originalPreactivationRouteRefused":true});
        }
        if let Some(activation) = activation {
            result["activationPreparation"] = activation;
            result["coldActivationPreparation"] = cold_activation.unwrap();
        }
        if let Some(files) = files {
            result["activationFiles"] = files;
            result["coldActivationFiles"] = cold_files.unwrap();
        }
        result
    } else {
        proof
    }
}
fn retire_runtime(
    input: &GateInput,
    root: &FixtureLayout,
    main_job: &str,
    child: &winbridge_platform::ManagedChild,
    execution_body_completed: bool,
    sentinel_retired: Option<&serde_json::Value>,
) {
    use winbridge_platform::process_identity::{observe_process, ProcessObservation};
    assert!(child.tree_is_empty().unwrap());
    let declaration = input.runtime.as_ref().unwrap();
    let bytes = fs::read(root.runtime().join("winbridge-activation-runtime.json")).unwrap();
    assert_eq!(winbridge_update::sha256(&bytes), declaration.marker_sha256);
    let binding: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        Path::new(binding["runDirectory"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        input.root.canonicalize().unwrap()
    );
    let mut jobs = vec![main_job.to_owned()];
    let mut activation_jobs = Vec::new();
    if root.join("supervisor.json").is_file() {
        let supervisor: SupervisorRecord =
            serde_json::from_slice(&fs::read(root.join("supervisor.json")).unwrap()).unwrap();
        let (activation, _) = observe_after_owned_exit(|| {
            UpdateJournal::inspect_activation(
                &root.runtime().join("update-state"),
                &supervisor.spec.update_id,
            )
        })
        .unwrap();
        if let Some(record) = activation {
            let identity = activation_process::job(&record);
            assert!(
                matches!(observe_process(&identity), ProcessObservation::Empty(_)),
                "Actual activation Job exit must be known before retiring test files"
            );
            jobs.push(identity.job_name.clone());
            activation_jobs.push(json!({"updateId":supervisor.spec.update_id,"identity":identity}));
        }
    }
    if input.second_target.is_some() {
        // This is the original fixture's already verified report, used only to
        // scope a readonly Job-empty query. It never creates physical custody.
        let bootstrap_path = root.join("bootstrap-observed.json");
        if bootstrap_path.is_file() {
            let report: serde_json::Value =
                serde_json::from_slice(&fs::read(bootstrap_path).unwrap()).unwrap();
            if let Some(sup) = bootstrap_retirement::supervisor(&report).unwrap() {
                let (saved, _) = observe_after_owned_exit(|| {
                    UpdateJournal::inspect_supervisor(
                        &root.runtime().join("update-state"),
                        &sup.spec.update_id,
                    )
                })
                .unwrap();
                assert_eq!(saved.spec, sup.spec, "Original bootstrap scope changed");
                assert_eq!(
                    saved.process, sup.process,
                    "Original bootstrap process changed"
                );
                let (record, _) = observe_after_owned_exit(|| {
                    UpdateJournal::inspect_activation(
                        &root.runtime().join("update-state"),
                        &sup.spec.update_id,
                    )
                })
                .unwrap();
                if let Some(record) = record {
                    let identity = activation_process::job(&record);
                    assert!(
                        matches!(observe_process(&identity), ProcessObservation::Empty(_)),
                        "Second activation Job cleanup must be known"
                    );
                    assert!(!jobs.contains(&identity.job_name));
                    jobs.push(identity.job_name.clone());
                    activation_jobs
                        .push(json!({"updateId":sup.spec.update_id,"identity":identity}));
                }
            }
        } else {
            assert!(
                !root
                    .join("bootstrap-fixture/trigger.ready")
                    .try_exists()
                    .unwrap(),
                "Bootstrap trigger published without an observed result; preserve test slot"
            );
        }
        let sentinel =
            sentinel_retired.expect("Original sentinel cleanup required before retirement");
        for key in [
            "processExited",
            "jobEmpty",
            "readersFinished",
            "originalOwnerCleanupOnly",
        ] {
            assert_eq!(sentinel[key], true);
        }
        let identity: winbridge_platform::process_identity::ProcessIdentity =
            serde_json::from_value(sentinel["identity"].clone()).unwrap();
        assert!(matches!(
            observe_process(&identity),
            ProcessObservation::Empty(_)
        ));
        assert!(!jobs.contains(&identity.job_name));
        jobs.push(identity.job_name);
        if execution_body_completed {
            assert_eq!(activation_jobs.len(), 2);
            assert_eq!(jobs.len(), 4);
        }
    } else {
        assert!(sentinel_retired.is_none());
    }
    let mut proof = json!({
        "schemaVersion":1,"kind":"winbridge_activation_runtime_retirement",
        "scenario":if input.second_target.is_some() {"native-main-two-generations"} else {"native-main"},"reservationId":binding["reservationId"],
        "markerSha256":declaration.marker_sha256,"sourceCommit":binding["sourceCommit"],
        "runtimeDirectory":binding["runtimeDirectory"],"runDirectory":binding["runDirectory"],
        "jobNames":jobs,"nativeExitConfirmed":true,"executionBodyCompleted":execution_body_completed,
        "archivalOnly":true,"newActivationPermit":false
    });
    if input.second_target.is_some() {
        proof["activationJobs"] = json!(activation_jobs);
        proof["sentinelRetirement"] = json!(sentinel_retired);
    }
    write(&input.root.join("runtime-retirement.json"), &proof);
}
#[test]
#[ignore = "Explicit clean native Main shutdown gate; builds a real candidate and retains case directories"]
fn actual_main_and_supervisor_confirm_exact_shutdown_without_runtime_replacement() {
    run_gate(false, false, false, false, false, false, false);
}
#[test]
#[ignore = "Explicit clean native Main15 replacement gate; preserves isolated runtime/history"]
fn actual_main_and_supervisor_replace_runtime_without_activation() {
    run_gate(true, false, false, false, false, false, false);
}
#[test]
#[ignore = "Explicit clean Main18 original-custody preparation, no activation launch"]
fn actual_main_prepares_activation_without_launch_or_cold_adoption() {
    run_gate(true, false, true, false, false, false, false);
}
#[test]
#[ignore = "Explicit clean Main15 replacement fault matrix; preserves all isolated cases"]
fn actual_main_preserves_replacement_faults_without_retry() {
    run_gate(true, true, false, false, false, false, false);
}
#[test]
#[ignore = "Explicit clean Main21 file binding; preserves original state without worker launch"]
fn actual_main_binds_activation_files_without_launch_or_cold_adoption() {
    run_gate(true, false, true, true, false, false, false);
}
#[test]
#[ignore = "Explicit clean Main22 suspended receiver; no state writer or installed update"]
fn actual_main_launches_one_private_receiver_before_state_handoff() {
    run_gate(true, false, true, true, true, false, false);
}
#[test]
#[ignore = "Explicit clean Main23 physical same-child state handoff; no state writer or installed update"]
fn actual_main_hands_the_existing_state_to_the_same_private_receiver() {
    run_gate(true, false, true, true, true, true, false);
}
#[test]
#[ignore = "Explicit clean Main24 same-child journal writer; never installed runtime"]
fn actual_main_activates_one_journal_writer_without_service_or_replay() {
    run_gate(true, false, true, true, true, true, true);
}
fn run_gate(
    replacement_requested: bool,
    faults_requested: bool,
    activation_requested: bool,
    files_requested: bool,
    process_requested: bool,
    state_requested: bool,
    writer_requested: bool,
) {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    run_gate_inner(
        [
            replacement_requested,
            faults_requested,
            activation_requested,
            files_requested,
            process_requested,
            state_requested,
            writer_requested,
        ],
        false,
        false,
        false,
        false,
        path,
    );
}
#[test]
#[ignore = "Explicit Main25 same-child local service with configured live test controller; no installed update"]
fn actual_main_activates_one_local_service_without_controller_or_replay() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    run_gate_inner(
        [true, false, true, true, true, true, true],
        true,
        false,
        false,
        false,
        path,
    );
}
#[test]
#[ignore = "Explicit Main26 same-child network/controller gate in stable runtime; never installed update"]
fn actual_main_connects_same_verified_worker_to_controller_without_commit_or_replay() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        21,
        "Use the exact Main26 SDK, never relabel this gate"
    );
    run_gate_inner(
        [true, false, true, true, true, true, true],
        true,
        true,
        false,
        false,
        path,
    );
}
#[test]
#[ignore = "Explicit schema27 Standard readonly-activation rollback; stable network slot and full candidate required"]
fn actual_main_rolls_back_unfinalized_standard_without_rewinding_current_authority() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(winbridge_update::journal::UPDATE_SCHEMA_VERSION, 27);
    run_gate_selected(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        false,
        false,
        false,
        path,
        NativeGenerationMode::UnfinalizedRollback,
    );
}
#[test]
#[ignore = "Explicit Main27 original-custody lifetime entry and observation past verification expiry; never installed update"]
fn actual_main_enters_same_child_lifetime_and_observes_after_original_deadline_without_replay() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        22,
        "Use the exact Main27 SDK"
    );
    run_gate_inner(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        false,
        path,
    );
}
#[test]
#[ignore = "Explicit Main28 incomplete private Ready body and late same-owner reconciliation; no installed update"]
fn actual_main_reconciles_partial_lifetime_ready_after_original_deadline_without_replay() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        22,
        "Use the exact Main28 SDK"
    );
    run_gate_inner(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        true,
        path,
    );
}
fn run_gate_inner(
    requested: [bool; 7],
    service_requested: bool,
    controller_requested: bool,
    lifetime_requested: bool,
    ready_loss_requested: bool,
    path: PathBuf,
) {
    run_gate_inner_with_resident(
        requested,
        service_requested,
        controller_requested,
        lifetime_requested,
        ready_loss_requested,
        false,
        path,
    );
}
#[test]
#[ignore = "Explicit Main29 readonly V7 original peer/current session after partial Ready; no installed update"]
fn actual_main_observes_resident_connection_after_partial_ready_without_replay() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        22,
        "Use exact Main29 SDK"
    );
    run_gate_inner_with_resident(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        true,
        true,
        path,
    );
}
fn run_gate_inner_with_resident(
    requested: [bool; 7],
    service_requested: bool,
    controller_requested: bool,
    lifetime_requested: bool,
    ready_loss_requested: bool,
    resident_requested: bool,
    path: PathBuf,
) {
    run_gate_inner_with_finalization(
        requested,
        service_requested,
        controller_requested,
        lifetime_requested,
        ready_loss_requested,
        resident_requested,
        false,
        path,
    );
}
#[test]
#[ignore = "Explicit Main30 original V8/Active/config-pin retirement; no installed update"]
fn actual_main_finalizes_same_worker_after_lost_v8_reply_without_replay() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        23,
        "Use exact Main30 SDK"
    );
    run_gate_inner_with_finalization(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        true,
        true,
        true,
        path,
    );
}
#[test]
#[ignore = "Explicit Main31 original keeper retirement/OS lock release; no installed update"]
fn actual_main_retires_coordinator_without_losing_worker_job_or_readers() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        24,
        "Use exact Main31 SDK"
    );
    let input: GateInput = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(input.keeper_retirement && input.activation_finalization);
    run_gate_inner_with_finalization(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        true,
        true,
        true,
        path,
    );
}
#[test]
#[ignore = "Explicit Main32 actual Active worker bootstrap; no installed update"]
fn actual_active_worker_bootstraps_next_coordinator() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit native gate input"),
    );
    assert_eq!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        25,
        "Use exact Main32 SDK"
    );
    let input: GateInput = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(input.next_bootstrap && input.keeper_retirement && input.activation_finalization);
    run_gate_inner_with_finalization(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        true,
        true,
        true,
        path,
    );
}
#[test]
#[ignore = "Explicit Main33 two isolated native generations plus separate v19 refusal; no installed update"]
fn actual_active_worker_completes_two_isolated_native_update_generations() {
    assert!(matches!(
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
        25..=27
    ));
    assert_eq!(winbridge_worker::store::JOURNAL_SCHEMA_VERSION, 19);
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_SHUTDOWN_GATE_INPUT").expect("Explicit Main33 input"),
    );
    run_gate_selected(
        [true, false, true, true, true, true, true],
        true,
        true,
        true,
        true,
        true,
        true,
        path,
        NativeGenerationMode::Two,
    );
}
#[allow(clippy::too_many_arguments)]
fn run_gate_inner_with_finalization(
    requested: [bool; 7],
    service_requested: bool,
    controller_requested: bool,
    lifetime_requested: bool,
    ready_loss_requested: bool,
    resident_requested: bool,
    finalization_requested: bool,
    path: PathBuf,
) {
    run_gate_selected(
        requested,
        service_requested,
        controller_requested,
        lifetime_requested,
        ready_loss_requested,
        resident_requested,
        finalization_requested,
        path,
        NativeGenerationMode::Single,
    );
}
#[allow(clippy::too_many_arguments)]
fn run_gate_selected(
    requested: [bool; 7],
    service_requested: bool,
    controller_requested: bool,
    lifetime_requested: bool,
    ready_loss_requested: bool,
    resident_requested: bool,
    finalization_requested: bool,
    path: PathBuf,
    mode: NativeGenerationMode,
) {
    let [replacement_requested, faults_requested, activation_requested, files_requested, process_requested, state_requested, writer_requested] =
        requested;
    let input: GateInput = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(
        input.second_target.is_some(),
        mode == NativeGenerationMode::Two,
        "Only the exact Main33 selector may consume a third source; legacy selectors reject it"
    );
    assert_eq!(
        input.unfinalized_rollback,
        mode == NativeGenerationMode::UnfinalizedRollback
    );
    if input.unfinalized_rollback {
        assert!(
            input.standard_rollback && input.activation_lifetime && !input.activation_finalization
        );
        assert!(!input.replacement_faults && input.rollback_baseline.is_some());
    }
    if mode == NativeGenerationMode::Two {
        assert!(input.next_bootstrap && input.keeper_retirement && input.activation_finalization);
        assert!(!input.candidate_support && !input.compatible_drain && !input.supplemental);
        let next = input.second_target.as_ref().unwrap();
        assert_ne!(next.source.source_commit, input.target.source_commit);
        assert_ne!(next.source.manifest_sha256, input.target.manifest_sha256);
        assert_ne!(
            Some(&next.source.source_commit),
            winbridge_build_identity::build_identity()
                .source_commit
                .as_ref()
        );
        for (archive, pin) in [
            (&input.archive, &input.target),
            (&next.archive, &next.source),
        ] {
            let checked = winbridge_update::archive::verify_archive(
                archive,
                &pin.archive_sha256,
                &pin.manifest_sha256,
            )
            .unwrap();
            assert_eq!(checked.source.source_commit, pin.source_commit);
        }
    }
    assert_eq!(input.activation_service, service_requested);
    assert_eq!(input.activation_controller, controller_requested);
    assert_eq!(input.activation_lifetime, lifetime_requested);
    assert_eq!(input.lifetime_ready_loss, ready_loss_requested);
    assert_eq!(input.resident_connection, resident_requested);
    assert_eq!(input.activation_finalization, finalization_requested);
    assert!(!finalization_requested || resident_requested);
    assert!(!resident_requested || ready_loss_requested);
    assert!(!ready_loss_requested || lifetime_requested);
    assert!(!lifetime_requested || controller_requested);
    assert!(!controller_requested || service_requested);
    assert!(
        !service_requested
            || (writer_requested
                && input.runtime.is_some()
                && input.controller_url.is_some()
                && input.instance_id.is_some())
    );
    assert_eq!(input.runtime_replacement, replacement_requested);
    assert_eq!(input.activation_preparation, activation_requested);
    assert_eq!(input.activation_files, files_requested);
    assert_eq!(input.activation_process, process_requested);
    assert_eq!(input.activation_state, state_requested);
    assert_eq!(input.activation_writer, writer_requested);
    assert!(input.runtime.is_none() || writer_requested);
    assert!(input.controller_url.is_none() || input.runtime.is_some());
    assert!(input
        .instance_id
        .as_ref()
        .is_none_or(|id| input.runtime.is_some() && winbridge_core::config::valid_id(id)));
    assert!(
        input.controller_url.is_none() || input.instance_id.is_some(),
        "Predeclare the network fixture identity before starting its controller"
    );
    assert!(!writer_requested || state_requested);
    assert!(!state_requested || process_requested);
    assert!(!process_requested || files_requested);
    assert!(!files_requested || activation_requested);
    assert!(!files_requested || input.validation_updater.is_some());
    if files_requested {
        assert_eq!(
            input
                .validation_updater
                .as_ref()
                .unwrap()
                .canonicalize()
                .unwrap(),
            input
                .root
                .parent()
                .unwrap()
                .join("activation-validation-updater.exe")
                .canonicalize()
                .unwrap(),
            "Activation diagnostics require the frozen updater from this run"
        );
    }
    assert_eq!(input.replacement_faults, faults_requested);
    assert!(
        !input.activation_preparation || (input.runtime_replacement && !input.replacement_faults)
    );
    assert!(
        !input.replacement_faults
            || (input.runtime_replacement && input.validation_updater.is_some())
    );
    assert!(!input.runtime_replacement || (input.runtime_preparation && !input.preparation_faults));
    assert!(!input.backup_faults || input.final_backup);
    assert!(!input.runtime_preparation || (input.final_backup && !input.backup_faults));
    assert!(
        !input.preparation_faults
            || (input.runtime_preparation && input.validation_updater.is_some())
    );
    assert!(!input.final_backup || !input.supplemental);
    assert!(input.root.is_dir());
    assert_ne!(
        winbridge_build_identity::build_identity()
            .source_commit
            .as_ref(),
        Some(&input.target.source_commit)
    );
    // Sequential cases share one verified source directory and compiler cache.
    // Each worker/runtime/state/installation remains separate. The previous
    // owned Job must be empty before the next case can lease these inputs.
    let stage = input.root.join("seed");
    let (initial_archive, initial_source) = if let Some(baseline) = &input.rollback_baseline {
        assert!(
            (faults_requested && mode == NativeGenerationMode::Single)
                || mode == NativeGenerationMode::UnfinalizedRollback
        );
        let build = winbridge_build_identity::build_identity();
        assert_eq!(
            build.source_commit.as_ref(),
            Some(&baseline.source.source_commit)
        );
        assert_eq!(
            build.source_manifest_sha256.as_ref(),
            Some(&baseline.source.manifest_sha256)
        );
        assert_ne!(
            baseline.source.manifest_sha256,
            input.target.manifest_sha256
        );
        (&baseline.archive, &baseline.source)
    } else {
        (&input.archive, &input.target)
    };
    winbridge_update::archive::stage_archive(initial_archive, initial_source, &stage).unwrap();
    fs::rename(stage.join("source"), input.root.join("source")).unwrap();
    let adapter = adapter(&input);
    let mut cases = Vec::new();
    let selected: Vec<(Fault, BackupFault)> = if input.backup_faults {
        [
            BackupFault::ExistingDestination,
            BackupFault::ExitAfterCopy,
            BackupFault::WrongInputReport,
            BackupFault::HoldBeforeCopy,
        ]
        .into_iter()
        .map(|b| (Fault::None, b))
        .collect()
    } else {
        let faults: &[Fault] = if input.final_backup {
            &[Fault::None]
        } else if input.supplemental {
            &[Fault::DelayedInstanceLock, Fault::SupervisorCrashBeforeExit]
        } else {
            &[
                Fault::None,
                Fault::LostAck,
                Fault::DelayedReply,
                Fault::ReceiptWriteDenied,
            ]
        };
        faults
            .iter()
            .copied()
            .map(|f| (f, BackupFault::None))
            .collect()
    };
    let preparation_faults: &[PreparationFault] = if input.preparation_faults {
        &[
            PreparationFault::ExistingDirectory,
            PreparationFault::ChangedCandidate,
            PreparationFault::HoldBeforeReceipt,
        ]
    } else {
        &[PreparationFault::None]
    };
    let replacement_faults: &[replacement::ReplacementFault] =
        if input.rollback_baseline.is_some() && !input.unfinalized_rollback {
            &[replacement::ReplacementFault::HoldBeforeReceipt]
        } else if input.replacement_faults {
            &[
                replacement::ReplacementFault::ExistingDirectory,
                replacement::ReplacementFault::LockedOldFile,
                replacement::ReplacementFault::ReceiptWriteDenied,
                replacement::ReplacementFault::HoldBeforeReceipt,
            ]
        } else {
            &[replacement::ReplacementFault::None]
        };
    for replacement_fault in replacement_faults {
        for preparation_fault in preparation_faults {
            for (fault, backup_fault) in &selected {
                let (fault, backup_fault) = (*fault, *backup_fault);
                cases.push(case(
                    &input,
                    fault,
                    &adapter,
                    backup_fault,
                    *preparation_fault,
                    *replacement_fault,
                ));
                write(
                    &input.root.join(format!("case-{}.json", cases.len())),
                    cases.last().unwrap(),
                );
                println!("Completed native case {fault:?}/{backup_fault:?}/{preparation_fault:?}/{replacement_fault:?}; owned Job closed and saved history checked");
            }
        }
    }
    let mut proof = json!({"schemaVersion":1,"kind":if input.unfinalized_rollback {"unfinalized_standard_rollback_native_proof"} else if mode == NativeGenerationMode::Two {"activation_two_generations_main_native_proof"} else if input.next_bootstrap {"activation_bootstrap_main_native_proof"} else if input.keeper_retirement {"activation_keeper_main_native_proof"} else if input.activation_finalization {"activation_finalization_main_native_proof"} else if input.resident_connection {"activation_resident_main_native_proof"} else if input.lifetime_ready_loss {"activation_lifetime_ready_loss_main_native_proof"} else if input.activation_lifetime {"activation_lifetime_main_native_proof"} else if input.activation_controller {"activation_controller_main_native_proof"} else if input.activation_service {"activation_service_main_native_proof"} else if input.activation_writer {"activation_writer_main_native_proof"} else if input.activation_state {"activation_state_main_native_proof"} else if input.activation_process {"activation_process_main_native_proof"} else if input.activation_files {"activation_files_main_native_proof"} else if input.activation_preparation {"activation_preparation_main_native_proof"} else if input.replacement_faults {"runtime_replacement_faults_native_proof"} else if input.runtime_replacement {"runtime_replacement_main_native_proof"} else if input.preparation_faults {"runtime_preparation_faults_native_proof"} else if input.runtime_preparation {"runtime_preparation_main_native_proof"} else if input.backup_faults {"state_backup_faults_native_proof"} else if input.final_backup {"state_backup_main_native_proof"} else if input.supplemental {"shutdown_main_supplemental_proof"} else {"shutdown_main_native_proof"},"passed":true,"platform":"windows","build":winbridge_build_identity::build_identity(),"target":input.target,"cases":cases,"normalMain":true,"actualOldRoles":true,"actualCandidateBuild":true,"validationFeature":true,"runtimeApplied":if input.replacement_faults {serde_json::Value::Null} else {json!(input.runtime_replacement)},"installedRuntimeApplied":false,"windowsOpened":false});
    if let Some(next) = &input.second_target {
        proof["secondTarget"] = json!(next.source);
    }
    if input.desktop_preparation || input.headless_preparation {
        let (name, key) = if input.headless_preparation {
            ("headless-cutover.json", "headless")
        } else {
            ("desktop-cutover.json", "desktop")
        };
        let desktop: serde_json::Value =
            serde_json::from_slice(&fs::read(input.root.join("None").join(name)).unwrap()).unwrap();
        let state = PathBuf::from(desktop["stateFile"]["path"].as_str().unwrap());
        assert_eq!(
            state.file_name().unwrap(),
            winbridge_core::desktop_state::DESKTOP_STATE_FILE
        );
        assert_eq!(
            winbridge_platform::file_identity(&fs::File::open(&state).unwrap()).unwrap(),
            desktop["stateFile"]["fileIdentity"]
        );
        assert_eq!(cached_build_sha256(&state), desktop["stateFile"]["sha256"]);
        proof[key] = desktop;
    }
    write(&input.root.join("proof.json"), &proof);
}
