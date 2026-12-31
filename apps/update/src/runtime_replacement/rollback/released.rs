//! A persisted Release is only a worker journal delta. It cannot prove Active.
use super::{require_same_journal_except, unfinalized};
use super::{same_rows, Result};
use crate::activation::finalization;
#[cfg(windows)]
use crate::activation::ActivationWriterRecord;
use rusqlite::{params, Connection};
use winbridge_protocol::update::{WorkerFinalizationCommand, WorkerUpdateLease, WorkerUpdatePhase};

#[cfg(windows)]
pub(super) fn compare(
    current: &Connection,
    saved: &Connection,
    writer: &ActivationWriterRecord,
    command: &WorkerFinalizationCommand,
    prior: &WorkerUpdateLease,
) -> Result<()> {
    unfinalized::require_writer_delta(current, saved, writer)?;
    compare_after_writer(current, saved, command, prior)
}

fn compare_after_writer(
    current: &Connection,
    saved: &Connection,
    command: &WorkerFinalizationCommand,
    prior: &WorkerUpdateLease,
) -> Result<()> {
    require_release(current, saved, command, prior)?;
    let mut checked = unfinalized::WRITER_TABLES.to_vec();
    checked.extend(["worker_update_leases", "worker_update_commands"]);
    require_same_journal_except(current, saved, &checked)
}

fn encode(v: &impl serde::Serialize) -> Result<String> {
    serde_json::to_string(v).map_err(|e| e.to_string())
}

fn require_release(
    current: &Connection,
    saved: &Connection,
    command: &WorkerFinalizationCommand,
    prior: &WorkerUpdateLease,
) -> Result<()> {
    let release = finalization::release_command(command)?;
    let id = &prior.spec.update_id;
    let key = &release.command_id;
    if id != &command.binding.lifetime_command.binding.update_id
        || prior.revision != release.expected_revision
        || prior.phase != WorkerUpdatePhase::Quiesced
    {
        return Err("Shutdown lease differs from V8".into());
    }
    let error = |e: rusqlite::Error| e.to_string();
    let lease = |db: &Connection, active: i64, expected: &WorkerUpdateLease| -> Result<i64> {
        db.query_row(
            "SELECT rowid FROM worker_update_leases WHERE id=?1 AND spec=?2
            AND revision=?3 AND phase=?4 AND active=?5 AND record=?6",
            params![
                id,
                encode(&expected.spec)?,
                i64::try_from(expected.revision).map_err(|e| e.to_string())?,
                encode(&expected.phase)?,
                active,
                encode(expected)?
            ],
            |r| r.get(0),
        )
        .map_err(error)
    };
    let old = lease(saved, 1, prior)?;
    let (payload, raw): (String, String) = current
        .query_row(
            "SELECT payload,receipt FROM worker_update_commands WHERE update_id=?1 AND key=?2",
            [id, key],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(error)?;
    let actual: WorkerUpdateLease = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let mut expected = prior.clone();
    expected.phase = WorkerUpdatePhase::Released;
    expected.revision = prior.revision.checked_add(1).ok_or("Revision overflow")?;
    expected.updated_at_ms = actual.updated_at_ms;
    expected.reason = release.reason.clone();
    if payload != encode(&release)?
        || raw != encode(&expected)?
        || expected.updated_at_ms < command.issued_at_ms.max(prior.updated_at_ms)
        || expected.updated_at_ms > winbridge_core::update::MAX_UPDATE_COUNTER
        || lease(current, 0, &expected)? != old
    {
        return Err("Release differs from the original V8 decision".into());
    }
    // Both leases were verified at the same rowid. Compare every other
    // row, including malformed entries with a NULL id.
    let other =
        format!("SELECT rowid,* FROM worker_update_leases WHERE rowid<>{old} ORDER BY rowid");
    let commands = "SELECT rowid,* FROM worker_update_commands
        WHERE update_id IS NOT ?1 OR key IS NOT ?2 ORDER BY rowid";
    if !same_rows(current, &other, [], saved, &other).map_err(error)?
        || !same_rows(
            current,
            commands,
            [id, key],
            saved,
            "SELECT rowid,* FROM worker_update_commands ORDER BY rowid",
        )
        .map_err(error)?
    {
        return Err("Unrelated worker update history changed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_one_exact_release_may_differ_from_shutdown() {
        let f = finalization::test_fixture();
        let crate::shutdown::ShutdownDeliveryState::Exited { receipt, .. } = f.shutdown.delivery
        else {
            panic!()
        };
        let prior = receipt.lease;
        let after = f.receipt.released_lease;
        let saved = Connection::open_in_memory().unwrap();
        let current = Connection::open_in_memory().unwrap();
        for (db, lease, active) in [(&saved, &prior, 1), (&current, &after, 0)] {
            db.execute_batch("CREATE TABLE output(task TEXT,bytes BLOB);
             INSERT INTO output VALUES('earlier',x'00ff');
             CREATE TABLE worker_update_leases(id TEXT PRIMARY KEY,spec TEXT,revision INTEGER,phase TEXT,active INTEGER,record TEXT);
             CREATE TABLE worker_update_commands(update_id TEXT,key TEXT,payload TEXT,receipt TEXT,PRIMARY KEY(update_id,key));
             INSERT INTO worker_update_commands VALUES('other','key','payload','receipt');
             INSERT INTO worker_update_leases VALUES('other','spec',1,'phase',0,'record');").unwrap();
            db.execute(
                "INSERT INTO worker_update_leases VALUES(?,?,?,?,?,?)",
                params![
                    lease.spec.update_id,
                    encode(&lease.spec).unwrap(),
                    lease.revision as i64,
                    encode(&lease.phase).unwrap(),
                    active,
                    encode(lease).unwrap()
                ],
            )
            .unwrap();
        }
        let check = || compare_after_writer(&current, &saved, &f.command, &prior);
        assert!(check().is_err());
        let release = finalization::release_command(&f.command).unwrap();
        current
            .execute(
                "INSERT INTO worker_update_commands VALUES(?,?,?,?)",
                params![
                    prior.spec.update_id,
                    release.command_id,
                    encode(&release).unwrap(),
                    encode(&after).unwrap()
                ],
            )
            .unwrap();
        check().unwrap();
        for change in [
            "UPDATE output SET bytes=x'ff00'",
            "INSERT INTO output VALUES('new',x'ff')",
            "CREATE TABLE changed(id TEXT)",
            "UPDATE worker_update_commands SET payload='{}' WHERE update_id!='other'",
            "UPDATE worker_update_commands SET receipt='{}' WHERE update_id!='other'",
            "UPDATE worker_update_commands SET key='another' WHERE update_id!='other'",
            "UPDATE worker_update_commands SET receipt='changed' WHERE update_id='other'",
            "INSERT INTO worker_update_commands VALUES('extra','key','payload','receipt')",
            "INSERT INTO worker_update_leases VALUES(NULL,'spec',1,'phase',0,'record')",
            "UPDATE worker_update_leases SET active=1 WHERE id!='other'",
            "UPDATE worker_update_leases SET revision=revision+1 WHERE id='other'",
            "UPDATE worker_update_leases SET rowid=12 WHERE id!='other'",
        ] {
            current.execute_batch("BEGIN").unwrap();
            current.execute_batch(change).unwrap();
            assert!(check().is_err(), "{change}");
            current.execute_batch("ROLLBACK").unwrap();
        }
        saved
            .execute(
                "INSERT INTO worker_update_commands VALUES(?,?,?,?)",
                params![
                    prior.spec.update_id,
                    release.command_id,
                    encode(&release).unwrap(),
                    encode(&after).unwrap()
                ],
            )
            .unwrap();
        assert!(check().is_err());
    }
}
