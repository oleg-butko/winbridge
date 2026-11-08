//! Real original SQLite opener/close/OS lease over a verified genuine SDK25 prefix.
//! No actual native worker/keeper acknowledgement is asserted here.
use super::*;
use crate::journal::{BridgeAdmissionSpec, BridgeParentExpectation, OriginalOpeningRetirement};
use std::io::Write;
use winbridge_protocol::update::KeeperBridgeOpeningPhaseV2;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    database: PathBuf,
    sha256: String,
    launch_id: String,
}
fn original(
    version: u32,
) -> (
    tempfile::TempDir,
    BridgeAdmissionSpec,
    BridgeParentExpectation,
) {
    let input = std::env::var_os("WINBRIDGE_OPENING_RETIREMENT_INPUT")
        .expect("Explicit verified closed SDK25 prefix input required");
    let input: Input =
        serde_json::from_slice(&crate::read(Path::new(&input), 65536).unwrap()).unwrap();
    let bytes = crate::read(&input.database, 64 * 1024 * 1024).unwrap();
    assert_eq!(crate::sha256(&bytes), input.sha256);
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("updates.sqlite"), bytes).unwrap();
    let source = connection(&root.path().join("updates.sqlite"), true).unwrap();
    assert_eq!(schema(&source).unwrap(), 25);
    let parent = keeper::read(&source, &input.launch_id).unwrap().unwrap();
    keeper::require_selected_role(&source, &parent.selected).unwrap();
    let ActivationFinalizationState::Confirmed { receipt } = &parent.finalization.state else {
        panic!("Confirmed prefix required")
    };
    let b = &parent.finalization.command.binding;
    let old = &b.lifetime_command.binding;
    let keeper = keeper_binding_from_receipt(
        old.update_id.clone(),
        old.launch_id.clone(),
        old.keeper.clone(),
        old.job_name.clone(),
        receipt,
        Some(parent.sha256().unwrap()),
    );
    let worker = SupervisorWorkerBinding {
        context: keeper.context.clone(),
        generation: keeper.generation.clone(),
        build: receipt.compatibility.identity.descriptor.build.clone(),
        process: keeper.worker.clone(),
        config_sha256: receipt.compatibility.worker_config_sha256.clone(),
        endpoint: "SQL component only; no live worker grant".into(),
    };
    let at = now_ms().unwrap();
    let spec = BridgeAdmissionSpec {
        session_id: Uuid::new_v4().to_string(),
        launch_id: Uuid::new_v4().to_string(),
        envelope_sha256: "a".repeat(64),
        request: UpdateRequest {
            contract_version: 1,
            idempotency_key: "opening-retirement-component".into(),
            expected: UpdateInstallationPin {
                installation_id: b.installation_id.clone(),
                scope_sha256: b.scope_sha256.clone(),
                worker_build_id: worker.build.build_id.clone(),
                worker_config_sha256: worker.config_sha256.clone(),
                baseline_manifest_sha256: b.source_manifest_sha256.clone(),
            },
            source: winbridge_protocol::update::UpdateSourcePin {
                archive_name: "fixture.zip".into(),
                archive_sha256: "b".repeat(64),
                manifest_sha256: "c".repeat(64),
                source_commit: "d".repeat(40),
            },
        },
        worker,
        keeper,
        prepared_at_ms: at,
        startup_deadline_at_ms: at + winbridge_protocol::update::KEEPER_LAUNCH_STARTUP_MS,
    };
    let historical = BridgeParentExpectation {
        owner_id: parent.selected.owner_id.unwrap(),
        owner_epoch: parent.selected.owner_epoch.unwrap(),
    };
    spec.require_parent(&source).unwrap();
    drop(source);
    if version == 26 {
        let (j, a, _) =
            UpdateJournal::open_existing_for_admission(root.path(), &spec.request.expected, 25)
                .unwrap();
        j.close_owned(&a).unwrap();
        drop(a);
    } else {
        assert_eq!(version, 25);
    }
    (root, spec, historical)
}
fn proof(name: &str, cases: serde_json::Value) {
    let output = std::env::var_os("WINBRIDGE_OPENING_RETIREMENT_PROOF_DIRECTORY")
        .expect("Explicit proof directory required");
    let path = Path::new(&output).join(format!("{name}.json"));
    let value = serde_json::json!({"kind":"original_opening_sql_retirement","case":name,"passed":true,
        "build":winbridge_build_identity::build_identity(),"cases":cases,"runtimeApplied":false,"networkStarted":false,
        "windowsOpened":false,"actualOriginalWorkerAuthority":false,"keeperAcknowledgementProved":false,"mixedSdkWorkflowProved":false});
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(&value).unwrap())
        .unwrap();
    file.sync_all().unwrap();
}
fn require_busy(r: &OriginalOpeningRetirement) {
    let error = r.last_error().expect("Actual close failure retained");
    assert_eq!(error.code, JournalErrorCode::Storage);
    assert!(
        error.message.contains("unfinalized"),
        "Expected actual sqlite3_close SQLITE_BUSY, got {error}"
    );
}
fn require_held(directory: &Path) {
    assert_eq!(
        owner_lock(directory).err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
}
fn finish(retirement: Box<OriginalOpeningRetirement>) {
    if let Err(r) = retirement.try_retire() {
        panic!("{}", r.diagnostics());
    }
}
#[test]
#[ignore = "Explicit verified closed SDK25 history; SQL-only component, no native acknowledgement"]
fn original_no_admission_retirement_retains_same_busy_sqlite_writer_and_outside_lease() {
    let (root, spec, parent) = original(26);
    let (mut j, a, _) =
        UpdateJournal::open_existing_for_admission(root.path(), &spec.request.expected, 26)
            .unwrap();
    let expected = j
        .observe_original_opening_receipt(&a, &spec, &parent)
        .unwrap();
    assert_eq!(expected.phase, KeeperBridgeOpeningPhaseV2::Claimed);
    assert_eq!(
        expected.before_history_sha256,
        expected.current_history_sha256
    );
    let outside = a.lock.clone();
    let mut statement = std::ptr::null_mut();
    assert_eq!(
        unsafe {
            rusqlite::ffi::sqlite3_prepare_v2(
                j.connection.handle(),
                c"SELECT 1".as_ptr(),
                -1,
                &mut statement,
                std::ptr::null_mut(),
            )
        },
        rusqlite::ffi::SQLITE_OK
    );
    let receipt = expected.clone();
    let r = j.prepare_original_opening_retirement(a, spec, parent, expected);
    let r = r
        .try_retire()
        .expect_err("Outside lease must retain original writer");
    require_held(root.path());
    drop(outside);
    let r = r
        .try_retire()
        .expect_err("Actual SQLITE_BUSY must return original writer");
    require_held(root.path());
    require_busy(&r);
    assert_eq!(
        unsafe { rusqlite::ffi::sqlite3_finalize(statement) },
        rusqlite::ffi::SQLITE_OK
    );
    finish(r);
    drop(owner_lock(root.path()).unwrap());
    proof(
        "outside-and-busy",
        serde_json::json!({"opening":receipt,"outsideLeaseRefused":true,"actualSqliteBusy":true,"sameWriterRetired":true,"osLeaseReleased":true}),
    );
}
#[test]
#[ignore = "Explicit verified closed SDK25 history; SQL-only component, no native acknowledgement"]
fn original_failed_opening_retirement_preserves_migration_receipt_without_claiming_again() {
    let mut cases = Vec::new();
    for (version, stage, phase, delta) in [
        (
            26,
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
    ] {
        let (root, spec, parent) = original(version);
        let mut f = UpdateJournal::open_existing_for_admission_guarded(
            root.path(),
            &spec.request.expected,
            version,
            |seen, _| {
                if seen == stage {
                    Err(storage("Injected return loss"))
                } else {
                    Ok(())
                }
            },
        )
        .err()
        .expect("Original failure retained");
        let expected = f.observe_original_opening_receipt(&spec, &parent).unwrap();
        assert_eq!(expected.phase, phase);
        assert_eq!(
            expected.before.owner_epoch + delta,
            expected.current.owner_epoch
        );
        assert_eq!(
            expected.before_history_sha256 == expected.current_history_sha256,
            version == 26
        );
        require_held(root.path());
        let mut statement = std::ptr::null_mut();
        assert_eq!(
            unsafe {
                rusqlite::ffi::sqlite3_prepare_v2(
                    f.fixture_journal().connection.handle(),
                    c"SELECT 1".as_ptr(),
                    -1,
                    &mut statement,
                    std::ptr::null_mut(),
                )
            },
            rusqlite::ffi::SQLITE_OK
        );
        let receipt = expected.clone();
        let r = f
            .prepare_original_opening_retirement(spec, parent, expected)
            .try_retire()
            .expect_err("Actual failed opener SQLITE_BUSY retains whole original");
        require_held(root.path());
        require_busy(&r);
        assert_eq!(
            unsafe { rusqlite::ffi::sqlite3_finalize(statement) },
            rusqlite::ffi::SQLITE_OK
        );
        finish(r);
        drop(owner_lock(root.path()).unwrap());
        cases.push(serde_json::json!({"stage":stage,"opening":receipt,"actualSqliteBusy":true,"sameWriterRetired":true,"osLeaseReleased":true}));
    }
    proof("failed-opening", serde_json::json!(cases));
}

#[test]
#[ignore = "Explicit verified closed SDK25 history; SQL-only component, no native acknowledgement"]
fn original_opening_retirement_refuses_changed_report_history_and_unresolved_transaction() {
    let mut cases = Vec::new();
    for fault in 0..3 {
        let (root, spec, parent) = original(26);
        let (mut j, a, _) =
            UpdateJournal::open_existing_for_admission(root.path(), &spec.request.expected, 26)
                .unwrap();
        let mut expected = j
            .observe_original_opening_receipt(&a, &spec, &parent)
            .unwrap();
        match fault {
            0 => expected.before_history_sha256 = "0".repeat(64),
            1 => {
                j.connection
                    .execute_batch("CREATE TABLE outside_history(value INTEGER);")
                    .unwrap();
            }
            2 => {
                j.connection
                    .execute_batch(
                        "BEGIN IMMEDIATE;CREATE TABLE unresolved_history(value INTEGER);",
                    )
                    .unwrap();
            }
            _ => unreachable!(),
        }
        // The SQL-only object cannot use an ACK for different data or silently
        // roll back an open transaction. Keep SAME original resources on error.
        let r = j
            .prepare_original_opening_retirement(a, spec, parent, expected)
            .try_retire()
            .expect_err("Changed history/report/transaction must retain writer");
        require_held(root.path());
        assert!(r.diagnostics()["firstError"].as_str().is_some());
        cases
            .push(serde_json::json!({"fault":fault,"retained":r.diagnostics(),"osLeaseHeld":true}));
        drop(r); // Explicit fixture teardown; production retains this object.
    }
    proof("refusals", serde_json::json!(cases));
}
