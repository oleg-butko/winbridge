//! Readonly comparison for an admitted writer which never reached finalization.
//! These checks do not restore files, release a lease or mint execution authority.
use super::{require_same_journal_except, same_rows, Result};
use crate::activation::{writer, ActivationWriterRecord, ActivationWriterState};
use rusqlite::Connection;
use winbridge_protocol::update::{StateBackupAuthority, WorkerJournalActivationReceipt};

fn authority(db: &Connection) -> Result<StateBackupAuthority> {
    let row: (String, i64, String) = db
        .query_row(
            "SELECT incarnation,epoch,authority FROM journal_authority WHERE singleton=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?;
    let count: i64 = db
        .query_row("SELECT count(*) FROM journal_authority", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if row.1 < 1 || count != 1 {
        return Err("Recovery authority header is invalid".into());
    }
    let mut bytes = b"winbridge.worker-state-authority.v1\n".to_vec();
    bytes.extend(serde_json::to_vec(&(&row.0, row.1 as u64, &row.2)).map_err(|e| e.to_string())?);
    Ok(StateBackupAuthority {
        incarnation: row.0,
        epoch: row.1 as u64,
        fingerprint_sha256: crate::sha256(&bytes),
    })
}

pub(crate) fn receipt(record: &ActivationWriterRecord) -> Result<&WorkerJournalActivationReceipt> {
    record.validate()?;
    match &record.state {
        ActivationWriterState::Confirmed { receipt } => Ok(receipt),
        _ => Err("Readonly activation recovery requires a confirmed writer".into()),
    }
}

/// The caller must obtain `record` from the validated original updater graph and
/// retain its owner lock. Only three EXACT, receipt-bound metadata changes are
/// allowed. Every other table, schema and output byte must still match backup.
pub(crate) fn require_worker_snapshot(
    current: &Connection,
    saved: &Connection,
    record: &ActivationWriterRecord,
) -> Result<()> {
    require_writer_delta(current, saved, record)?;
    require_same_journal_except(current, saved, WRITER_TABLES)
}

pub(super) const WRITER_TABLES: &[&str] = &[
    "journal_authority",
    "resource_policy",
    "worker_journal_activations",
];

pub(super) fn require_writer_delta(
    current: &Connection,
    saved: &Connection,
    record: &ActivationWriterRecord,
) -> Result<()> {
    let result = receipt(record)?;
    let command = &record.command;
    if authority(saved)? != command.binding.expected_authority
        || authority(current)? != result.authority
    {
        return Err("Readonly recovery writer/header does not match its receipt".into());
    }
    let policy = |db: &Connection| -> Result<(i64, Option<String>)> {
        let count: i64 = db
            .query_row("SELECT count(*) FROM resource_policy", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if count != 1 {
            return Err("Recovery policy row count differs".into());
        }
        db.query_row(
            "SELECT epoch,policy FROM resource_policy WHERE singleton=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())
    };
    let old_policy = policy(saved)?;
    let current_policy = policy(current)?;
    if old_policy.0 != command.binding.expected_authority.epoch as i64
        || current_policy.0 != result.authority.epoch as i64
        || old_policy.1 != current_policy.1
    {
        return Err("Resource policy changed beyond the admitted writer epoch".into());
    }
    let id = &command.binding.update_id;
    let exists: bool = saved
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM worker_journal_activations WHERE update_id=?1)",
            [id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if exists
        || !same_rows(
            current,
            "SELECT _rowid_,* FROM worker_journal_activations WHERE update_id<>?1 ORDER BY _rowid_",
            [id],
            saved,
            "SELECT _rowid_,* FROM worker_journal_activations ORDER BY _rowid_",
        )
        .map_err(|e| e.to_string())?
    {
        return Err("Prior journal activation history changed".into());
    }
    let row:(String,String,String,String)=current.query_row("SELECT command_id,command_sha256,command,receipt FROM worker_journal_activations WHERE update_id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(|e|e.to_string())?;
    if row.0 != command.command_id
        || row.1 != writer::command_sha256(command)?
        || serde_json::from_str::<serde_json::Value>(&row.2).map_err(|e| e.to_string())?
            != serde_json::to_value(command).map_err(|e| e.to_string())?
        || serde_json::from_str::<serde_json::Value>(&row.3).map_err(|e| e.to_string())?
            != serde_json::to_value(result).map_err(|e| e.to_string())?
    {
        return Err("Current activation metadata differs from the admitted writer".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Connection, Connection, ActivationWriterRecord) {
        let (graph, _, _) = crate::activation::lifetime::test_fixture();
        let mut record = graph.writer;
        let before = Connection::open_in_memory().unwrap();
        let after = Connection::open_in_memory().unwrap();
        let incarnation = record
            .command
            .binding
            .expected_authority
            .incarnation
            .clone();
        let epoch = record.command.binding.expected_authority.epoch;
        for (db, epoch, owner) in [(&before, epoch, "old"), (&after, epoch + 1, "new")] {
            db.execute_batch("CREATE TABLE journal_authority(singleton INTEGER PRIMARY KEY,incarnation TEXT,epoch INTEGER,authority TEXT);CREATE TABLE resource_policy(singleton INTEGER PRIMARY KEY,epoch INTEGER,policy TEXT);CREATE TABLE worker_journal_activations(update_id TEXT PRIMARY KEY,command_id TEXT,command_sha256 TEXT,command TEXT,receipt TEXT);CREATE TABLE tasks(id TEXT,record TEXT);CREATE TABLE output(task TEXT,bytes BLOB);INSERT INTO tasks VALUES('task','preserve events');INSERT INTO output VALUES('task',x'00ff');INSERT INTO worker_journal_activations VALUES('prior','key','hash','{}','{}');").unwrap();
            db.execute(
                "INSERT INTO journal_authority VALUES(1,?1,?2,?3)",
                rusqlite::params![incarnation, epoch as i64, owner],
            )
            .unwrap();
            db.execute(
                "INSERT INTO resource_policy VALUES(1,?1,NULL)",
                [epoch as i64],
            )
            .unwrap();
        }
        record.command.binding.expected_authority = authority(&before).unwrap();
        let ActivationWriterState::Confirmed { receipt } = &mut record.state else {
            panic!("confirmed fixture")
        };
        receipt.authority = authority(&after).unwrap();
        receipt.command_sha256 = writer::command_sha256(&record.command).unwrap();
        after
            .execute(
                "INSERT INTO worker_journal_activations VALUES(?1,?2,?3,?4,?5)",
                rusqlite::params![
                    record.command.binding.update_id,
                    record.command.command_id,
                    receipt.command_sha256,
                    serde_json::to_string(&record.command).unwrap(),
                    serde_json::to_string(receipt).unwrap()
                ],
            )
            .unwrap();
        (before, after, record)
    }
    #[test]
    fn accepts_only_the_admitted_metadata_without_changing_current_authority() {
        let (old, current, record) = fixture();
        let header = authority(&current).unwrap();
        require_worker_snapshot(&current, &old, &record).unwrap();
        assert_eq!(authority(&current).unwrap(), header);
    }
    #[test]
    fn refuses_new_work_changed_output_policy_or_activation_history() {
        for change in [
            "UPDATE tasks SET record='changed'",
            "UPDATE output SET bytes=x'0102'",
            "UPDATE resource_policy SET policy='{}'",
            "UPDATE journal_authority SET epoch=epoch+1",
            "UPDATE worker_journal_activations SET receipt='{}' WHERE update_id<>'prior'",
            "INSERT INTO worker_journal_activations VALUES('foreign','x','x','{}','{}')",
        ] {
            let (old, current, record) = fixture();
            current.execute_batch(change).unwrap();
            assert!(
                require_worker_snapshot(&current, &old, &record).is_err(),
                "{change}"
            );
        }
    }
}
