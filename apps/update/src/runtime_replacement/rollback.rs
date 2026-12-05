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
        if kind != "table" {
            continue;
        }
        let quoted = name.replace('"', "\"\"");
        let sql = format!("SELECT _rowid_, * FROM main.\"{quoted}\" ORDER BY _rowid_");
        let mut current_statement = current.prepare(&sql).map_err(error)?;
        let mut saved_statement = saved.prepare(&sql).map_err(error)?;
        let columns = saved_statement.column_count();
        let mut current_rows = current_statement.query([]).map_err(error)?;
        let mut saved_rows = saved_statement.query([]).map_err(error)?;
        loop {
            match (
                current_rows.next().map_err(error)?,
                saved_rows.next().map_err(error)?,
            ) {
                (Some(a), Some(b)) => {
                    for col in 0..columns {
                        if a.get_ref(col).map_err(error)? != b.get_ref(col).map_err(error)? {
                            return Err(format!(
                                "Worker journal changed after final backup: {name}"
                            ));
                        }
                    }
                }
                (None, None) => break,
                _ => return Err(format!("Worker journal changed after final backup: {name}")),
            }
        }
    }
    Ok(())
}

#[cfg(all(windows, feature = "update-validation"))]
mod windows;
#[cfg(all(windows, feature = "update-validation"))]
pub use windows::{finish_fixture_rollback, restore_runtime_files};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact::ImageEvidence;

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
