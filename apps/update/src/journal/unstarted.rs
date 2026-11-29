//! Retire only a Requested root with no supervisor/delegation. This records a
//! failed attempt; it never performs rollback or launches anything.
use super::*;
use winbridge_protocol::update::UpdateEvent;

pub(crate) const RETIRED_REASON: &str =
    "Unstarted update retired offline; runtime and worker journal unchanged";

impl UpdateJournal {
    /// Trusted offline driver: caller must hold the stopped worker's instance
    /// lock as well as this journal's authority. Later phases are never adopted.
    pub(crate) fn retire_unstarted(
        &mut self,
        authority: &UpdateAuthority,
        id: &str,
        key: &str,
    ) -> Result<UpdateRecord> {
        let command = UpdateCommand {
            idempotency_key: format!("retire-unstarted-{}", crate::sha256(key.as_bytes())),
            expected_revision: 0,
            event: UpdateEvent::Fail,
            reason: RETIRED_REASON.into(),
        };
        self.advance_with_driver(authority, id, &command, Driver::Lifecycle, |tx, current| {
            // The transaction has staged the Fail but has not committed it.
            // Revision 0 can only be the original Requested root; any refusal
            // below rolls back both the new record and its transition.
            if current.request.idempotency_key != key
                || current.revision != 1
                || current.phase != UpdatePhase::FailedBeforeCutover
            {
                return Err(fail(JournalErrorCode::PreconditionsChanged,
                    "Only the original unstarted request may be retired"));
            }
            let reserved: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM supervisor_launches WHERE update_id=?1) OR EXISTS(SELECT 1 FROM bootstrap_reservations WHERE update_id=?1)",
                [id], |row| row.get(0),
            ).map_err(storage)?;
            if reserved {
                return Err(fail(JournalErrorCode::PreconditionsChanged,
                    "Supervisor or delegation exists; preserve the original recovery attempt"));
            }
            Ok(())
        })
    }
}
