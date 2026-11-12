//! Real SDK25 history and SQL; fixture peer metadata grants no native custody.
use super::*;
use std::io::Write;
use winbridge_protocol::update::{
    keeper_binding_from_receipt, SupervisorWorkerBinding, UpdateSourcePin,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    directory: PathBuf,
    database_sha256: String,
    launch_id: String,
    proof: PathBuf,
}

fn specification(parent: &keeper::KeeperSelection) -> crate::journal::BridgeAdmissionSpec {
    let crate::activation::finalization::ActivationFinalizationState::Confirmed { receipt } =
        &parent.finalization.state
    else {
        panic!("Complete original Active required")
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
        endpoint: "SQL component only; no live worker authority".into(),
    };
    let at = now_ms().unwrap();
    crate::journal::BridgeAdmissionSpec {
        session_id: Uuid::new_v4().to_string(),
        launch_id: Uuid::new_v4().to_string(),
        envelope_sha256: "a".repeat(64),
        request: winbridge_protocol::update::UpdateRequest {
            contract_version: 1,
            idempotency_key: "genuine-parent-prefix-sql-first".into(),
            expected: winbridge_protocol::update::UpdateInstallationPin {
                installation_id: b.installation_id.clone(),
                scope_sha256: b.scope_sha256.clone(),
                worker_build_id: worker.build.build_id.clone(),
                worker_config_sha256: worker.config_sha256.clone(),
                baseline_manifest_sha256: b.source_manifest_sha256.clone(),
            },
            source: UpdateSourcePin {
                archive_name: "next.zip".into(),
                archive_sha256: "b".repeat(64),
                manifest_sha256: "c".repeat(64),
                source_commit: "d".repeat(40),
            },
        },
        worker,
        keeper,
        prepared_at_ms: at,
        startup_deadline_at_ms: at + winbridge_protocol::update::KEEPER_LAUNCH_STARTUP_MS,
    }
}

#[test]
#[ignore = "Explicit verified pre-claim SDK25 prefix; SQL component only, never live authority"]
fn genuine_sdk25_parent5_migrates_admits_aborts_and_reenters_owner8_without_rewriting_selection() {
    let input = std::env::var_os("WINBRIDGE_BRIDGE_PARENT_PREFIX_INPUT")
        .expect("Explicit verified closed SDK25 prefix input required");
    let input: Input =
        serde_json::from_slice(&crate::read(Path::new(&input), 65536).unwrap()).unwrap();
    let database = input.directory.join("updates.sqlite");
    let original = crate::read(&database, 64 * 1024 * 1024).unwrap();
    assert_eq!(crate::sha256(&original), input.database_sha256);
    assert!(!input.directory.join("owner.lock").exists());
    let source = connection(&database, true).unwrap();
    assert_eq!(schema(&source).unwrap(), 25);
    let before = info(&source).unwrap(); // Complete real graph, not a two-table substitute.
    assert_eq!(before.owner_epoch, 5);
    assert!(before.active_update_id.is_none());
    let parent = keeper::read(&source, &input.launch_id).unwrap().unwrap();
    keeper::require_selected_role(&source, &parent.selected).unwrap();
    let historical = crate::journal::BridgeParentExpectation {
        owner_id: parent.selected.owner_id.clone().unwrap(),
        owner_epoch: parent.selected.owner_epoch.unwrap(),
    };
    assert_eq!(historical.owner_epoch, 5);
    assert_eq!(
        source
            .query_row(
                "SELECT owner FROM installation WHERE singleton=1",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
        historical.owner_id
    );
    let spec = specification(&parent);
    spec.require_parent(&source).unwrap();
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("update-state");
    fs::create_dir(&directory).unwrap();
    let copy = directory.join("updates.sqlite");
    source
        .execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
        .unwrap();
    // No native attestation is claimed: this is the private SQL data boundary.
    let (mut journal, owner, migration) = UpdateJournal::open_existing_for_bridge_admission(
        &directory,
        &spec,
        &historical,
        25,
        || Ok(()),
    )
    .unwrap_or_else(|f| panic!("Genuine complete prefix admission refused: {f}"));
    assert_eq!(
        journal.info().unwrap().schema_version,
        UPDATE_SCHEMA_VERSION
    );
    assert_eq!(owner.epoch(), 7);
    let opening_before_first = journal
        .observe_pre_effects_without_admission(&owner, &spec, &historical)
        .unwrap();
    assert_eq!(opening_before_first["historyVerified"], true);
    assert_eq!(opening_before_first["admissionAbsent"], true);
    assert_eq!(
        keeper::read(&journal.connection, &input.launch_id)
            .unwrap()
            .as_ref(),
        Some(&parent)
    );
    let mut attempt = journal
        .begin_bridge_admission_attempt(&owner, &spec, &spec.request.expected)
        .unwrap();
    let crate::journal::BridgeAdmissionOutcome::Committed(admission) = journal
        .issue_bridge_admission(&owner, &mut attempt)
        .unwrap()
    else {
        panic!("New disposable copy must produce an actual new COMMIT")
    };
    let creation = KeeperCreationEvidence {
        session_id: spec.session_id.clone(),
        launch_id: spec.launch_id.clone(),
        ticket_sha256: "b".repeat(64),
        envelope_sha256: spec.envelope_sha256.clone(),
        process: admission.record().updater.clone(),
        expires_at_ms: spec.startup_deadline_at_ms,
        image: KeeperLaunchFile {
            sha256: "a".repeat(64),
            bytes: 100,
            file_identity: "SQL component image".into(),
        },
        config: KeeperLaunchFile {
            sha256: "c".repeat(64),
            bytes: 100,
            file_identity: "SQL component config".into(),
        },
        excluded_job: "SQL component only; no native Job".into(),
        predecessor: None,
    };
    let process = creation.process.clone();
    let runtime = root.path().to_path_buf();
    // Release the admission's extra lease reference before fallible retirement.
    drop(attempt);
    let mut f =
        fixture_from_admitted_at_runtime(root, journal, owner, admission, &runtime, process);
    let mut cleanup = reserve(&mut f);
    progress(&mut f, &mut cleanup, 3);
    let subject = f
        .journal
        .original_bridge_abort_closing_subject(&mut cleanup)
        .unwrap();
    let report = KeeperBridgeClosingReport {
        closing_id: Uuid::new_v4().to_string(),
        creation,
        abort: f.challenge.abort.clone(),
        original_owner_id: historical.owner_id.clone(),
        original_owner_epoch: 5,
        original_journal_schema: 25,
        token_sha256: "e".repeat(64),
        subject,
    };
    let current = KeeperBridgeCurrentOwner {
        owner_id: f.owner.owner_id().into(),
        owner_epoch: 7,
        journal_schema: UPDATE_SCHEMA_VERSION,
        sql_closing: Some(Box::new(report)),
    };
    let Fixture {
        journal,
        owner,
        intent,
        _root,
        ..
    } = f;
    journal
        .prepare_original_bridge_abort_retirement(owner, intent, cleanup)
        .try_retire()
        .unwrap_or_else(|r| panic!("{}", r.diagnostics()));
    let mut next = spec;
    next.session_id = Uuid::new_v4().to_string();
    next.launch_id = Uuid::new_v4().to_string();
    next.request.idempotency_key = "genuine-parent-prefix-sql-second".into();
    next.prepared_at_ms = now_ms().unwrap();
    next.startup_deadline_at_ms =
        next.prepared_at_ms + winbridge_protocol::update::KEEPER_LAUNCH_STARTUP_MS;
    let (mut journal, owner, second_migration) =
        open_checked(&directory, &next, &historical, 25, &current, || Ok(()))
            .unwrap_or_else(|f| panic!("Genuine complete prefix reentry refused: {f}"));
    assert_eq!(owner.epoch(), 8);
    let opening_before_second = journal
        .observe_pre_effects_without_admission(&owner, &next, &historical)
        .unwrap();
    assert_eq!(opening_before_second["historyVerified"], true);
    assert_eq!(opening_before_second["admissionAbsent"], true);
    assert_eq!(
        keeper::read(&journal.connection, &input.launch_id)
            .unwrap()
            .as_ref(),
        Some(&parent)
    );
    assert!(journal.info().unwrap().active_update_id.is_none());
    assert_eq!(
        owner_lock(&directory).err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
    drop(owner);
    drop(journal);
    drop(owner_lock(&directory).unwrap());
    assert_eq!(info(&source).unwrap(), before);
    drop(source);
    assert_eq!(fs::read(&database).unwrap(), original);
    assert!(!input.directory.join("owner.lock").exists());
    let proof = serde_json::json!({"schemaVersion":1,"kind":"genuine_sdk25_parent_prefix_sql_reentry",
        "passed":true,"build":crate::build_identity(),"databaseSha256":input.database_sha256,
        "historicalLaunchId":input.launch_id,"historicalParentEpoch":5,"firstOwnerEpoch":7,"secondOwnerEpoch":8,
        "migration":migration,"secondMigration":second_migration,"firstOpening":opening_before_first,"secondOpening":opening_before_second,"immutableSelectionPreserved":true,
        "fullHistoricalGraphVerified":true,"sourceBytesUnchanged":true,"sameLeaseHeldThroughEachAttempt":true,
        "disposableConsistentCopiesOnly":true,"actualLiveWorkerAuthorized":false,"mixedSdkWorkflowProved":false,
        "runtimeApplied":false,"networkStarted":false,"windowsOpened":false});
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(input.proof)
        .unwrap();
    output
        .write_all(&serde_json::to_vec_pretty(&proof).unwrap())
        .unwrap();
    output.sync_all().unwrap();
}

#[test]
#[ignore = "Explicit verified SDK25 prefix, actual retained SQL operation only; no native peer authority"]
fn genuine_sdk25_parent5_opening_failure_observes_same_migration6_or_claim7_without_admission_or_unlock(
) {
    let input = std::env::var_os("WINBRIDGE_BRIDGE_PARENT_PREFIX_INPUT")
        .expect("Explicit closed SDK25 prefix input required");
    let input: Input =
        serde_json::from_slice(&crate::read(Path::new(&input), 65536).unwrap()).unwrap();
    let database = input.directory.join("updates.sqlite");
    let bytes = crate::read(&database, 64 * 1024 * 1024).unwrap();
    assert_eq!(crate::sha256(&bytes), input.database_sha256);
    let source = connection(&database, true).unwrap();
    let before = info(&source).unwrap();
    assert_eq!((before.schema_version, before.owner_epoch), (25, 5));
    let parent = keeper::read(&source, &input.launch_id).unwrap().unwrap();
    let historical = crate::journal::BridgeParentExpectation {
        owner_id: parent.selected.owner_id.clone().unwrap(),
        owner_epoch: 5,
    };
    let mut checks = Vec::new();
    for stage in ["after_migration", "owner_claimed", "lost_claim_return"] {
        let spec = specification(&parent);
        let copy = tempfile::tempdir().unwrap();
        source
            .execute(
                "VACUUM INTO ?1",
                [copy.path().join("updates.sqlite").to_str().unwrap()],
            )
            .unwrap();
        let mut failed = UpdateJournal::open_existing_for_admission_using(
            copy.path(),
            &spec.request.expected,
            25,
            |here, c| {
                if here == "before_migration" {
                    crate::journal::bridge_preflight::require_parent_before_migration(
                        copy.path(),
                        &spec,
                        &historical,
                        25,
                    )?;
                } else if let Some(c) = c {
                    crate::journal::bridge_preflight::validate_parent_role(c, &spec, &historical)?;
                }
                if here == stage {
                    Err(storage(
                        "Original component scope expired; retain same operation",
                    ))
                } else {
                    Ok(())
                }
            },
            || {
                if stage == "lost_claim_return" {
                    Err(storage("Actual own claim COMMIT return lost"))
                } else {
                    Ok(())
                }
            },
        )
        .err()
        .unwrap();
        let count = failed.fixture_journal().connection.total_changes();
        let observation = failed
            .observe_pre_effects_without_admission(&spec, &historical)
            .unwrap();
        assert_eq!(observation["historyVerified"], true);
        assert_eq!(observation["admissionAbsent"], true);
        assert_eq!(
            observation["snapshot"]["info"]["ownerEpoch"],
            if stage == "after_migration" { 6 } else { 7 }
        );
        assert_eq!(
            observation["snapshot"]["info"]["schemaVersion"],
            UPDATE_SCHEMA_VERSION
        );
        assert_eq!(observation["retirementAuthorized"], false);
        assert_eq!(
            failed
                .observe_pre_effects_without_admission(&spec, &historical)
                .unwrap(),
            observation
        );
        let journal = failed.fixture_journal();
        assert_eq!(journal.connection.total_changes(), count);
        assert_eq!(
            keeper::read(&journal.connection, &input.launch_id)
                .unwrap()
                .as_ref(),
            Some(&parent)
        );
        assert_eq!(
            journal
                .connection
                .query_row("SELECT count(*) FROM bridge_admissions", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            owner_lock(copy.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        checks.push(serde_json::json!({"stage":stage,"observation":observation,"progress":failed.diagnostics(),"historicalParentUnchanged":true,"admissions":0,"readOnlyObservation":true}));
        drop(failed);
        drop(owner_lock(copy.path()).unwrap());
    }
    // Complete genuine causal history, fresh consistent copies and real SQL
    // transactions. Fault DDL is installed BEFORE this operation's baseline;
    // no native original-worker/keeper authority is claimed by these callbacks.
    let mut admission_outcomes = Vec::new();
    for outcome in ["known", "lost", "rollback", "duplicate"] {
        let mut spec = specification(&parent);
        if outcome == "duplicate" {
            spec.request.idempotency_key = record(&source, &parent.selected.spec.update_id)
                .unwrap()
                .request
                .idempotency_key;
        }
        let copy = tempfile::tempdir().unwrap();
        let path = copy.path().join("updates.sqlite");
        source
            .execute("VACUUM INTO ?1", [path.to_str().unwrap()])
            .unwrap();
        if outcome == "rollback" {
            let c = connection(&path, false).unwrap();
            c.execute_batch("CREATE TABLE proof_parent(id INTEGER PRIMARY KEY); CREATE TABLE proof_child(id INTEGER REFERENCES proof_parent(id) DEFERRABLE INITIALLY DEFERRED); CREATE TRIGGER proof_admission_rollback AFTER INSERT ON updates BEGIN INSERT INTO proof_child VALUES(999); END;").unwrap();
        }
        let (mut journal, owner, _) = UpdateJournal::open_existing_for_bridge_admission(
            copy.path(),
            &spec,
            &historical,
            25,
            || Ok(()),
        )
        .unwrap();
        let no_row = journal
            .observe_pre_effects_without_admission(&owner, &spec, &historical)
            .unwrap();
        assert_eq!(no_row["admissionAbsent"], true);
        assert_eq!(no_row["historyVerified"], true);
        let process = winbridge_platform::infrastructure::stamp(std::process::id()).unwrap();
        let mut attempt = journal
            .begin_bridge_admission_attempt(&owner, &spec, &spec.request.expected)
            .unwrap();
        let issued = if outcome == "lost" {
            journal.issue_bridge_admission_attempt_fixture(
                &owner,
                &mut attempt,
                &process,
                now_ms,
                true,
            )
        } else {
            journal.issue_bridge_admission(&owner, &mut attempt)
        };
        assert_eq!(issued.is_ok(), outcome == "known");
        let count = journal.connection.total_changes();
        let observed = journal
            .observe_original_bridge_admission(&owner, &mut attempt)
            .unwrap();
        if matches!(outcome, "rollback" | "duplicate") {
            assert!(observed.is_none());
            assert!(journal.connection.is_autocommit());
            assert_eq!(
                journal
                    .observe_pre_effects_without_admission(&owner, &spec, &historical)
                    .unwrap(),
                no_row
            );
        } else {
            assert!(
                observed.is_some(),
                "Resolve actual COMMIT before choosing any no-row path"
            );
            assert!(journal
                .observe_pre_effects_without_admission(&owner, &spec, &historical)
                .is_err());
        }
        assert!(
            journal
                .issue_bridge_admission(&owner, &mut attempt)
                .is_err(),
            "No reissue, including rollback"
        );
        assert_eq!(journal.connection.total_changes(), count);
        assert_eq!(
            owner_lock(copy.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        admission_outcomes.push(serde_json::json!({"outcome":outcome,"originalOpening":no_row,
            "admissionObserved":observed.is_some(),"reissueRefused":true,"sameLeaseRetained":true,"noObservationWrites":true}));
    }
    assert_eq!(info(&source).unwrap(), before);
    drop(source);
    assert_eq!(fs::read(&database).unwrap(), bytes);
    let proof = serde_json::json!({"schemaVersion":1,"kind":"genuine_sdk25_no_admission_opening_observation","passed":true,
        "build":crate::build_identity(),"databaseSha256":input.database_sha256,"historicalLaunchId":input.launch_id,
        "checks":checks,"fullHistoryVerified":true,"admissionOutcomes":admission_outcomes,"sourceBytesUnchanged":true,"actualLiveWorkerAuthorized":false,"mixedSdkWorkflowProved":false,
        "retirementAuthorized":false,"runtimeApplied":false,"networkStarted":false,"windowsOpened":false});
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(input.proof)
        .unwrap();
    output
        .write_all(&serde_json::to_vec_pretty(&proof).unwrap())
        .unwrap();
    output.sync_all().unwrap();
}
