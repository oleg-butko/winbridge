//! Real SQL/migration/OS lease, synthetic causal history and process metadata.
//! No native original worker, live keeper, CLI or mixed-SDK workflow is proved.
use super::*;
use crate::journal::bridge_reentry_preflight::{lineage_history, open_checked, snapshot};
use winbridge_protocol::update::{
    KeeperBridgeClosingReport, KeeperBridgeClosingSubject, KeeperBridgeCurrentOwner,
    KeeperCreationEvidence, KeeperLaunchFile,
};

struct Closed {
    directory: PathBuf,
    spec: crate::journal::BridgeAdmissionSpec,
    historical: crate::journal::BridgeParentExpectation,
    current: KeeperBridgeCurrentOwner,
    old_root: UpdateRecord,
    _root: tempfile::TempDir,
}
fn closed(handoff: bool) -> Closed {
    let (root, mut j, owner, admission, spec, process) =
        handoff_sql_fixture_for_epoch(true, Some(5));
    complete_bridge_schema(&mut j);
    if handoff {
        let mut attempt = j
            .begin_bridge_handoff_fixture(&owner, &admission, spec.clone(), process.clone())
            .unwrap();
        j.commit_bridge_handoff_fixture(
            &owner,
            &mut attempt,
            &process,
            spec.ready.admitted_at_ms + 1,
            || Ok(()),
        )
        .unwrap();
    }
    let mut f = fixture_from_admitted(root, j, owner, admission, spec.supervisor, process);
    let mut e = reserve(&mut f);
    progress(&mut f, &mut e, 3);
    let subject = f
        .journal
        .original_bridge_abort_closing_subject(&mut e)
        .unwrap();
    let KeeperBridgeClosingSubject::BeforeSourceAborted { ref update_id, .. } = subject else {
        panic!()
    };
    let old = crate::journal::bridge_admission::read(&f.journal.connection, update_id)
        .unwrap()
        .unwrap();
    let parent = keeper::read(&f.journal.connection, &old.spec.keeper.launch_id)
        .unwrap()
        .unwrap();
    let historical = crate::journal::BridgeParentExpectation {
        owner_id: parent.selected.owner_id.clone().unwrap(),
        owner_epoch: parent.selected.owner_epoch.unwrap(),
    };
    let sup = supervisor::read(&f.journal.connection, update_id).ok();
    let file = KeeperLaunchFile {
        sha256: "a".repeat(64),
        bytes: 100,
        file_identity: "inert fixture image".into(),
    };
    let mut creation = KeeperCreationEvidence {
        session_id: old.spec.session_id.clone(),
        launch_id: old.spec.launch_id.clone(),
        ticket_sha256: "b".repeat(64),
        envelope_sha256: old.spec.envelope_sha256.clone(),
        process: old.updater.clone(),
        expires_at_ms: old.spec.startup_deadline_at_ms,
        image: file.clone(),
        config: file,
        excluded_job: "fixture excluded Job".into(),
        predecessor: None,
    };
    if let Some(s) = &sup {
        creation.image.sha256 = s.spec.image_sha256.clone();
        creation.image.file_identity = s.spec.image_identity.clone();
        creation.config.sha256 = s.spec.config_sha256.clone();
        creation.excluded_job = s.spec.excluded_domain.clone().unwrap();
    }
    let report = KeeperBridgeClosingReport {
        closing_id: Uuid::new_v4().to_string(),
        creation,
        abort: f.challenge.abort.clone(),
        original_owner_id: historical.owner_id.clone(),
        original_owner_epoch: historical.owner_epoch,
        original_journal_schema: 25,
        token_sha256: sup
            .as_ref()
            .map(|s| s.spec.token_sha256.clone())
            .unwrap_or_else(|| "c".repeat(64)),
        subject,
    };
    let current = KeeperBridgeCurrentOwner {
        owner_id: f.owner.owner_id.clone(),
        owner_epoch: f.owner.epoch,
        journal_schema: UPDATE_SCHEMA_VERSION,
        sql_closing: Some(Box::new(report)),
    };
    assert_eq!(historical.owner_epoch, 5);
    assert_eq!(current.owner_epoch, 7);
    let old_root = f.journal.get(&old.update.update_id).unwrap();
    let mut spec = old.spec;
    spec.session_id = Uuid::new_v4().to_string();
    spec.launch_id = Uuid::new_v4().to_string();
    spec.request.idempotency_key = "next genuine request in SQL component".into();
    spec.prepared_at_ms = now_ms().unwrap() + 2;
    spec.startup_deadline_at_ms = spec.prepared_at_ms + 20_000;
    let directory = f.journal.directory.clone();
    let Fixture {
        journal,
        owner,
        intent,
        _root,
        ..
    } = f;
    assert!(journal
        .prepare_original_bridge_abort_retirement(owner, intent, e)
        .try_retire()
        .is_ok());
    Closed {
        directory,
        spec,
        historical,
        current,
        old_root,
        _root,
    }
}
#[test]
fn reentry_sql_snapshot_binds_parent5_and_closed7_without_rewriting_history_or_claiming_ownership()
{
    for handoff in [false, true] {
        let f = closed(handoff);
        let lock = owner_lock(&f.directory).unwrap();
        let mut c = connection(&f.directory.join("updates.sqlite"), true).unwrap();
        let before = c.total_changes();
        snapshot(&mut c, &f.spec, &f.historical, 25, &f.current).unwrap();
        assert_eq!(c.total_changes(), before);
        assert_eq!(
            migrating_owner::owner_stamp(&c).unwrap(),
            (f.current.owner_id.clone(), 7)
        );
        assert_eq!(record(&c, &f.old_root.update_id).unwrap(), f.old_root);
        assert_eq!(
            keeper::read(&c, &f.spec.keeper.launch_id)
                .unwrap()
                .unwrap()
                .selected
                .owner_epoch,
            Some(5)
        );
        assert_eq!(
            owner_lock(&f.directory).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        drop(lock);
    }
}
#[test]
fn reentry_sql_snapshot_refuses_changed_closed_receipts_owner_and_parent() {
    let f = closed(false);
    let _lock = owner_lock(&f.directory).unwrap();
    // Each fault changes only request data. Use the same sealed history via
    // a read-only connection and prove no failed observation leaves a transaction.
    let mut c = connection(&f.directory.join("updates.sqlite"), true).unwrap();
    for fault in 0..10 {
        let (mut current, mut historical, mut spec) =
            (f.current.clone(), f.historical.clone(), f.spec.clone());
        match fault {
            0 => current.owner_id = Uuid::new_v4().to_string(),
            1 => current.owner_epoch += 1,
            2 => historical.owner_epoch += 1,
            3 => spec.keeper.selection_sha256 = Some("0".repeat(64)),
            4 => {
                if let KeeperBridgeClosingSubject::BeforeSourceAborted {
                    root_record_sha256, ..
                } = &mut current.sql_closing.as_mut().unwrap().subject
                {
                    *root_record_sha256 = "0".repeat(64)
                }
            }
            5 => {
                if let KeeperBridgeClosingSubject::BeforeSourceAborted {
                    abort_record_sha256,
                    ..
                } = &mut current.sql_closing.as_mut().unwrap().subject
                {
                    *abort_record_sha256 = "0".repeat(64)
                }
            }
            6 => {
                current
                    .sql_closing
                    .as_mut()
                    .unwrap()
                    .creation
                    .envelope_sha256 = "0".repeat(64)
            }
            7 => current.sql_closing.as_mut().unwrap().creation.process.birth = "9991".into(),
            8 => {
                current.sql_closing.as_mut().unwrap().subject =
                    KeeperBridgeClosingSubject::NoSqlAttempt {
                        worker_confirmation_sha256: "0".repeat(64),
                    }
            }
            _ => current.sql_closing = None,
        }
        assert!(
            snapshot(&mut c, &spec, &historical, 25, &current).is_err(),
            "fault {fault}"
        );
        assert!(c.is_autocommit(), "fault {fault} left an open transaction");
        assert_eq!(
            migrating_owner::owner_stamp(&c).unwrap(),
            (f.current.owner_id.clone(), f.current.owner_epoch)
        );
        assert_eq!(record(&c, &f.old_root.update_id).unwrap(), f.old_root);
    }
    snapshot(&mut c, &f.spec, &f.historical, 25, &f.current).unwrap();
}
#[test]
fn reentry_sql_claim_snapshot_rejects_changed_terminal_content_at_same_revision() {
    let f = closed(false);
    let _lock = owner_lock(&f.directory).unwrap();
    let mut c = connection(&f.directory.join("updates.sqlite"), false).unwrap();
    let mut changed = record(&c, &f.old_root.update_id).unwrap();
    changed.reason = Some("Changed terminal content at same revision".into());
    c.execute(
        "UPDATE updates SET record=?1 WHERE id=?2",
        params![encode(&changed).unwrap(), changed.update_id],
    )
    .unwrap();
    let tx = c
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    assert!(lineage_history(&tx, &f.spec, &f.historical, 25, &f.current).is_err());
    assert_eq!(
        migrating_owner::owner_stamp(&tx).unwrap(),
        (f.current.owner_id, 7)
    );
}
#[test]
fn reentry_sql_open_rejects_partial_historical_fixture_before_backup_or_owner_lock() {
    // This scoped SQL fixture intentionally has an embedded, partial causal
    // prefix. It can test the new snapshot, but cannot stand in for the genuine
    // complete SDK25 history. Keep the full generic history guard enabled.
    let f = closed(false);
    let failure = open_checked(&f.directory, &f.spec, &f.historical, 25, &f.current, || {
        Ok(())
    })
    .err()
    .unwrap();
    assert_eq!(failure.error().code, JournalErrorCode::Corrupt);
    assert!(!failure.lease_retained());
    assert!(failure.possible_backup().is_none());
    let c = connection(&f.directory.join("updates.sqlite"), true).unwrap();
    assert_eq!(
        migrating_owner::owner_stamp(&c).unwrap(),
        (f.current.owner_id, 7)
    );
    assert!(owner_lock(&f.directory).is_ok());
}

#[test]
fn reentry_sql_no_sql_lineage_refuses_cold6_and_scope_refusal_precedes_any_sqlite_open() {
    let f = closed(false);
    let current = KeeperBridgeCurrentOwner {
        owner_id: f.historical.owner_id.clone(),
        owner_epoch: 5,
        journal_schema: 25,
        sql_closing: None,
    };
    let mut c = connection(&f.directory.join("updates.sqlite"), false).unwrap();
    // Metadata-only downgrade, not a genuine SDK25 writer. Refusal is before
    // reading the historical prefix or any backup/DDL/claim.
    c.pragma_update(None, "user_version", 25).unwrap();
    let foreign = Uuid::new_v4().to_string();
    c.execute("UPDATE installation SET epoch=6,owner=?1", [&foreign])
        .unwrap();
    assert!(snapshot(&mut c, &f.spec, &f.historical, 25, &current).is_err());
    assert_eq!(schema(&c).unwrap(), 25);
    assert_eq!(migrating_owner::owner_stamp(&c).unwrap(), (foreign, 6));
    let target = tempfile::tempdir().unwrap();
    let path = target.path().join("updates.sqlite");
    fs::write(&path, b"not SQLite; actual scope must refuse first").unwrap();
    let failure = open_checked(target.path(), &f.spec, &f.historical, 25, &current, || {
        Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Original native scope unavailable",
        ))
    })
    .err()
    .unwrap();
    assert!(!failure.lease_retained());
    assert!(failure.possible_backup().is_none());
    assert_eq!(
        fs::read(&path).unwrap(),
        b"not SQLite; actual scope must refuse first"
    );
    assert!(!target.path().join("owner.lock").exists());
}

#[cfg(windows)]
#[path = "reentry_preflight_tests/genuine_prefix_tests.rs"]
mod genuine_prefix_tests;
