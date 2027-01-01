//! Repeated receiver checkpoints open fresh connections. Only reuse a successful
//! absence of blockers for the same SQLite read snapshot. No process, authority,
//! deadline, or current activation checks are cached.
use super::*;

static VERIFIED: Mutex<Option<String>> = Mutex::new(None);
#[cfg(all(test, windows))]
pub(in crate::journal) fn reset_cold_sample() {
    *VERIFIED.lock().unwrap() = None;
}

// A supervisor can use its writable handle only while it holds a pinned
// read transaction. Never dispatch readers for an unstarted or write transaction.
fn eligible(c: &Connection) -> bool {
    if c.is_autocommit() {
        return false;
    }
    match c.is_readonly(rusqlite::MAIN_DB) {
        Ok(true) => true,
        #[cfg(feature = "bundled-sqlite")]
        Ok(false) => matches!(
            c.transaction_state(Some(rusqlite::MAIN_DB)),
            Ok(rusqlite::TransactionState::Read)
        ),
        _ => false,
    }
}

// Keep serialization bounded. SQLite serializes the main database as seen by
// this transaction (including WAL pages), unlike hashing the file on disk.
fn fingerprint(c: &Connection) -> Option<String> {
    if !eligible(c) {
        return None;
    }
    let size = |pragma| c.query_row(pragma, [], |r| r.get::<_, i64>(0)).ok();
    let bytes = size("PRAGMA main.page_count")?.checked_mul(size("PRAGMA main.page_size")?)?;
    if !(1..=64 * 1024 * 1024).contains(&bytes) {
        return None;
    }
    let data = c.serialize(rusqlite::MAIN_DB).ok()?;
    (data.len() as i64 == bytes).then(|| crate::sha256(&data))
}

pub(super) fn blocking(
    c: &Connection,
    timing: &mut Option<crate::activation::FinalizationScanTiming>,
) -> Result<Option<String>> {
    check_pinned(c, &VERIFIED, |c, key| super::scan_pinned(c, timing, key))
}

#[cfg(test)]
fn check(
    c: &Connection,
    verified: &Mutex<Option<String>>,
    scan: impl FnOnce(&Connection) -> Result<Option<String>>,
) -> Result<Option<String>> {
    check_pinned(c, verified, |c, _| scan(c))
}

fn check_pinned(
    c: &Connection,
    verified: &Mutex<Option<String>>,
    scan: impl FnOnce(&Connection, Option<&str>) -> Result<Option<String>>,
) -> Result<Option<String>> {
    let Some(key) = fingerprint(c) else {
        return scan(c, None);
    };
    if verified.lock().is_ok_and(|v| v.as_ref() == Some(&key)) {
        return Ok(None);
    }
    let pending = scan(c, Some(&key))?;
    if pending.is_none() {
        if let Ok(mut entry) = verified.lock() {
            *entry = Some(key);
        }
    }
    Ok(pending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "bundled-sqlite")]
    #[test]
    fn writer_connection_reuses_only_pinned_read_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("updates.sqlite");
        let mut c = Connection::open(&path).unwrap();
        c.execute_batch(
            "PRAGMA journal_mode=WAL; CREATE TABLE t(body TEXT);
                         INSERT INTO t VALUES('old');",
        )
        .unwrap();
        let cache = Mutex::new(None);
        let pin = |tx: &Connection| {
            tx.query_row("SELECT body FROM t", [], |r| r.get::<_, String>(0))
                .unwrap()
        };

        let tx = c.transaction().unwrap();
        assert!(fingerprint(&tx).is_none());
        assert_eq!(pin(&tx), "old");
        check(&tx, &cache, |_| Ok(None)).unwrap();
        assert!(cache.lock().unwrap().is_some());
        tx.commit().unwrap();

        let tx = c.transaction().unwrap();
        assert_eq!(pin(&tx), "old");
        check(&tx, &cache, |_| panic!("identical pinned read")).unwrap();
        tx.execute("UPDATE t SET body='temporary'", []).unwrap();
        assert!(fingerprint(&tx).is_none());
        assert!(check(&tx, &cache, |_| Err(bad("write"))).is_err());
        tx.rollback().unwrap();

        let tx = c
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        assert_eq!(pin(&tx), "old");
        assert!(fingerprint(&tx).is_none());
        assert!(check(&tx, &cache, |_| Err(bad("reserved writer"))).is_err());
        tx.rollback().unwrap();

        let tx = c.transaction().unwrap();
        assert_eq!(pin(&tx), "old");
        Connection::open(&path)
            .unwrap()
            .execute("UPDATE t SET body='new'", [])
            .unwrap();
        check(&tx, &cache, |_| panic!("still reading old snapshot")).unwrap();
        tx.commit().unwrap();
        let tx = c.transaction().unwrap();
        assert_eq!(pin(&tx), "new");
        assert!(check(&tx, &cache, |_| Err(bad("new snapshot"))).is_err());
        assert_eq!(
            check(&tx, &cache, |_| Ok(Some("pending".into())))
                .unwrap()
                .as_deref(),
            Some("pending")
        );
        assert!(check(&tx, &cache, |_| Err(bad("pending was not cached"))).is_err());
    }

    #[test]
    fn empty_scan_and_snapshot_hit_have_distinct_diagnostics() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("updates.sqlite");
        let writer = Connection::open(&path).unwrap();
        writer
            .execute_batch(
                "PRAGMA application_id=1463965008; PRAGMA user_version=27;
            CREATE TABLE updates(id TEXT, phase TEXT);
            CREATE TABLE activation_lifetime_records(id TEXT);
            CREATE TABLE activation_finalization_intents(id TEXT);
            CREATE TABLE activation_finalization_records(id TEXT);
            CREATE TABLE activation_finalization_history(id TEXT);",
            )
            .unwrap();
        let cache = Mutex::new(None);
        let mut reader = connection(&path, true).unwrap();
        let mut inspect = || {
            let tx = reader.transaction().unwrap();
            let mut timing = None;
            let pending = check(&tx, &cache, |c| super::super::scan(c, &mut timing))?;
            assert!(pending.is_none());
            tx.commit().map_err(storage)?;
            Ok::<_, JournalError>(timing)
        };
        assert_eq!(inspect().unwrap().unwrap().rows, 0);
        assert!(inspect().unwrap().is_none());
        writer
            .execute(
                "INSERT INTO activation_finalization_history VALUES('orphan')",
                [],
            )
            .unwrap();
        assert!(inspect().is_err());
    }

    #[test]
    fn same_revision_wal_change_requires_fresh_validation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("updates.sqlite");
        let mut writer = Connection::open(&path).unwrap();
        writer
            .execute_batch(
                "PRAGMA journal_mode=WAL; CREATE TABLE t(rev INTEGER,body TEXT);
          INSERT INTO t VALUES(1,'old'); PRAGMA wal_checkpoint(TRUNCATE);",
            )
            .unwrap();
        let cache = Mutex::new(None);
        let mut reader = connection(&path, true).unwrap();
        assert!(fingerprint(&reader).is_none());
        assert!(fingerprint(&writer.transaction().unwrap()).is_none());
        let first = reader.transaction().unwrap();
        let key = fingerprint(&first).unwrap();
        assert!(check(&first, &cache, |_| Err(bad("invalid"))).is_err());
        assert_eq!(
            check(&first, &cache, |_| Ok(Some("pending".into())))
                .unwrap()
                .as_deref(),
            Some("pending")
        );
        assert!(cache.lock().unwrap().is_none());
        check(&first, &cache, |_| Ok(None)).unwrap();
        writer.execute("UPDATE t SET body='new'", []).unwrap();
        assert_eq!(fingerprint(&first).unwrap(), key);
        check(&first, &cache, |_| panic!("same snapshot")).unwrap();
        first.commit().unwrap();
        let mut other = connection(&path, true).unwrap();
        let next = other.transaction().unwrap();
        assert_ne!(fingerprint(&next).unwrap(), key);
        assert!(check(&next, &cache, |_| Err(bad("changed"))).is_err());
    }
}

pub(super) mod parallel;
