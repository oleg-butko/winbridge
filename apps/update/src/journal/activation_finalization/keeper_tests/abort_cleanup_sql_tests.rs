//! Real SQLite/OS lease; original admission and peer metadata are synthetic.
//! These component tests do not prove native application exit or mixed SDKs.
use super::*;
use crate::abort::{AbortPhase, AbortRecord};
use crate::journal::{BridgeAbortCleanupExecution, BridgeAbortIntentExecution};
use winbridge_protocol::update::DesktopEarlyUpdateAttempt;

struct Fixture {
    journal: UpdateJournal,
    owner: UpdateAuthority,
    intent: BridgeAbortIntentExecution,
    challenge: UpdaterBridgeAbortCleanupChallenge,
    confirmation: UpdaterBridgeAbortWorkerConfirmation,
    _root: tempfile::TempDir,
}
fn fixture(handoff: bool) -> Fixture {
    let (root, j, owner, admission, spec, process) = if handoff {
        let f = baseline_control_fixture(true);
        (
            f._root,
            f.journal,
            f.owner,
            f.admission,
            f.supervisor.spec,
            f.process,
        )
    } else {
        let (root, mut j, owner, admission, spec, process) = handoff_sql_fixture(true);
        complete_bridge_schema(&mut j);
        (root, j, owner, admission, spec.supervisor, process)
    };
    fixture_from_admitted(root, j, owner, admission, spec, process)
}
fn fixture_from_admitted(
    root: tempfile::TempDir,
    j: UpdateJournal,
    owner: UpdateAuthority,
    admission: Box<crate::journal::BridgeAdmissionCommit>,
    spec: winbridge_protocol::update::SupervisorSpec,
    process: winbridge_protocol::update::SupervisorProcess,
) -> Fixture {
    fixture_from_admitted_at_runtime(
        root,
        j,
        owner,
        admission,
        Path::new(&spec.runtime_directory),
        process,
    )
}
fn fixture_from_admitted_at_runtime(
    root: tempfile::TempDir,
    mut j: UpdateJournal,
    owner: UpdateAuthority,
    admission: Box<crate::journal::BridgeAdmissionCommit>,
    runtime: &Path,
    process: winbridge_protocol::update::SupervisorProcess,
) -> Fixture {
    let s = &admission.record().spec;
    let binding = UpdaterBridgeAbortBinding {
        request_id: Uuid::new_v4().to_string(),
        session_id: s.session_id.clone(),
        launch_id: s.launch_id.clone(),
        envelope_sha256: s.envelope_sha256.clone(),
    };
    let mut intent = j
        .reserve_bridge_abort_fixture(&owner, &admission, binding.clone(), runtime, &process)
        .unwrap();
    j.issue_original_bridge_abort_intent(&mut intent).unwrap();
    let record = j
        .observe_original_bridge_abort_intent(&mut intent)
        .unwrap()
        .unwrap();
    let challenge = UpdaterBridgeAbortCleanupChallenge {
        challenge_id: Uuid::new_v4().to_string(),
        abort: binding,
        updater: winbridge_platform::infrastructure::stamp(std::process::id()).unwrap(),
        subject: UpdaterBridgeAbortCleanupSubject::BeforeSource {
            update_id: record.spec.update_id.clone(),
            owner_id: record.spec.owner_id.clone(),
            owner_epoch: record.spec.owner_epoch,
            updater_journal_schema: UPDATE_SCHEMA_VERSION,
            intent_sha256: updater_bridge_abort_cleanup_sha256(&record).unwrap(),
        },
    };
    let confirmation = UpdaterBridgeAbortWorkerConfirmation {
        challenge_sha256: updater_bridge_abort_cleanup_sha256(&challenge).unwrap(),
        observation_id: Uuid::new_v4().to_string(),
        observed_at_ms: now_ms().unwrap(),
        lease: None,
    };
    Fixture {
        journal: j,
        owner,
        intent,
        challenge,
        confirmation,
        _root: root,
    }
}
fn reserve(f: &mut Fixture) -> BridgeAbortCleanupExecution {
    f.journal
        .reserve_bridge_abort_cleanup_fixture(
            &mut f.intent,
            f.challenge.clone(),
            f.confirmation.clone(),
        )
        .unwrap()
}
fn observe(f: &mut Fixture, e: &mut BridgeAbortCleanupExecution) -> AbortRecord {
    f.journal
        .observe_original_bridge_abort_cleanup(e)
        .unwrap()
        .unwrap()
}
fn progress(f: &mut Fixture, e: &mut BridgeAbortCleanupExecution, count: usize) {
    for _ in 0..count {
        f.journal
            .issue_original_bridge_abort_cleanup_step(e)
            .unwrap();
    }
}

#[test]
fn original_cleanup_sql_lost_return_at_each_commit_observes_same_snapshot_with_and_without_handoff()
{
    for handoff in [false, true] {
        let mut f = fixture(handoff);
        let directory = f.journal.directory.clone();
        let id = f.intent.fixture_spec().update_id;
        let mut e = reserve(&mut f);
        assert!(!e.completed());
        assert_eq!(e.diagnostics()["sqlCompleted"], false);
        for phase in [
            AbortPhase::Verified,
            AbortPhase::Released,
            AbortPhase::Completed,
        ] {
            assert!(f
                .journal
                .issue_bridge_abort_cleanup_fixture(&mut e, true)
                .is_err());
            assert!(e.step_issued() && !e.completed());
            assert!(f
                .journal
                .issue_original_bridge_abort_cleanup_step(&mut e)
                .is_err());
            let record = observe(&mut f, &mut e);
            assert_eq!(record.phase, phase);
            assert!(record.cleanup_verified && record.worker_released.is_none());
            assert_eq!(observe(&mut f, &mut e), record);
            assert_eq!(
                owner_lock(&directory).unwrap_err().code,
                JournalErrorCode::OwnerBusy
            );
            // Old BeginAbort authority remains unable to finish or unlock work.
            assert!(check_authority(&f.journal.connection, f.intent.fixture_authority()).is_err());
            assert!(f
                .journal
                .finish_abort(
                    f.intent.fixture_authority(),
                    &record,
                    false,
                    "No cleanup grant"
                )
                .is_err());
        }
        assert!(e.completed());
        assert_eq!(e.diagnostics()["sqlCompleted"], true);
        assert_eq!(
            f.journal.get(&id).unwrap().phase,
            UpdatePhase::FailedBeforeCutover
        );
        match supervisor::read(&f.journal.connection, &id) {
            Ok(s) => {
                assert!(handoff);
                assert_eq!(s.phase, SupervisorPhase::Stopped);
            }
            Err(error) => {
                assert!(!handoff);
                assert_eq!(error.code, JournalErrorCode::NotFound);
            }
        }
        assert!(f
            .journal
            .issue_original_bridge_abort_cleanup_step(&mut e)
            .is_err());
    }
}

#[test]
fn original_cleanup_sql_failed_writes_and_commits_never_reissue_after_fault_removal() {
    for step in 0..3 {
        for deferred in [false, true] {
            let mut f = fixture(true);
            let mut e = reserve(&mut f);
            progress(&mut f, &mut e, step);
            let before = observe(&mut f, &mut e);
            if deferred {
                f.journal.connection.execute_batch("CREATE TABLE cleanup_fault(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED); CREATE TRIGGER cleanup_fault_trigger AFTER UPDATE ON update_aborts BEGIN INSERT INTO cleanup_fault VALUES('absent'); END;").unwrap();
            } else {
                f.journal.connection.execute_batch("CREATE TRIGGER cleanup_fault_trigger BEFORE UPDATE ON update_aborts BEGIN SELECT RAISE(IGNORE); END;").unwrap();
            }
            assert!(f
                .journal
                .issue_original_bridge_abort_cleanup_step(&mut e)
                .is_err());
            assert!(e.step_issued() && !e.completed());
            assert!(f.journal.connection.is_autocommit());
            assert!(f
                .journal
                .observe_original_bridge_abort_cleanup(&mut e)
                .unwrap()
                .is_none());
            f.journal
                .connection
                .execute_batch("DROP TRIGGER cleanup_fault_trigger;")
                .unwrap();
            assert!(f
                .journal
                .issue_original_bridge_abort_cleanup_step(&mut e)
                .is_err());
            assert!(f
                .journal
                .observe_original_bridge_abort_cleanup(&mut e)
                .unwrap()
                .is_none());
            assert_eq!(
                abort::read(&f.journal.connection, &before.spec.update_id).unwrap(),
                before
            );
            assert!(check_authority(&f.journal.connection, f.intent.fixture_authority()).is_err());
        }
    }
}

#[test]
fn original_cleanup_sql_terminal_step_refuses_same_revision_root_content_change() {
    let mut f = fixture(true);
    let mut e = reserve(&mut f);
    progress(&mut f, &mut e, 2);
    let id = f.intent.fixture_spec().update_id;
    // Keep root/history mutually consistent while changing data outside this
    // retained cleanup. Revision/phase-only checks must not adopt that state.
    let mut changed = f.journal.get(&id).unwrap();
    changed.reason = Some("unexpected same-revision state".into());
    f.journal
        .connection
        .execute(
            "UPDATE updates SET record=?1 WHERE id=?2",
            params![encode(&changed).unwrap(), id],
        )
        .unwrap();
    f.journal
        .connection
        .execute(
            "UPDATE transitions SET record=?1 WHERE update_id=?2 AND revision=?3",
            params![encode(&changed).unwrap(), id, changed.revision as i64],
        )
        .unwrap();
    assert_eq!(f.journal.get(&id).unwrap(), changed);
    assert!(f
        .journal
        .issue_original_bridge_abort_cleanup_step(&mut e)
        .is_err());
    assert!(!e.completed());
    assert_eq!(
        abort::read(&f.journal.connection, &id).unwrap().phase,
        AbortPhase::Released
    );
}

#[test]
fn original_cleanup_sql_rejects_open_transaction_and_keeps_its_lease_after_other_authorities_drop()
{
    let mut f = fixture(true);
    let mut e = reserve(&mut f);
    f.journal
        .connection
        .execute_batch("BEGIN IMMEDIATE;")
        .unwrap();
    assert!(f
        .journal
        .issue_original_bridge_abort_cleanup_step(&mut e)
        .is_err());
    assert!(f
        .journal
        .observe_original_bridge_abort_cleanup(&mut e)
        .is_err());
    assert!(!e.step_issued() && !f.journal.connection.is_autocommit());
    f.journal.connection.execute_batch("ROLLBACK;").unwrap();
    let Fixture {
        journal,
        owner,
        intent,
        _root: root,
        ..
    } = f;
    let directory = journal.directory.clone();
    drop(intent);
    drop(owner);
    drop(journal);
    assert_eq!(
        owner_lock(&directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
    drop(e);
    drop(owner_lock(&directory).unwrap());
    drop(root);
}

#[test]
fn original_cleanup_sql_cannot_bind_twice_or_adopt_changed_confirmation_owner_or_supervisor() {
    for fault in 0..5 {
        let mut f = fixture(true);
        let id = f.intent.fixture_spec().update_id;
        match fault {
            0 => f.confirmation.challenge_sha256 = "0".repeat(64),
            1 => f.challenge.updater.birth.push('1'),
            2 => f
                .journal
                .connection
                .execute("UPDATE installation SET epoch=epoch+1", [])
                .map(|_| ())
                .unwrap(),
            3 => {
                let mut s = supervisor::read(&f.journal.connection, &id).unwrap();
                s.owner_id = Some(Uuid::new_v4().to_string());
                f.journal
                    .connection
                    .execute_batch("DROP TRIGGER supervisor_identity;")
                    .unwrap();
                f.journal
                    .connection
                    .execute(
                        "UPDATE supervisor_launches SET record=?1 WHERE update_id=?2",
                        params![encode(&s).unwrap(), id],
                    )
                    .unwrap();
            }
            _ => {
                let _e = reserve(&mut f);
            }
        }
        assert!(f
            .journal
            .reserve_bridge_abort_cleanup_fixture(
                &mut f.intent,
                f.challenge.clone(),
                f.confirmation.clone()
            )
            .is_err());
        assert_eq!(
            abort::read(&f.journal.connection, &id).unwrap().phase,
            AbortPhase::Intent
        );
    }
}

fn add_worker_release(f: &mut Fixture) {
    let abort = f.intent.fixture_spec();
    let a = bridge_admission::read(&f.journal.connection, &abort.update_id)
        .unwrap()
        .unwrap();
    let at = now_ms().unwrap();
    let before = WorkerUpdateLease {
        spec: WorkerUpdateSpec {
            update_id: abort.update_id.clone(),
            instance_id: a.spec.worker.context.instance_id,
            journal_incarnation: a.spec.worker.context.journal_incarnation,
            worker_generation: a.spec.worker.generation,
            updater_owner_id: abort.owner_id,
            updater_epoch: abort.owner_epoch,
            source_directory: "K:\\owned-source".into(),
            baseline_manifest_sha256: a.spec.request.expected.baseline_manifest_sha256,
            target_manifest_sha256: a.spec.request.source.manifest_sha256,
            projects: vec!["source".into()],
        },
        phase: WorkerUpdatePhase::SourcePending,
        revision: 0,
        accepted_at_ms: at,
        updated_at_ms: at,
        reason: "Original source pending".into(),
    };
    let command = WorkerUpdateCommand {
        command_id: format!("abort-release-{}", abort.update_id),
        expected_revision: 0,
        action: WorkerUpdateAction::Release,
        source_manifest_sha256: None,
        reason: BRIDGE_ABORT_RELEASE_REASON.into(),
    };
    let released = WorkerUpdateLease {
        phase: WorkerUpdatePhase::Released,
        revision: 1,
        reason: command.reason.clone(),
        ..before.clone()
    };
    f.confirmation.observed_at_ms = at;
    f.confirmation.lease = Some(UpdaterBridgeAbortLeaseRelease {
        before,
        command,
        released_revision: 1,
        released_at_ms: at,
        released_reason: released.reason.clone(),
        receipt_sha256: updater_bridge_abort_cleanup_sha256(&released).unwrap(),
    });
}

#[test]
fn original_cleanup_sql_preserves_exact_worker_release_through_all_three_receipts() {
    let mut f = fixture(true);
    add_worker_release(&mut f);
    let release = f.confirmation.lease.clone().unwrap();
    let mut e = reserve(&mut f);
    for phase in [
        AbortPhase::Verified,
        AbortPhase::Released,
        AbortPhase::Completed,
    ] {
        progress(&mut f, &mut e, 1);
        let r = observe(&mut f, &mut e);
        assert_eq!(r.phase, phase);
        assert_eq!(r.worker_before.as_ref(), Some(&release.before));
        assert_eq!(r.release_command.as_ref(), Some(&release.command));
        if phase != AbortPhase::Verified {
            assert_eq!(
                updater_bridge_abort_cleanup_sha256(r.worker_released.as_ref().unwrap()).unwrap(),
                release.receipt_sha256
            );
        }
    }
    assert!(e.completed());
}

#[test]
fn original_cleanup_sql_refuses_foreign_worker_receipts_before_any_cleanup_write() {
    for fault in 0..5 {
        let mut f = fixture(true);
        add_worker_release(&mut f);
        let release = f.confirmation.lease.as_mut().unwrap();
        match fault {
            0 => release.before.spec.worker_generation = Uuid::new_v4().to_string(),
            1 => release.command.expected_revision = 1,
            2 => release.receipt_sha256 = "0".repeat(64),
            3 => release.before.spec.target_manifest_sha256 = "0".repeat(64),
            _ => release.released_revision = 2,
        }
        assert!(f
            .journal
            .reserve_bridge_abort_cleanup_fixture(
                &mut f.intent,
                f.challenge.clone(),
                f.confirmation.clone()
            )
            .is_err());
        assert_eq!(
            abort::read(&f.journal.connection, &f.intent.fixture_spec().update_id)
                .unwrap()
                .phase,
            AbortPhase::Intent
        );
    }
}

#[test]
fn attempt_warning_matches_the_journal_root_and_clears_only_for_its_owner() {
    let mut f = fixture(false);
    let directory = f.journal.directory.clone();
    let scope = installation_info(&f.journal.connection)
        .unwrap()
        .scope_sha256;
    let id = f.intent.fixture_spec().update_id.clone();
    let rooted = f.journal.get(&id).unwrap().request;
    let previous = UpdateJournal::publish_desktop_status(&directory, &scope).unwrap();
    assert!(previous.is_some());
    let attempt_id = Uuid::new_v4().to_string();
    let mut attempt = DesktopEarlyUpdateAttempt {
        schema_version: 1,
        attempt_id: attempt_id.clone(),
        key: rooted.idempotency_key.clone(),
        target_source_commit: rooted.source.source_commit.clone(),
        detail: "Original helper build failed".into(),
        reported_at_ms: 200,
        update: None,
        previous_outcome: None,
    };
    assert_eq!(
        UpdateJournal::publish_early_desktop_attempt(
            &directory,
            &scope,
            &rooted,
            None,
            attempt.clone()
        )
        .unwrap(),
        None
    );
    assert_eq!(
        winbridge_platform::desktop_update_status::read_early_attempt(&directory).unwrap(),
        None
    );
    let foreign = Uuid::new_v4().to_string();
    assert_eq!(
        UpdateJournal::publish_early_desktop_attempt(
            &directory,
            &scope,
            &rooted,
            Some(&foreign),
            attempt.clone()
        )
        .unwrap(),
        None
    );
    let rooted_notice = UpdateJournal::publish_early_desktop_attempt(
        &directory,
        &scope,
        &rooted,
        Some(&id),
        attempt.clone(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(rooted_notice.update, previous);
    assert_eq!(rooted_notice.previous_outcome, previous);
    assert_eq!(
        winbridge_platform::desktop_update_status::read_early_attempt(&directory).unwrap(),
        Some(rooted_notice)
    );
    let mut unrooted = rooted.clone();
    unrooted.idempotency_key = "helper-failure".into();
    assert!(UpdateJournal::publish_early_desktop_attempt(
        &directory,
        &scope,
        &unrooted,
        None,
        attempt.clone()
    )
    .is_err());
    attempt.key.clone_from(&unrooted.idempotency_key);
    let saved = UpdateJournal::publish_early_desktop_attempt(
        &directory,
        &scope,
        &unrooted,
        None,
        attempt.clone(),
    )
    .unwrap()
    .unwrap();
    assert!(saved.update.is_none());
    assert!(serde_json::to_value(&saved)
        .unwrap()
        .get("update")
        .is_none());
    assert_eq!(saved.previous_outcome, previous);
    assert!(UpdateJournal::find_request(&directory, &unrooted)
        .unwrap()
        .is_none());
    UpdateJournal::clear_early_desktop_attempt(&directory, &Uuid::new_v4().to_string()).unwrap();
    assert_eq!(
        winbridge_platform::desktop_update_status::read_early_attempt(&directory).unwrap(),
        Some(saved)
    );
    UpdateJournal::clear_early_desktop_attempt(&directory, &attempt_id).unwrap();
    assert_eq!(
        winbridge_platform::desktop_update_status::read_early_attempt(&directory).unwrap(),
        None
    );
    assert_eq!(
        winbridge_platform::desktop_update_status::read(&directory).unwrap(),
        previous
    );

    let mut cleanup = reserve(&mut f);
    progress(&mut f, &mut cleanup, 3);
    let settled = UpdateJournal::publish_desktop_status(&directory, &scope).unwrap();
    assert_eq!(
        settled.as_ref().unwrap().state,
        DesktopUpdateState::FailedBeforeCutover
    );
    attempt.key.clone_from(&rooted.idempotency_key);
    assert_eq!(
        UpdateJournal::publish_early_desktop_attempt(
            &directory,
            &scope,
            &rooted,
            Some(&id),
            attempt
        )
        .unwrap(),
        None
    );
    assert_eq!(
        winbridge_platform::desktop_update_status::read(&directory).unwrap(),
        settled
    );
}

#[test]
fn original_cleanup_retirement_closes_writer_and_all_authorities_only_after_exact_terminal_snapshot(
) {
    for handoff in [false, true] {
        let mut f = fixture(handoff);
        let mut e = reserve(&mut f);
        let scope = installation_info(&f.journal.connection)
            .unwrap()
            .scope_sha256;
        let id = f.intent.fixture_spec().update_id.clone();
        assert_eq!(
            UpdateJournal::publish_failed_desktop_status(&f.journal.directory, &scope, &id)
                .unwrap(),
            None
        );
        assert_eq!(
            winbridge_platform::desktop_update_status::read(&f.journal.directory).unwrap(),
            None
        );
        assert!(f
            .journal
            .original_bridge_abort_closing_subject(&mut e)
            .is_err());
        progress(&mut f, &mut e, 3);
        let subject = f
            .journal
            .original_bridge_abort_closing_subject(&mut e)
            .unwrap();
        assert!(matches!(
            subject,
            KeeperBridgeClosingSubject::BeforeSourceAborted {
                owner_epoch: 4..,
                ..
            }
        ));
        let directory = f.journal.directory.clone();
        let retirement: Box<crate::journal::BridgeAbortRetirement> = f
            .journal
            .prepare_original_bridge_abort_retirement(f.owner, f.intent, e);
        assert_eq!(retirement.diagnostics()["writerHeld"], true);
        retirement
            .try_retire()
            .unwrap_or_else(|r| panic!("{}", r.diagnostics()));
        let status = winbridge_platform::desktop_update_status::read(&directory)
            .unwrap()
            .unwrap();
        assert_eq!(status.state, DesktopUpdateState::FailedBeforeCutover);
        assert!(matches!(
            subject,
            KeeperBridgeClosingSubject::BeforeSourceAborted { ref update_id, .. }
                if *update_id == status.update_id
        ));
        assert_eq!(
            UpdateJournal::publish_failed_desktop_status(
                &directory,
                &scope,
                &Uuid::new_v4().to_string()
            )
            .unwrap(),
            None
        );
        assert_eq!(
            winbridge_platform::desktop_update_status::read(&directory).unwrap(),
            Some(status.clone())
        );
        assert_eq!(
            UpdateJournal::publish_failed_desktop_status(&directory, &scope, &id).unwrap(),
            Some(status)
        );
        drop(owner_lock(&directory).expect("No authority/attempt/gate kept the original OS lease"));
    }
}

#[test]
fn original_cleanup_retirement_unknown_outside_reference_keeps_same_writer_and_lock_until_reference_drops(
) {
    for hold_gate in [false, true] {
        let mut f = fixture(true);
        let mut e = reserve(&mut f);
        progress(&mut f, &mut e, 3);
        let directory = f.journal.directory.clone();
        let extra_file = (!hold_gate).then(|| f.owner.lock.clone());
        let extra_gate = hold_gate.then(|| {
            f.owner
                .bridge_abort
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .clone()
        });
        let retirement = f
            .journal
            .prepare_original_bridge_abort_retirement(f.owner, f.intent, e);
        let retirement = match retirement.try_retire() {
            Err(r) => r,
            Ok(()) => panic!("Outside ownership was hidden"),
        };
        assert_eq!(retirement.diagnostics()["writerHeld"], true);
        assert_eq!(
            owner_lock(&directory).unwrap_err().code,
            JournalErrorCode::OwnerBusy
        );
        drop(extra_file);
        drop(extra_gate);
        retirement
            .try_retire()
            .unwrap_or_else(|r| panic!("{}", r.diagnostics()));
        drop(owner_lock(&directory).unwrap());
    }
}

#[test]
fn original_cleanup_retirement_publication_failure_retains_writer_and_retries_only_the_report() {
    let mut f = fixture(true);
    let mut e = reserve(&mut f);
    progress(&mut f, &mut e, 3);
    let directory = f.journal.directory.clone();
    let before = installation_info(&f.journal.connection).unwrap();
    let publisher = winbridge_platform::desktop_update_status::lock_publisher(&directory).unwrap();
    let retirement = f
        .journal
        .prepare_original_bridge_abort_retirement(f.owner, f.intent, e);
    let retirement = retirement
        .try_retire()
        .expect_err("Busy presentation writer must be retained");
    assert_eq!(retirement.diagnostics()["writerHeld"], true);
    assert_eq!(
        installation_info(&connection(&directory.join("updates.sqlite"), true).unwrap()).unwrap(),
        before
    );
    assert_eq!(
        owner_lock(&directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
    assert!(winbridge_platform::desktop_update_status::read(&directory)
        .unwrap()
        .is_none());
    drop(publisher);
    retirement
        .try_retire()
        .unwrap_or_else(|r| panic!("{}", r.diagnostics()));
    let status = winbridge_platform::desktop_update_status::read(&directory)
        .unwrap()
        .unwrap();
    assert_eq!(status.state, DesktopUpdateState::FailedBeforeCutover);
    assert_eq!(
        installation_info(&connection(&directory.join("updates.sqlite"), true).unwrap()).unwrap(),
        before
    );
    drop(owner_lock(&directory).unwrap());
}

#[test]
fn retiring_publication_requires_the_exact_latest_terminal_root_and_is_idempotent() {
    let mut f = fixture(true);
    let mut e = reserve(&mut f);
    let id = f.intent.fixture_spec().update_id;
    let directory = f.journal.directory.clone();
    let scope = f.owner.scope_sha256.clone();
    assert!(f
        .journal
        .publish_retiring_desktop_status(&scope, &id, DesktopUpdateState::FailedBeforeCutover)
        .is_err());
    progress(&mut f, &mut e, 3);
    let before = installation_info(&f.journal.connection).unwrap();
    for (expected_scope, expected_id, state) in [
        (
            "b".repeat(64),
            id.clone(),
            DesktopUpdateState::FailedBeforeCutover,
        ),
        (
            scope.clone(),
            Uuid::new_v4().to_string(),
            DesktopUpdateState::FailedBeforeCutover,
        ),
        (
            scope.clone(),
            id.clone(),
            DesktopUpdateState::WorkerConfirmed,
        ),
        (scope.clone(), id.clone(), DesktopUpdateState::InProgress),
    ] {
        assert!(f
            .journal
            .publish_retiring_desktop_status(&expected_scope, &expected_id, state)
            .is_err());
        assert!(winbridge_platform::desktop_update_status::read(&directory)
            .unwrap()
            .is_none());
    }
    let first = f
        .journal
        .publish_retiring_desktop_status(&scope, &id, DesktopUpdateState::FailedBeforeCutover)
        .unwrap();
    let identity = || {
        let file = fs::File::open(directory.join(DesktopUpdateStatus::FILE_NAME)).unwrap();
        winbridge_platform::file_identity(&file).unwrap()
    };
    let old_identity = identity();
    let second = f
        .journal
        .publish_retiring_desktop_status(&scope, &id, DesktopUpdateState::FailedBeforeCutover)
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(identity(), old_identity);
    assert_eq!(installation_info(&f.journal.connection).unwrap(), before);
    assert_eq!(
        owner_lock(&directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
}

#[test]
fn original_cleanup_retirement_sqlite_busy_retains_same_connection_and_all_authorities_for_close_retry(
) {
    let mut f = fixture(true);
    let mut e = reserve(&mut f);
    progress(&mut f, &mut e, 3);
    let directory = f.journal.directory.clone();
    let mut statement = std::ptr::null_mut();
    assert_eq!(
        unsafe {
            rusqlite::ffi::sqlite3_prepare_v2(
                f.journal.connection.handle(),
                c"SELECT 1".as_ptr(),
                -1,
                &mut statement,
                std::ptr::null_mut(),
            )
        },
        rusqlite::ffi::SQLITE_OK
    );
    let retirement = f
        .journal
        .prepare_original_bridge_abort_retirement(f.owner, f.intent, e);
    let retirement = match retirement.try_retire() {
        Err(r) => r,
        Ok(()) => panic!("SQLITE_BUSY did not preserve writer"),
    };
    assert_eq!(retirement.diagnostics()["writerHeld"], true);
    assert_eq!(
        owner_lock(&directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
    assert_eq!(
        unsafe { rusqlite::ffi::sqlite3_finalize(statement) },
        rusqlite::ffi::SQLITE_OK
    );
    retirement
        .try_retire()
        .unwrap_or_else(|r| panic!("{}", r.diagnostics()));
    drop(owner_lock(&directory).unwrap());
}

#[path = "abort_cleanup_sql_tests/reentry_preflight_tests.rs"]
mod reentry_preflight_tests;
