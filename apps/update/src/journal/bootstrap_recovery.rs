//! Terminal recovery only. This does not reconstruct an original launch grant.
use super::*;
use winbridge_protocol::update::{SupervisorPhase, SupervisorRecord, UpdateEvent};

impl UpdateJournal {
    /// Trusted offline maintenance. The caller must retain the stopped original
    /// processes/empty Jobs, worker-state lock and unchanged runtime/config pins.
    /// `physical` rechecks those retained facts; it must never acquire Worker
    /// mutexes. Neither this method nor its result permits process creation.
    ///
    /// This initial repair accepts only the immediately following owner epoch.
    /// It deliberately refuses a different history instead of inventing an
    /// acknowledged coordinator or changing the legacy schema-27 owner rules.
    pub fn retire_bootstrap_after_offline_cleanup(
        &mut self,
        authority: &UpdateAuthority,
        expected: &UpdateRecord,
        expected_supervisor: &SupervisorRecord,
        physical: impl FnMut() -> std::result::Result<(), String>,
    ) -> Result<UpdateRecord> {
        self.retire_bootstrap_with_readiness(
            authority,
            expected,
            expected_supervisor,
            physical,
            info,
        )
    }

    // Like accept_record_using: graph fixtures test the atomic transaction
    // without inventing a complete native lifetime graph. Production always
    // uses info(), including its unresolved-finalization check.
    pub(super) fn retire_bootstrap_with_readiness(
        &mut self,
        authority: &UpdateAuthority,
        expected: &UpdateRecord,
        expected_supervisor: &SupervisorRecord,
        mut physical: impl FnMut() -> std::result::Result<(), String>,
        readiness: fn(&Connection) -> Result<UpdateJournalInfo>,
    ) -> Result<UpdateRecord> {
        self.check_directory(authority)?;
        physical().map_err(storage)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        check_authority(&tx, authority)?;
        let current = record(&tx, &expected.update_id)?;
        let supervisor = supervisor::read(&tx, &expected.update_id)?;
        let reservation = bootstrap::read(&tx, &expected.update_id)?.ok_or_else(|| {
            fail(
                JournalErrorCode::PreconditionsChanged,
                "No original bootstrap reservation",
            )
        })?;
        let later_receipt: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM supervisor_receipts WHERE launch_id=?1 AND phase!=?2)",
                params![supervisor.spec.launch_id, encode(&SupervisorPhase::Intent)?],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if &current != expected
            || &supervisor != expected_supervisor
            || current.phase != UpdatePhase::Requested
            || current.revision != 0
            || supervisor.phase != SupervisorPhase::Intent
            || supervisor.revision != 0
            || supervisor.process.is_some()
            || supervisor.owner_id.is_some()
            || supervisor.owner_epoch.is_some()
            || later_receipt
            || reservation.intent.update != current
            || reservation.supervisor != supervisor
            || current.request.expected.installation_id != authority.installation_id
            || current.request.expected.scope_sha256 != authority.scope_sha256
            || supervisor.spec.parent_epoch.checked_add(1) != Some(authority.epoch)
            || readiness(&tx)?.active_update_id.as_deref() != Some(current.update_id.as_str())
        {
            return Err(fail(JournalErrorCode::PreconditionsChanged,
                "Offline recovery requires the exact Requested0/Intent0 bootstrap and next owner epoch"));
        }
        let reason = "Abandoned bootstrap retired after offline process cleanup; runtime replacement was not started";
        let command = UpdateCommand {
            idempotency_key: format!("offline-bootstrap-stop-{}", current.update_id),
            expected_revision: 0,
            event: UpdateEvent::Fail,
            reason: reason.into(),
        };
        let mut next = current.clone();
        next.phase = advance_update(current.phase, command.event)
            .map_err(|e| fail(JournalErrorCode::InvalidRequest, e))?;
        next.revision = 1;
        next.updated_at_ms = now_ms()?.max(current.updated_at_ms);
        next.reason = Some(reason.into());
        let raw = encode(&next)?;
        one(tx.execute("UPDATE updates SET record=?1,revision=1,phase=?2,active=0 WHERE id=?3 AND revision=0",
            params![raw, encode(&next.phase)?, next.update_id]).map_err(storage)?)?;
        append_transition(
            &tx,
            &UpdateTransition {
                sequence: 0,
                update_id: next.update_id.clone(),
                revision: 1,
                previous_phase: Some(current.phase),
                phase: next.phase,
                occurred_at_ms: next.updated_at_ms,
                owner_epoch: authority.epoch,
                owner_id: authority.owner_id.clone(),
                command: Some(command.clone()),
            },
            Some(&encode(&command)?),
            &raw,
        )?;
        let mut stopped = supervisor.clone();
        stopped.phase = SupervisorPhase::Stopped;
        stopped.revision = 1;
        stopped.owner_id = Some(authority.owner_id.clone());
        stopped.owner_epoch = Some(authority.epoch);
        stopped.updated_at_ms = next.updated_at_ms.max(supervisor.updated_at_ms);
        stopped.reason = reason.into();
        supervisor::persist(&tx, &supervisor, &stopped)?;
        physical().map_err(storage)?;
        if record(&tx, &next.update_id)? != next
            || bootstrap::read(&tx, &next.update_id)? != Some(reservation)
            || readiness(&tx)?.active_update_id.is_some()
        {
            return Err(fail(
                JournalErrorCode::Corrupt,
                "Offline recovery readback changed",
            ));
        }
        tx.commit().map_err(|e| {
            storage(format!(
                "Offline recovery COMMIT unconfirmed; inspect the same root, no replay: {e}"
            ))
        })?;
        Ok(next)
    }
}
