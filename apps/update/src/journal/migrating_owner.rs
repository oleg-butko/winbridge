//! Fresh updater keeps one actual OS lease through migration and ownership.
//! An uncertain failure retains that same lease; it is never a retry token.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MigrationOwnership {
    pub from_schema: u32,
    pub to_schema: u32,
    pub previous_owner_epoch: u64,
    pub owner_epoch: u64,
    pub backup_path: Option<PathBuf>,
}

#[must_use = "Retain the original OS lease after uncertain migration/owner COMMIT; do not reopen or retry"]
pub struct MigratingOwnerFailure {
    error: JournalError,
    // Rust drops fields in declaration order: close the writer and DB pin
    // before releasing its original OS ownership barrier.
    journal: Option<UpdateJournal>,
    database: Option<File>,
    lock: Option<File>,
    backup: Option<PathBuf>,
}
impl fmt::Debug for MigratingOwnerFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MigratingOwnerFailure")
            .field("error", &self.error)
            .field("lease_retained", &self.lease_retained())
            .finish_non_exhaustive()
    }
}
impl fmt::Display for MigratingOwnerFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}
impl std::error::Error for MigratingOwnerFailure {}
impl MigratingOwnerFailure {
    pub(super) fn before_open(error: JournalError) -> Box<Self> {
        Box::new(Self {
            error,
            lock: None,
            database: None,
            journal: None,
            backup: None,
        })
    }
    pub fn error(&self) -> &JournalError {
        &self.error
    }
    pub fn lease_retained(&self) -> bool {
        self.lock.is_some()
    }
    /// May name a partial backup on error. Its existence is never success proof.
    pub fn possible_backup(&self) -> Option<&Path> {
        self.backup.as_deref()
    }
}

pub(super) fn require_lock(directory: &Path, lock: &File) -> Result<()> {
    safe(&directory.join("owner.lock"))?;
    if winbridge_platform::file_identity(lock).map_err(storage)?
        != winbridge_platform::file_identity(
            &File::open(directory.join("owner.lock")).map_err(storage)?,
        )
        .map_err(storage)?
    {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original owner lock was replaced",
        ));
    }
    Ok(())
}

pub(super) fn require_database(directory: &Path, pin: Option<&File>) -> Result<()> {
    if let Some(pin) = pin {
        check_files(directory)?;
        winbridge_platform::require_single_link_handle(pin).map_err(storage)?;
        if winbridge_platform::file_identity(pin).map_err(storage)?
            != winbridge_platform::file_identity(
                &File::open(directory.join("updates.sqlite")).map_err(storage)?,
            )
            .map_err(storage)?
        {
            return Err(fail(
                JournalErrorCode::StaleOwner,
                "Original admission database path changed",
            ));
        }
    }
    Ok(())
}

fn database_pin(directory: &Path) -> Result<File> {
    check_files(directory)?;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
        options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    let file = options
        .open(directory.join("updates.sqlite"))
        .map_err(storage)?;
    if !file.metadata().map_err(storage)?.is_file() {
        return Err(storage("Existing updater DB must be regular"));
    }
    winbridge_platform::require_single_link_handle(&file).map_err(storage)?;
    Ok(file)
}
fn inspect_expected(
    directory: &Path,
    pin: &File,
    expected: &UpdateInstallationPin,
    from: u32,
) -> Result<UpdateJournalInfo> {
    check_files(directory)?;
    if winbridge_platform::file_identity(pin).map_err(storage)?
        != winbridge_platform::file_identity(
            &File::open(directory.join("updates.sqlite")).map_err(storage)?,
        )
        .map_err(storage)?
    {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original updater DB path was replaced",
        ));
    }
    let mut c = connection(&directory.join("updates.sqlite"), true)?;
    let tx = c.transaction().map_err(storage)?;
    if schema(&tx)? != from || from == 0 {
        return Err(fail(
            JournalErrorCode::UnsupportedSchema,
            "Admission input schema changed; no migration",
        ));
    }
    let value = info(&tx)?;
    if value.installation_id != expected.installation_id
        || value.scope_sha256 != expected.scope_sha256
    {
        return Err(fail(
            JournalErrorCode::ScopeMismatch,
            "Admission installation/scope changed",
        ));
    }
    if value.active_update_id.is_some() || supervisor::active(&tx)? {
        return Err(fail(
            JournalErrorCode::InstallationBusy,
            "An earlier root/supervisor must be reconciled before new admission",
        ));
    }
    tx.commit().map_err(storage)?;
    Ok(value)
}

impl UpdateJournal {
    /// Trusted fresh-updater driver only. Never initializes a blank DB or
    /// reconstructs original process/Active custody. The caller still needs
    /// its live launch session, image/config pins and explicit admission.
    pub fn open_existing_for_admission(
        directory: &Path,
        expected: &UpdateInstallationPin,
        from_schema: u32,
    ) -> std::result::Result<(Self, UpdateAuthority, MigrationOwnership), Box<MigratingOwnerFailure>>
    {
        Self::open_existing_for_admission_checked(directory, expected, from_schema, |_| Ok(()))
    }
    pub(super) fn open_existing_for_admission_checked(
        directory: &Path,
        expected: &UpdateInstallationPin,
        from_schema: u32,
        mut checkpoint: impl FnMut(&'static str) -> Result<()>,
    ) -> std::result::Result<(Self, UpdateAuthority, MigrationOwnership), Box<MigratingOwnerFailure>>
    {
        let mut retained = Box::new(MigratingOwnerFailure {
            error: storage("Original admission open unconfirmed"),
            lock: None,
            database: None,
            journal: None,
            backup: None,
        });
        let result = (|| -> Result<(UpdateAuthority, MigrationOwnership)> {
            if !(1..=UPDATE_SCHEMA_VERSION).contains(&from_schema)
                || !valid_hash(&expected.scope_sha256, &[64])
                || Uuid::parse_str(&expected.installation_id).is_err()
            {
                return Err(fail(
                    JournalErrorCode::InvalidRequest,
                    "Invalid original installation/schema",
                ));
            }
            check_files(directory)?;
            let directory = directory.canonicalize().map_err(storage)?;
            retained.database = Some(database_pin(&directory)?);
            inspect_expected(
                &directory,
                retained.database.as_ref().unwrap(),
                expected,
                from_schema,
            )?;
            retained.lock = Some(owner_lock(&directory)?);
            let before = inspect_expected(
                &directory,
                retained.database.as_ref().unwrap(),
                expected,
                from_schema,
            )?;
            checkpoint("before_migration")?;
            require_lock(&directory, retained.lock.as_ref().unwrap())?;
            require_database(&directory, retained.database.as_ref())?;
            retained.journal = Some(Self::open_under_lock(
                &directory,
                &expected.scope_sha256,
                retained.lock.as_ref(),
                &mut retained.backup,
                Some(&expected.installation_id),
            )?);
            checkpoint("after_migration")?;
            let journal = retained.journal.as_mut().unwrap();
            journal.database_pin = retained.database.take();
            let (installation_id, scope_sha256, epoch, owner_id) = journal.claim_owner_under_lock(
                retained.lock.as_ref().unwrap(),
                Some(&expected.scope_sha256),
                Some(&expected.installation_id),
            )?;
            checkpoint("owner_claimed")?;
            let observation = MigrationOwnership {
                from_schema,
                to_schema: UPDATE_SCHEMA_VERSION,
                previous_owner_epoch: before.owner_epoch,
                owner_epoch: epoch,
                backup_path: retained.backup.clone(),
            };
            let authority = UpdateAuthority {
                lock: Arc::new(retained.lock.take().unwrap()),
                bridge_action: Arc::default(),
                bridge_action_permit: None,
                bridge_abort: Arc::default(),
                bridge_abort_permit: None,
                directory,
                installation_id,
                scope_sha256,
                epoch,
                owner_id,
            };
            Ok((authority, observation))
        })();
        match result {
            Ok((owner, observation)) => Ok((retained.journal.take().unwrap(), owner, observation)),
            Err(error) => {
                retained.error = error;
                Err(retained)
            }
        }
    }
}

#[cfg(test)]
mod tests;
