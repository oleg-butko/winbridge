//! Project a single update from one read-only SQLite snapshot.
use super::*;
use crate::activation::finalization::{ActivationFinalizationRecord, ActivationFinalizationState};
use winbridge_protocol::update::{DesktopUpdateState, DesktopUpdateStatus};

pub(super) fn project(
    root: UpdateRecord,
    finalization: Option<ActivationFinalizationRecord>,
) -> DesktopUpdateStatus {
    let (state, updated_at_ms, finalization_revision) = match root.phase {
        UpdatePhase::Committed => match finalization {
            Some(fact) => {
                let state = match fact.state {
                    ActivationFinalizationState::ReleasePending {} => {
                        DesktopUpdateState::AwaitingWorkerConfirmation
                    }
                    ActivationFinalizationState::Indeterminate { .. } => {
                        DesktopUpdateState::ActivationUnknown
                    }
                    ActivationFinalizationState::Confirmed { .. } => {
                        DesktopUpdateState::WorkerConfirmed
                    }
                };
                (state, fact.updated_at_ms, Some(fact.revision))
            }
            None => (
                DesktopUpdateState::AwaitingWorkerConfirmation,
                root.updated_at_ms,
                None,
            ),
        },
        phase => {
            let state = match phase {
                UpdatePhase::Deferred => DesktopUpdateState::Deferred,
                UpdatePhase::FailedBeforeCutover => DesktopUpdateState::FailedBeforeCutover,
                UpdatePhase::ManualIntervention => DesktopUpdateState::ManualIntervention,
                _ => DesktopUpdateState::InProgress,
            };
            (state, root.updated_at_ms, None)
        }
    };
    DesktopUpdateStatus {
        schema_version: 1,
        update_id: root.update_id,
        root_revision: root.revision,
        finalization_revision,
        phase: root.phase,
        state,
        target_source_commit: root.request.source.source_commit,
        updated_at_ms,
    }
}

impl UpdateJournal {
    pub fn inspect_desktop_status(
        directory: &Path,
        expected_scope: &str,
        id: &str,
    ) -> Result<DesktopUpdateStatus> {
        check_files(directory)?;
        let mut connection = connection(&directory.join("updates.sqlite"), true)?;
        let tx = connection.transaction().map_err(storage)?;
        if installation_info(&tx)?.scope_sha256 != expected_scope {
            return Err(fail(
                JournalErrorCode::ScopeMismatch,
                "Update journal belongs to different installation paths",
            ));
        }
        let root = record(&tx, id)?;
        let finalization = if root.phase == UpdatePhase::Committed {
            activation_finalization::read(&tx, id)?.map(|(_, fact)| fact)
        } else {
            None
        };
        let view = project(root, finalization);
        tx.commit().map_err(storage)?;
        Ok(view)
    }
}
