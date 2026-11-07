//! Real SQLite/OS lock, synthetic original causal/process prefix. No native grant.
use super::*;
use crate::journal::BridgeAbortIntentExecution;
use winbridge_protocol::update::UpdaterBridgeAbortBinding;

fn binding(f: &BaselineControlFixture) -> UpdaterBridgeAbortBinding {
    let s = &f.admission.record().spec;
    UpdaterBridgeAbortBinding {
        request_id: Uuid::new_v4().to_string(),
        session_id: s.session_id.clone(),
        launch_id: s.launch_id.clone(),
        envelope_sha256: s.envelope_sha256.clone(),
    }
}
fn reserve(f: &mut BaselineControlFixture) -> BridgeAbortIntentExecution {
    let b = binding(f);
    f.journal
        .reserve_bridge_abort_fixture(
            &f.owner,
            &f.admission,
            b,
            Path::new(&f.supervisor.spec.runtime_directory),
            &f.process,
        )
        .unwrap()
}

#[test]
fn bridge_abort_intent_fences_ordinary_and_derived_baseline_callbacks_before_sql_and_only_observes_its_lost_commit_return(
) {
    let mut f = baseline_control_fixture(true);
    let baseline = f
        .journal
        .authorize_bridge_baseline_fixture(&f.owner, &mut f.action, f.approval.clone(), &f.process)
        .unwrap();
    let mut e = reserve(&mut f);
    for a in [
        &f.owner,
        baseline.fixture_authority(),
        e.fixture_authority(),
    ] {
        assert_eq!(
            check_authority(&f.journal.connection, a).unwrap_err().code,
            JournalErrorCode::InstallationBusy
        );
        if a.bridge_abort_permit.is_none() {
            assert!(f.journal.admit_abort(a, e.fixture_spec()).is_err());
        }
    }
    // Reserving alone must not grant cleanup or leave an ordinary abort write.
    // Use only the dedicated intent method; no derived authority escapes in production.
    assert!(crate::journal::bridge_action::check_baseline_authority(
        &f.journal.connection,
        baseline.fixture_authority(),
        &f.supervisor.spec.update_id
    )
    .is_err());
    assert!(!e.issued() && !e.known());
    assert!(f
        .journal
        .observe_original_bridge_abort_intent(&mut e)
        .is_err());
    assert!(f
        .journal
        .issue_bridge_abort_intent_fixture(&mut e, true)
        .is_err());
    assert!(e.issued() && !e.known());
    let r = f
        .journal
        .observe_original_bridge_abort_intent(&mut e)
        .unwrap()
        .unwrap();
    assert_eq!(r.phase, crate::abort::AbortPhase::Intent);
    assert!(!r.cleanup_verified && r.worker_released.is_none());
    assert!(e.known());
    assert_eq!(
        f.journal.get(&r.spec.update_id).unwrap().phase,
        UpdatePhase::Aborting
    );
    assert!(f
        .journal
        .issue_original_bridge_abort_intent(&mut e)
        .is_err());
    assert!(f
        .journal
        .finish_abort(e.fixture_authority(), &r, false, "Not a cleanup proof")
        .is_err());
    assert_eq!(
        f.journal
            .observe_original_bridge_abort_intent(&mut e)
            .unwrap(),
        Some(r)
    );
}

#[test]
fn bridge_abort_intent_failed_insert_or_commit_never_unlocks_or_reissues_after_fault_removal() {
    for deferred in [false, true] {
        let mut f = baseline_control_fixture(true);
        let mut e = reserve(&mut f);
        if deferred {
            f.journal.connection.execute_batch("CREATE TABLE abort_fault(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED);CREATE TRIGGER abort_fault_trigger AFTER INSERT ON update_aborts BEGIN INSERT INTO abort_fault VALUES('missing-root');END;").unwrap();
        } else {
            f.journal.connection.execute_batch("CREATE TRIGGER abort_fault_trigger BEFORE INSERT ON update_aborts BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        }
        assert!(f
            .journal
            .issue_original_bridge_abort_intent(&mut e)
            .is_err());
        assert!(f.journal.connection.is_autocommit());
        assert_eq!(e.diagnostics()["expectedReceiptHeld"], deferred);
        assert!(f
            .journal
            .observe_original_bridge_abort_intent(&mut e)
            .unwrap()
            .is_none());
        f.journal
            .connection
            .execute_batch("DROP TRIGGER abort_fault_trigger;")
            .unwrap();
        assert!(f
            .journal
            .issue_original_bridge_abort_intent(&mut e)
            .is_err());
        assert!(check_authority(&f.journal.connection, &f.owner).is_err());
        assert_eq!(
            f.journal.get(&f.supervisor.spec.update_id).unwrap().phase,
            UpdatePhase::Requested
        );
    }
}

#[test]
fn bridge_abort_intent_refuses_open_transactions_foreign_handles_and_changed_owner_or_receipt() {
    for fault in 0..4 {
        let mut f = baseline_control_fixture(true);
        let mut e = reserve(&mut f);
        f.journal
            .issue_original_bridge_abort_intent(&mut e)
            .unwrap();
        match fault {
            0 => {
                f.journal
                    .connection
                    .execute_batch("BEGIN IMMEDIATE;")
                    .unwrap();
                assert!(f
                    .journal
                    .observe_original_bridge_abort_intent(&mut e)
                    .is_err());
                assert!(!f.journal.connection.is_autocommit());
                f.journal.connection.execute_batch("ROLLBACK;").unwrap();
                assert!(f
                    .journal
                    .observe_original_bridge_abort_intent(&mut e)
                    .unwrap()
                    .is_some());
                continue;
            }
            1 => {
                let a = e.fixture_authority();
                let forged = UpdateAuthority {
                    lock: Arc::new(
                        OpenOptions::new()
                            .read(true)
                            .write(true)
                            .open(f.journal.directory.join("owner.lock"))
                            .unwrap(),
                    ),
                    bridge_action: a.bridge_action.clone(),
                    bridge_action_permit: None,
                    bridge_abort: a.bridge_abort.clone(),
                    bridge_abort_permit: a.bridge_abort_permit.clone(),
                    directory: a.directory.clone(),
                    installation_id: a.installation_id.clone(),
                    scope_sha256: a.scope_sha256.clone(),
                    epoch: a.epoch,
                    owner_id: a.owner_id.clone(),
                };
                assert!(crate::journal::bridge_abort::check_intent_authority(
                    &f.journal.connection,
                    &forged,
                    &f.supervisor.spec.update_id
                )
                .is_err());
                continue;
            }
            2 => {
                f.journal
                    .connection
                    .execute(
                        "UPDATE installation SET epoch=epoch+1,owner=?1",
                        [Uuid::new_v4().to_string()],
                    )
                    .unwrap();
            }
            _ => {
                f.journal.connection.execute_batch("DROP TRIGGER abort_identity;UPDATE update_aborts SET record=json_set(record,'$.reason','changed');").unwrap();
            }
        }
        assert!(f
            .journal
            .observe_original_bridge_abort_intent(&mut e)
            .is_err());
    }
}

#[test]
fn bridge_abort_intent_retains_the_same_os_lease_after_ordinary_authority_and_action_drop() {
    let mut f = baseline_control_fixture(true);
    let e = reserve(&mut f);
    let BaselineControlFixture {
        journal,
        owner,
        action,
        _root,
        ..
    } = f;
    drop(action);
    drop(owner);
    assert_eq!(
        owner_lock(&journal.directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
    drop(e);
    let lock = owner_lock(&journal.directory).unwrap();
    drop(lock);
}

#[test]
fn bridge_abort_intent_cannot_adopt_an_outside_committed_receipt_even_if_its_spec_is_identical() {
    let mut f = baseline_control_fixture(true);
    let mut e = reserve(&mut f);
    // Test-only access to the private scoped authority models an outside issue.
    // Its row alone cannot replace the expected record captured by this attempt.
    f.journal
        .admit_abort(e.fixture_authority(), e.fixture_spec())
        .unwrap();
    assert!(f
        .journal
        .issue_original_bridge_abort_intent(&mut e)
        .is_err());
    assert!(e.issued() && !e.known());
    assert!(f
        .journal
        .observe_original_bridge_abort_intent(&mut e)
        .unwrap()
        .is_none());
    let b = binding(&f);
    assert!(f
        .journal
        .reserve_bridge_abort_fixture(
            &f.owner,
            &f.admission,
            b,
            Path::new(&f.supervisor.spec.runtime_directory),
            &f.process
        )
        .is_err());
}

#[test]
fn bridge_abort_intent_refuses_foreign_binding_runtime_process_or_owner_before_reserving_callbacks()
{
    for fault in 0..7 {
        let mut f = baseline_control_fixture(true);
        let mut b = binding(&f);
        let mut process = f.process.clone();
        let mut runtime = PathBuf::from(&f.supervisor.spec.runtime_directory);
        match fault {
            0 => b.session_id = Uuid::new_v4().to_string(),
            1 => b.launch_id = Uuid::new_v4().to_string(),
            2 => b.envelope_sha256 = "0".repeat(64),
            3 => b.request_id = "invalid".into(),
            4 => process.process_id += 1,
            5 => runtime = f._root.path().to_path_buf(),
            _ => {
                f.journal
                    .connection
                    .execute("UPDATE installation SET epoch=epoch+1", [])
                    .unwrap();
            }
        }
        assert!(f
            .journal
            .reserve_bridge_abort_fixture(&f.owner, &f.admission, b, &runtime, &process)
            .is_err());
        assert!(f.owner.bridge_abort.lock().unwrap().is_none());
        let count: i64 = f
            .journal
            .connection
            .query_row("SELECT count(*) FROM update_aborts", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}
