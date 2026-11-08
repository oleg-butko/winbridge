//! Historical selection and actual last closed SQL owner are separate facts.
//! The production entry requires the opaque native V2 scope. Tests below the
//! private data boundary prove SQL/lease behavior, never native authorization.
use super::*;
use crate::abort::AbortPhase;
use winbridge_protocol::update::{
    updater_bridge_abort_cleanup_sha256, KeeperBridgeClosingSubject, KeeperBridgeCurrentOwner,
    SupervisorPhase,
};

fn stale(message: &str) -> JournalError {
    fail(JournalErrorCode::StaleOwner, message)
}
fn historical(
    c: &Connection,
    spec: &BridgeAdmissionSpec,
    original: &BridgeParentExpectation,
) -> Result<()> {
    let info = installation_info(c)?;
    if info.installation_id != spec.request.expected.installation_id
        || info.scope_sha256 != spec.request.expected.scope_sha256
    {
        return Err(fail(
            JournalErrorCode::ScopeMismatch,
            "Reentry installation/scope changed",
        ));
    }
    bridge_preflight::validate_parent_role(c, spec, original)
}
fn validate_data(
    original: &BridgeParentExpectation,
    from: u32,
    current: &KeeperBridgeCurrentOwner,
) -> Result<()> {
    original.validate()?;
    if !(25..=UPDATE_SCHEMA_VERSION).contains(&from)
        || !(from..=UPDATE_SCHEMA_VERSION).contains(&current.journal_schema)
        || !Uuid::parse_str(&current.owner_id).is_ok_and(|u| u.to_string() == current.owner_id)
        || !(1..=MAX_UPDATE_COUNTER).contains(&current.owner_epoch)
    {
        return Err(fail(
            JournalErrorCode::InvalidRequest,
            "Invalid reentry owner/schema lineage",
        ));
    }
    if current.sql_closing.is_none()
        && (current.owner_id != original.owner_id
            || current.owner_epoch != original.owner_epoch
            || current.journal_schema != from)
    {
        return Err(stale(
            "No SQL closing can establish a different current owner",
        ));
    }
    Ok(())
}
pub(super) fn lineage_history(
    c: &Connection,
    spec: &BridgeAdmissionSpec,
    original: &BridgeParentExpectation,
    from: u32,
    current: &KeeperBridgeCurrentOwner,
) -> Result<()> {
    historical(c, spec, original)?;
    let Some(closing) = &current.sql_closing else {
        return Ok(());
    };
    let KeeperBridgeClosingSubject::BeforeSourceAborted {
        update_id,
        owner_id,
        owner_epoch,
        updater_journal_schema,
        abort_record_sha256,
        root_record_sha256,
        worker_confirmation_sha256,
    } = &closing.subject
    else {
        return Err(stale(
            "A no-SQL closing cannot replace a genuine SQL-owner receipt",
        ));
    };
    let creation = &closing.creation;
    if closing.original_owner_id != original.owner_id
        || closing.original_owner_epoch != original.owner_epoch
        || closing.original_journal_schema != from
        || owner_id != &current.owner_id
        || *owner_epoch != current.owner_epoch
        || *updater_journal_schema != current.journal_schema
        || *owner_epoch <= original.owner_epoch
        || owner_id == &original.owner_id
        || !valid_hash(worker_confirmation_sha256, &[64])
        || !valid_hash(&closing.token_sha256, &[64])
        || closing.abort.session_id != creation.session_id
        || closing.abort.launch_id != creation.launch_id
        || closing.abort.envelope_sha256 != creation.envelope_sha256
        || Uuid::parse_str(&closing.abort.request_id).is_err()
        || creation.session_id == spec.session_id
        || creation.launch_id == spec.launch_id
    {
        return Err(stale(
            "Reentry closing changed historical/current owner or creation/abort correlation",
        ));
    }
    let admission = bridge_admission::read(c, &creation.session_id)?
        .ok_or_else(|| stale("Last closed original admission missing"))?;
    let root = record(c, update_id)?;
    let abort = abort::read(c, update_id)?;
    if admission.spec.launch_id != creation.launch_id
        || admission.spec.envelope_sha256 != creation.envelope_sha256
        || admission.spec.startup_deadline_at_ms != creation.expires_at_ms
        || admission.updater != creation.process
        || admission.spec.keeper != spec.keeper
        || admission.spec.worker != spec.worker
        || admission.spec.request.expected != spec.request.expected
        || admission.spec.request.idempotency_key == spec.request.idempotency_key
        || admission.owner_id != current.owner_id
        || admission.owner_epoch != current.owner_epoch
        || admission.update.update_id != *update_id
        || root.phase != UpdatePhase::FailedBeforeCutover
        || root.request != admission.spec.request
        || abort.spec.owner_id != current.owner_id
        || abort.spec.owner_epoch != current.owner_epoch
        || abort.phase != AbortPhase::Completed
        || !abort.cleanup_verified
        || abort.spec.source_digest.is_some()
        || abort.spec.build_digest.is_some()
        || abort.spec.candidate_digest.is_some()
        || abort::evidence(c, update_id)? != (None, None, None)
        || updater_bridge_abort_cleanup_sha256(&root).map_err(storage)? != *root_record_sha256
        || updater_bridge_abort_cleanup_sha256(&abort).map_err(storage)? != *abort_record_sha256
    {
        return Err(stale(
            "Last closed root/admission/abort receipts changed before reentry",
        ));
    }
    match supervisor::read(c, update_id) {
        Ok(s)
            if s.phase == SupervisorPhase::Stopped
                && s.spec.launch_id == creation.launch_id
                && s.process.as_ref() == Some(&creation.process)
                && s.owner_id.as_deref() == Some(current.owner_id.as_str())
                && s.owner_epoch == Some(current.owner_epoch)
                && s.spec.image_sha256 == creation.image.sha256
                && s.spec.image_identity == creation.image.file_identity
                && s.spec.config_sha256 == creation.config.sha256
                && s.spec.excluded_domain.as_ref() == Some(&creation.excluded_job)
                && s.spec.token_sha256 == closing.token_sha256
                && s.spec.worker.as_ref() == Some(&spec.worker) => {}
        Err(e) if e.code == JournalErrorCode::NotFound => {}
        Ok(_) => {
            return Err(fail(
                JournalErrorCode::InstallationBusy,
                "Last closed original supervisor is not the same stopped process",
            ))
        }
        Err(e) => return Err(e),
    }
    Ok(())
}
pub(super) fn snapshot(
    c: &mut Connection,
    spec: &BridgeAdmissionSpec,
    original: &BridgeParentExpectation,
    from: u32,
    current: &KeeperBridgeCurrentOwner,
) -> Result<()> {
    spec.validate()?;
    validate_data(original, from, current)?;
    let tx = c.transaction().map_err(storage)?;
    if schema(&tx)? != current.journal_schema {
        return Err(fail(
            JournalErrorCode::UnsupportedSchema,
            "Reentry current schema changed before migration",
        ));
    }
    if migrating_owner::owner_stamp(&tx)? != (current.owner_id.clone(), current.owner_epoch) {
        return Err(stale(
            "Actual database differs from the keeper's last closed owner",
        ));
    }
    lineage_history(&tx, spec, original, from, current)?;
    tx.commit().map_err(storage)
}
pub(super) fn open_checked(
    directory: &Path,
    spec: &BridgeAdmissionSpec,
    original: &BridgeParentExpectation,
    from: u32,
    current_owner: &KeeperBridgeCurrentOwner,
    mut current: impl FnMut() -> Result<()>,
) -> std::result::Result<
    (UpdateJournal, UpdateAuthority, MigrationOwnership),
    Box<MigratingOwnerFailure>,
> {
    (|| {
        current()?;
        spec.validate()?;
        validate_data(original, from, current_owner)
    })()
    .map_err(MigratingOwnerFailure::before_open)?;
    UpdateJournal::open_existing_for_admission_guarded(
        directory,
        &spec.request.expected,
        current_owner.journal_schema,
        |stage, tx| {
            current()?;
            if stage == "before_migration" {
                check_files(directory)?;
                let mut c = connection(&directory.join("updates.sqlite"), true)?;
                snapshot(&mut c, spec, original, from, current_owner)?;
            } else if let Some(c) = tx {
                // The generic opener compares its exact captured migration stamp IN
                // this claim transaction. Revalidate historical/root/abort receipts
                // here as well; migration never rewrites the selected parent.
                lineage_history(c, spec, original, from, current_owner)?;
                if current_owner.journal_schema == UPDATE_SCHEMA_VERSION
                    && migrating_owner::owner_stamp(c)?
                        != (current_owner.owner_id.clone(), current_owner.owner_epoch)
                {
                    return Err(stale("Reentry owner changed before same-schema claim"));
                }
            }
            Ok(())
        },
    )
}

#[cfg(windows)]
impl UpdateJournal {
    /// Trusted native V2 coordinator only. The application driver must retain
    /// the same attempt/resources, bind phase endpoints before SQL and forbid
    /// reissue after uncertainty. This entry never accepts a supplied owner DTO.
    pub fn open_existing_for_reentry_admission(
        spec: &BridgeAdmissionSpec,
        original: &crate::bootstrap::OriginalWorkerReentryAuthorizationAttempt,
    ) -> std::result::Result<(Self, UpdateAuthority, MigrationOwnership), Box<MigratingOwnerFailure>>
    {
        let error = |message| fail(JournalErrorCode::PreconditionsChanged, message);
        original
            .require_authorized_current()
            .map_err(|e| MigratingOwnerFailure::before_open(error(e)))?;
        let e = &original.bootstrap().original;
        let grant = original.evidence().ok_or_else(|| {
            MigratingOwnerFailure::before_open(error("V2 worker grant missing".into()))
        })?;
        let expected = BridgeAdmissionSpec {
            session_id: e.session_id.clone(),
            launch_id: e.launch_id.clone(),
            envelope_sha256: grant.creation.creation.envelope_sha256.clone(),
            request: e.request.clone(),
            worker: e.worker.clone(),
            keeper: e.keeper.clone(),
            prepared_at_ms: e.prepared_at_ms,
            startup_deadline_at_ms: e.startup_deadline_at_ms,
        };
        if *spec != expected || e.updater_journal_schema != UPDATE_SCHEMA_VERSION {
            return Err(MigratingOwnerFailure::before_open(error(
                "V2 SQL input changed actual original request/schema".into(),
            )));
        }
        let historical = BridgeParentExpectation {
            owner_id: e.keeper_owner_id.clone(),
            owner_epoch: e.keeper_owner_epoch,
        };
        open_checked(
            &original.runtime_directory().join("update-state"),
            spec,
            &historical,
            e.original_journal_schema,
            &grant.creation.reentry.current_owner,
            || original.require_authorized_current().map_err(&error),
        )
    }
}
