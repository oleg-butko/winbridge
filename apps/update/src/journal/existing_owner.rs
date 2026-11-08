//! Existing bootstrap journals need no initialization or migration. Validate
//! their complete history once, inside the transaction that acquires ownership.
use super::*;

impl UpdateJournal {
    /// Internal startup only. Returns the same native lock + fenced authority as
    /// `open` followed by `acquire_owner`, without a redundant history read in
    /// `open`. It never creates/migrates a database or imports saved authority.
    pub(crate) fn open_existing_owned(
        directory: &Path,
        scope_sha256: &str,
    ) -> Result<(Self, UpdateAuthority)> {
        if !valid_hash(scope_sha256, &[64]) {
            return Err(fail(
                JournalErrorCode::InvalidRequest,
                "Invalid installation scope SHA-256",
            ));
        }
        check_files(directory)?;
        let directory = directory.canonicalize().map_err(storage)?;
        let path = directory.join("updates.sqlite");
        let inspector = connection(&path, true)?;
        if schema(&inspector)? != UPDATE_SCHEMA_VERSION {
            return Err(fail(
                JournalErrorCode::UnsupportedSchema,
                "Bootstrap ownership requires an existing current updater journal",
            ));
        }
        // A cheap preliminary refusal, never permission to mutate. The full
        // installation/history/scope check is repeated under BEGIN IMMEDIATE.
        if installation_info(&inspector)?.scope_sha256 != scope_sha256 {
            return Err(fail(
                JournalErrorCode::ScopeMismatch,
                "Journal belongs to different installation paths; preserve it",
            ));
        }
        let mode: String = inspector
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .map_err(storage)?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Bootstrap journal must already use WAL; preserve it",
            ));
        }
        drop(inspector);
        let connection = connection(&path, false)?;
        connection
            .execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")
            .map_err(storage)?;
        let mut journal = Self {
            connection,
            directory,
            database_pin: None,
            original_opening: None,
        };
        let authority = journal.acquire_owner_for_scope(Some(scope_sha256))?;
        Ok((journal, authority))
    }
}

#[cfg(test)]
mod tests;
