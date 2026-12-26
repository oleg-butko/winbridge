//! Repeated receiver checkpoints open fresh connections. Only reuse a successful
//! absence of blockers for the same SQLite read snapshot. No process, authority,
//! deadline, or current activation checks are cached.
use super::*;

static VERIFIED: Mutex<Option<String>> = Mutex::new(None);
#[cfg(all(test, windows))]
pub(in crate::journal) fn reset_cold_sample() {
    *VERIFIED.lock().unwrap() = None;
}

// Keep serialization bounded. SQLite serializes the main database as seen by
// this transaction (including WAL pages), unlike hashing the file on disk.
fn fingerprint(c: &Connection) -> Option<String> {
    if c.is_autocommit() || !c.is_readonly(rusqlite::MAIN_DB).ok()? {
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

pub(super) fn blocking(c: &Connection) -> Result<Option<String>> {
    check(c, &VERIFIED, super::scan)
}

fn check(
    c: &Connection,
    verified: &Mutex<Option<String>>,
    scan: impl FnOnce(&Connection) -> Result<Option<String>>,
) -> Result<Option<String>> {
    let Some(key) = fingerprint(c) else {
        return scan(c);
    };
    if verified.lock().is_ok_and(|v| v.as_ref() == Some(&key)) {
        return Ok(None);
    }
    let pending = scan(c)?;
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
