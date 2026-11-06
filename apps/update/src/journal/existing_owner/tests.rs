use super::*;

fn scope() -> String {
    "a".repeat(64)
}
fn setup() -> (tempfile::TempDir, UpdateJournal) {
    let root = tempfile::tempdir().unwrap();
    let journal = UpdateJournal::open(root.path(), &scope()).unwrap();
    (root, journal)
}
fn owner(c: &Connection) -> (i64, String) {
    c.query_row("SELECT epoch,owner FROM installation", [], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })
    .unwrap()
}
fn code(result: Result<(UpdateJournal, UpdateAuthority)>) -> JournalErrorCode {
    result.err().expect("Claim must be refused").code
}

#[test]
fn existing_owner_claim_keeps_physical_lock_epoch_and_fencing() {
    let (root, mut old) = setup();
    let previous = old.acquire_owner().unwrap();
    let epoch = previous.epoch();
    drop(previous);
    let (mut journal, authority) =
        UpdateJournal::open_existing_owned(root.path(), &scope()).unwrap();
    assert_eq!(authority.epoch(), epoch + 1);
    journal.check_directory(&authority).unwrap();
    check_authority(&journal.connection, &authority).unwrap();
    assert_eq!(
        code(UpdateJournal::open_existing_owned(root.path(), &scope())),
        JournalErrorCode::OwnerBusy
    );
    assert_eq!(
        old.acquire_owner().err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
    let before = journal.info().unwrap();
    journal.close_owned(&authority).unwrap();
    assert_eq!(
        old.acquire_owner().err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
    drop(authority);
    let (_, next) = UpdateJournal::open_existing_owned(root.path(), &scope()).unwrap();
    assert_eq!(next.epoch(), before.owner_epoch + 1);
}

#[test]
fn existing_owner_refuses_missing_blank_old_and_foreign_without_initialization() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing");
    assert!(UpdateJournal::open_existing_owned(&missing, &scope()).is_err());
    assert!(!missing.exists());
    assert_eq!(
        code(UpdateJournal::open_existing_owned(root.path(), "invalid")),
        JournalErrorCode::InvalidRequest
    );
    assert!(!root.path().join("updates.sqlite").exists());
    for (version, app) in [
        (0, 0),
        (24, APPLICATION_ID),
        (UPDATE_SCHEMA_VERSION + 1, APPLICATION_ID),
        (25, 42),
    ] {
        let child = root.path().join(format!("v{version}-{app}"));
        fs::create_dir(&child).unwrap();
        let path = child.join("updates.sqlite");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(&format!(
            "PRAGMA user_version={version}; PRAGMA application_id={app};"
        ))
        .unwrap();
        drop(c);
        let before = fs::read(&path).unwrap();
        assert_eq!(
            code(UpdateJournal::open_existing_owned(&child, &scope())),
            JournalErrorCode::UnsupportedSchema
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(!child.join("owner.lock").exists());
        assert_eq!(
            fs::read_dir(&child).unwrap().count(),
            1,
            "No migration or backup"
        );
    }
}

#[test]
fn existing_owner_refuses_wrong_scope_without_claiming() {
    let (root, journal) = setup();
    let before = owner(&journal.connection);
    assert_eq!(
        code(UpdateJournal::open_existing_owned(
            root.path(),
            &"b".repeat(64)
        )),
        JournalErrorCode::ScopeMismatch
    );
    assert_eq!(owner(&journal.connection), before);
    assert!(!root.path().join("owner.lock").exists());
}

#[test]
fn existing_owner_rechecks_scope_and_schema_inside_claim_transaction() {
    for change in [
        "UPDATE installation SET scope=replace(scope,'a','b')",
        "PRAGMA user_version=24",
    ] {
        let (root, mut journal) = setup();
        let before = owner(&journal.connection);
        // Represents a change after preliminary inspection. The shared consuming
        // transaction must refuse it instead of trusting that earlier header.
        journal.connection.execute_batch(change).unwrap();
        let error = journal
            .acquire_owner_for_scope(Some(&scope()))
            .err()
            .unwrap();
        assert_eq!(
            error.code,
            if change.starts_with("UPDATE") {
                JournalErrorCode::ScopeMismatch
            } else {
                JournalErrorCode::UnsupportedSchema
            }
        );
        assert_eq!(owner(&journal.connection), before);
        owner_lock(root.path()).unwrap();
    }
}

#[test]
fn existing_owner_checks_finalization_history_before_changing_epoch() {
    let (root, journal) = setup();
    let before = owner(&journal.connection);
    // The cheap installation header is valid; a partial historical ledger is
    // corrupt and must still prevent the combined claim.
    journal
        .connection
        .execute_batch("PRAGMA foreign_keys=OFF")
        .unwrap();
    let orphan = serde_json::json!({"revision":0,
        "command":{"binding":{"lifetimeCommand":{"binding":{"updateId":"orphan"}}}}});
    journal
        .connection
        .execute(
            "INSERT INTO activation_finalization_history VALUES('orphan',0,?1)",
            [orphan.to_string()],
        )
        .unwrap();
    assert_eq!(
        installation_info(&journal.connection).unwrap().scope_sha256,
        scope()
    );
    assert_eq!(
        code(UpdateJournal::open_existing_owned(root.path(), &scope())),
        JournalErrorCode::Corrupt
    );
    assert_eq!(owner(&journal.connection), before);
    owner_lock(root.path()).unwrap();
}

#[test]
fn existing_owner_ignored_epoch_write_rolls_back_and_releases_lock() {
    let (root, journal) = setup();
    let before = owner(&journal.connection);
    journal.connection.execute_batch(
        "CREATE TRIGGER deny_claim BEFORE UPDATE ON installation BEGIN SELECT RAISE(IGNORE); END;",
    ).unwrap();
    assert_eq!(
        code(UpdateJournal::open_existing_owned(root.path(), &scope())),
        JournalErrorCode::Storage
    );
    assert_eq!(owner(&journal.connection), before);
    owner_lock(root.path()).unwrap();
    journal
        .connection
        .execute_batch("DROP TRIGGER deny_claim")
        .unwrap();
    let (_, authority) = UpdateJournal::open_existing_owned(root.path(), &scope()).unwrap();
    assert_eq!(authority.epoch(), before.0 as u64 + 1);
}

#[test]
fn existing_owner_refuses_non_wal_without_converting_it() {
    let (root, journal) = setup();
    let before = owner(&journal.connection);
    journal
        .connection
        .execute_batch("PRAGMA journal_mode=DELETE")
        .unwrap();
    assert_eq!(
        code(UpdateJournal::open_existing_owned(root.path(), &scope())),
        JournalErrorCode::PreconditionsChanged
    );
    assert_eq!(owner(&journal.connection), before);
    assert!(!root.path().join("owner.lock").exists());
    let mode: String = journal
        .connection
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
}

#[test]
fn existing_owner_rechecks_wal_inside_claim_transaction() {
    let (root, mut journal) = setup();
    let before = owner(&journal.connection);
    journal
        .connection
        .execute_batch("PRAGMA journal_mode=DELETE")
        .unwrap();
    assert_eq!(
        journal
            .acquire_owner_for_scope(Some(&scope()))
            .err()
            .unwrap()
            .code,
        JournalErrorCode::PreconditionsChanged
    );
    assert_eq!(owner(&journal.connection), before);
    owner_lock(root.path()).unwrap();
}
