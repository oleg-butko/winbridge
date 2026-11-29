//! Exercise the public offline command against real journal fixtures.
use std::{fs, process::Command};
use winbridge_protocol::update::*;
use winbridge_update::{journal::UpdateJournal, UpdateConfig};
fn fixture() -> (tempfile::TempDir, UpdateConfig, UpdateRecord) {
    let root = tempfile::tempdir().unwrap();
    let runtime = root.path().join("runtime");
    let source = root.path().join("source");
    let state = runtime.join("state");
    fs::create_dir_all(&state).unwrap();
    fs::create_dir(&source).unwrap();
    fs::create_dir(root.path().join("workspace")).unwrap();
    // The recovery adapter must never interpret or change worker SQLite.
    fs::write(
        state.join("journal.sqlite"),
        b"opaque worker state for file pin",
    )
    .unwrap();
    fs::write(state.join("worker.lock"), b"").unwrap();
    let config_path = runtime.join("worker.json");
    fs::write(&config_path, serde_json::to_vec(&serde_json::json!({
        "schemaVersion":1,"instanceId":"recovery","nodeId":"worker", "stateDirectory":state,
        "worker":{"controllerUrl":null,"keepRunningOnUiExit":true},
        "projects":[{"id":"fixture","workspaceRoot":root.path().join("workspace"),"allowDirectCommands":false,"maxConcurrentMutations":1,"recipes":[]}]
    })).unwrap()).unwrap();
    winbridge_core::config::WorkerConfig::load(&config_path).unwrap();
    let config = UpdateConfig {
        schema_version: 4,
        source_directory: source,
        runtime_directory: runtime,
        worker_config_path: config_path,
        source_packages_directory: None,
        build: None,
        installation: Some(winbridge_update::InstallationPolicy {
            schema_version: 1,
            cargo_executable: root.path().join("cargo"),
            compiler_cache_directory: root.path().join("cache"),
            notify_desktop_in_tray: false,
        }),
    };
    let mut journal = UpdateJournal::open(
        &config.runtime_directory.join("update-state"),
        &winbridge_update::installation_scope(&config).unwrap(),
    )
    .unwrap();
    let info = journal.info().unwrap();
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: "unstarted-recovery".into(),
        source: UpdateSourcePin {
            archive_name: "source.zip".into(),
            archive_sha256: "a".repeat(64),
            manifest_sha256: "b".repeat(64),
            source_commit: "c".repeat(40),
        },
        expected: UpdateInstallationPin {
            installation_id: info.installation_id,
            scope_sha256: info.scope_sha256,
            worker_build_id: "loaded-worker".into(),
            worker_config_sha256: winbridge_update::sha256(
                &fs::read(&config.worker_config_path).unwrap(),
            ),
            baseline_manifest_sha256: "d".repeat(64),
        },
    };
    let owner = journal.acquire_owner().unwrap();
    let update = journal.accept(&owner, &request, &request.expected).unwrap();
    (root, config, update)
}

fn config_file(config: &UpdateConfig) -> std::path::PathBuf {
    let root = config.runtime_directory.parent().unwrap();
    let cargo = root.join("cargo.exe");
    fs::write(&cargo, b"inert; recovery never executes a compiler").unwrap();
    let cache = root.join("cache");
    fs::create_dir(&cache).unwrap();
    let packages = root.join("packages");
    fs::create_dir(&packages).unwrap();
    let path = config.runtime_directory.join("updater.json");
    fs::write(&path,serde_json::to_vec(&serde_json::json!({
        "schemaVersion":4,"sourceDirectory":config.source_directory,"runtimeDirectory":config.runtime_directory,
        "workerConfigPath":config.worker_config_path,"sourcePackagesDirectory":packages,
        "build":{"powershellExecutable":std::env::current_exe().unwrap(),"timeoutMs":1800000},
        "installation":{"schemaVersion":1,"cargoExecutable":cargo,"compilerCacheDirectory":cache}
    })).unwrap()).unwrap();
    path
}
fn run(config: &std::path::Path, record: &UpdateRecord) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
        .arg("--config")
        .arg(config)
        .args([
            "journal",
            "retire-unstarted",
            &record.update_id,
            &record.request.idempotency_key,
        ])
        .output()
        .unwrap()
}
#[test]
fn offline_cli_retires_one_original_request_and_keeps_worker_state() {
    let (_root, config, original) = fixture();
    let path = config_file(&config);
    let worker_path = config.runtime_directory.join("state/journal.sqlite");
    let bytes = fs::read(&worker_path).unwrap();
    let output = run(&path, &original);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["kind"], "unstarted_update_retired");
    assert_eq!(value["update"]["phase"], "failed_before_cutover");
    assert_eq!(value["workerJournalModified"], false);
    assert_eq!(value["runtimeApplied"], false);
    let dir = config.runtime_directory.join("update-state");
    let before = UpdateJournal::inspect(&dir).unwrap();
    assert!(before.active_update_id.is_none());
    let duplicate = run(&path, &original);
    assert!(
        duplicate.status.success(),
        "{}",
        String::from_utf8_lossy(&duplicate.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&duplicate.stdout).unwrap()["alreadyRetired"],
        true
    );
    assert_eq!(UpdateJournal::inspect(&dir).unwrap(), before);
    assert_eq!(fs::read(worker_path).unwrap(), bytes);
}
#[test]
fn public_command_refuses_a_live_worker_before_any_journal_change() {
    use fs2::FileExt;
    let (_root, config, original) = fixture();
    let path = config_file(&config);
    let dir = config.runtime_directory.join("update-state");
    let before = UpdateJournal::read_snapshot(&dir, Some(&original.update_id)).unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(config.runtime_directory.join("state/worker.lock"))
        .unwrap();
    held.try_lock_exclusive().unwrap();
    let output = run(&path, &original);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Worker must be stopped"));
    assert_eq!(
        UpdateJournal::read_snapshot(&dir, Some(&original.update_id)).unwrap(),
        before
    );
}
