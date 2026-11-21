//! Real SQLite/file lease; synthetic causal/process metadata, NOT a live
//! original worker/creator or an actual schema migration.
use super::*;
use crate::journal::{BridgeAdmissionCommit, BridgeAdmissionOutcome, BridgeHandoffSpec};

fn handoff_sql_fixture(
    migrated: bool,
) -> (
    tempfile::TempDir,
    UpdateJournal,
    UpdateAuthority,
    Box<BridgeAdmissionCommit>,
    BridgeHandoffSpec,
    SupervisorProcess,
) {
    handoff_sql_fixture_for_epoch(migrated, None)
}
fn handoff_sql_fixture_for_epoch(
    migrated: bool,
    epoch: Option<u64>,
) -> (
    tempfile::TempDir,
    UpdateJournal,
    UpdateAuthority,
    Box<BridgeAdmissionCommit>,
    BridgeHandoffSpec,
    SupervisorProcess,
) {
    let (_prefix, j, a, spec, fresh) = bridge_fixture_for_epoch(epoch);
    let root = tempfile::tempdir().unwrap();
    let runtime = root.path().join("runtime");
    let directory = runtime.join("update-state");
    fs::create_dir_all(&directory).unwrap();
    j.connection
        .execute(
            "VACUUM INTO ?1",
            [directory.join("updates.sqlite").to_str().unwrap()],
        )
        .unwrap();
    let owner_id = a.owner_id.clone();
    let epoch = a.epoch;
    let installation = a.installation_id.clone();
    let scope = a.scope_sha256.clone();
    drop(j);
    drop(a);
    let mut j = UpdateJournal {
        connection: connection(&directory.join("updates.sqlite"), false).unwrap(),
        directory: directory.canonicalize().unwrap(),
        database_pin: None,
        original_opening: None,
    };
    // VACUUM copies the schema/data, while these settings belong to the new
    // connection. Match production writers regardless of SQLite build defaults.
    j.connection
        .execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")
        .unwrap();
    assert_eq!(
        j.connection
            .query_row("PRAGMA foreign_keys", [], |row| row.get::<_, u32>(0))
            .unwrap(),
        1
    );
    let mut a = UpdateAuthority {
        lock: Arc::new(owner_lock(&directory).unwrap()),
        bridge_action: Arc::default(),
        bridge_action_permit: None,
        bridge_abort: Arc::default(),
        bridge_abort_permit: None,
        directory: j.directory.clone(),
        installation_id: installation,
        scope_sha256: scope,
        epoch,
        owner_id,
    };
    if migrated {
        j.connection
            .execute("UPDATE installation SET epoch=epoch+1", [])
            .unwrap();
        a.epoch += 1;
    }
    let BridgeAdmissionOutcome::Committed(admission) = j
        .accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, || {
            now_ms().map(|at| at + 1)
        })
        .unwrap()
    else {
        panic!("New COMMIT required")
    };
    let at = admission.record().admitted_at_ms;
    let parent = keeper::read(&j.connection, &spec.keeper.launch_id)
        .unwrap()
        .unwrap();
    let ready = UpdaterBridgeReady {
        bridge_ready_version: 1,
        creation: KeeperCreationEvidence {
            session_id: spec.session_id.clone(),
            launch_id: spec.launch_id.clone(),
            ticket_sha256: "a".repeat(64),
            envelope_sha256: spec.envelope_sha256.clone(),
            process: fresh.clone(),
            expires_at_ms: spec.startup_deadline_at_ms,
            image: KeeperLaunchFile {
                sha256: "b".repeat(64),
                bytes: 100,
                file_identity: "handoff-image".into(),
            },
            config: KeeperLaunchFile {
                sha256: "c".repeat(64),
                bytes: 100,
                file_identity: "handoff-config".into(),
            },
            excluded_job: "handoff-domain".into(),
            predecessor: None,
        },
        worker: spec.worker.clone(),
        request: spec.request.clone(),
        original_owner_id: parent.selected.owner_id.unwrap(),
        original_owner_epoch: parent.selected.owner_epoch.unwrap(),
        from_schema: if migrated { 25 } else { UPDATE_SCHEMA_VERSION },
        to_schema: UPDATE_SCHEMA_VERSION,
        owner_id: a.owner_id.clone(),
        owner_epoch: a.epoch,
        update_id: admission.record().update.update_id.clone(),
        admitted_at_ms: at,
    };
    let binding = UpdaterBridgeHandoffBinding {
        request_id: Uuid::new_v4().to_string(),
        session_id: spec.session_id.clone(),
        launch_id: spec.launch_id.clone(),
        ready_sha256: updater_bridge_ready_sha256(&ready).unwrap(),
        token_sha256: "d".repeat(64),
        keeper: KeeperLaunchStatus {
            launch_id: spec.launch_id.clone(),
            ticket_sha256: ready.creation.ticket_sha256.clone(),
            phase: KeeperLaunchPhase::ReadyConfirmed,
            process: Some(fresh.clone()),
            expires_at_ms: spec.startup_deadline_at_ms,
            reason: None,
        },
    };
    let supervisor = SupervisorSpec {
        launch_id: spec.launch_id.clone(),
        update_id: ready.update_id.clone(),
        parent: spec.worker.process.clone(),
        parent_owner_id: ready.original_owner_id.clone(),
        parent_epoch: ready.original_owner_epoch,
        token_sha256: binding.token_sha256.clone(),
        config_path: runtime
            .canonicalize()
            .unwrap()
            .join("winbridge-update.local.json")
            .to_string_lossy()
            .into_owned(),
        config_sha256: ready.creation.config.sha256.clone(),
        runtime_directory: runtime
            .canonicalize()
            .unwrap()
            .to_string_lossy()
            .into_owned(),
        image_path: runtime
            .canonicalize()
            .unwrap()
            .join("update-bridge")
            .join(&spec.session_id)
            .join("supervisor/winbridge-update.exe")
            .to_string_lossy()
            .into_owned(),
        image_sha256: ready.creation.image.sha256.clone(),
        image_identity: ready.creation.image.file_identity.clone(),
        excluded_domain: Some(ready.creation.excluded_job.clone()),
        endpoint: winbridge_transport::supervisor::endpoint(
            &directory,
            &updater_bridge_control_endpoint_id(&binding).unwrap(),
        )
        .unwrap(),
        accepted_at_ms: spec.prepared_at_ms,
        startup_deadline_at_ms: Some(spec.startup_deadline_at_ms),
        worker: Some(spec.worker.clone()),
    };
    (
        root,
        j,
        a,
        admission,
        BridgeHandoffSpec {
            binding,
            ready,
            supervisor,
        },
        fresh,
    )
}

#[path = "abort_intent_tests.rs"]
mod abort_intent_tests;

struct BaselineControlFixture {
    admission: Box<BridgeAdmissionCommit>,
    journal: UpdateJournal,
    owner: UpdateAuthority,
    action: crate::journal::BridgeActionReservation,
    approval: UpdaterBridgeActionApproval,
    supervisor: SupervisorRecord,
    process: SupervisorProcess,
    receipt: crate::runtime_baseline::RuntimeBaselineReceipt,
    _root: tempfile::TempDir,
}
#[path = "abort_cleanup_sql_tests.rs"]
mod abort_cleanup_sql_tests;

fn complete_bridge_schema(journal: &mut UpdateJournal) {
    // Keep the synthetic causal prefix untouched. Supply missing layout
    // objects from a real production-created current schema, never hand-written
    // empty stand-ins or relaxed production readers.
    let template_root = tempfile::tempdir().unwrap();
    let template = UpdateJournal::open(template_root.path(), &"a".repeat(64)).unwrap();
    let objects:Vec<(String,String)>=template.connection.prepare(
        "SELECT name,sql FROM sqlite_master WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY CASE type WHEN 'table' THEN 0 WHEN 'index' THEN 1 ELSE 2 END,name"
    ).unwrap().query_map([],|r|Ok((r.get(0)?,r.get(1)?))).unwrap()
        .collect::<std::result::Result<_,_>>().unwrap();
    for (name, sql) in objects {
        let exists: bool = journal
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name=?1)",
                [name],
                |r| r.get(0),
            )
            .unwrap();
        if !exists {
            journal.connection.execute_batch(&sql).unwrap();
        }
    }
    drop(template);
}
fn baseline_control_fixture(issued: bool) -> BaselineControlFixture {
    let (root, mut journal, owner, admission, mut spec, process) = handoff_sql_fixture(true);
    complete_bridge_schema(&mut journal);
    // Real owned configuration/read paths, while causal worker/process metadata
    // remains explicitly synthetic. No marker fixture image is executed.
    let runtime = PathBuf::from(&spec.supervisor.runtime_directory);
    let source = root.path().join("source");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("Cargo.toml"), b"fixture").unwrap();
    let worker_config = runtime.join("worker.local.json");
    fs::write(&worker_config, b"{}").unwrap();
    let config = serde_json::to_vec(&serde_json::json!({"schemaVersion":1,
        "sourceDirectory":source.canonicalize().unwrap(),"runtimeDirectory":runtime,
        "workerConfigPath":worker_config}))
    .unwrap();
    fs::write(&spec.supervisor.config_path, &config).unwrap();
    spec.ready.creation.config.sha256 = crate::sha256(&config);
    spec.ready.creation.config.bytes = config.len() as u64;
    spec.ready.creation.config.file_identity =
        winbridge_platform::file_identity(&fs::File::open(&spec.supervisor.config_path).unwrap())
            .unwrap();
    spec.supervisor.config_sha256 = spec.ready.creation.config.sha256.clone();
    spec.binding.ready_sha256 = updater_bridge_ready_sha256(&spec.ready).unwrap();
    spec.supervisor.endpoint = winbridge_transport::supervisor::endpoint(
        &runtime.join("update-state"),
        &updater_bridge_control_endpoint_id(&spec.binding).unwrap(),
    )
    .unwrap();
    let mut handoff = journal
        .begin_bridge_handoff_fixture(&owner, &admission, spec.clone(), process.clone())
        .unwrap();
    let known = journal
        .commit_bridge_handoff_fixture(
            &owner,
            &mut handoff,
            &process,
            spec.ready.admitted_at_ms + 1,
            || Ok(()),
        )
        .unwrap();
    let input = updater_bridge_baseline_input_sha256(&spec.ready.request).unwrap();
    let mut action = journal
        .reserve_bridge_baseline_fixture(&owner, &known, &input, process.clone())
        .unwrap();
    if issued {
        journal
            .issue_bridge_baseline_fixture(&owner, &mut action, &process)
            .unwrap();
    }
    let intent = crate::runtime_baseline::RuntimeBaselineIntent {
        schema_version: 1,
        update_id: spec.ready.update_id.clone(),
        owner_id: owner.owner_id.clone(),
        owner_epoch: owner.epoch,
        launch_id: spec.supervisor.launch_id.clone(),
        worker: spec.ready.worker.clone(),
        config_sha256: spec.supervisor.config_sha256.clone(),
        request_sha256: crate::runtime_baseline::digest(&spec.ready.request).unwrap(),
        parent_revision: 1,
        admitted_at_ms: now_ms().unwrap(),
    };
    let receipt = crate::journal::runtime_baseline::tests::fixture_receipt(
        Path::new(&spec.supervisor.runtime_directory),
        &spec.ready.request.expected,
        &intent,
    );
    let approval = UpdaterBridgeActionApproval {
        action: action.wire_binding(),
        loaded_worker: receipt.loaded_worker.clone(),
        approved_at_ms: now_ms().unwrap(),
    };
    BaselineControlFixture {
        admission,
        journal,
        owner,
        action,
        approval,
        supervisor: known.record().clone(),
        process,
        receipt,
        _root: root,
    }
}

#[test]
fn interrupted_coordinator_projects_only_its_current_cutover_attempt() {
    use winbridge_platform::desktop_update_status;

    let mut fixture = baseline_control_fixture(false);
    let journal = &mut fixture.journal;
    let directory = journal.directory.clone();
    let supervisor = &fixture.supervisor;
    let id = &supervisor.spec.update_id;
    let scope = &fixture.owner.scope_sha256;
    let publish = |supervisor: &SupervisorRecord| {
        UpdateJournal::publish_interrupted_desktop_attempt(
            &directory,
            scope,
            supervisor,
            Uuid::new_v4().to_string(),
            "Finalization stopped".into(),
        )
        .unwrap()
    };
    assert!(publish(supervisor).is_none());

    // Project a coherent synthetic cutover record without running a process
    // or exercising replacement authority in this component test.
    let mut root = journal.get(id).unwrap();
    root.phase = UpdatePhase::Replacing;
    let raw = encode(&root).unwrap();
    journal
        .connection
        .execute(
            "UPDATE updates SET record=?1,phase=?2 WHERE id=?3",
            params![raw, encode(&root.phase).unwrap(), id],
        )
        .unwrap();
    journal
        .connection
        .execute(
            "UPDATE transitions SET record=?1 WHERE update_id=?2 AND revision=?3",
            params![raw, id, root.revision as i64],
        )
        .unwrap();

    let mut changed = supervisor.clone();
    changed.revision += 1;
    assert!(publish(&changed).is_none());
    assert!(desktop_update_status::read_early_attempt(&directory)
        .unwrap()
        .is_none());

    let warning = publish(supervisor).unwrap();
    assert_eq!(warning.update.as_ref().unwrap().update_id, *id);
    assert_eq!(warning.key, root.request.idempotency_key);
    assert_eq!(warning.detail, "Finalization stopped");
    assert_eq!(
        desktop_update_status::read_early_attempt(&directory).unwrap(),
        Some(warning)
    );
    assert_eq!(journal.get(id).unwrap(), root);
}
#[test]
fn bridge_control_callback_capability_allows_only_baseline_cas_and_observes_its_original_lost_commit_return(
) {
    let mut f = baseline_control_fixture(true);
    let epoch = installation_info(&f.journal.connection)
        .unwrap()
        .owner_epoch;
    let mut execution = f
        .journal
        .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, f.approval.clone(), &f.process)
        .unwrap();
    assert_eq!(execution.approval(), &f.approval);
    assert!(f
        .journal
        .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, f.approval.clone(), &f.process)
        .is_err());
    assert_eq!(
        check_authority(&f.journal.connection, &f.owner)
            .unwrap_err()
            .code,
        JournalErrorCode::InstallationBusy
    );
    assert_eq!(
        check_authority(&f.journal.connection, execution.fixture_authority())
            .unwrap_err()
            .code,
        JournalErrorCode::InstallationBusy,
        "Even a leaked derived capability cannot run a generic writer"
    );
    let id = f.supervisor.spec.update_id.clone();
    let foreign = UpdateCommand {
        idempotency_key: "foreign-source-callback".into(),
        expected_revision: 0,
        event: UpdateEvent::BeginPreparation,
        reason: "Wrong callback family".into(),
    };
    assert_eq!(
        f.journal
            .advance_with_driver(
                execution.fixture_authority(),
                &id,
                &foreign,
                Driver::Source,
                |_, _| Ok(())
            )
            .unwrap_err()
            .code,
        JournalErrorCode::InstallationBusy
    );
    let mut wrong = f.supervisor.clone();
    wrong.spec.update_id = Uuid::new_v4().to_string();
    assert!(f
        .journal
        .check_runtime_baseline_authority(execution.fixture_authority(), &wrong)
        .is_err());
    {
        let (a, loaded, expected) = execution.capture_inputs().unwrap();
        assert_eq!(loaded, &f.approval.loaded_worker);
        let intent = f
            .journal
            .admit_runtime_baseline(a, &f.supervisor)
            .unwrap()
            .intent
            .unwrap();
        let mut receipt = f.receipt.clone();
        receipt.intent_sha256 = crate::runtime_baseline::digest(&intent).unwrap();
        receipt.parent_revision = intent.parent_revision + 1;
        receipt.observed_at_ms = now_ms().unwrap().max(intent.admitted_at_ms);
        *expected = Some(receipt.clone());
        // SQL really commits; the original caller then loses its return.
        let lost = f
            .journal
            .complete_runtime_baseline(a, &f.supervisor, &receipt)
            .and_then(|_| Err::<(), _>(storage("Injected caller return loss after COMMIT")));
        assert!(lost.is_err());
    }
    execution.retain_capture_failure("Injected caller return loss after COMMIT");
    assert!(!execution.complete_known());
    assert!(
        execution.capture_inputs().is_err(),
        "Unknown return cannot reissue file reads/callbacks"
    );
    assert!(f
        .journal
        .observe_original_bridge_baseline(&f.action, &mut execution)
        .unwrap());
    assert!(execution.complete_known());
    assert!(matches!(
        f.journal
            .original_bridge_baseline_control_observation(&f.action, &mut execution)
            .unwrap(),
        winbridge_protocol::update::UpdaterBridgeControlResult::BaselineCaptured { .. }
    ));
    assert_eq!(
        execution.capture_failure(),
        Some("Injected caller return loss after COMMIT")
    );
    assert!(
        f.journal
            .check_runtime_baseline_authority(execution.fixture_authority(), &f.supervisor)
            .is_err(),
        "Completed callback is fenced"
    );
    assert_eq!(f.journal.get(&id).unwrap().revision, 2);
    assert_eq!(
        installation_info(&f.journal.connection)
            .unwrap()
            .owner_epoch,
        epoch
    );
    assert_eq!(
        owner_lock(&f.journal.directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
}

#[test]
fn bridge_control_callback_capability_refuses_unissued_foreign_input_process_or_owner_without_unlocking(
) {
    let mut unissued = baseline_control_fixture(false);
    assert!(unissued
        .journal
        .authorize_bridge_baseline_fixture(
            &unissued.owner,
            &mut unissued.action,
            unissued.approval.clone(),
            &unissued.process
        )
        .is_err());
    assert_eq!(
        unissued
            .journal
            .get(&unissued.supervisor.spec.update_id)
            .unwrap()
            .revision,
        0
    );
    let mut f = baseline_control_fixture(true);
    for fault in 0..6 {
        let mut bad = f.approval.clone();
        match fault {
            0 => bad.action.action_id = Uuid::new_v4().to_string(),
            1 => bad.action.input_sha256 = "0".repeat(64),
            2 => bad.action.root_revision = 1,
            3 => bad.action.owner_epoch += 1,
            4 => bad.loaded_worker.process.birth = "foreign".into(),
            _ => bad.loaded_worker.descriptor.build.build_id = "foreign".into(),
        }
        assert!(
            f.journal
                .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, bad, &f.process)
                .is_err(),
            "{fault}"
        );
    }
    let mut foreign = f.process.clone();
    foreign.birth = "foreign".into();
    assert!(f
        .journal
        .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, f.approval.clone(), &foreign)
        .is_err());
    let execution = f
        .journal
        .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, f.approval.clone(), &f.process)
        .unwrap();
    f.journal
        .connection
        .execute("UPDATE installation SET epoch=epoch+1", [])
        .unwrap();
    assert_eq!(
        f.journal
            .check_runtime_baseline_authority(execution.fixture_authority(), &f.supervisor)
            .unwrap_err()
            .code,
        JournalErrorCode::StaleOwner
    );
    assert_eq!(
        owner_lock(&f.journal.directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
}

#[test]
fn bridge_control_owned_callback_retains_same_physical_lease_after_base_owner_and_action_are_dropped(
) {
    let BaselineControlFixture {
        admission: _,
        mut journal,
        owner,
        mut action,
        approval,
        supervisor: _,
        process,
        receipt: _,
        _root,
    } = baseline_control_fixture(true);
    let before = installation_info(&journal.connection).unwrap();
    let execution = journal
        .authorize_bridge_baseline_fixture(&owner, &mut action, approval, &process)
        .unwrap();
    drop(owner);
    drop(action);
    assert_eq!(
        owner_lock(&journal.directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
    assert_eq!(installation_info(&journal.connection).unwrap(), before);
    drop(execution);
    let _lease = owner_lock(&journal.directory).unwrap();
    assert_eq!(installation_info(&journal.connection).unwrap(), before);
    drop(_lease);
    drop(journal);
    drop(_root);
}

#[test]
fn bridge_action_reservation_fences_same_owner_callbacks_and_preserves_original_observation() {
    let (_root, mut j, a, admission, spec, fresh) = handoff_sql_fixture(false);
    let mut attempt = j
        .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
        .unwrap();
    let known = j
        .commit_bridge_handoff_fixture(
            &a,
            &mut attempt,
            &fresh,
            spec.ready.admitted_at_ms + 1,
            || Ok(()),
        )
        .unwrap();
    let before = j.connection.total_changes();
    let mut action = j
        .reserve_bridge_baseline_fixture(&a, &known, &"e".repeat(64), fresh.clone())
        .unwrap();
    assert_eq!(action.binding().update_id, spec.ready.update_id);
    assert_eq!(action.binding().handoff_request_id, spec.binding.request_id);
    assert!(!action.issued());
    assert_eq!(
        check_authority(&j.connection, &a).unwrap_err().code,
        JournalErrorCode::InstallationBusy
    );
    assert!(j
        .accept(&a, &spec.ready.request, &spec.ready.request.expected)
        .is_err());
    assert!(j
        .advance(
            &a,
            &spec.ready.update_id,
            &UpdateCommand {
                idempotency_key: "reserved-action-callback".into(),
                expected_revision: 0,
                event: UpdateEvent::Fail,
                reason: "unrelated same-owner callback".into(),
            }
        )
        .is_err());
    assert!(j.check_source_authority(&a).is_err());
    assert!(j
        .reserve_bridge_baseline_fixture(&a, &known, &"f".repeat(64), fresh.clone())
        .is_err());
    j.issue_bridge_baseline_fixture(&a, &mut action, &fresh)
        .unwrap();
    assert!(action.issued());
    assert!(j
        .issue_bridge_baseline_fixture(&a, &mut action, &fresh)
        .is_err());
    let observed = j
        .observe_bridge_handoff_fixture(&a, &attempt, &fresh)
        .unwrap()
        .unwrap();
    assert_eq!(observed.receipt(), known.receipt());
    assert_eq!(
        j.connection.total_changes(),
        before,
        "Reservation/issue/observation create no SQL effects"
    );
    let failure = j.close_owned(&a).unwrap_err();
    assert_eq!(failure.error().code, JournalErrorCode::InstallationBusy);
    let (j, _) = failure.into_parts();
    drop(action);
    assert_eq!(
        check_authority(&j.connection, &a).unwrap_err().code,
        JournalErrorCode::InstallationBusy,
        "Caller loss must not clear an unknown action or permit another callback"
    );
}

#[test]
fn bridge_action_reservation_retains_same_os_lease_after_authority_drop_without_claiming_epoch() {
    let (_root, mut j, a, admission, spec, fresh) = handoff_sql_fixture(true);
    let mut attempt = j
        .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
        .unwrap();
    let known = j
        .commit_bridge_handoff_fixture(
            &a,
            &mut attempt,
            &fresh,
            spec.ready.admitted_at_ms + 1,
            || Ok(()),
        )
        .unwrap();
    let before = installation_info(&j.connection).unwrap();
    let original_identity = winbridge_platform::file_identity(&a.lock).unwrap();
    let action = j
        .reserve_bridge_baseline_fixture(&a, &known, &"e".repeat(64), fresh)
        .unwrap();
    assert_eq!(installation_info(&j.connection).unwrap(), before);
    assert_eq!(
        winbridge_platform::file_identity(&a.lock).unwrap(),
        original_identity
    );
    drop(a);
    assert_eq!(
        owner_lock(&j.directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
    assert_eq!(installation_info(&j.connection).unwrap(), before);
    drop(action);
    let _next_lock = owner_lock(&j.directory).unwrap();
    assert_eq!(installation_info(&j.connection).unwrap(), before);
}

#[test]
fn bridge_action_reservation_refuses_foreign_process_input_or_stale_owner_without_new_attempt() {
    let (_root, mut j, a, admission, spec, fresh) = handoff_sql_fixture(false);
    let mut attempt = j
        .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
        .unwrap();
    let known = j
        .commit_bridge_handoff_fixture(
            &a,
            &mut attempt,
            &fresh,
            spec.ready.admitted_at_ms + 1,
            || Ok(()),
        )
        .unwrap();
    assert!(j
        .reserve_bridge_baseline_fixture(&a, &known, "bad", fresh.clone())
        .is_err());
    let mut foreign = fresh.clone();
    foreign.process_id += 1;
    assert!(j
        .reserve_bridge_baseline_fixture(&a, &known, &"e".repeat(64), foreign.clone())
        .is_err());
    check_authority(&j.connection, &a).unwrap();
    let mut action = j
        .reserve_bridge_baseline_fixture(&a, &known, &"e".repeat(64), fresh.clone())
        .unwrap();
    assert!(j
        .issue_bridge_baseline_fixture(&a, &mut action, &foreign)
        .is_err());
    assert!(!action.issued());
    j.connection
        .execute("UPDATE installation SET epoch=epoch+1", [])
        .unwrap();
    assert!(j
        .issue_bridge_baseline_fixture(&a, &mut action, &fresh)
        .is_err());
    assert!(!action.issued());
    assert!(
        a.bridge_action.lock().unwrap().is_some(),
        "Refusal retains the same reservation"
    );
    assert_eq!(
        owner_lock(&j.directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
}
#[test]
fn bridge_handoff_records_actual_migration_owner_once_without_fabricating_parent_or_unlocking_effects(
) {
    for migrated in [false, true] {
        let (_root, mut j, a, admission, spec, fresh) = handoff_sql_fixture(migrated);
        let mut attempt = j
            .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
            .unwrap();
        assert!(j
            .observe_bridge_handoff_fixture(&a, &attempt, &fresh)
            .is_err());
        let known = j
            .commit_bridge_handoff_fixture(
                &a,
                &mut attempt,
                &fresh,
                spec.ready.admitted_at_ms + 1,
                || Ok(()),
            )
            .unwrap();
        assert_eq!(
            known.record().spec.parent_epoch,
            spec.ready.original_owner_epoch
        );
        assert_eq!(
            known.record().owner_epoch,
            Some(spec.ready.original_owner_epoch + if migrated { 2 } else { 1 })
        );
        assert_eq!(known.record().revision, 0);
        assert_eq!(known.receipt().binding, spec.binding);
        assert_eq!(
            j.supervisor(&spec.supervisor.launch_id).unwrap(),
            *known.record()
        );
        assert!(j
            .commit_bridge_handoff_fixture(
                &a,
                &mut attempt,
                &fresh,
                spec.ready.admitted_at_ms + 2,
                || panic!("Handoff reissued")
            )
            .is_err());
        assert!(j
            .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
            .is_err());
        let observed = j
            .observe_bridge_handoff_fixture(&a, &attempt, &fresh)
            .unwrap()
            .unwrap();
        assert_eq!(observed.receipt(), known.receipt());
        let error = j
            .advance(
                &a,
                &spec.ready.update_id,
                &UpdateCommand {
                    idempotency_key: "no-control-interlock".into(),
                    expected_revision: 0,
                    event: UpdateEvent::Fail,
                    reason: "Handoff alone grants no effects".into(),
                },
            )
            .unwrap_err();
        assert_eq!(error.code, JournalErrorCode::InstallationBusy);
        assert_eq!(
            owner_lock(&j.directory).unwrap_err().code,
            JournalErrorCode::OwnerBusy
        );
    }
}
#[test]
fn bridge_handoff_lost_commit_ack_observes_only_original_attempt_and_cannot_attach_from_cold_rows()
{
    let (_root, mut j, a, admission, spec, fresh) = handoff_sql_fixture(true);
    let mut original = j
        .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
        .unwrap();
    let mut foreign = spec.clone();
    foreign.binding.request_id = Uuid::new_v4().to_string();
    foreign.supervisor.endpoint = winbridge_transport::supervisor::endpoint(
        &j.directory,
        &updater_bridge_control_endpoint_id(&foreign.binding).unwrap(),
    )
    .unwrap();
    let mut other = j
        .begin_bridge_handoff_fixture(&a, &admission, foreign, fresh.clone())
        .unwrap();
    assert!(j
        .commit_bridge_handoff_fixture(
            &a,
            &mut original,
            &fresh,
            spec.ready.admitted_at_ms + 1,
            || Err(fail(
                JournalErrorCode::Storage,
                "Injected lost COMMIT return"
            ))
        )
        .is_err());
    assert!(original.issued());
    assert!(j
        .commit_bridge_handoff_fixture(
            &a,
            &mut original,
            &fresh,
            spec.ready.admitted_at_ms + 2,
            || panic!("Reissued after unknown return")
        )
        .is_err());
    assert!(j
        .commit_bridge_handoff_fixture(
            &a,
            &mut other,
            &fresh,
            spec.ready.admitted_at_ms + 2,
            || panic!("Foreign original won")
        )
        .is_err());
    assert!(j
        .observe_bridge_handoff_fixture(&a, &other, &fresh)
        .is_err());
    assert!(j
        .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
        .is_err());
    let recovered = j
        .observe_bridge_handoff_fixture(&a, &original, &fresh)
        .unwrap()
        .unwrap();
    assert_eq!(recovered.record().owner_epoch, Some(a.epoch));
    assert_eq!(recovered.receipt().binding, spec.binding);
    let mut changed = fresh.clone();
    changed.birth = "9912345".into();
    assert_eq!(
        j.observe_bridge_handoff_fixture(&a, &original, &changed)
            .err()
            .unwrap()
            .code,
        JournalErrorCode::StaleOwner
    );
    j.connection
        .execute("UPDATE installation SET epoch=epoch+1", [])
        .unwrap();
    assert_eq!(
        j.observe_bridge_handoff_fixture(&a, &original, &fresh)
            .err()
            .unwrap()
            .code,
        JournalErrorCode::StaleOwner
    );
}
#[test]
fn bridge_handoff_rejects_changed_bindings_and_expiry_without_an_active_receipt_or_new_owner() {
    let (_root, mut j, a, admission, spec, fresh) = handoff_sql_fixture(true);
    for fault in 0..12 {
        let mut bad = spec.clone();
        match fault {
            0 => bad.binding.ready_sha256 = "f".repeat(64),
            1 => bad.binding.session_id = Uuid::new_v4().to_string(),
            2 => bad.binding.keeper.phase = KeeperLaunchPhase::Created,
            3 => bad.supervisor.parent_epoch += 1,
            4 => bad.supervisor.parent_owner_id = Uuid::new_v4().to_string(),
            5 => bad.supervisor.endpoint.push('x'),
            6 => bad.supervisor.image_path.push('x'),
            7 => bad.supervisor.config_sha256 = "e".repeat(64),
            8 => bad.ready.owner_epoch += 1,
            9 => bad.binding.keeper.process.as_mut().unwrap().birth = "987654".into(),
            10 => bad.binding.keeper.expires_at_ms += 1,
            _ => bad.ready.from_schema = 26,
        }
        assert!(
            j.begin_bridge_handoff_fixture(&a, &admission, bad, fresh.clone())
                .is_err(),
            "{fault}"
        );
    }
    let mut attempt = j
        .begin_bridge_handoff_fixture(&a, &admission, spec.clone(), fresh.clone())
        .unwrap();
    assert!(j
        .commit_bridge_handoff_fixture(
            &a,
            &mut attempt,
            &fresh,
            spec.ready.creation.expires_at_ms,
            || panic!("Expired Handoff committed")
        )
        .is_err());
    assert!(attempt.issued());
    assert!(j
        .observe_bridge_handoff_fixture(&a, &attempt, &fresh)
        .unwrap()
        .is_none());
    let count: i64 = j
        .connection
        .query_row(
            "SELECT count(*) FROM supervisor_launches WHERE update_id=?1",
            [&spec.ready.update_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
    assert_eq!(
        record(&j.connection, &spec.ready.update_id).unwrap(),
        admission.record().update
    );
}

#[test]
fn bridge_control_baseline_driver_reads_the_fixed_installed_set_once_and_commits_under_its_scoped_capability(
) {
    let mut f = baseline_control_fixture(true);
    let mut execution = f
        .journal
        .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, f.approval.clone(), &f.process)
        .unwrap();
    let mut checkpoints = 0;
    let observed = crate::runtime_baseline::capture_bridge(
        &mut f.journal,
        &mut execution,
        &f.supervisor,
        || {
            checkpoints += 1;
            Ok(())
        },
    )
    .unwrap();
    assert!(checkpoints >= 4);
    assert_eq!(
        observed.receipt.as_ref().unwrap().loaded_worker,
        f.approval.loaded_worker
    );
    assert_eq!(
        observed.receipt.as_ref().unwrap().installed,
        f.receipt.installed
    );
    assert_eq!(
        f.journal
            .get(&f.supervisor.spec.update_id)
            .unwrap()
            .revision,
        2
    );
    assert!(f
        .journal
        .observe_original_bridge_baseline(&f.action, &mut execution)
        .unwrap());
    assert!(crate::runtime_baseline::capture_bridge(
        &mut f.journal,
        &mut execution,
        &f.supervisor,
        || panic!("A completed capture cannot run again")
    )
    .is_err());
    assert!(
        execution.capture_failure().is_none(),
        "Denied repeat is not a new capture failure"
    );
    assert_eq!(
        check_authority(&f.journal.connection, &f.owner)
            .unwrap_err()
            .code,
        JournalErrorCode::InstallationBusy
    );
}

#[test]
fn bridge_control_baseline_driver_keeps_failed_physical_reads_pending_and_refuses_reissue_after_file_restoration(
) {
    let mut f = baseline_control_fixture(true);
    let mut execution = f
        .journal
        .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, f.approval.clone(), &f.process)
        .unwrap();
    let image = PathBuf::from(&f.receipt.installed.images[0].path);
    let original = fs::read(&image).unwrap();
    fs::write(&image, b"changed owned marker image").unwrap();
    assert!(crate::runtime_baseline::capture_bridge(
        &mut f.journal,
        &mut execution,
        &f.supervisor,
        || Ok(())
    )
    .is_err());
    let first_failure = execution.capture_failure().unwrap().to_owned();
    assert!(!first_failure.is_empty());
    assert_eq!(
        f.journal
            .get(&f.supervisor.spec.update_id)
            .unwrap()
            .revision,
        1
    );
    assert!(!f
        .journal
        .observe_original_bridge_baseline(&f.action, &mut execution)
        .unwrap());
    fs::write(&image, original).unwrap();
    assert!(crate::runtime_baseline::capture_bridge(
        &mut f.journal,
        &mut execution,
        &f.supervisor,
        || panic!("A failed capture cannot be reissued")
    )
    .is_err());
    assert_eq!(execution.capture_failure(), Some(first_failure.as_str()));
    for _ in 0..2 {
        assert_eq!(
            f.journal
                .original_bridge_baseline_control_observation(&f.action, &mut execution)
                .unwrap(),
            winbridge_protocol::update::UpdaterBridgeControlResult::BaselineUnconfirmed {
                approval: Box::new(f.approval.clone()),
                message: first_failure.clone(),
            }
        );
    }
    assert!(f
        .journal
        .runtime_baseline(&f.supervisor.spec.update_id)
        .unwrap()
        .receipt
        .is_none());
    assert_eq!(
        owner_lock(&f.journal.directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
}
