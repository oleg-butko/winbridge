//! Recover the original file set without replaying the interrupted replacement.
use super::Result;
use crate::runtime_exchange::FileExchangeState;
use rusqlite::Connection;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RuntimeImage {
    Original,
    Missing,
    Candidate,
}

/// The only ambiguous OS effects are a rename issued without its receipt.
/// Match the actual locations to the saved causal prefix before planning any move.
fn plan_file(
    state: &FileExchangeState,
    live: RuntimeImage,
    original_retained: bool,
    candidate_prepared: bool,
) -> Result<(bool, bool)> {
    use FileExchangeState::*;
    use RuntimeImage::*;
    let phase = match state {
        Indeterminate { previous, .. } => previous.as_ref(),
        phase => phase,
    };
    match (phase, live, original_retained, candidate_prepared) {
        (Prepared {} | RetireIssued {}, Original, false, true) => Ok((false, false)),
        (RetireIssued {} | Retired { .. } | PlaceIssued { .. }, Missing, true, true) => {
            Ok((false, true))
        }
        (PlaceIssued { .. } | Installed { .. }, Candidate, true, false) => Ok((true, true)),
        _ => Err("Runtime files do not match the recorded replacement prefix".into()),
    }
}

fn require_same_journal(current: &Connection, saved: &Connection) -> Result<()> {
    require_same_journal_except(current, saved, &[])
}

fn require_same_journal_except(
    current: &Connection,
    saved: &Connection,
    checked: &[&str],
) -> Result<()> {
    let schema = |db: &Connection| -> rusqlite::Result<Vec<(String, String, Option<String>)>> {
        let mut statement =
            db.prepare("SELECT type,name,sql FROM sqlite_schema ORDER BY type,name")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        rows.collect()
    };
    let error = |e: rusqlite::Error| e.to_string();
    for pragma in ["application_id", "user_version"] {
        let read =
            |db: &Connection| db.pragma_query_value(None, pragma, |row| row.get::<_, i32>(0));
        if read(current).map_err(error)? != read(saved).map_err(error)? {
            return Err("Worker journal format changed after final backup".into());
        }
    }
    let tables = schema(saved).map_err(error)?;
    if tables != schema(current).map_err(error)? {
        return Err("Worker journal schema changed after final backup".into());
    }
    for (kind, name, _) in tables {
        if kind != "table" || checked.contains(&name.as_str()) {
            continue;
        }
        let quoted = name.replace('"', "\"\"");
        let sql = format!("SELECT _rowid_, * FROM main.\"{quoted}\" ORDER BY _rowid_");
        if !same_rows(current, &sql, [], saved, &sql).map_err(error)? {
            return Err(format!("Journal changed after final backup: {name}"));
        }
    }
    Ok(())
}

fn same_rows(
    current: &Connection,
    current_sql: &str,
    parameters: impl rusqlite::Params,
    saved: &Connection,
    saved_sql: &str,
) -> rusqlite::Result<bool> {
    let mut current_statement = current.prepare(current_sql)?;
    let mut saved_statement = saved.prepare(saved_sql)?;
    let columns = saved_statement.column_count();
    if current_statement.column_count() != columns {
        return Ok(false);
    }
    let mut current_rows = current_statement.query(parameters)?;
    let mut saved_rows = saved_statement.query([])?;
    loop {
        match (current_rows.next()?, saved_rows.next()?) {
            (Some(a), Some(b)) => {
                for col in 0..columns {
                    if a.get_ref(col)? != b.get_ref(col)? {
                        return Ok(false);
                    }
                }
            }
            (None, None) => return Ok(true),
            _ => return Ok(false),
        }
    }
}

fn require_idle_predecessor(current: &Connection, prior: &Connection, id: &str) -> Result<()> {
    for (table, key, order) in [
        ("updates", "id", "id"),
        ("transitions", "update_id", "sequence"),
    ] {
        let current_sql = format!("SELECT * FROM {table} WHERE {key}<>?1 ORDER BY {order}");
        let prior_sql = format!("SELECT * FROM {table} ORDER BY {order}");
        if !same_rows(current, &current_sql, [id], prior, &prior_sql).map_err(|e| e.to_string())? {
            return Err(
                "Idle updater archive is missing prior history or contains different history"
                    .into(),
            );
        }
    }
    let previous_max: i64 = prior
        .query_row(
            "SELECT coalesce(max(sequence),0) FROM transitions",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let first: Option<i64> = current
        .query_row(
            "SELECT min(sequence) FROM transitions WHERE update_id=?1",
            [id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if first.is_none_or(|sequence| sequence <= previous_max) {
        return Err("Interrupted update does not follow the idle archive history".into());
    }
    Ok(())
}

#[cfg(windows)]
mod windows;
#[cfg(all(windows, feature = "update-validation"))]
pub use windows::{finish_fixture_rollback, restore_runtime_files};
#[cfg(windows)]
pub use windows::{
    inspect_partial_replacement, inspect_released_standard, inspect_unfinalized_standard,
    prepare_rollback_checkpoint, rollback_interrupted_standard, rollback_released_test,
    rollback_unfinalized_standard,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact::ImageEvidence;

    #[test]
    fn idle_archive_cannot_drop_unrelated_updater_history() {
        let current = Connection::open_in_memory().unwrap();
        let prior = Connection::open_in_memory().unwrap();
        for connection in [&current, &prior] {
            connection
                .execute_batch(
                    "CREATE TABLE updates(id TEXT, record TEXT);
                 CREATE TABLE transitions(sequence INTEGER, update_id TEXT, record TEXT);
                 INSERT INTO updates VALUES('old','committed');
                 INSERT INTO transitions VALUES(1,'old','committed');",
                )
                .unwrap();
        }
        current
            .execute_batch(
                "INSERT INTO updates VALUES('original','replacing');
             INSERT INTO transitions VALUES(2,'original','replacing');",
            )
            .unwrap();
        require_idle_predecessor(&current, &prior, "original").unwrap();
        current
            .execute_batch(
                "INSERT INTO updates VALUES('foreign','committed');
             INSERT INTO transitions VALUES(3,'foreign','committed');",
            )
            .unwrap();
        assert!(require_idle_predecessor(&current, &prior, "original").is_err());
    }

    #[test]
    fn additional_worker_output_or_new_authority_blocks_recovery() {
        let current = Connection::open_in_memory().unwrap();
        let saved = Connection::open_in_memory().unwrap();
        for db in [&current, &saved] {
            db.execute_batch(
                "CREATE TABLE output(body BLOB);
                 INSERT INTO output VALUES(x'ff0081');
                 CREATE TABLE authority(epoch INTEGER);
                 INSERT INTO authority VALUES(1);",
            )
            .unwrap();
        }
        require_same_journal(&current, &saved).unwrap();
        current
            .execute("UPDATE output SET body=x'ff0082'", [])
            .unwrap();
        assert!(require_same_journal(&current, &saved)
            .unwrap_err()
            .contains("output"));
        current
            .execute_batch("UPDATE output SET body=x'ff0081'; UPDATE authority SET epoch=2;")
            .unwrap();
        assert!(require_same_journal(&current, &saved)
            .unwrap_err()
            .contains("authority"));
    }

    #[test]
    fn restore_uses_only_file_locations_explained_by_the_saved_prefix() {
        use FileExchangeState::*;
        use RuntimeImage::*;
        let retained = ImageEvidence {
            path: "retained".into(),
            bytes: 1,
            file_identity: "original".into(),
            sha256: "0".repeat(64),
            query_supported: true,
        };
        let place = PlaceIssued { retained };
        assert_eq!(
            plan_file(&Prepared {}, Original, false, true),
            Ok((false, false))
        );
        assert_eq!(
            plan_file(&RetireIssued {}, Missing, true, true),
            Ok((false, true))
        );
        assert_eq!(plan_file(&place, Missing, true, true), Ok((false, true)));
        assert_eq!(plan_file(&place, Candidate, true, false), Ok((true, true)));
        let uncertain = Indeterminate {
            previous: Box::new(RetireIssued {}),
            reason: "interrupted".into(),
        };
        assert_eq!(
            plan_file(&uncertain, Missing, true, true),
            Ok((false, true))
        );
        assert!(plan_file(&Prepared {}, Missing, true, true).is_err());
        assert!(plan_file(&RetireIssued {}, Candidate, true, false).is_err());
        assert!(plan_file(&place, Candidate, true, true).is_err());
        assert!(plan_file(&place, Candidate, false, false).is_err());
    }
}

mod released;
mod unfinalized;
