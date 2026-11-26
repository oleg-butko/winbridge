//! Real SQLite transactions, synthetic offline/process custody. No native repair.
use super::*;

fn prepared() -> (Fixture, UpdateJournal, UpdateRecord, SupervisorRecord) {
    let (mut fixture, intent, spec) = delegation_setup();
    let tx = fixture.c.transaction().unwrap();
    crate::journal::bootstrap::reserve(&tx, &fixture.a, intent.clone(), spec, |_, _| Ok(()))
        .unwrap();
    tx.commit().unwrap();
    let supervisor = supervisor::read(&fixture.c, &intent.update.update_id).unwrap();
    // Model the next exclusive maintenance writer; this fixture does not claim
    // that any Windows process has exited or that an OS lock was reacquired.
    fixture.a.epoch += 1;
    fixture.a.owner_id = uuid::Uuid::new_v4().to_string();
    fixture
        .c
        .execute(
            "UPDATE installation SET epoch=?1,owner=?2 WHERE singleton=1",
            params![fixture.a.epoch as i64, fixture.a.owner_id],
        )
        .unwrap();
    let connection = std::mem::replace(&mut fixture.c, Connection::open_in_memory().unwrap());
    let journal = UpdateJournal {
        original_opening: None,
        database_pin: None,
        directory: fixture.a.directory.clone(),
        connection,
    };
    (fixture, journal, intent.update, supervisor)
}

#[test]
fn offline_bootstrap_retirement_preserves_reservation_and_releases_both_active_slots() {
    let (fixture, mut journal, root, supervisor) = prepared();
    let before = crate::journal::bootstrap::read(&journal.connection, &root.update_id).unwrap();
    let mut checkpoints = 0;
    let retired = journal
        .retire_fixture(&fixture.a, &root, &supervisor, || {
            checkpoints += 1;
            Ok(())
        })
        .unwrap();
    assert_eq!(checkpoints, 2);
    assert_eq!(retired.phase, UpdatePhase::FailedBeforeCutover);
    assert_eq!(retired.request, root.request);
    assert_eq!(retired.accepted_at_ms, root.accepted_at_ms);
    assert_eq!(retired.revision, 1);
    assert_eq!(
        crate::journal::bootstrap::read(&journal.connection, &root.update_id).unwrap(),
        before
    );
    assert!(installation_info(&journal.connection)
        .unwrap()
        .active_update_id
        .is_none());
    assert!(!supervisor::active(&journal.connection).unwrap());
    let stopped = journal.supervisor(&root.update_id).unwrap();
    assert_eq!(stopped.phase, SupervisorPhase::Stopped);
    assert_eq!(stopped.spec, supervisor.spec);
    assert!(stopped.process.is_none());
    assert_eq!(stopped.owner_epoch, Some(fixture.a.epoch));
    let saved: String = journal
        .connection
        .query_row(
            "SELECT record FROM supervisor_receipts WHERE launch_id=?1 AND phase=?2",
            params![
                supervisor.spec.launch_id,
                encode(&SupervisorPhase::Intent).unwrap()
            ],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(decode::<SupervisorRecord>(&saved).unwrap(), supervisor);
    // Repeating the old mutation is refused; the committed result remains
    // available through readonly root/supervisor inspection after a lost ACK.
    assert!(journal
        .retire_fixture(&fixture.a, &root, &supervisor, || Ok(()))
        .is_err());
    assert_eq!(journal.get(&root.update_id).unwrap(), retired);
}

#[test]
fn failed_offline_checkpoint_rolls_back_root_and_supervisor_together() {
    for failure in [1, 2] {
        let (fixture, mut journal, root, supervisor) = prepared();
        let before = journal.transitions(0, 100).unwrap();
        let mut checkpoints = 0;
        assert!(journal
            .retire_fixture(&fixture.a, &root, &supervisor, || {
                checkpoints += 1;
                if checkpoints == failure {
                    Err("Offline custody changed".into())
                } else {
                    Ok(())
                }
            })
            .is_err());
        assert!(journal.connection.is_autocommit());
        assert_eq!(journal.get(&root.update_id).unwrap(), root);
        assert_eq!(journal.supervisor(&root.update_id).unwrap(), supervisor);
        assert_eq!(journal.transitions(0, 100).unwrap(), before);
        assert!(supervisor::active(&journal.connection).unwrap());
    }
}

#[test]
fn offline_retirement_refuses_another_epoch_or_changed_request_before_writing() {
    for fault in 0..3 {
        let (mut fixture, mut journal, root, supervisor) = prepared();
        let mut expected = root.clone();
        match fault {
            0 => {
                fixture.a.epoch += 1;
                journal
                    .connection
                    .execute(
                        "UPDATE installation SET epoch=?1 WHERE singleton=1",
                        [fixture.a.epoch as i64],
                    )
                    .unwrap();
            }
            1 => expected.request.idempotency_key.push_str("-other"),
            _ => expected.revision += 1,
        }
        assert!(journal
            .retire_fixture(&fixture.a, &expected, &supervisor, || Ok(()))
            .is_err());
        assert_eq!(journal.get(&root.update_id).unwrap(), root);
        assert_eq!(journal.supervisor(&root.update_id).unwrap(), supervisor);
    }
}

#[test]
fn offline_retirement_refuses_later_supervisor_receipts() {
    let (fixture, mut journal, root, supervisor) = prepared();
    journal
        .connection
        .execute(
            "INSERT INTO supervisor_receipts VALUES(?1,?2,?3)",
            params![
                supervisor.spec.launch_id,
                encode(&SupervisorPhase::Spawned).unwrap(),
                encode(&supervisor).unwrap()
            ],
        )
        .unwrap();
    assert!(journal
        .retire_fixture(&fixture.a, &root, &supervisor, || Ok(()))
        .is_err());
    assert_eq!(journal.get(&root.update_id).unwrap(), root);
    assert_eq!(journal.supervisor(&root.update_id).unwrap(), supervisor);
}

impl UpdateJournal {
    fn retire_fixture(
        &mut self,
        authority: &UpdateAuthority,
        root: &UpdateRecord,
        supervisor: &SupervisorRecord,
        physical: impl FnMut() -> std::result::Result<(), String>,
    ) -> Result<UpdateRecord> {
        self.retire_bootstrap_with_readiness(
            authority,
            root,
            supervisor,
            physical,
            installation_info,
        )
    }
}

#[test]
fn public_recovery_keeps_full_readiness_validation() {
    let (fixture, mut journal, root, supervisor) = prepared();
    // This synthetic fixture deliberately lacks the full activation graph.
    // The public native path must refuse it, rather than use the test hook.
    assert!(journal
        .retire_bootstrap_after_offline_cleanup(&fixture.a, &root, &supervisor, || Ok(()))
        .is_err());
    assert_eq!(journal.get(&root.update_id).unwrap(), root);
    assert_eq!(journal.supervisor(&root.update_id).unwrap(), supervisor);
}
