//! Schema27 GUI outbox. Separate revisions preserve the exact root binding
//! while commands are pending. Database observations are never physical permits.
use super::*;
use crate::desktop_exit::{self as data, *};
use std::time::Instant;
use winbridge_protocol::update::*;

fn bad(message: impl Into<String>) -> JournalError {
    fail(JournalErrorCode::Corrupt, message)
}

#[cfg(test)]
#[path = "desktop_exit_tests.rs"]
mod tests;

/// Test-only synthetic prior DDL, never a genuine old SDK writer/compatibility
/// proof. Keep schema25/26 fixtures free of the schema27 tables and triggers.
#[cfg(test)]
pub(in crate::journal) fn synthetic_prior_schema(c: &Connection, version: u32) {
    assert_eq!(schema(c).unwrap(), 27);
    assert!(matches!(version, 25..=27));
    if version < 27 {
        c.execute_batch("DROP TRIGGER desktop_exit_intent_immutable;DROP TRIGGER desktop_exit_intent_retained;DROP TRIGGER desktop_exit_record_identity;DROP TRIGGER desktop_exit_record_retained;DROP TRIGGER desktop_exit_history_immutable;DROP TRIGGER desktop_exit_history_retained;DROP TABLE desktop_exit_history;DROP TABLE desktop_exit_records;DROP TABLE desktop_exit_intents;").unwrap();
    }
    if version == 25 {
        c.execute_batch("DROP TABLE bridge_admissions;").unwrap();
    }
    c.pragma_update(None, "user_version", version).unwrap();
}
pub(super) fn migrate(c: &Connection) -> Result<()> {
    c.execute_batch(r#"
CREATE TABLE desktop_exit_intents(id TEXT PRIMARY KEY REFERENCES updates(id),request_id TEXT NOT NULL UNIQUE,root_record TEXT NOT NULL CHECK(json_valid(root_record)),record TEXT NOT NULL CHECK(json_valid(record)));
CREATE TABLE desktop_exit_records(id TEXT PRIMARY KEY REFERENCES desktop_exit_intents(id),revision INTEGER NOT NULL CHECK(revision BETWEEN 0 AND 6),record TEXT NOT NULL CHECK(json_valid(record)));
CREATE TABLE desktop_exit_history(id TEXT NOT NULL REFERENCES desktop_exit_intents(id),revision INTEGER NOT NULL CHECK(revision BETWEEN 0 AND 6),record TEXT NOT NULL CHECK(json_valid(record)),PRIMARY KEY(id,revision));
CREATE TRIGGER desktop_exit_intent_immutable BEFORE UPDATE ON desktop_exit_intents BEGIN SELECT RAISE(ABORT,'Desktop exit intent immutable');END;
CREATE TRIGGER desktop_exit_intent_retained BEFORE DELETE ON desktop_exit_intents BEGIN SELECT RAISE(ABORT,'Desktop exit intent retained');END;
CREATE TRIGGER desktop_exit_record_identity BEFORE UPDATE ON desktop_exit_records WHEN NEW.id!=OLD.id OR NEW.revision!=OLD.revision+1 OR json_extract(NEW.record,'$.intent') IS NOT json_extract(OLD.record,'$.intent') OR json_extract(OLD.record,'$.delivery.state') IN ('exited','cancelled','abandoned') BEGIN SELECT RAISE(ABORT,'Desktop exit identity/revision/terminal immutable');END;
CREATE TRIGGER desktop_exit_record_retained BEFORE DELETE ON desktop_exit_records BEGIN SELECT RAISE(ABORT,'Desktop exit record retained');END;
CREATE TRIGGER desktop_exit_history_immutable BEFORE UPDATE ON desktop_exit_history BEGIN SELECT RAISE(ABORT,'Desktop exit history immutable');END;
CREATE TRIGGER desktop_exit_history_retained BEFORE DELETE ON desktop_exit_history BEGIN SELECT RAISE(ABORT,'Desktop exit history retained');END;
PRAGMA user_version=27;
"#).map_err(storage)
}
fn valid_step(old: &DesktopExitRecord, next: &DesktopExitRecord) -> Result<()> {
    use DesktopExitDelivery as D;
    old.validate().map_err(bad)?;
    next.validate().map_err(bad)?;
    let expected = match &next.delivery {
        D::SaveIssued { at_ms } => old.issue_save(*at_ms),
        D::SaveUncertain { at_ms, reason, .. } | D::ExitUncertain { at_ms, reason, .. } => {
            old.uncertain(*at_ms, reason.clone())
        }
        D::Saved { at_ms, receipt } => old.saved(*at_ms, receipt.as_ref().clone()),
        D::ExitIssued { at_ms, .. } => old.issue_exit(*at_ms),
        D::Exited {
            at_ms, physical, ..
        } => old.exited(*at_ms, physical.clone()),
        D::Cancelled { at_ms, reason } | D::Abandoned { at_ms, reason, .. } => {
            old.cancel_before_exit(*at_ms, reason.clone())
        }
        _ => return Err(bad("Unsupported desktop delivery transition")),
    }
    .map_err(bad)?;
    if expected != *next || next.revision != old.revision + 1 {
        return Err(bad("Desktop delivery is not the exact append-only step"));
    }
    Ok(())
}
fn delivery(
    c: &Connection,
    intent: &DesktopExitIntent,
    mut observe: impl FnMut(&DesktopExitRecord),
) -> Result<DesktopExitRecord> {
    let id = &intent.binding.update_id;
    let (revision, raw): (i64, String) = c
        .query_row(
            "SELECT revision,record FROM desktop_exit_records WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(storage)?;
    let current: DesktopExitRecord = decode(&raw)?;
    current.validate().map_err(bad)?;
    if current.revision != counter(revision)? || current.intent != *intent {
        return Err(bad("Desktop outbox identity/current revision differs"));
    }
    let mut q=c.prepare("SELECT revision,record FROM desktop_exit_history WHERE id=?1 ORDER BY revision LIMIT 8").map_err(storage)?;
    let rows = q
        .query_map([id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(storage)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(storage)?;
    if rows.len() > 7 || rows.len() as u64 != current.revision + 1 {
        return Err(bad("Desktop outbox history missing/oversized"));
    }
    let mut previous = DesktopExitRecord::prepared(intent.clone()).map_err(bad)?;
    for (index, (revision, raw)) in rows.into_iter().enumerate() {
        let next: DesktopExitRecord = decode(&raw)?;
        if revision != index as i64 || next.revision != index as u64 {
            return Err(bad("Desktop outbox history sequence gap"));
        }
        if index == 0 {
            if next != previous {
                return Err(bad("Desktop history must start Prepared"));
            }
        } else {
            valid_step(&previous, &next)?;
        }
        observe(&next);
        previous = next;
    }
    if previous != current {
        return Err(bad("Desktop outbox current/history differs"));
    }
    Ok(current)
}
fn validate_binding(c: &Connection, root: &UpdateRecord, intent: &DesktopExitIntent) -> Result<()> {
    intent.validate().map_err(bad)?;
    let b = &intent.binding;
    let baseline = runtime_baseline::read(c, &root.update_id)?
        .receipt
        .ok_or_else(|| bad("Desktop intent without verified runtime baseline"))?;
    let descriptor = baseline
        .installed
        .manifest
        .artifacts
        .iter()
        .find(|a| a.descriptor.role == winbridge_protocol::ArtifactRole::Desktop)
        .ok_or_else(|| bad("Baseline has no desktop"))?;
    let sup = supervisor::read(c, &b.launch_id)?;
    if b.update_id != root.update_id
        || b.request_sha256 != crate::runtime_baseline::digest(&root.request).map_err(bad)?
        || b.runtime_baseline_sha256 != data::digest(&baseline).map_err(bad)?
        || b.desktop.descriptor != descriptor.descriptor
        || b.desktop.runtime_directory != baseline.installed.runtime_directory
        || b.desktop.runtime_identity != baseline.installed.runtime_identity
        || b.worker.process != baseline.loaded_worker.process
        || b.worker.build != baseline.loaded_worker.descriptor.build
        || sup.spec.update_id != root.update_id
        || sup.spec.worker.as_ref() != Some(&b.worker)
        || sup.process.as_ref() != Some(&b.supervisor)
        || sup.owner_id.as_deref() != Some(b.owner_id.as_str())
        || sup.owner_epoch != Some(b.owner_epoch)
        || sup.spec.config_sha256 != b.updater_config_sha256
    {
        return Err(bad(
            "Desktop intent belongs to another original root/baseline/supervisor/runtime",
        ));
    }
    Ok(())
}
pub(super) fn read(c: &Connection, id: &str) -> Result<Option<DesktopExitRecord>> {
    read_with_history(c, id, |_| {})
}
fn read_with_history(
    c: &Connection,
    id: &str,
    observe: impl FnMut(&DesktopExitRecord),
) -> Result<Option<DesktopExitRecord>> {
    if schema(c)? < 27 {
        return Ok(None);
    }
    let row: Option<(String, String, String)> = c
        .query_row(
            "SELECT request_id,root_record,record FROM desktop_exit_intents WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(storage)?;
    let Some((request_id, root_raw, intent_raw)) = row else {
        return Ok(None);
    };
    let intent: DesktopExitIntent = decode(&intent_raw)?;
    let original: UpdateRecord = decode(&root_raw)?;
    let current = record(c, id)?;
    let historical: String = c
        .query_row(
            "SELECT record FROM transitions WHERE update_id=?1 AND revision=?2",
            params![id, intent.binding.root_revision as i64],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if original != decode::<UpdateRecord>(&historical)?
        || original.phase != UpdatePhase::CandidateVerified
        || original.update_id != id
        || original.revision != intent.binding.root_revision
        || original.request != current.request
        || original.accepted_at_ms != current.accepted_at_ms
        || current.revision < original.revision
        || request_id != intent.request_id
    {
        return Err(bad(
            "Desktop intent original verified root snapshot differs",
        ));
    }
    validate_binding(c, &current, &intent)?;
    delivery(c, &intent, observe).map(Some)
}

fn timing_event(record: &DesktopExitRecord, previous_at_ms: &mut u64) -> serde_json::Value {
    use DesktopExitDelivery as D;
    let state = match &record.delivery {
        D::Prepared => "prepared",
        D::SaveIssued { .. } => "save_issued",
        D::SaveUncertain { .. } => "save_uncertain",
        D::Saved { .. } => "saved",
        D::ExitIssued { .. } => "exit_issued",
        D::ExitUncertain { .. } => "exit_uncertain",
        D::Exited { .. } => "exited",
        D::Cancelled { .. } => "cancelled",
        D::Abandoned { .. } => "abandoned",
    };
    let at_ms = record.updated_at_ms();
    let binding = &record.intent.binding;
    let since_previous = record
        .revision
        .checked_sub(1)
        .map(|_| at_ms - *previous_at_ms);
    *previous_at_ms = at_ms;
    serde_json::json!({
        "revision": record.revision, "state": state, "atMs": at_ms,
        "sinceAdmissionMs": at_ms - binding.admitted_at_ms,
        "sincePreviousMs": since_previous,
        "remainingMs": binding.deadline_at_ms as i64 - at_ms as i64,
        "savedAtMs": match &record.delivery { D::Saved { receipt, .. } => Some(receipt.saved_at_ms), _ => None },
        "processExitObservedAtMs": match &record.delivery { D::Exited { physical, .. } => Some(physical.observed_at_ms), _ => None },
        "reason": match &record.delivery {
            D::SaveUncertain { reason, .. } | D::ExitUncertain { reason, .. }
            | D::Cancelled { reason, .. } | D::Abandoned { reason, .. } => Some(reason),
            _ => None,
        },
    })
}
pub(super) fn before_root(c: &Connection, id: &str, event: UpdateEvent) -> Result<()> {
    let Some(outbox) = read(c, id)? else {
        return Ok(());
    };
    let allowed = match outbox.delivery {
        DesktopExitDelivery::Exited { .. } => true,
        // No exit permission exists in these states. Abort/fail/defer competes
        // with issue_desktop_exit in the same SQLite writer transaction: once
        // the root moves, that original permit can never issue Exit. Retain the
        // original save outcome verbatim; abort does not claim a GUI cancellation.
        DesktopExitDelivery::Prepared
        | DesktopExitDelivery::SaveIssued { .. }
        | DesktopExitDelivery::SaveUncertain { .. }
        | DesktopExitDelivery::Saved { .. }
        | DesktopExitDelivery::Cancelled { .. }
        | DesktopExitDelivery::Abandoned { .. } => matches!(
            event,
            UpdateEvent::BeginAbort
                | UpdateEvent::AbortCompleted
                | UpdateEvent::Fail
                | UpdateEvent::Defer
        ),
        _ => false,
    };
    if !allowed {
        return Err(fail(
            JournalErrorCode::InstallationBusy,
            "Desktop save/exit remains pending or abandoned; no unrelated root transition/cutover",
        ));
    }
    Ok(())
}
fn require(
    c: &Connection,
    a: &UpdateAuthority,
    s: &SupervisorRecord,
    intent: &DesktopExitIntent,
) -> Result<()> {
    check_authority(c, a)?;
    runtime_baseline::current_supervisor(c, a, s)?;
    let root = record(c, &intent.binding.update_id)?;
    let b = &intent.binding;
    if root.phase != UpdatePhase::CandidateVerified
        || root.revision != b.root_revision
        || b.owner_id != a.owner_id()
        || b.owner_epoch != a.epoch()
        || b.launch_id != s.spec.launch_id
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Original desktop root/owner/revision changed; no rebind",
        ));
    }
    validate_binding(c, &root, intent)
}
fn persist(c: &Connection, old: &DesktopExitRecord, next: &DesktopExitRecord) -> Result<()> {
    valid_step(old, next)?;
    let id = &old.intent.binding.update_id;
    one(c.execute("UPDATE desktop_exit_records SET revision=?1,record=?2 WHERE id=?3 AND revision=?4 AND record=?5",params![next.revision as i64,encode(next)?,id,old.revision as i64,encode(old)?]).map_err(storage)?)?;
    one(c
        .execute(
            "INSERT INTO desktop_exit_history VALUES(?1,?2,?3)",
            params![id, next.revision as i64, encode(next)?],
        )
        .map_err(storage)?)?;
    if delivery(c, &old.intent, |_| {})? != *next {
        return Err(bad("Desktop write/readback ignored; no ACK"));
    }
    Ok(())
}
impl UpdateJournal {
    /// One original-owner snapshot: absent outbox is a necessary condition,
    /// never physical no-GUI proof. The caller must still hold its launch gate.
    #[cfg(any(windows, test))]
    pub(crate) fn headless_desktop_snapshot(
        &self,
        owner: &UpdateAuthority,
        supervisor: &SupervisorRecord,
    ) -> Result<UpdateRecord> {
        self.check_source_authority(owner)?;
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        if super::supervisor::read(&tx, &supervisor.spec.launch_id)? != *supervisor {
            return Err(bad("Original headless supervisor changed"));
        }
        let root = record(&tx, &supervisor.spec.update_id)?;
        if read(&tx, &root.update_id)?.is_some() {
            return Err(bad("Existing Desktop intent forbids headless fallback"));
        }
        tx.commit().map_err(storage)?;
        Ok(root)
    }
    /// Read the original source connection as one snapshot before consuming
    /// physical GUI custody. These rows alone cannot construct that custody.
    #[cfg(windows)]
    pub(crate) fn desktop_replacement_snapshot(
        &self,
        owner: &UpdateAuthority,
        supervisor: &SupervisorRecord,
    ) -> Result<(UpdateRecord, DesktopExitRecord)> {
        self.check_source_authority(owner)?;
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        if super::supervisor::read(&tx, &supervisor.spec.launch_id)? != *supervisor {
            return Err(bad(
                "Original desktop supervisor changed before replacement",
            ));
        }
        let root = record(&tx, &supervisor.spec.update_id)?;
        let desktop =
            read(&tx, &root.update_id)?.ok_or_else(|| bad("Original desktop outbox missing"))?;
        tx.commit().map_err(storage)?;
        Ok((root, desktop))
    }
    #[cfg(windows)]
    pub(crate) fn complete_desktop_exited(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        p: &DesktopExitPermit,
        custody: &crate::desktop_driver::OriginalDesktopExitGuard<'_>,
    ) -> Result<DesktopExitRecord> {
        custody.require_current().map_err(bad)?;
        let record = self.desktop_data_step(a, s, p, |old| {
            use DesktopExitDelivery as D;
            let receipt = match &old.delivery {
                D::ExitIssued { receipt, .. }
                | D::ExitUncertain { receipt, .. }
                | D::Exited { receipt, .. } => receipt,
                _ => return Err("Original Exit was not committed".into()),
            };
            if receipt.as_ref() != custody.receipt() {
                return Err("Physical custody belongs to another Saved receipt".into());
            }
            if matches!(old.delivery, D::Exited { .. }) {
                custody.require_current()?;
                return Ok(old.clone());
            }
            let now = now_ms().map_err(|e| e.to_string())?;
            old.exited(now, custody.evidence(now)?)
        })?;
        custody.require_current().map_err(bad)?;
        Ok(record)
    }
    pub fn inspect_desktop_exit(directory: &Path, id: &str) -> Result<Option<DesktopExitRecord>> {
        check_files(directory)?;
        let mut c = connection(&directory.join("updates.sqlite"), true)?;
        let tx = c.transaction().map_err(storage)?;
        let record = read(&tx, id)?;
        tx.commit().map_err(storage)?;
        Ok(record)
    }

    /// A scoped, validated journal snapshot for operators. A recorded issue
    /// carries no evidence that Desktop received or acted on the command.
    pub fn inspect_desktop_timing(
        directory: &Path,
        scope: &str,
        id: &str,
    ) -> Result<serde_json::Value> {
        check_files(directory)?;
        let mut c = connection(&directory.join("updates.sqlite"), true)?;
        let tx = c.transaction().map_err(storage)?;
        if installation_info(&tx)?.scope_sha256 != scope {
            return Err(bad(
                "Desktop timing journal belongs to a different installation",
            ));
        }
        let root = record(&tx, id)?;
        let mut events = Vec::new();
        let mut previous_at_ms = 0;
        let desktop = read_with_history(&tx, id, |record| {
            events.push(timing_event(record, &mut previous_at_ms));
        })?;
        let desktop = desktop.map(|record| {
            let binding = &record.intent.binding;
            serde_json::json!({
                "requestId": record.intent.request_id,
                "pid": binding.desktop.process.process_id, "birth": binding.desktop.process.birth,
                "admittedAtMs": binding.admitted_at_ms, "deadlineAtMs": binding.deadline_at_ms,
                "events": events,
            })
        });
        tx.commit().map_err(storage)?;
        Ok(serde_json::json!({
            "schemaVersion": 1, "kind": "update_desktop_timing", "readOnly": true,
            "updateId": root.update_id, "key": root.request.idempotency_key,
            "rootPhase": root.phase, "rootRevision": root.revision, "desktop": desktop,
        }))
    }
    /// Trusted data admission only. The consuming driver must retain the
    /// original desktop discovery and verify all physical scope before sending.
    pub fn admit_desktop_exit(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        request_id: String,
        desktop: DesktopSessionBinding,
        reason: String,
    ) -> Result<DesktopExitAdmission> {
        // Without both pinned images the original 120s contract is the ceiling.
        self.admit_desktop_exit_with_window(a, s, request_id, desktop, reason, ExitWindow::Legacy)
    }

    pub(crate) fn admit_desktop_exit_with_window(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        request_id: String,
        desktop: DesktopSessionBinding,
        reason: String,
        window: ExitWindow,
    ) -> Result<DesktopExitAdmission> {
        self.check_directory(a)?;
        let deadline = Instant::now()
            .checked_add(Duration::from_millis(window.millis()))
            .ok_or_else(|| storage("Desktop monotonic deadline overflow"))?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        check_authority(&tx, a)?;
        runtime_baseline::current_supervisor(&tx, a, s)?;
        if let Some(old) = read(&tx, &s.spec.update_id)? {
            if old.intent.request_id != request_id
                || old.intent.binding.desktop != desktop
                || old.intent.reason != reason
            {
                return Err(fail(
                    JournalErrorCode::KeyConflict,
                    "Desktop command already bound to another immutable payload",
                ));
            }
            return Ok(DesktopExitAdmission::Observed(Box::new(old)));
        }
        let root = record(&tx, &s.spec.update_id)?;
        if root.phase != UpdatePhase::CandidateVerified {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Desktop save requires a verified candidate",
            ));
        }
        let baseline = runtime_baseline::read(&tx, &root.update_id)?
            .receipt
            .ok_or_else(|| bad("Runtime baseline missing"))?;
        let now = now_ms()?;
        let intent = DesktopExitIntent::new(
            request_id,
            DesktopExitBinding {
                update_id: root.update_id.clone(),
                launch_id: s.spec.launch_id.clone(),
                owner_id: a.owner_id().into(),
                owner_epoch: a.epoch(),
                root_revision: root.revision,
                request_sha256: crate::runtime_baseline::digest(&root.request).map_err(bad)?,
                runtime_baseline_sha256: data::digest(&baseline).map_err(bad)?,
                updater_config_sha256: s.spec.config_sha256.clone(),
                worker: s
                    .spec
                    .worker
                    .clone()
                    .ok_or_else(|| bad("Bound worker missing"))?,
                supervisor: s
                    .process
                    .clone()
                    .ok_or_else(|| bad("Original supervisor missing"))?,
                desktop,
                admitted_at_ms: now,
                deadline_at_ms: now
                    .checked_add(window.millis())
                    .filter(|n| *n <= MAX_UPDATE_COUNTER)
                    .ok_or_else(|| bad("Desktop wall deadline overflow"))?,
            },
            reason,
        )
        .map_err(|e| fail(JournalErrorCode::InvalidRequest, e))?;
        require(&tx, a, s, &intent)?;
        let initial = DesktopExitRecord::prepared(intent.clone()).map_err(bad)?;
        let id = &root.update_id;
        one(tx
            .execute(
                "INSERT INTO desktop_exit_intents VALUES(?1,?2,?3,?4)",
                params![id, intent.request_id, encode(&root)?, encode(&intent)?],
            )
            .map_err(storage)?)?;
        one(tx
            .execute(
                "INSERT INTO desktop_exit_records VALUES(?1,0,?2)",
                params![id, encode(&initial)?],
            )
            .map_err(storage)?)?;
        one(tx
            .execute(
                "INSERT INTO desktop_exit_history VALUES(?1,0,?2)",
                params![id, encode(&initial)?],
            )
            .map_err(storage)?)?;
        if read(&tx, id)?.as_ref() != Some(&initial) {
            return Err(bad("Desktop admission readback ignored"));
        }
        tx.commit().map_err(storage)?;
        Ok(DesktopExitAdmission::Fresh(Box::new(DesktopExitPermit {
            intent,
            deadline,
        })))
    }
    pub fn issue_desktop_save(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        p: &DesktopExitPermit,
    ) -> Result<DesktopSaveIssue> {
        self.check_directory(a)?;
        p.require_original_deadline(now_ms()?)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        require(&tx, a, s, &p.intent)?;
        let old =
            read(&tx, &p.intent.binding.update_id)?.ok_or_else(|| bad("Desktop intent missing"))?;
        if old.intent != p.intent {
            return Err(bad("Original desktop permit differs"));
        }
        if old.delivery != DesktopExitDelivery::Prepared {
            return Ok(DesktopSaveIssue::Observed(Box::new(old)));
        }
        let next = old.issue_save(now_ms()?).map_err(bad)?;
        persist(&tx, &old, &next)?;
        p.require_original_deadline(now_ms()?)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        tx.commit().map_err(storage)?;
        p.require_original_deadline(now_ms()?)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        Ok(DesktopSaveIssue::Fresh(Box::new(DesktopSaveIssuePermit {
            record: next,
        })))
    }
    /// Data ACK only. The original driver separately verifies/retains the actual
    /// materialized state-file pin and same GUI process before calling this.
    pub fn acknowledge_desktop_saved(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        p: &DesktopExitPermit,
        receipt: DesktopSavedReceipt,
    ) -> Result<DesktopExitRecord> {
        self.desktop_data_step(a, s, p, |old| {
            old.saved(now_ms().map_err(|e| e.to_string())?, receipt)
        })
    }
    pub fn mark_desktop_exit_uncertain(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        p: &DesktopExitPermit,
        reason: String,
    ) -> Result<DesktopExitRecord> {
        self.desktop_data_step(a, s, p, |old| {
            old.uncertain(now_ms().map_err(|e| e.to_string())?, reason)
        })
    }
    pub fn cancel_desktop_before_exit(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        p: &DesktopExitPermit,
        reason: String,
    ) -> Result<DesktopExitRecord> {
        self.desktop_data_step(a, s, p, |old| {
            old.cancel_before_exit(now_ms().map_err(|e| e.to_string())?, reason)
        })
    }
    fn desktop_data_step(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        p: &DesktopExitPermit,
        step: impl FnOnce(&DesktopExitRecord) -> std::result::Result<DesktopExitRecord, String>,
    ) -> Result<DesktopExitRecord> {
        self.check_directory(a)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        require(&tx, a, s, &p.intent)?;
        let old =
            read(&tx, &p.intent.binding.update_id)?.ok_or_else(|| bad("Desktop intent missing"))?;
        if old.intent != p.intent {
            return Err(bad("Original desktop permit differs"));
        }
        let next = step(&old).map_err(bad)?;
        if next != old {
            persist(&tx, &old, &next)?;
        }
        tx.commit().map_err(storage)?;
        Ok(next)
    }
    pub fn issue_desktop_exit(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        p: &DesktopExitPermit,
    ) -> Result<DesktopExitIssue> {
        self.check_directory(a)?;
        p.require_original_deadline(now_ms()?)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        require(&tx, a, s, &p.intent)?;
        let old =
            read(&tx, &p.intent.binding.update_id)?.ok_or_else(|| bad("Desktop intent missing"))?;
        if old.intent != p.intent {
            return Err(bad("Original desktop permit differs"));
        }
        if !matches!(old.delivery, DesktopExitDelivery::Saved { .. }) {
            return Ok(DesktopExitIssue::Observed(Box::new(old)));
        }
        let next = old.issue_exit(now_ms()?).map_err(bad)?;
        persist(&tx, &old, &next)?;
        p.require_original_deadline(now_ms()?)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        tx.commit().map_err(storage)?;
        p.require_original_deadline(now_ms()?)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        Ok(DesktopExitIssue::Fresh(Box::new(DesktopExitIssuePermit {
            record: next,
        })))
    }
}
