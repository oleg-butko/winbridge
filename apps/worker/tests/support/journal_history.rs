//! Snapshot the exact history rows for both Main25 and fast portable regressions.
//! The optional normalization validates only resource_policy.epoch. All other
//! values remain in the digest; an unexpected table shape is an error.
use rusqlite::{Connection, OpenFlags};
use serde_json::json;
use std::path::Path;
use winbridge_worker::store::Store;

pub fn snapshot(path: &Path, policy_epoch: Option<(u64, u64)>) -> serde_json::Value {
    snapshot_inner(path, policy_epoch, None)
}
/// Exclude only this generation's separately validated activation receipt.
/// Every earlier receipt remains byte-for-byte part of the history digest.
pub fn snapshot_retaining_prior_activations(
    path: &Path,
    policy_epoch: Option<(u64, u64)>,
    current_update: &str,
) -> serde_json::Value {
    assert!(!current_update.is_empty());
    snapshot_inner(path, policy_epoch, Some(current_update))
}
fn snapshot_inner(
    path: &Path,
    policy_epoch: Option<(u64, u64)>,
    current_update: Option<&str>,
) -> serde_json::Value {
    if let Some((before, after)) = policy_epoch {
        assert_eq!(before.checked_add(1), Some(after));
    }
    let mut c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    c.execute_batch("PRAGMA query_only=ON").unwrap();
    let tx = c.transaction().unwrap();
    let names: Vec<String> = tx.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name != 'journal_authority' AND (name != 'worker_journal_activations' OR ?1) ORDER BY name").unwrap()
        .query_map([current_update.is_some()], |r| r.get(0)).unwrap().collect::<Result<_,_>>().unwrap();
    assert!(
        current_update.is_none()
            || names
                .iter()
                .any(|name| name == "worker_journal_activations")
    );
    let mut data = Vec::new();
    let mut policy_checked = false;
    for name in names {
        assert!(name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
        let retain = name == "worker_journal_activations" && current_update.is_some();
        let mut q = tx
            .prepare(&format!(
                "SELECT * FROM {name} {} ORDER BY rowid",
                if retain {
                    "WHERE update_id IS NULL OR update_id != ?1"
                } else {
                    ""
                }
            ))
            .unwrap();
        if retain {
            assert_eq!(
                q.column_names(),
                [
                    "update_id",
                    "command_id",
                    "command_sha256",
                    "command",
                    "receipt"
                ]
            );
        }
        let columns = q.column_count();
        let parameters = current_update.filter(|_| retain);
        let mut cursor = q.query(rusqlite::params_from_iter(parameters)).unwrap();
        let mut rows = Vec::new();
        while let Some(row) = cursor.next().unwrap() {
            rows.push(
                (0..columns)
                    .map(|i| row.get::<_, rusqlite::types::Value>(i))
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap(),
            );
        }
        drop(cursor);
        if let Some((before, after)) = policy_epoch.filter(|_| name == "resource_policy") {
            assert_eq!(q.column_names(), ["singleton", "epoch", "policy"]);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0][0], rusqlite::types::Value::Integer(1));
            assert_eq!(
                rows[0][1],
                rusqlite::types::Value::Integer(i64::try_from(after).unwrap())
            );
            rows[0][1] = rusqlite::types::Value::Integer(i64::try_from(before).unwrap());
            policy_checked = true;
        }
        data.push((name, format!("{rows:?}")));
    }
    assert!(policy_epoch.is_none() || policy_checked);
    let tasks: i64 = tx
        .query_row("SELECT count(*) FROM tasks", [], |r| r.get(0))
        .unwrap();
    let output: i64 = tx
        .query_row("SELECT count(*) FROM output", [], |r| r.get(0))
        .unwrap();
    tx.commit().unwrap();
    json!({"sha256":winbridge_update::sha256(&serde_json::to_vec(&data).unwrap()),"tasks":tasks,"output":output})
}
/// Exercise real current-schema SQLite; no process/IPC/activation proof is claimed.
pub fn assert_reconciliation_contract() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("journal.sqlite");
    let mut store = Store::open(&path).unwrap();
    let request = serde_json::from_value(json!({"protocolVersion":1,"requestId":"history",
        "projectId":"fixture","idempotencyKey":"history","timeoutMs":1000,
        "command":{"kind":"direct","executable":"not-executed","arguments":[],"workingDirectory":"."}})).unwrap();
    let task = store
        .accept(
            request,
            winbridge_protocol::ResolvedCommand {
                executable: "not-executed".into(),
                arguments: vec![],
                working_directory: temp.path().to_str().unwrap().into(),
                timeout_ms: 1000,
            },
            None,
        )
        .unwrap();
    let original_output = b"preserved output";
    store
        .append_output(
            &task.task_id,
            winbridge_protocol::OutputStream::Stdout,
            0,
            original_output,
            1024,
        )
        .unwrap();
    drop(store);
    let baseline = snapshot(&path, None);
    assert_eq!(baseline["tasks"], 1);
    assert_eq!(baseline["output"], 1);
    let c = Connection::open(&path).unwrap();
    c.execute("UPDATE resource_policy SET epoch=1", []).unwrap();
    assert_ne!(snapshot(&path, None), baseline);
    assert_eq!(snapshot(&path, Some((0, 1))), baseline);
    assert_eq!(
        c.query_row("SELECT epoch FROM resource_policy", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    c.execute("UPDATE output SET bytes=?1", [b"corrupt output".as_slice()])
        .unwrap();
    assert_ne!(snapshot(&path, Some((0, 1))), baseline);
    c.execute("UPDATE output SET bytes=?1", [original_output.as_slice()])
        .unwrap();
    assert_eq!(snapshot(&path, Some((0, 1))), baseline);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        snapshot(&path, Some((0, 2)))
    }))
    .is_err());
    c.execute("UPDATE resource_policy SET policy='{}'", [])
        .unwrap();
    assert_ne!(snapshot(&path, Some((0, 1))), baseline);
    c.execute("UPDATE resource_policy SET epoch=2", []).unwrap();
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        snapshot(&path, Some((0, 1)))
    }))
    .is_err());
    c.execute("UPDATE resource_policy SET epoch=1", []).unwrap();
    c.execute("ALTER TABLE resource_policy ADD COLUMN unexpected TEXT", [])
        .unwrap();
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        snapshot(&path, Some((0, 1)))
    }))
    .is_err());
    assert_prior_activation_contract();
}

fn assert_prior_activation_contract() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("history.sqlite");
    drop(Store::open(&path).unwrap());
    let c = Connection::open(&path).unwrap();
    // Synthetic receipt contents exercise only history preservation, never an
    // activation permit. Typed receipt validation remains in the native caller.
    // Keep real FK enforcement on every platform (the bundled Windows SQLite
    // enables it by default). Seed inert parent rows before the baseline so
    // receipt mutations cannot accidentally change unrelated history.
    c.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    assert_eq!(
        c.query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    for id in ["prior", "current", "changed", "unexpected"] {
        c.execute(
            "INSERT INTO worker_update_leases VALUES(?1,'{}',0,'released',0,'{}')",
            [id],
        )
        .unwrap();
    }
    let insert = |id: &str| {
        c.execute(
            "INSERT INTO worker_journal_activations VALUES(?1,?2,?3,?4,?5)",
            rusqlite::params![id, format!("command-{id}"), "a".repeat(64), "{}", "{}"],
        )
        .unwrap();
    };
    insert("prior");
    assert_eq!(
        c.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r
            .get::<_, i64>(
            0
        ))
        .unwrap(),
        0
    );
    let before = snapshot_retaining_prior_activations(&path, None, "current");
    insert("current");
    assert_eq!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    c.execute("UPDATE resource_policy SET epoch=1", []).unwrap();
    assert_eq!(
        snapshot_retaining_prior_activations(&path, Some((0, 1)), "current"),
        before
    );
    assert_ne!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    c.execute("UPDATE resource_policy SET epoch=0", []).unwrap();
    assert_ne!(
        snapshot_retaining_prior_activations(&path, None, "prior"),
        before
    );
    c.execute_batch("DROP TRIGGER worker_journal_activation_immutable; DROP TRIGGER worker_journal_activation_retained;").unwrap();
    for column in ["command_id", "command_sha256", "command", "receipt"] {
        let old: String = c
            .query_row(
                &format!("SELECT {column} FROM worker_journal_activations WHERE update_id='prior'"),
                [],
                |r| r.get(0),
            )
            .unwrap();
        let changed = if column == "command_sha256" {
            "b".repeat(64)
        } else {
            "{\"changed\":true}".into()
        };
        c.execute(
            &format!("UPDATE worker_journal_activations SET {column}=?1 WHERE update_id='prior'"),
            [&changed],
        )
        .unwrap();
        assert_ne!(
            snapshot_retaining_prior_activations(&path, None, "current"),
            before
        );
        c.execute(
            &format!("UPDATE worker_journal_activations SET {column}=?1 WHERE update_id='prior'"),
            [&old],
        )
        .unwrap();
        assert_eq!(
            snapshot_retaining_prior_activations(&path, None, "current"),
            before
        );
    }
    c.execute(
        "UPDATE worker_journal_activations SET update_id='changed' WHERE update_id='prior'",
        [],
    )
    .unwrap();
    assert_ne!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    c.execute(
        "UPDATE worker_journal_activations SET update_id='prior' WHERE update_id='changed'",
        [],
    )
    .unwrap();
    insert("unexpected");
    assert_ne!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    c.execute(
        "DELETE FROM worker_journal_activations WHERE update_id='unexpected'",
        [],
    )
    .unwrap();
    assert_eq!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    c.execute(
        "DELETE FROM worker_journal_activations WHERE update_id='prior'",
        [],
    )
    .unwrap();
    assert_ne!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    insert("prior");
    c.execute(
        "INSERT INTO worker_journal_activations VALUES(NULL,'null-id',?1,'{}','{}')",
        ["a".repeat(64)],
    )
    .unwrap();
    assert_ne!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    c.execute(
        "DELETE FROM worker_journal_activations WHERE update_id IS NULL",
        [],
    )
    .unwrap();
    assert_eq!(
        snapshot_retaining_prior_activations(&path, None, "current"),
        before
    );
    c.execute(
        "ALTER TABLE worker_journal_activations ADD COLUMN unexpected TEXT",
        [],
    )
    .unwrap();
    assert!(
        std::panic::catch_unwind(|| snapshot_retaining_prior_activations(&path, None, "current"))
            .is_err()
    );
    c.execute("DROP TABLE worker_journal_activations", [])
        .unwrap();
    assert!(
        std::panic::catch_unwind(|| snapshot_retaining_prior_activations(&path, None, "current"))
            .is_err()
    );
}
