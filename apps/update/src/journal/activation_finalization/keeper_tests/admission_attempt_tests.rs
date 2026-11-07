//! Real SQLite/OS lease, synthetic causal/process prefix. Not live admission.
use super::*;

#[test]
fn bridge_admission_attempt_observes_its_real_commit_after_lost_return_without_reissue_or_cold_attach(
) {
    let (_root, mut j, a, spec, fresh) = bridge_fixture();
    let mut attempt = j
        .begin_bridge_admission_attempt_fixture(&a, &spec, &fresh)
        .unwrap();
    assert!(!attempt.issued());
    assert!(j
        .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
        .is_err());
    assert!(j
        .issue_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh, admitted_at, true)
        .is_err());
    assert!(attempt.issued() && attempt.commit_observation_pending());
    assert_eq!(attempt.diagnostics()["expectedRecordHeld"], true);
    assert!(j.connection.is_autocommit());
    let observed = j
        .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
        .unwrap()
        .unwrap();
    let original = observed.record().clone();
    assert!(!attempt.commit_observation_pending());
    j.require_original_bridge_admission(&a, &observed).unwrap();
    assert_eq!(
        j.observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
            .unwrap()
            .unwrap()
            .record(),
        &original
    );
    assert!(j
        .issue_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh, admitted_at, false)
        .is_err());
    assert!(j
        .begin_bridge_admission_attempt_fixture(&a, &spec, &fresh)
        .is_err());
    assert!(matches!(
        j.accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, admitted_at)
            .unwrap(),
        crate::journal::BridgeAdmissionOutcome::Existing(_)
    ));
    assert_eq!(j.get(&original.update.update_id).unwrap(), original.update);
    assert_eq!(a.epoch(), original.owner_epoch);
}

#[test]
fn bridge_admission_attempt_failed_commit_stays_unconfirmed_and_cannot_retry_after_fault_removal() {
    for deferred in [false, true] {
        let (_root, mut j, a, spec, fresh) = bridge_fixture();
        let mut attempt = j
            .begin_bridge_admission_attempt_fixture(&a, &spec, &fresh)
            .unwrap();
        if deferred {
            j.connection.execute_batch("CREATE TABLE admission_fault(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED);CREATE TRIGGER admission_fault_trigger AFTER INSERT ON bridge_admissions BEGIN INSERT INTO admission_fault VALUES('missing-root');END;").unwrap();
        } else {
            j.connection.execute_batch("CREATE TRIGGER admission_fault_trigger BEFORE INSERT ON bridge_admissions BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        }
        assert!(j
            .issue_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh, admitted_at, false)
            .is_err());
        assert!(j.connection.is_autocommit());
        assert!(j
            .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
            .unwrap()
            .is_none());
        assert_eq!(attempt.diagnostics()["expectedRecordHeld"], deferred);
        j.connection
            .execute_batch("DROP TRIGGER admission_fault_trigger;")
            .unwrap();
        assert!(j
            .issue_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh, admitted_at, false)
            .is_err());
        assert!(j
            .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
            .unwrap()
            .is_none());
        let count: i64 = j
            .connection
            .query_row("SELECT count(*) FROM bridge_admissions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
        assert_eq!(
            owner_lock(&j.directory).unwrap_err().code,
            JournalErrorCode::OwnerBusy
        );
    }
}

#[test]
fn bridge_admission_attempt_refuses_open_transactions_foreign_process_handles_and_changed_owner_or_root(
) {
    for fault in 0..5 {
        let (_root, mut j, a, spec, fresh) = bridge_fixture();
        let mut attempt = j
            .begin_bridge_admission_attempt_fixture(&a, &spec, &fresh)
            .unwrap();
        let saved = match j
            .issue_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh, admitted_at, false)
            .unwrap()
        {
            crate::journal::BridgeAdmissionOutcome::Committed(c) => c.record().clone(),
            _ => panic!("original commit required"),
        };
        match fault {
            0 => {
                j.connection.execute_batch("BEGIN IMMEDIATE").unwrap();
                assert!(j
                    .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
                    .is_err());
                assert!(
                    !j.connection.is_autocommit(),
                    "Observer must not COMMIT/rollback a prior transaction"
                );
                j.connection.execute_batch("ROLLBACK").unwrap();
            }
            1 => {
                let mut other = fresh.clone();
                other.birth = "999999998".into();
                assert!(j
                    .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &other)
                    .is_err());
            }
            2 => {
                let file = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(j.directory.join("owner.lock"))
                    .unwrap();
                let forged = UpdateAuthority {
                    lock: Arc::new(file),
                    bridge_action: a.bridge_action.clone(),
                    bridge_action_permit: None,
                    bridge_abort: Arc::default(),
                    bridge_abort_permit: None,
                    directory: a.directory.clone(),
                    installation_id: a.installation_id.clone(),
                    scope_sha256: a.scope_sha256.clone(),
                    epoch: a.epoch,
                    owner_id: a.owner_id.clone(),
                };
                assert!(j
                    .observe_bridge_admission_attempt_fixture(&forged, &mut attempt, &fresh)
                    .is_err());
            }
            3 => {
                j.connection
                    .execute("UPDATE installation SET epoch=epoch+1", [])
                    .unwrap();
                assert!(j
                    .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
                    .is_err());
            }
            _ => {
                let mut changed = saved.update.clone();
                changed.reason = Some("foreign change".into());
                j.connection
                    .execute(
                        "UPDATE updates SET record=?1 WHERE id=?2",
                        params![encode(&changed).unwrap(), changed.update_id],
                    )
                    .unwrap();
                assert!(j
                    .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
                    .is_err());
            }
        }
    }
}

#[test]
fn bridge_admission_attempt_retains_the_same_physical_owner_lease_after_authority_drop() {
    let (_root, mut j, a, spec, fresh) = bridge_fixture();
    let attempt = j
        .begin_bridge_admission_attempt_fixture(&a, &spec, &fresh)
        .unwrap();
    let directory = j.directory.clone();
    drop(a);
    assert_eq!(
        owner_lock(&directory).unwrap_err().code,
        JournalErrorCode::OwnerBusy
    );
    drop(attempt);
    let lease = owner_lock(&directory).unwrap();
    drop(lease);
}

#[test]
fn bridge_admission_attempt_cannot_adopt_an_identical_row_committed_outside_its_own_issue() {
    let (_root, mut j, a, spec, fresh) = bridge_fixture();
    let mut attempt = j
        .begin_bridge_admission_attempt_fixture(&a, &spec, &fresh)
        .unwrap();
    let _other = j
        .accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, admitted_at)
        .unwrap();
    assert!(matches!(
        j.issue_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh, admitted_at, false)
            .unwrap(),
        crate::journal::BridgeAdmissionOutcome::Existing(_)
    ));
    assert!(attempt.issued());
    assert_eq!(attempt.diagnostics()["expectedRecordHeld"], false);
    assert!(j
        .observe_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh)
        .unwrap()
        .is_none());
    assert!(j
        .issue_bridge_admission_attempt_fixture(&a, &mut attempt, &fresh, admitted_at, false)
        .is_err());
}
