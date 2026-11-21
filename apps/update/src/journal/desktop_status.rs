//! Project a single update from one read-only SQLite snapshot.
use super::*;
use crate::activation::finalization::{ActivationFinalizationRecord, ActivationFinalizationState};
use std::io::Write;
use winbridge_platform::{desktop_update_status, require_safe_path, source_files::PinnedDirectory};
use winbridge_protocol::update::{
    DesktopEarlyUpdateAttempt, DesktopUpdateState, DesktopUpdateStatus, SupervisorPhase,
    SupervisorRecord,
};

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

fn check_scope(connection: &Connection, expected_scope: &str) -> Result<()> {
    if installation_info(connection)?.scope_sha256 != expected_scope {
        return Err(fail(
            JournalErrorCode::ScopeMismatch,
            "Update journal belongs to different installation paths",
        ));
    }
    Ok(())
}

fn read_view(connection: &Connection, id: &str) -> Result<DesktopUpdateStatus> {
    let root = record(connection, id)?;
    let finalization = if root.phase == UpdatePhase::Committed {
        activation_finalization::read(connection, id)?.map(|(_, fact)| fact)
    } else {
        None
    };
    let status = project(root, finalization);
    if !status.is_valid() {
        return Err(fail(
            JournalErrorCode::Corrupt,
            "Invalid desktop update status",
        ));
    }
    Ok(status)
}

impl UpdateJournal {
    /// The original coordinator can leave a diagnostic after the old worker
    /// stops. This publishes a view only and never advances the update.
    #[cfg(any(windows, test))]
    pub(crate) fn publish_interrupted_desktop_attempt(
        directory: &Path,
        expected_scope: &str,
        supervisor: &SupervisorRecord,
        attempt_id: String,
        detail: String,
    ) -> Result<Option<DesktopEarlyUpdateAttempt>> {
        let id = &supervisor.spec.update_id;
        check_files(directory)?;
        let connection = connection(&directory.join("updates.sqlite"), true)?;
        check_scope(&connection, expected_scope)?;
        let root = record(&connection, id)?;
        drop(connection);
        Self::publish_checked_desktop_attempt(
            directory,
            expected_scope,
            &root.request,
            Some(id),
            Some(supervisor),
            DesktopEarlyUpdateAttempt {
                schema_version: 1,
                attempt_id,
                key: root.request.idempotency_key.clone(),
                target_source_commit: root.request.source.source_commit.clone(),
                detail,
                reported_at_ms: now_ms()?,
                update: None,
                previous_outcome: None,
            },
        )
    }

    /// Publish an attempt warning using one read-only snapshot of the original
    /// request and the latest root. The caller's earlier root observation is
    /// part of the check, while the journal supplies the displayed state.
    pub fn publish_early_desktop_attempt(
        directory: &Path,
        expected_scope: &str,
        request: &UpdateRequest,
        observed_update_id: Option<&str>,
        attempt: DesktopEarlyUpdateAttempt,
    ) -> Result<Option<DesktopEarlyUpdateAttempt>> {
        Self::publish_checked_desktop_attempt(
            directory,
            expected_scope,
            request,
            observed_update_id,
            None,
            attempt,
        )
    }

    fn publish_checked_desktop_attempt(
        directory: &Path,
        expected_scope: &str,
        request: &UpdateRequest,
        observed_update_id: Option<&str>,
        supervisor: Option<&SupervisorRecord>,
        mut attempt: DesktopEarlyUpdateAttempt,
    ) -> Result<Option<DesktopEarlyUpdateAttempt>> {
        let pin = PinnedDirectory::acquire(directory, None).map_err(storage)?;
        check_files(directory)?;
        let mut conn = connection(&directory.join("updates.sqlite"), true)?;
        let _publisher = desktop_update_status::lock_publisher(directory).map_err(storage)?;
        let tx = conn.transaction().map_err(storage)?;
        check_scope(&tx, expected_scope)?;
        let root = Self::find_request_in(&tx, request)?;
        if root.as_ref().map(|record| record.update_id.as_str()) != observed_update_id {
            return Ok(None);
        }
        if let Some(supervisor) = supervisor {
            let saved = super::supervisor::read(&tx, &supervisor.spec.update_id)?;
            if &saved != supervisor
                || saved.phase != SupervisorPhase::Active
                || !root.as_ref().is_some_and(|record| {
                    matches!(
                        record.phase,
                        UpdatePhase::Stopping
                            | UpdatePhase::Replacing
                            | UpdatePhase::VerifyingLocal
                            | UpdatePhase::AwaitingController
                            | UpdatePhase::Committed
                            | UpdatePhase::ManualIntervention
                    )
                })
            {
                return Ok(None);
            }
        }
        attempt.update = if let Some(id) = observed_update_id {
            let Some(view) = latest_view(&tx)?
                .filter(|view| view.update_id == id && view.needs_attempt_diagnosis())
            else {
                return Ok(None);
            };
            Some(view)
        } else {
            None
        };
        tx.commit().map_err(storage)?;
        attempt.previous_outcome = desktop_update_status::read(directory).map_err(storage)?;
        let bytes = serde_json::to_vec(&attempt).map_err(storage)?;
        if !attempt.is_valid()
            || attempt.key != request.idempotency_key
            || attempt.target_source_commit != request.source.source_commit
            || bytes.len() as u64 > DesktopEarlyUpdateAttempt::MAX_BYTES
        {
            return Err(storage(
                "Early update attempt presentation differs from the request",
            ));
        }
        publish_bytes(
            directory,
            &pin,
            DesktopEarlyUpdateAttempt::FILE_NAME,
            &bytes,
        )?;
        Ok(Some(attempt))
    }

    pub fn clear_early_desktop_attempt(directory: &Path, attempt_id: &str) -> Result<()> {
        let _pin = PinnedDirectory::acquire(directory, None).map_err(storage)?;
        let _publisher = desktop_update_status::lock_publisher(directory).map_err(storage)?;
        if desktop_update_status::read_early_attempt(directory)
            .map_err(storage)?
            .is_some_and(|attempt| attempt.attempt_id == attempt_id)
        {
            desktop_update_status::clear_early_attempt(directory).map_err(storage)?;
        }
        Ok(())
    }

    pub fn inspect_desktop_status(
        directory: &Path,
        expected_scope: &str,
        id: &str,
    ) -> Result<DesktopUpdateStatus> {
        check_files(directory)?;
        let mut connection = connection(&directory.join("updates.sqlite"), true)?;
        let tx = connection.transaction().map_err(storage)?;
        check_scope(&tx, expected_scope)?;
        let view = read_view(&tx, id)?;
        tx.commit().map_err(storage)?;
        Ok(view)
    }

    /// Publish a journal snapshot after the caller's durable transition.
    /// The lock serializes presentation writers only. No update authority is acquired.
    pub fn publish_desktop_status(
        directory: &Path,
        expected_scope: &str,
    ) -> Result<Option<DesktopUpdateStatus>> {
        Self::publish_latest_desktop_status(directory, expected_scope, None)
    }

    /// A late or unfamiliar failure cannot replace the current presentation.
    pub fn publish_failed_desktop_status(
        directory: &Path,
        expected_scope: &str,
        id: &str,
    ) -> Result<Option<DesktopUpdateStatus>> {
        Self::publish_latest_desktop_status(directory, expected_scope, Some(id))
    }

    fn publish_latest_desktop_status(
        directory: &Path,
        expected_scope: &str,
        failure_id: Option<&str>,
    ) -> Result<Option<DesktopUpdateStatus>> {
        let pin = PinnedDirectory::acquire(directory, None).map_err(storage)?;
        check_files(directory)?;
        let mut connection = connection(&directory.join("updates.sqlite"), true)?;
        check_scope(&connection, expected_scope)?;

        let _publisher = desktop_update_status::lock_publisher(directory).map_err(storage)?;

        let tx = connection.transaction().map_err(storage)?;
        check_scope(&tx, expected_scope)?;
        let status = latest_view(&tx)?;
        tx.commit().map_err(storage)?;
        if failure_id.is_some_and(|id| {
            !status.as_ref().is_some_and(|view| {
                view.update_id == id
                    && matches!(
                        view.state,
                        DesktopUpdateState::FailedBeforeCutover | DesktopUpdateState::Deferred
                    )
            })
        }) {
            return Ok(None);
        }
        if let Some(view) = &status {
            publish_file(directory, &pin, view)?;
        } else {
            pin.revalidate().map_err(storage)?;
            desktop_update_status::clear(directory).map_err(storage)?;
        }
        Ok(status)
    }
    /// Called after the original owner verifies its terminal outcome and before
    /// it retires the writer. Uses this same connection, retaining no SQL reader.
    #[cfg(any(windows, test))]
    pub(crate) fn publish_retiring_desktop_status(
        &mut self,
        expected_scope: &str,
        id: &str,
        expected_state: DesktopUpdateState,
    ) -> Result<DesktopUpdateStatus> {
        check_scope(&self.connection, expected_scope)?;
        let directory = &self.directory;
        let pin = PinnedDirectory::acquire(directory, None).map_err(storage)?;
        check_files(directory)?;
        let _publisher = desktop_update_status::lock_publisher(directory).map_err(storage)?;
        let tx = self.connection.transaction().map_err(storage)?;
        check_scope(&tx, expected_scope)?;
        let status = latest_view(&tx)?.ok_or_else(|| storage("Retiring update status missing"))?;
        if status.update_id != id
            || status.state != expected_state
            || !matches!(
                expected_state,
                DesktopUpdateState::WorkerConfirmed | DesktopUpdateState::FailedBeforeCutover
            )
        {
            return Err(storage(
                "Retiring update status differs from the verified outcome",
            ));
        }
        tx.commit().map_err(storage)?;
        publish_file(directory, &pin, &status)?;
        Ok(status)
    }
}

fn latest_view(connection: &Connection) -> Result<Option<DesktopUpdateStatus>> {
    let latest: Option<String> = connection
        .query_row(
            "SELECT update_id FROM transitions ORDER BY sequence DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(storage)?;
    latest
        .as_deref()
        .map(|id| read_view(connection, id))
        .transpose()
}

fn publish_file(
    directory: &Path,
    pin: &PinnedDirectory,
    status: &DesktopUpdateStatus,
) -> Result<()> {
    if desktop_update_status::read(directory)
        .ok()
        .flatten()
        .as_ref()
        == Some(status)
    {
        return pin.revalidate().map_err(storage);
    }
    let bytes = serde_json::to_vec(status).map_err(storage)?;
    publish_bytes(directory, pin, DesktopUpdateStatus::FILE_NAME, &bytes)
}

fn publish_bytes(
    directory: &Path,
    pin: &PinnedDirectory,
    filename: &str,
    bytes: &[u8],
) -> Result<()> {
    let path = directory.join(filename);
    require_safe_path(&path).map_err(storage)?;
    let pending = directory.join(format!("desktop-status-{}.pending", Uuid::new_v4()));
    pin.revalidate().map_err(storage)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pending)
        .map_err(storage)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written
        .and_then(|()| pin.revalidate())
        .and_then(|()| require_safe_path(&path))
        .and_then(|()| fs::rename(&pending, &path));
    if result.is_err() && pin.revalidate().is_ok() {
        let _ = fs::remove_file(&pending);
    }
    result.map_err(storage)?;
    winbridge_platform::source_files::sync_parent(&path).map_err(storage)
}
