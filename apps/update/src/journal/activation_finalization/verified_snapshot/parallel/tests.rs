#[cfg(any(windows, feature = "update-validation"))]
use super::super::super::{scan, timed_blocking};
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

fn fixture() -> (tempfile::TempDir, Connection, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("updates.sqlite");
    let writer = Connection::open(&path).unwrap();
    writer
        .execute_batch(
            "PRAGMA journal_mode=WAL; CREATE TABLE sample(value TEXT);
        INSERT INTO sample VALUES('old'); PRAGMA wal_checkpoint(TRUNCATE);",
        )
        .unwrap();
    let reader = connection(&path, true).unwrap();
    (dir, writer, reader)
}

fn value(c: &Connection) -> String {
    c.query_row("SELECT value FROM sample", [], |r| r.get(0))
        .unwrap()
}

fn ids() -> Vec<String> {
    (0..11).map(|i| i.to_string()).collect()
}

#[test]
fn wal_commit_between_pins_discards_partial_set_before_any_work() {
    let (dir, writer, mut reader) = fixture();
    let tx = reader.transaction().unwrap();
    let path = dir.path().join("updates.sqlite");
    let key = fingerprint(&tx).unwrap();
    let mut attempts = 0;
    let result: Option<Vec<()>> = partitioned(
        &tx,
        &ids(),
        || {
            attempts += 1;
            if attempts == 2 {
                writer.execute("UPDATE sample SET value='new'", []).unwrap();
            }
            pin(&path, &key)
        },
        |_, _| panic!("mixed snapshots must never dispatch"),
    );
    assert_eq!(attempts, 2);
    assert!(result.is_none());
    assert_eq!(value(&tx), "old");
    tx.commit().unwrap();
    assert_eq!(value(&reader), "new");
}

#[test]
fn wal_commit_after_last_pin_preserves_order_and_exact_coverage() {
    let (dir, writer, mut reader) = fixture();
    let tx = reader.transaction().unwrap();
    let key = fingerprint(&tx).unwrap();
    let mut opened = 0;
    let parts = partitioned(
        &tx,
        &ids(),
        || {
            let c = pin(&dir.path().join("updates.sqlite"), &key)?;
            opened += 1;
            if opened == READERS - 1 {
                writer.execute("UPDATE sample SET value='new'", []).unwrap();
            }
            Some(c)
        },
        |c, part| {
            assert_eq!(value(c), "old");
            Some(part.to_vec())
        },
    )
    .unwrap();
    assert_eq!(parts.concat(), ids());
    assert_eq!(value(&writer), "new");
}

#[test]
fn reader_error_or_panic_joins_every_worker_and_discards_results() {
    let (dir, _writer, mut reader) = fixture();
    let tx = reader.transaction().unwrap();
    let key = fingerprint(&tx).unwrap();
    for panic in [false, true] {
        let finished = AtomicUsize::new(0);
        let result = partitioned(
            &tx,
            &ids(),
            || pin(&dir.path().join("updates.sqlite"), &key),
            |c, part| {
                if part[0] == "2" {
                    assert!(!panic, "injected reader panic");
                    return None;
                }
                let seen = value(c);
                finished.fetch_add(1, Ordering::SeqCst);
                Some(seen)
            },
        );
        assert!(result.is_none());
        assert_eq!(finished.load(Ordering::SeqCst), READERS - 1);
        assert_eq!(value(&tx), "old");
    }
}

#[cfg(any(windows, feature = "update-validation"))]
#[test]
#[ignore = "Requires a pinned journal-read-copy; only a fresh SQLite backup is changed"]
fn compare_wal_fallbacks() {
    use std::time::Instant;
    let source = PathBuf::from(std::env::var_os("WINBRIDGE_HISTORY_COPY").unwrap());
    assert_eq!(source.file_name().unwrap(), "journal-read-copy");
    check_files(&source).unwrap();
    let digest = std::env::var("WINBRIDGE_HISTORY_SHA256").unwrap();
    let original = source.join("updates.sqlite");
    let verify = || {
        assert_eq!(fs::read_dir(&source).unwrap().count(), 1);
        assert_eq!(
            crate::sha256(&crate::read(&original, 64 * 1024 * 1024).unwrap()),
            digest
        );
    };
    verify();
    let scratch = tempfile::tempdir_in(source.parent().unwrap()).unwrap();
    let path = scratch.path().join("updates.sqlite");
    connection(&original, true)
        .unwrap()
        .backup(rusqlite::MAIN_DB, &path, None)
        .unwrap();
    let writer = connection(&path, false).unwrap();
    let mode: String = writer
        .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    writer
        .execute_batch("CREATE TABLE wal_probe(value INTEGER); INSERT INTO wal_probe VALUES(1)")
        .unwrap();
    let mut reader = connection(&path, true).unwrap();
    let tx = reader.transaction().unwrap();
    assert_eq!(schema(&tx).unwrap(), UPDATE_SCHEMA_VERSION);
    assert!(installation_info(&tx).unwrap().active_update_id.is_none());
    let ids = tx
        .prepare("SELECT id FROM activation_finalization_records ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert!(ids.len() >= 4);
    let mut baseline = None;
    assert!(scan(&tx, &mut baseline).unwrap().is_none());
    let baseline = baseline.unwrap();
    assert_eq!(baseline.rows, ids.len() as u64);
    println!(
        "wal baseline rows={} elapsedMs={}",
        baseline.rows, baseline.elapsed_ms
    );
    tx.commit().unwrap();
    let tx = reader.transaction().unwrap();
    let (pending, measured) = timed_blocking(&tx).unwrap();
    assert!(pending.is_none());
    let measured = measured.unwrap();
    assert_eq!(measured.rows, baseline.rows);
    assert_eq!(measured.readers as usize, READERS);
    assert!(timed_blocking(&tx).unwrap().1.is_none());
    println!(
        "wal integrated readers={} rows={} elapsedMs={} prefixSumMs={}",
        measured.readers, measured.rows, measured.elapsed_ms, measured.prefix_ms
    );
    tx.commit().unwrap();
    // The cold supervisor owns a writable connection. Exercise two separate
    // deferred READ transactions and invalidate the old cache before timing.
    #[cfg(feature = "bundled-sqlite")]
    {
        writer.execute("UPDATE wal_probe SET value=3", []).unwrap();
        for round in 0..2 {
            let tx = writer.unchecked_transaction().unwrap();
            assert!(!eligible(&tx));
            assert_eq!(schema(&tx).unwrap(), UPDATE_SCHEMA_VERSION);
            let now = Instant::now();
            let (pending, scan) = timed_blocking(&tx).unwrap();
            assert!(pending.is_none());
            let readers = scan.as_ref().map_or(0, |s| s.readers as usize);
            if round == 0 {
                assert_eq!(scan.unwrap().rows, baseline.rows);
                assert_eq!(readers, READERS);
            } else {
                assert!(scan.is_none());
            }
            println!(
                "wal supervisor round={round} readers={readers} elapsedMs={}",
                now.elapsed().as_millis()
            );
            tx.commit().unwrap();
        }
        writer.execute("UPDATE wal_probe SET value=1", []).unwrap();
    }
    // Each round pins the original before any additional reader. The final round
    // commits a real history gap while the first auxiliary reader is open.
    for scenario in ["stable", "reader-error", "after-last-pin", "between-pins"] {
        let started = Instant::now();
        let tx = reader.transaction().unwrap();
        let key = fingerprint(&tx).unwrap();
        let cache = Mutex::new(None);
        let mut opened = 0;
        let mut fallback = None;
        let completed = AtomicUsize::new(0);
        let outcome = check(&tx, &cache, |c| {
            let parts = partitioned(
                c,
                &ids,
                || {
                    let aux = pin(&path, &key)?;
                    opened += 1;
                    if scenario == "between-pins" && opened == 1 {
                        writer.execute_batch("BEGIN; DROP TRIGGER runtime_replacement_history_retained;
                        DELETE FROM runtime_replacement_history WHERE revision=11 AND id=(SELECT min(id) FROM activation_finalization_records);
                        COMMIT;").unwrap();
                        assert_eq!(writer.changes(), 1);
                    }
                    if scenario == "after-last-pin" && opened == READERS - 1 {
                        writer.execute("UPDATE wal_probe SET value=2", []).unwrap();
                    }
                    Some(aux)
                },
                |conn, part| {
                    if scenario == "reader-error" && part[0] == ids[ids.len() / READERS] {
                        confirmed(conn, &part[..1])?;
                        return None;
                    }
                    let marker: i64 = conn
                        .query_row("SELECT value FROM wal_probe", [], |r| r.get(0))
                        .unwrap();
                    assert_eq!(marker, if scenario == "between-pins" { 2 } else { 1 });
                    let elapsed = confirmed(conn, part)?;
                    completed.fetch_add(part.len(), Ordering::SeqCst);
                    Some(elapsed)
                },
            );
            assert!(cache.lock().unwrap().is_none());
            if parts.is_some() {
                Ok(None)
            } else {
                scan(c, &mut fallback)
            }
        });
        assert!(outcome.unwrap().is_none());
        assert_eq!(cache.lock().unwrap().as_ref(), Some(&key));
        let done = completed.load(Ordering::SeqCst);
        let serial = fallback.map_or(0, |v| v.rows);
        println!(
            "wal {scenario} opened={opened} completed={done} serial={serial} elapsedMs={}",
            started.elapsed().as_millis()
        );
        match scenario {
            "stable" | "after-last-pin" => assert_eq!((opened, done, serial), (3, ids.len(), 0)),
            "reader-error" => assert_eq!(
                (opened, done, serial),
                (
                    3,
                    ids.len() - (ids.len() * 2 / READERS - ids.len() / READERS),
                    baseline.rows
                )
            ),
            _ => assert_eq!((opened, done, serial), (1, 0, baseline.rows)),
        }
        tx.commit().unwrap();
        if scenario == "between-pins" {
            let next = reader.transaction().unwrap();
            assert_ne!(fingerprint(&next).unwrap(), key);
            let err = check_pinned(&next, &cache, |c, key| {
                super::super::super::scan_pinned(c, &mut None, key)
            })
            .unwrap_err();
            assert_eq!(err.message, "Replacement history missing/oversized");
            assert_eq!(cache.lock().unwrap().as_ref(), Some(&key));
            println!("wal next rejected missing revision; cache unchanged");
        }
    }
    drop(reader);
    drop(writer);
    scratch.close().unwrap();
    verify();
}
