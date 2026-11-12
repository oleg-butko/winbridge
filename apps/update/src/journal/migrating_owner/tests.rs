//! Real migration/lock/history with synthetic worker metadata, not a live bridge.
use super::*;
use winbridge_protocol::update::{UpdateEvent, UpdateSourcePin};

fn setup(version: u32) -> (tempfile::TempDir, UpdateInstallationPin, UpdateRecord) {
    setup_with_scope(version, &"a".repeat(64))
}

fn setup_with_scope(
    version: u32,
    scope: &str,
) -> (tempfile::TempDir, UpdateInstallationPin, UpdateRecord) {
    let root = tempfile::tempdir().unwrap();
    let mut j = UpdateJournal::open(root.path(), scope).unwrap();
    let a = j.acquire_owner().unwrap();
    let info = j.info().unwrap();
    let expected = UpdateInstallationPin {
        installation_id: info.installation_id,
        scope_sha256: info.scope_sha256,
        worker_build_id: "model-worker".into(),
        worker_config_sha256: "b".repeat(64),
        baseline_manifest_sha256: "c".repeat(64),
    };
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: "retained-history".into(),
        expected: expected.clone(),
        source: UpdateSourcePin {
            archive_name: "source.zip".into(),
            archive_sha256: "d".repeat(64),
            manifest_sha256: "e".repeat(64),
            source_commit: "f".repeat(40),
        },
    };
    let update = j.accept(&a, &request, &expected).unwrap();
    let saved = j
        .advance(
            &a,
            &update.update_id,
            &UpdateCommand {
                idempotency_key: "known failure".into(),
                expected_revision: 0,
                event: UpdateEvent::Fail,
                reason: "Metadata-only fixture finished".into(),
            },
        )
        .unwrap();
    drop(j);
    drop(a);
    let c = connection(&root.path().join("updates.sqlite"), false).unwrap();
    desktop_exit::synthetic_prior_schema(&c, version);
    (root, expected, saved)
}

#[test]
fn migration_and_acquisition_keep_one_os_lease_and_exact_retained_history() {
    let (root, expected, saved) = setup(25);
    let before = UpdateJournal::inspect(root.path()).unwrap();
    let mut checkpoints = Vec::new();
    let (mut j, a, report) =
        UpdateJournal::open_existing_for_admission_checked(root.path(), &expected, 25, |stage| {
            assert_eq!(
                owner_lock(root.path()).err().unwrap().code,
                JournalErrorCode::OwnerBusy
            );
            checkpoints.push(stage);
            Ok(())
        })
        .unwrap();
    assert_eq!(
        checkpoints,
        vec!["before_migration", "after_migration", "owner_claimed"]
    );
    assert_eq!(
        (report.from_schema, report.to_schema),
        (25, UPDATE_SCHEMA_VERSION)
    );
    assert_eq!(report.previous_owner_epoch, before.owner_epoch);
    assert_eq!(report.owner_epoch, before.owner_epoch + 2);
    assert_eq!(j.get(&saved.update_id).unwrap(), saved);
    let backup = connection(report.backup_path.as_ref().unwrap(), true).unwrap();
    assert_eq!(info(&backup).unwrap(), before);
    assert_eq!(record(&backup, &saved.update_id).unwrap(), saved);
    assert_eq!(
        owner_lock(root.path()).err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
    j.close_owned(&a).unwrap();
    assert!(owner_lock(root.path()).is_err());
    drop(a);
    assert!(owner_lock(root.path()).is_ok());
}

#[test]
fn current_schema_has_no_backup_or_migration_epoch_and_refuses_scope_schema_changes() {
    let (root, expected, _) = setup(UPDATE_SCHEMA_VERSION);
    let before = UpdateJournal::inspect(root.path()).unwrap();
    for (expected, version) in [
        (
            UpdateInstallationPin {
                scope_sha256: "f".repeat(64),
                ..expected.clone()
            },
            UPDATE_SCHEMA_VERSION,
        ),
        (expected.clone(), 25),
    ] {
        let e = UpdateJournal::open_existing_for_admission(root.path(), &expected, version)
            .err()
            .unwrap();
        assert!(!e.lease_retained());
        assert_eq!(UpdateJournal::inspect(root.path()).unwrap(), before);
    }
    let (_, a, report) =
        UpdateJournal::open_existing_for_admission(root.path(), &expected, UPDATE_SCHEMA_VERSION)
            .unwrap();
    assert!(report.backup_path.is_none());
    assert_eq!(a.epoch(), before.owner_epoch + 1);
}

#[test]
fn post_migration_and_owner_uncertainty_retain_the_original_barrier() {
    for failure_stage in ["after_migration", "owner_claimed"] {
        let (root, expected, saved) = setup(25);
        let failure = UpdateJournal::open_existing_for_admission_checked(
            root.path(),
            &expected,
            25,
            |stage| {
                if stage == failure_stage {
                    Err(storage("Injected uncertainty; observe original attempt"))
                } else {
                    Ok(())
                }
            },
        )
        .err()
        .unwrap();
        assert!(failure.lease_retained());
        assert!(failure.possible_backup().is_some());
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        let current = UpdateJournal::read_snapshot(root.path(), Some(&saved.update_id)).unwrap();
        assert_eq!(current.1, Some(saved));
        assert_eq!(current.0.schema_version, UPDATE_SCHEMA_VERSION);
        drop(failure);
        assert!(owner_lock(root.path()).is_ok());
    }
}

#[test]
fn original_installation_is_rechecked_before_migration_and_before_owner_claim() {
    for (version, stage) in [
        (25, "before_migration"),
        (UPDATE_SCHEMA_VERSION, "after_migration"),
    ] {
        let (root, expected, _) = setup(version);
        let before = UpdateJournal::inspect(root.path()).unwrap();
        let failure = UpdateJournal::open_existing_for_admission_checked(
            root.path(),
            &expected,
            version,
            |here| {
                if here == stage {
                    let c = connection(&root.path().join("updates.sqlite"), false)?;
                    c.execute(
                        "UPDATE installation SET installation=?1",
                        [Uuid::new_v4().to_string()],
                    )
                    .map_err(storage)?;
                }
                Ok(())
            },
        )
        .err()
        .unwrap();
        assert_eq!(failure.error().code, JournalErrorCode::ScopeMismatch);
        assert!(failure.lease_retained());
        assert!(failure.possible_backup().is_none());
        let after = UpdateJournal::inspect(root.path()).unwrap();
        assert_eq!(after.owner_epoch, before.owner_epoch);
        assert_eq!(after.schema_version, version);
        assert!(owner_lock(root.path()).is_err());
    }
}

#[cfg(unix)]
#[test]
fn replaced_database_before_migration_cannot_create_a_backup_or_claim_an_owner() {
    let (root, expected, saved) = setup(25);
    let failure =
        UpdateJournal::open_existing_for_admission_checked(root.path(), &expected, 25, |stage| {
            assert_eq!(stage, "before_migration");
            fs::rename(
                root.path().join("updates.sqlite"),
                root.path().join("retained.sqlite"),
            )
            .map_err(storage)?;
            fs::write(root.path().join("updates.sqlite"), b"foreign replacement").map_err(storage)
        })
        .err()
        .unwrap();
    assert_eq!(failure.error().code, JournalErrorCode::StaleOwner);
    assert!(failure.lease_retained());
    assert!(failure.possible_backup().is_none());
    assert_eq!(
        fs::read(root.path().join("updates.sqlite")).unwrap(),
        b"foreign replacement"
    );
    let c = connection(&root.path().join("retained.sqlite"), true).unwrap();
    assert_eq!(schema(&c).unwrap(), 25);
    assert_eq!(record(&c, &saved.update_id).unwrap(), saved);
    assert_eq!(
        owner_lock(root.path()).err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
}

#[cfg(unix)]
#[test]
fn replaced_database_cannot_receive_owner_ack_after_migration() {
    let (root, expected, _) = setup(25);
    let failure =
        UpdateJournal::open_existing_for_admission_checked(root.path(), &expected, 25, |stage| {
            if stage == "after_migration" {
                fs::rename(
                    root.path().join("updates.sqlite"),
                    root.path().join("original-retained.sqlite"),
                )
                .map_err(storage)?;
                fs::write(root.path().join("updates.sqlite"), b"foreign replacement")
                    .map_err(storage)?;
            }
            Ok(())
        })
        .err()
        .unwrap();
    assert_eq!(failure.error().code, JournalErrorCode::StaleOwner);
    assert!(failure.lease_retained());
    assert!(owner_lock(root.path()).is_err());
}

#[test]
fn legacy_owner_claim_still_refuses_an_old_schema_without_epoch_mutation() {
    let root = tempfile::tempdir().unwrap();
    let mut j = UpdateJournal::open(root.path(), &"a".repeat(64)).unwrap();
    let before = j.info().unwrap();
    j.connection
        .pragma_update(None, "user_version", 25)
        .unwrap();
    assert_eq!(
        j.acquire_owner().err().unwrap().code,
        JournalErrorCode::UnsupportedSchema
    );
    assert_eq!(
        installation_info(&j.connection).unwrap().owner_epoch,
        before.owner_epoch
    );
}

#[test]
fn blank_missing_future_and_live_owner_never_migrate_or_initialize() {
    let (root, expected, _) = setup(25);
    let before = UpdateJournal::inspect(root.path()).unwrap();
    let lock = owner_lock(root.path()).unwrap();
    let failure = UpdateJournal::open_existing_for_admission(root.path(), &expected, 25)
        .err()
        .unwrap();
    assert_eq!(failure.error().code, JournalErrorCode::OwnerBusy);
    assert!(!failure.lease_retained());
    assert_eq!(UpdateJournal::inspect(root.path()).unwrap(), before);
    drop(lock);
    let missing = root.path().join("missing");
    assert!(UpdateJournal::open_existing_for_admission(&missing, &expected, 25).is_err());
    assert!(!missing.exists());
    let empty = tempfile::tempdir().unwrap();
    fs::write(empty.path().join("updates.sqlite"), b"").unwrap();
    assert!(UpdateJournal::open_existing_for_admission(empty.path(), &expected, 25).is_err());
    assert!(!empty.path().join("owner.lock").exists());
    assert_eq!(
        fs::metadata(empty.path().join("updates.sqlite"))
            .unwrap()
            .len(),
        0
    );
    let c = connection(&root.path().join("updates.sqlite"), false).unwrap();
    c.pragma_update(None, "user_version", 27).unwrap();
    drop(c);
    let bytes = fs::read(root.path().join("updates.sqlite")).unwrap();
    assert!(UpdateJournal::open_existing_for_admission(root.path(), &expected, 25).is_err());
    assert_eq!(fs::read(root.path().join("updates.sqlite")).unwrap(), bytes);
}

#[cfg(windows)]
#[test]
fn original_database_handle_denies_windows_replacement_until_owned_close() {
    let (root, expected, saved) = setup(25);
    let database = root.path().join("updates.sqlite");
    let replacement = root.path().join("replacement.sqlite");
    let (mut j, a, _) =
        UpdateJournal::open_existing_for_admission_checked(root.path(), &expected, 25, |stage| {
            assert!(fs::rename(&database, &replacement).is_err(), "{stage}");
            assert!(fs::remove_file(&database).is_err(), "{stage}");
            Ok(())
        })
        .unwrap();
    assert_eq!(j.get(&saved.update_id).unwrap(), saved);
    j.close_owned(&a).unwrap();
    // The authority still owns owner.lock, but successful close releases DB pin.
    fs::rename(&database, &replacement).unwrap();
    assert!(owner_lock(root.path()).is_err());
}

fn old_command(binary: &Path) -> std::process::Command {
    let command = std::process::Command::new(binary);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut command = command;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
        command
    }
    #[cfg(not(windows))]
    command
}

#[test]
#[ignore = "Requires an explicitly retained actual SDK25 updater executable; readonly process probe only"]
fn actual_sdk25_reader_refuses_the_migrated_schema_without_changing_it() {
    let binary = PathBuf::from(
        std::env::var_os("WINBRIDGE_SDK25_UPDATER").expect("Explicit actual old updater required"),
    );
    let binary = binary.canonicalize().unwrap();
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ);
    }
    let image_pin = options.open(&binary).unwrap();
    winbridge_platform::require_single_link_handle(&image_pin).unwrap();
    let image_sha = crate::sha256(&fs::read(&binary).unwrap());
    let query_child = old_command(&binary)
        .arg("--bootstrap-support")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let query_pid = query_child.id();
    let query = query_child.wait_with_output().unwrap();
    assert!(query.status.success());
    let support: serde_json::Value = serde_json::from_slice(&query.stdout).unwrap();
    assert_eq!(support["updaterJournalSchema"], 25);
    assert_eq!(support["process"]["processId"], query_pid);
    let runtime = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let worker = runtime.path().join("worker.json");
    fs::write(&worker, b"{}").unwrap();
    let config = runtime.path().join("updater.json");
    fs::write(&config,serde_json::to_vec(&serde_json::json!({"schemaVersion":1,"sourceDirectory":source.path(),"runtimeDirectory":runtime.path(),"workerConfigPath":worker})).unwrap()).unwrap();
    let scope = crate::installation_scope(&crate::load_config(&config).unwrap()).unwrap();
    let (root, expected, saved) = setup_with_scope(25, &scope);
    let state = runtime.path().join("update-state");
    fs::rename(root.path(), &state).unwrap();
    let old = old_command(&binary)
        .arg("--config")
        .arg(&config)
        .args(["journal", "status"])
        .output()
        .unwrap();
    assert!(
        old.status.success(),
        "{}",
        String::from_utf8_lossy(&old.stderr)
    );
    let old: serde_json::Value = serde_json::from_slice(&old.stdout).unwrap();
    assert_eq!(old["info"]["schemaVersion"], 25);
    assert_eq!(old["readOnly"], true);
    let (mut j, a, migration) =
        UpdateJournal::open_existing_for_admission(state.as_path(), &expected, 25).unwrap();
    let before = j.info().unwrap();
    let data = fs::read(state.as_path().join("updates.sqlite")).unwrap();
    let out = old_command(&binary)
        .args(["--config"])
        .arg(&config)
        .args(["journal", "status"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let reason = String::from_utf8(out.stderr).unwrap();
    assert!(
        reason.contains(&format!("schema {}", UPDATE_SCHEMA_VERSION))
            && reason.contains("Unsupported"),
        "{reason}"
    );
    assert_eq!(j.info().unwrap(), before);
    assert_eq!(j.get(&saved.update_id).unwrap(), saved);
    assert_eq!(
        fs::read(state.as_path().join("updates.sqlite")).unwrap(),
        data
    );
    assert_eq!(crate::sha256(&fs::read(&binary).unwrap()), image_sha);
    assert_eq!(
        winbridge_platform::file_identity(&image_pin).unwrap(),
        winbridge_platform::file_identity(&File::open(&binary).unwrap()).unwrap()
    );
    j.close_owned(&a).unwrap();
    drop(a);
    assert!(owner_lock(&state).is_ok());
    println!(
        "WinBridge SDK25 refusal trace {}",
        serde_json::json!({
            "schemaVersion":1,"imagePath":binary,"imageSha256":image_sha,"queryPid":query_pid,
            "query":support,"oldStatus":old,"migration":migration,"current":before,
            "refusalExitCode":out.status.code(),"refusal":reason,"refusalStdoutEmpty":true,
            "retainedHistoryUnchanged":true,"databaseBytesUnchanged":true,"imageUnchanged":true,
            "ownedCloseVerified":true,"ownerReleased":true,"mixedSdkWorkflowProved":false
        })
    );
}

#[test]
fn admission_claim_transaction_refuses_changed_owner_after_migration_without_adopting_it() {
    for version in [25, 26, UPDATE_SCHEMA_VERSION] {
        for epoch_change in [false, true] {
            let (root, expected, saved) = setup(version);
            let foreign = Uuid::new_v4().to_string();
            let mut changed = None;
            let failure = UpdateJournal::open_existing_for_admission_checked(
                root.path(),
                &expected,
                version,
                |stage| {
                    if stage == "after_migration" {
                        let c = connection(&root.path().join("updates.sqlite"), false)?;
                        c.execute(
                            "UPDATE installation SET owner=?1,epoch=epoch+?2",
                            params![foreign, if epoch_change { 1 } else { 0 }],
                        )
                        .map_err(storage)?;
                        changed = Some(owner_stamp(&c)?);
                    }
                    Ok(())
                },
            )
            .err()
            .unwrap();
            assert_eq!(failure.error().code, JournalErrorCode::StaleOwner);
            assert!(failure.lease_retained());
            assert_eq!(
                failure.possible_backup().is_some(),
                version < UPDATE_SCHEMA_VERSION
            );
            assert_eq!(
                owner_lock(root.path()).err().unwrap().code,
                JournalErrorCode::OwnerBusy
            );
            let c = connection(&root.path().join("updates.sqlite"), true).unwrap();
            assert_eq!(owner_stamp(&c).unwrap(), changed.unwrap());
            assert_eq!(record(&c, &saved.update_id).unwrap(), saved);
            drop(failure);
            assert!(owner_lock(root.path()).is_ok());
        }
    }
}
#[test]
fn admission_claim_transaction_refuses_new_active_root_after_migration_without_claiming_owner() {
    for version in [25, 26, UPDATE_SCHEMA_VERSION] {
        let (root, expected, saved) = setup(version);
        let mut stamp = None;
        let failure = UpdateJournal::open_existing_for_admission_checked(
            root.path(),
            &expected,
            version,
            |stage| {
                if stage == "after_migration" {
                    let c = connection(&root.path().join("updates.sqlite"), false)?;
                    stamp = Some(owner_stamp(&c)?);
                    c.execute(
                        "UPDATE updates SET active=1 WHERE id=?1",
                        [&saved.update_id],
                    )
                    .map_err(storage)?;
                }
                Ok(())
            },
        )
        .err()
        .unwrap();
        assert_eq!(failure.error().code, JournalErrorCode::InstallationBusy);
        assert!(failure.lease_retained());
        let c = connection(&root.path().join("updates.sqlite"), true).unwrap();
        assert_eq!(owner_stamp(&c).unwrap(), stamp.unwrap());
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
    }
}

#[test]
fn admission_claim_keeps_unclaimed_initial_stamp_and_fences_same_schema7_to8_with_transactional_hook(
) {
    let (root, expected, saved) = setup(UPDATE_SCHEMA_VERSION);
    for _ in 1..7 {
        let (j, a, _) = UpdateJournal::open_existing_for_admission(
            root.path(),
            &expected,
            UPDATE_SCHEMA_VERSION,
        )
        .unwrap();
        j.close_owned(&a).unwrap();
        drop(a);
    }
    let mut claim_checked = false;
    let (j, a, r) = UpdateJournal::open_existing_for_admission_guarded(
        root.path(),
        &expected,
        UPDATE_SCHEMA_VERSION,
        |stage, c| {
            if stage == "before_owner_claim" {
                let c = c.unwrap();
                assert!(!c.is_autocommit());
                assert_eq!(owner_stamp(c)?.1, 7);
                claim_checked = true;
            }
            Ok(())
        },
    )
    .unwrap();
    assert!(claim_checked);
    assert_eq!((r.previous_owner_epoch, r.owner_epoch), (7, 8));
    assert!(r.backup_path.is_none());
    assert_eq!(record(&j.connection, &saved.update_id).unwrap(), saved);
    j.close_owned(&a).unwrap();
    drop(a);
    let initial = tempfile::tempdir().unwrap();
    let mut j = UpdateJournal::open(initial.path(), &expected.scope_sha256).unwrap();
    let mut pin = expected;
    pin.installation_id = j.info().unwrap().installation_id;
    drop(j);
    let (_j, _a, r) =
        UpdateJournal::open_existing_for_admission(initial.path(), &pin, UPDATE_SCHEMA_VERSION)
            .unwrap();
    assert_eq!((r.previous_owner_epoch, r.owner_epoch), (0, 1));
}
#[test]
fn admission_claim_refusal_or_lost_return_retains_same_writer_and_lease_at_exact_owner_stamp() {
    for lost in [false, true] {
        let (root, expected, saved) = setup(UPDATE_SCHEMA_VERSION);
        let before = UpdateJournal::inspect(root.path()).unwrap().owner_epoch;
        let failure = UpdateJournal::open_existing_for_admission_guarded(
            root.path(),
            &expected,
            UPDATE_SCHEMA_VERSION,
            |stage, c| {
                if (lost && stage == "owner_claimed") || (!lost && stage == "before_owner_claim") {
                    if let Some(c) = c {
                        assert!(!c.is_autocommit());
                    }
                    return Err(fail(
                        JournalErrorCode::PreconditionsChanged,
                        "Actual original scope refused this checkpoint",
                    ));
                }
                Ok(())
            },
        )
        .err()
        .unwrap();
        assert!(failure.lease_retained());
        assert!(failure.possible_backup().is_none());
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        let c = connection(&root.path().join("updates.sqlite"), true).unwrap();
        assert_eq!(
            owner_stamp(&c).unwrap().1,
            before + if lost { 1 } else { 0 }
        );
        assert_eq!(record(&c, &saved.update_id).unwrap(), saved);
    }
}

#[test]
fn original_opening_failure_keeps_writer_and_expected_migration_after_sql_rollback() {
    for commit_failure in [false, true] {
        let (root, expected, saved) = setup(25);
        let c = connection(&root.path().join("updates.sqlite"), false).unwrap();
        if commit_failure {
            c.execute_batch("CREATE TABLE migration_commit_fault(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED); CREATE TRIGGER refuse_migration AFTER UPDATE ON installation BEGIN INSERT INTO migration_commit_fault VALUES('absent'); END;").unwrap();
        } else {
            c.execute_batch("CREATE TRIGGER refuse_migration BEFORE UPDATE ON installation BEGIN SELECT RAISE(ABORT,'injected migration failure'); END;").unwrap();
        }
        drop(c);
        let mut failure = UpdateJournal::open_existing_for_admission(root.path(), &expected, 25)
            .err()
            .unwrap();
        assert!(failure.journal.is_some() && failure.lease_retained());
        let migration = failure.progress.migration.as_ref().unwrap();
        assert!(!migration.acknowledged);
        assert_eq!(
            migration.expected.info.owner_epoch,
            migration.before.info.owner_epoch + 1
        );
        let writer = failure.journal.as_ref().unwrap();
        let changes = writer.connection.total_changes();
        let before = info(&writer.connection).unwrap();
        assert_eq!(before.schema_version, 25);
        for _ in 0..2 {
            assert_eq!(
                failure.observe_without_admission().unwrap()["outcome"],
                "migration_not_committed"
            );
        }
        failure
            .journal
            .as_mut()
            .unwrap()
            .connection
            .execute_batch("DROP TRIGGER refuse_migration;")
            .unwrap();
        // Removing the cause is not permission to replay migration.
        assert_eq!(
            failure.observe_without_admission().unwrap()["outcome"],
            "migration_not_committed"
        );
        assert_eq!(
            failure.journal.as_ref().unwrap().connection.total_changes(),
            changes
        );
        assert_eq!(
            record(
                &failure.journal.as_ref().unwrap().connection,
                &saved.update_id
            )
            .unwrap(),
            saved
        );
        assert_eq!(UpdateJournal::inspect(root.path()).unwrap(), before);
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        let mut backup = None;
        assert!(UpdateJournal::open_under_lock_retained(
            root.path(),
            &expected.scope_sha256,
            failure.lock.as_ref(),
            &mut backup,
            Some(&expected.installation_id),
            &mut failure.journal,
            &mut failure.progress
        )
        .is_err());
        assert!(backup.is_none());
    }
}

#[test]
fn original_opening_observes_known_migration_and_lost_claim_return_without_new_owner_or_unlock() {
    for stage in ["after_migration", "owner_claimed", "lost_claim_return"] {
        let (root, expected, _) = setup(25);
        let mut failure = UpdateJournal::open_existing_for_admission_using(
            root.path(),
            &expected,
            25,
            |here, _| {
                if here == stage {
                    Err(storage("original scope expired after durable operation"))
                } else {
                    Ok(())
                }
            },
            || {
                if stage == "lost_claim_return" {
                    Err(storage("real claim COMMIT returned no acknowledgment"))
                } else {
                    Ok(())
                }
            },
        )
        .err()
        .unwrap();
        assert!(failure.journal.is_some());
        assert!(failure.progress.migration.as_ref().unwrap().acknowledged);
        let claim = failure.progress.claim.as_ref();
        assert_eq!(claim.is_some(), stage != "after_migration");
        if let Some(c) = claim {
            assert_eq!(c.acknowledged, stage == "owner_claimed");
        }
        let expected_outcome = if claim.is_some() {
            "claim_observed"
        } else {
            "migration_observed"
        };
        let original = failure.journal.as_ref().unwrap().connection.total_changes();
        let a = failure.observe_without_admission().unwrap();
        assert_eq!(a["outcome"], expected_outcome);
        assert_eq!(a["retirementAuthorized"], false);
        assert_eq!(failure.observe_without_admission().unwrap(), a);
        assert_eq!(
            failure.journal.as_ref().unwrap().connection.total_changes(),
            original
        );
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        assert!(failure.journal.as_ref().unwrap().connection.is_autocommit());
    }
}

#[test]
fn original_opening_commit_failure_and_foreign_owner_never_become_a_recovery_permission() {
    let (root, expected, _) = setup(UPDATE_SCHEMA_VERSION);
    let c = connection(&root.path().join("updates.sqlite"), false).unwrap();
    c.execute_batch("CREATE TABLE deferred_claim_fault(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED);CREATE TRIGGER deferred_claim_fault AFTER UPDATE ON installation BEGIN INSERT INTO deferred_claim_fault VALUES('absent');END;").unwrap();
    drop(c);
    let mut failure =
        UpdateJournal::open_existing_for_admission(root.path(), &expected, UPDATE_SCHEMA_VERSION)
            .err()
            .unwrap();
    assert!(failure.progress.claim.is_some());
    assert!(!failure.progress.claim.as_ref().unwrap().acknowledged);
    let first = failure.observe_without_admission().unwrap();
    assert_eq!(first["outcome"], "claim_not_committed");
    let j = failure.journal.as_mut().unwrap();
    j.connection
        .execute_batch("DROP TRIGGER deferred_claim_fault; BEGIN IMMEDIATE;")
        .unwrap();
    assert!(failure.observe_without_admission().is_err());
    assert!(!failure.journal.as_ref().unwrap().connection.is_autocommit());
    failure
        .journal
        .as_mut()
        .unwrap()
        .connection
        .execute_batch("ROLLBACK;")
        .unwrap();
    assert_eq!(failure.observe_without_admission().unwrap(), first);
    failure
        .journal
        .as_mut()
        .unwrap()
        .connection
        .execute(
            "UPDATE installation SET owner=?1",
            [Uuid::new_v4().to_string()],
        )
        .unwrap();
    assert!(failure.observe_without_admission().is_err());
    assert_eq!(
        owner_lock(root.path()).err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
}

#[test]
fn original_opening_observation_cannot_undo_acknowledged_or_already_observed_ownership() {
    for lost in [false, true] {
        let (root, expected, _) = setup(UPDATE_SCHEMA_VERSION);
        let mut failure = UpdateJournal::open_existing_for_admission_using(
            root.path(),
            &expected,
            UPDATE_SCHEMA_VERSION,
            |stage, _| {
                if stage == "owner_claimed" {
                    Err(storage("caller lost result"))
                } else {
                    Ok(())
                }
            },
            || {
                if lost {
                    Err(storage("lost COMMIT return"))
                } else {
                    Ok(())
                }
            },
        )
        .err()
        .unwrap();
        if lost {
            assert_eq!(
                failure.observe_without_admission().unwrap()["outcome"],
                "claim_observed"
            );
        }
        let before = failure.progress.claim.as_ref().unwrap().before.clone();
        failure
            .journal
            .as_mut()
            .unwrap()
            .connection
            .execute(
                "UPDATE installation SET epoch=?1,owner=?2",
                params![before.info.owner_epoch as i64, before.owner_id],
            )
            .unwrap();
        assert!(failure.observe_without_admission().is_err());
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
    }
}

#[test]
fn original_opening_success_keeps_history_without_extra_owner_and_survives_real_sqlite_close_failure(
) {
    let (root, expected, _) = setup(UPDATE_SCHEMA_VERSION);
    let (mut journal, owner, _) =
        UpdateJournal::open_existing_for_admission(root.path(), &expected, UPDATE_SCHEMA_VERSION)
            .unwrap();
    assert_eq!(
        Arc::strong_count(&owner.lock),
        1,
        "Opening receipt must not create an extra owner"
    );
    let count = journal.connection.total_changes();
    let observed = journal.observe_original_opening(&owner).unwrap();
    assert_eq!(observed["historyVerified"], true);
    assert_eq!(observed["retirementAuthorized"], false);
    assert_eq!(observed["outcome"], "claim_observed");
    assert_eq!(journal.observe_original_opening(&owner).unwrap(), observed);
    assert_eq!(journal.connection.total_changes(), count);
    let foreign = UpdateAuthority {
        lock: Arc::new(owner.lock.try_clone().unwrap()),
        bridge_action: Arc::default(),
        bridge_action_permit: None,
        bridge_abort: Arc::default(),
        bridge_abort_permit: None,
        directory: owner.directory.clone(),
        installation_id: owner.installation_id.clone(),
        scope_sha256: owner.scope_sha256.clone(),
        epoch: owner.epoch,
        owner_id: owner.owner_id.clone(),
    };
    assert!(
        journal.observe_original_opening(&foreign).is_err(),
        "Equal metadata/OS file is not the same actual authority"
    );
    drop(foreign);
    assert_eq!(journal.observe_original_opening(&owner).unwrap(), observed);
    let mut statement = std::ptr::null_mut();
    assert_eq!(
        unsafe {
            rusqlite::ffi::sqlite3_prepare_v2(
                journal.connection.handle(),
                c"SELECT 1".as_ptr(),
                -1,
                &mut statement,
                std::ptr::null_mut(),
            )
        },
        rusqlite::ffi::SQLITE_OK
    );
    let failure = journal.close_owned(&owner).unwrap_err();
    let (mut journal, _) = failure.into_parts();
    assert_eq!(journal.observe_original_opening(&owner).unwrap(), observed);
    assert_eq!(
        owner_lock(root.path()).err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
    assert_eq!(
        unsafe { rusqlite::ffi::sqlite3_finalize(statement) },
        rusqlite::ffi::SQLITE_OK
    );
    journal.close_owned(&owner).unwrap();
    assert_eq!(Arc::strong_count(&owner.lock), 1);
    assert!(owner_lock(root.path()).is_err());
    drop(owner);
    drop(owner_lock(root.path()).unwrap());
    // A new ordinary opening/current row cannot reconstruct that original memory.
    let mut cold = UpdateJournal::open(root.path(), &expected.scope_sha256).unwrap();
    let owner = cold.acquire_owner().unwrap();
    assert!(cold.observe_original_opening(&owner).is_err());
}

#[test]
fn original_opening_history_hash_preserves_types_multiplicity_and_logical_rows_across_reordering() {
    use rusqlite::types::Value;
    let (root, expected, _) = setup(UPDATE_SCHEMA_VERSION);
    let c = connection(&root.path().join("updates.sqlite"), false).unwrap();
    c.execute_batch("CREATE TABLE proof_values(v); INSERT INTO proof_values VALUES(NULL),(1),(1.0),('1'),(X'31'),(''),(X''),('a|b'),('a|b');").unwrap();
    drop(c);
    let (mut journal, owner, _) =
        UpdateJournal::open_existing_for_admission(root.path(), &expected, UPDATE_SCHEMA_VERSION)
            .unwrap();
    let before = journal.observe_original_opening(&owner).unwrap();
    let values = journal
        .connection
        .prepare("SELECT v FROM proof_values ORDER BY rowid DESC")
        .unwrap()
        .query_map([], |r| r.get::<_, Value>(0))
        .unwrap()
        .collect::<std::result::Result<Vec<_>, _>>()
        .unwrap();
    journal
        .connection
        .execute("DELETE FROM proof_values", [])
        .unwrap();
    for value in &values {
        journal
            .connection
            .execute("INSERT INTO proof_values VALUES(?1)", [value])
            .unwrap();
    }
    assert_eq!(journal.observe_original_opening(&owner).unwrap(), before);
    let id: i64 = journal
        .connection
        .query_row(
            "SELECT rowid FROM proof_values WHERE typeof(v)='integer'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    for different in [
        Value::Real(1.0),
        Value::Text("1".into()),
        Value::Blob(vec![49]),
        Value::Null,
    ] {
        journal
            .connection
            .execute(
                "UPDATE proof_values SET v=?1 WHERE rowid=?2",
                params![different, id],
            )
            .unwrap();
        assert!(
            journal.observe_original_opening(&owner).is_err(),
            "SQLite storage classes are significant"
        );
        journal
            .connection
            .execute("UPDATE proof_values SET v=1 WHERE rowid=?1", [id])
            .unwrap();
        assert_eq!(journal.observe_original_opening(&owner).unwrap(), before);
    }
    journal
        .connection
        .execute(
            "DELETE FROM proof_values WHERE rowid=(SELECT min(rowid) FROM proof_values)",
            [],
        )
        .unwrap();
    assert!(
        journal.observe_original_opening(&owner).is_err(),
        "One duplicate's removal must be detected"
    );
}

#[test]
fn original_opening_full_history_rejects_coherent_old_record_ddl_sequence_and_value_changes() {
    for version in [25, 26, UPDATE_SCHEMA_VERSION] {
        for fault in 0..5 {
            let (root, expected, saved) = setup(version);
            let mut failure = UpdateJournal::open_existing_for_admission_checked(
                root.path(),
                &expected,
                version,
                |stage| {
                    if stage == "owner_claimed" {
                        Err(storage("Stop before original admission"))
                    } else {
                        Ok(())
                    }
                },
            )
            .err()
            .unwrap();
            let before = failure.observe_original_history().unwrap();
            assert_eq!(before["historyVerified"], true);
            let journal = failure.journal.as_mut().unwrap();
            let summary = info(&journal.connection).unwrap();
            match fault {
                0 => {
                    // Keep root and its latest transition mutually coherent and
                    // preserve owner/schema/last sequence. The old matcher passes.
                    let mut changed = saved.clone();
                    changed.reason = Some("Coherent foreign historical rewrite".into());
                    let json = encode(&changed).unwrap();
                    journal
                        .connection
                        .execute(
                            "UPDATE updates SET record=?1 WHERE id=?2",
                            params![json, saved.update_id],
                        )
                        .unwrap();
                    journal
                        .connection
                        .execute(
                            "UPDATE transitions SET record=?1 WHERE update_id=?2 AND revision=?3",
                            params![json, saved.update_id, saved.revision as i64],
                        )
                        .unwrap();
                    assert_eq!(
                        record(&journal.connection, &saved.update_id).unwrap(),
                        changed
                    );
                }
                1 => {
                    journal.connection.execute_batch("CREATE TABLE foreign_unowned(v); INSERT INTO foreign_unowned VALUES(1);").unwrap();
                }
                2 => {
                    journal.connection.execute_batch("CREATE TRIGGER updates AFTER UPDATE ON installation BEGIN SELECT 1; END;").unwrap();
                }
                3 => {
                    journal
                        .connection
                        .execute_batch("CREATE INDEX foreign_index ON updates(key,id);")
                        .unwrap();
                }
                _ => {
                    journal
                        .connection
                        .execute(
                            "UPDATE sqlite_sequence SET seq=seq+1 WHERE name='transitions'",
                            [],
                        )
                        .unwrap();
                }
            }
            assert_eq!(info(&journal.connection).unwrap(), summary);
            assert_eq!(
                failure.observe_without_admission().unwrap()["snapshot"],
                before["snapshot"],
                "Owner summary alone is intentionally diagnostic only"
            );
            assert!(
                failure.observe_original_history().is_err(),
                "version {version} fault {fault}"
            );
            assert_eq!(
                owner_lock(root.path()).err().unwrap().code,
                JournalErrorCode::OwnerBusy
            );
        }
    }
}

#[test]
fn original_opening_typed_receipt_distinguishes_rollback_migration_and_claim_without_owner_adoption(
) {
    use winbridge_protocol::update::KeeperBridgeOpeningPhaseV2;
    for (version, stage, phase, delta) in [
        (
            UPDATE_SCHEMA_VERSION,
            "before_owner_claim",
            KeeperBridgeOpeningPhaseV2::Unchanged,
            0,
        ),
        (
            25,
            "after_migration",
            KeeperBridgeOpeningPhaseV2::Migrated,
            1,
        ),
        (25, "owner_claimed", KeeperBridgeOpeningPhaseV2::Claimed, 2),
        (
            26,
            "after_migration",
            KeeperBridgeOpeningPhaseV2::Migrated,
            1,
        ),
        (26, "owner_claimed", KeeperBridgeOpeningPhaseV2::Claimed, 2),
        (
            UPDATE_SCHEMA_VERSION,
            "owner_claimed",
            KeeperBridgeOpeningPhaseV2::Claimed,
            1,
        ),
    ] {
        let (root, expected, _) = setup(version);
        let mut f = UpdateJournal::open_existing_for_admission_guarded(
            root.path(),
            &expected,
            version,
            |seen, _| {
                if seen == stage {
                    Err(storage("Injected original return loss"))
                } else {
                    Ok(())
                }
            },
        )
        .err()
        .expect("Same failed operation retained");
        let receipt = f.opening_receipt_fixture().unwrap();
        assert_eq!(receipt.phase, phase);
        assert_eq!(
            receipt.current.owner_epoch,
            receipt.before.owner_epoch + delta
        );
        assert_eq!(
            receipt.before_history_sha256 == receipt.current_history_sha256,
            version == UPDATE_SCHEMA_VERSION
        );
        assert_eq!(f.opening_receipt_fixture().unwrap(), receipt);
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
    }
}
