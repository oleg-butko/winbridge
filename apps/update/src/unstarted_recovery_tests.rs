use super::*;
use crate::journal::JournalErrorCode;
use std::fs;
use winbridge_protocol::update::*;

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
        installation: Some(crate::InstallationPolicy {
            schema_version: 1,
            cargo_executable: root.path().join("cargo"),
            compiler_cache_directory: root.path().join("cache"),
            notify_desktop_in_tray: false,
        }),
    };
    let mut journal = UpdateJournal::open(
        &config.runtime_directory.join("update-state"),
        &crate::installation_scope(&config).unwrap(),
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
            worker_config_sha256: crate::sha256(&fs::read(&config.worker_config_path).unwrap()),
            baseline_manifest_sha256: "d".repeat(64),
        },
    };
    let owner = journal.acquire_owner().unwrap();
    let update = journal.accept(&owner, &request, &request.expected).unwrap();
    (root, config, update)
}

#[test]
fn retires_only_the_unstarted_root_preserves_worker_bytes_and_is_idempotent() {
    let (_root, config, original) = fixture();
    let worker_path = config.runtime_directory.join("state/journal.sqlite");
    let bytes = fs::read(&worker_path).unwrap();
    let r = retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key,
    )
    .unwrap();
    assert_eq!(r.update.phase, UpdatePhase::FailedBeforeCutover);
    assert_eq!(r.update.revision, 1);
    assert_eq!(r.update.request, original.request);
    assert!(!r.runtime_applied && !r.worker_journal_modified && !r.already_retired);
    let dir = config.runtime_directory.join("update-state");
    let info = UpdateJournal::inspect(&dir).unwrap();
    assert!(info.active_update_id.is_none());
    let again = retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key,
    )
    .unwrap();
    assert!(again.already_retired);
    assert_eq!(again.update, r.update);
    assert_eq!(UpdateJournal::inspect(&dir).unwrap(), info);
    assert_eq!(fs::read(worker_path).unwrap(), bytes);
}

#[test]
fn live_worker_or_updater_owner_is_never_replaced() {
    use fs2::FileExt;
    let (_root, config, original) = fixture();
    let dir = config.runtime_directory.join("update-state");
    let before = UpdateJournal::read_snapshot(&dir, Some(&original.update_id)).unwrap();
    let worker = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(config.runtime_directory.join("state/worker.lock"))
        .unwrap();
    worker.try_lock_exclusive().unwrap();
    assert!(retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key
    )
    .unwrap_err()
    .contains("Worker must be stopped"));
    drop(worker);
    let mut journal = UpdateJournal::open(&dir, &before.0.scope_sha256).unwrap();
    let owner = journal.acquire_owner().unwrap();
    let epoch = journal.info().unwrap().owner_epoch;
    assert!(retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key
    )
    .is_err());
    assert_eq!(journal.info().unwrap().owner_epoch, epoch);
    assert_eq!(journal.get(&original.update_id).unwrap(), original);
    drop(owner);
}

#[test]
fn wrong_key_changed_config_or_later_phase_cannot_retire_an_attempt() {
    let (_root, config, original) = fixture();
    let dir = config.runtime_directory.join("update-state");
    let before = UpdateJournal::read_snapshot(&dir, Some(&original.update_id)).unwrap();
    assert!(retire(&config, &original.update_id, "another-key").is_err());
    let bytes = fs::read(&config.worker_config_path).unwrap();
    let mut changed = bytes.clone();
    changed.push(b' ');
    fs::write(&config.worker_config_path, changed).unwrap();
    assert!(retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key
    )
    .is_err());
    fs::write(&config.worker_config_path, bytes).unwrap();
    assert_eq!(
        UpdateJournal::read_snapshot(&dir, Some(&original.update_id)).unwrap(),
        before
    );
    let mut journal = UpdateJournal::open(&dir, &before.0.scope_sha256).unwrap();
    let owner = journal.acquire_owner().unwrap();
    let later = journal
        .advance(
            &owner,
            &original.update_id,
            &UpdateCommand {
                idempotency_key: "begin".into(),
                expected_revision: 0,
                event: UpdateEvent::BeginPreparation,
                reason: "Begin preparation".into(),
            },
        )
        .unwrap();
    drop(owner);
    drop(journal);
    let before = UpdateJournal::inspect(&dir).unwrap();
    assert!(retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key
    )
    .is_err());
    assert_eq!(UpdateJournal::inspect(&dir).unwrap(), before);
    assert_eq!(
        UpdateJournal::read_snapshot(&dir, Some(&original.update_id))
            .unwrap()
            .1
            .unwrap(),
        later
    );
}

#[test]
fn even_an_unreadable_supervisor_record_refuses_recovery_without_claiming_owner() {
    let (_root, config, original) = fixture();
    let dir = config.runtime_directory.join("update-state");
    let connection = rusqlite::Connection::open(dir.join("updates.sqlite")).unwrap();
    connection.execute("INSERT INTO supervisor_launches(update_id,launch_id,spec,revision,active,record) VALUES(?1,?2,'{}',0,1,'{}')",rusqlite::params![original.update_id,uuid::Uuid::new_v4().to_string()]).unwrap();
    drop(connection);
    let before = UpdateJournal::inspect(&dir).unwrap();
    assert!(retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key
    )
    .is_err());
    assert_eq!(UpdateJournal::inspect(&dir).unwrap(), before);
}

#[test]
fn wrong_key_rolls_back_the_staged_lifecycle_transition() {
    let (_root, config, original) = fixture();
    let dir = config.runtime_directory.join("update-state");
    let scope = crate::installation_scope(&config).unwrap();
    let mut journal = UpdateJournal::open(&dir, &scope).unwrap();
    let owner = journal.acquire_owner().unwrap();
    // Wrong key must roll the staged lifecycle transition back entirely.
    assert_eq!(
        journal
            .retire_unstarted(&owner, &original.update_id, "wrong")
            .unwrap_err()
            .code,
        JournalErrorCode::PreconditionsChanged
    );
    assert_eq!(journal.get(&original.update_id).unwrap(), original);
}

#[test]
fn missing_project_workspace_does_not_block_unstarted_recovery() {
    let (root, config, original) = fixture();
    fs::remove_dir(root.path().join("workspace")).unwrap();
    let report = retire(
        &config,
        &original.update_id,
        &original.request.idempotency_key,
    )
    .unwrap();
    assert_eq!(report.update.phase, UpdatePhase::FailedBeforeCutover);
}
