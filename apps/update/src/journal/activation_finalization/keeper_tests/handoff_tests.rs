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
    let (_prefix, j, a, spec, fresh) = bridge_fixture();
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
    };
    let mut a = UpdateAuthority {
        lock: Arc::new(owner_lock(&directory).unwrap()),
        bridge_action: Arc::default(),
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
        from_schema: if migrated { 25 } else { 26 },
        to_schema: 26,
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
