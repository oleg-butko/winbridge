//! Exact retained parent/old-owner check before any migration or new owner.
//! Expectations are data; caller must already hold its actual original live
//! worker/creator authorization. No saved rows reconstruct that authorization.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeParentExpectation {
    pub owner_id: String,
    pub owner_epoch: u64,
}
impl BridgeParentExpectation {
    pub(super) fn validate(&self) -> Result<()> {
        if !Uuid::parse_str(&self.owner_id).is_ok_and(|u| u.to_string() == self.owner_id)
            || !(1..=MAX_UPDATE_COUNTER).contains(&self.owner_epoch)
        {
            return Err(fail(
                JournalErrorCode::InvalidRequest,
                "Invalid original bridge owner expectation",
            ));
        }
        Ok(())
    }
}
pub(super) fn require_parent_before_migration(
    directory: &Path,
    spec: &BridgeAdmissionSpec,
    original: &BridgeParentExpectation,
    from: u32,
) -> Result<()> {
    spec.validate()?;
    original.validate()?;
    check_files(directory)?;
    let mut c = connection(&directory.join("updates.sqlite"), true)?;
    validate_parent_snapshot(&mut c, spec, original, from)
}
pub(super) fn validate_parent_snapshot(
    c: &mut Connection,
    spec: &BridgeAdmissionSpec,
    original: &BridgeParentExpectation,
    from: u32,
) -> Result<()> {
    spec.validate()?;
    original.validate()?;
    let tx = c.transaction().map_err(storage)?;
    if schema(&tx)? != from {
        return Err(fail(
            JournalErrorCode::UnsupportedSchema,
            "Original bridge schema changed before migration",
        ));
    }
    // The existing migration opener already performed its complete coherent
    // history/no-active-root snapshot under this same OS lease. Read the parent
    // and durable old owner together here; do not repeat a partial history check
    // in place of that full validation or acquire a different lock.
    let info = installation_info(&tx)?;
    if info.installation_id != spec.request.expected.installation_id
        || info.scope_sha256 != spec.request.expected.scope_sha256
    {
        return Err(fail(
            JournalErrorCode::ScopeMismatch,
            "Original bridge installation/scope changed",
        ));
    }
    let owner: Option<String> = tx
        .query_row(
            "SELECT owner FROM installation WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if owner.as_deref() != Some(&original.owner_id) || info.owner_epoch != original.owner_epoch {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original bridge owner changed; no migration or backup",
        ));
    }
    validate_parent_role(&tx, spec, original)?;
    tx.commit().map_err(storage)
}

pub(super) fn validate_parent_role(
    c: &Connection,
    spec: &BridgeAdmissionSpec,
    original: &BridgeParentExpectation,
) -> Result<()> {
    let parent = spec.require_parent(c)?;
    let binding = &parent.finalization.command.binding.lifetime_command.binding;
    if parent.selected.owner_id.as_deref() != Some(&original.owner_id)
        || parent.selected.owner_epoch != Some(original.owner_epoch)
        || binding.updater_owner_id != original.owner_id
        || binding.updater_epoch != original.owner_epoch
    {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original bridge parent and cached old owner differ",
        ));
    }
    Ok(())
}

impl UpdateJournal {
    /// Trusted fresh coordinator only. `current` must check the same opaque
    /// original creator/worker scope without foreign IPC or any updater SQL.
    /// Its first call precedes ALL SQLite inspection. The same actual OS lease
    /// then spans parent preflight, consistent backup, migration and acquisition.
    /// Any uncertain failure retains that lease exactly as the generic opener.
    pub fn open_existing_for_bridge_admission(
        directory: &Path,
        spec: &BridgeAdmissionSpec,
        original: &BridgeParentExpectation,
        from_schema: u32,
        mut current: impl FnMut() -> Result<()>,
    ) -> std::result::Result<(Self, UpdateAuthority, MigrationOwnership), Box<MigratingOwnerFailure>>
    {
        let before = (|| {
            current()?;
            spec.validate()?;
            original.validate()?;
            if !(25..=UPDATE_SCHEMA_VERSION).contains(&from_schema) {
                return Err(fail(
                    JournalErrorCode::UnsupportedSchema,
                    "Bridge admission requires supported original schema25 or later",
                ));
            }
            Ok(())
        })();
        before.map_err(MigratingOwnerFailure::before_open)?;
        Self::open_existing_for_admission_guarded(
            directory,
            &spec.request.expected,
            from_schema,
            |stage, connection| {
                current()?;
                if stage == "before_migration" {
                    // Last action at this checkpoint: no external callback can
                    // replace the checked old owner before returning to open.
                    require_parent_before_migration(directory, spec, original, from_schema)?;
                } else if let Some(c) = connection {
                    validate_parent_role(c, spec, original)?;
                    if from_schema == UPDATE_SCHEMA_VERSION
                        && migrating_owner::owner_stamp(c)?
                            != (original.owner_id.clone(), original.owner_epoch)
                    {
                        return Err(fail(
                            JournalErrorCode::StaleOwner,
                            "Original bridge owner changed before claim",
                        ));
                    }
                }
                Ok(())
            },
        )
    }
}

#[cfg(all(test, windows))]
mod retained_tests;
