//! Schema15: replacement admission/history and guarded physical callbacks.
use super::*;
use crate::runtime_replacement::*;
use winbridge_protocol::update::SupervisorRecord;
fn bad(e: impl Into<String>) -> JournalError {
    fail(JournalErrorCode::Corrupt, e)
}
pub(super) fn migrate(c: &Connection) -> Result<()> {
    c.execute_batch(r#"
CREATE TABLE runtime_replacement_intents(id TEXT PRIMARY KEY REFERENCES runtime_preparation_records(id),record TEXT NOT NULL CHECK(json_valid(record)));
CREATE TABLE runtime_replacement_records(id TEXT PRIMARY KEY REFERENCES runtime_replacement_intents(id),revision INTEGER NOT NULL CHECK(revision>=0 AND revision<=23),record TEXT NOT NULL CHECK(json_valid(record)));
CREATE TABLE runtime_replacement_history(id TEXT NOT NULL REFERENCES runtime_replacement_records(id),revision INTEGER NOT NULL CHECK(revision>=0 AND revision<=23),record TEXT NOT NULL CHECK(json_valid(record)),PRIMARY KEY(id,revision));
CREATE TRIGGER runtime_replacement_intent_immutable BEFORE UPDATE ON runtime_replacement_intents BEGIN SELECT RAISE(ABORT,'Replacement intent immutable');END;
CREATE TRIGGER runtime_replacement_intent_retained BEFORE DELETE ON runtime_replacement_intents BEGIN SELECT RAISE(ABORT,'Replacement intent retained');END;
CREATE TRIGGER runtime_replacement_record_identity BEFORE UPDATE ON runtime_replacement_records WHEN NEW.id!=OLD.id OR NEW.revision!=OLD.revision+1 OR json_extract(NEW.record,'$.intent') IS NOT json_extract(OLD.record,'$.intent') OR json_extract(OLD.record,'$.state.phase') IN('files_moved','indeterminate') BEGIN SELECT RAISE(ABORT,'Replacement identity/revision/terminal immutable');END;
CREATE TRIGGER runtime_replacement_record_retained BEFORE DELETE ON runtime_replacement_records BEGIN SELECT RAISE(ABORT,'Replacement record retained');END;
CREATE TRIGGER runtime_replacement_history_immutable BEFORE UPDATE ON runtime_replacement_history BEGIN SELECT RAISE(ABORT,'Replacement history immutable');END;
CREATE TRIGGER runtime_replacement_history_retained BEFORE DELETE ON runtime_replacement_history BEGIN SELECT RAISE(ABORT,'Replacement history retained');END;
PRAGMA user_version=15;
"#).map_err(storage)
}
fn id(intent: &RuntimeReplacementIntent) -> &str {
    &intent.preparation.plan.update_id
}
fn ledger(c: &Connection, intent: &RuntimeReplacementIntent) -> Result<RuntimeReplacementRecord> {
    #[cfg(test)]
    let _sample = super::history_profile::span("replacementLedger");
    let (revision, raw): (i64, String) = c
        .query_row(
            "SELECT revision,record FROM runtime_replacement_records WHERE id=?1",
            [id(intent)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(storage)?;
    let current: RuntimeReplacementRecord = decode(&raw)?;
    current.validate().map_err(bad)?;
    if &current.intent != intent || current.revision != counter(revision)? {
        return Err(bad("Replacement intent/current differs"));
    }
    let mut statement = c.prepare("SELECT revision,record FROM runtime_replacement_history WHERE id=?1 ORDER BY revision LIMIT 25").map_err(storage)?;
    let rows = statement
        .query_map([id(intent)], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(storage)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(storage)?;
    if rows.len() as u64 != current.revision + 1 {
        return Err(bad("Replacement history missing/oversized"));
    }
    let mut previous = RuntimeReplacementRecord::planned(intent.clone()).map_err(bad)?;
    for (index, (revision, raw)) in rows.into_iter().enumerate() {
        let next: RuntimeReplacementRecord = decode(&raw)?;
        if revision != index as i64 || next.revision != index as u64 {
            return Err(bad("Replacement history sequence gap"));
        }
        if index == 0 {
            if previous != next {
                return Err(bad("Replacement history must begin Planned"));
            }
        } else {
            previous.advance(&next).map_err(bad)?;
        }
        previous = next;
    }
    if previous != current {
        return Err(bad("Replacement current/history differ"));
    }
    Ok(current)
}
pub(super) fn read(c: &Connection, update_id: &str) -> Result<Option<RuntimeReplacementRecord>> {
    #[cfg(test)]
    let _sample = super::history_profile::span("replacement");
    if schema(c)? < 15 {
        return Ok(None);
    }
    let raw: Option<String> = c
        .query_row(
            "SELECT record FROM runtime_replacement_intents WHERE id=?1",
            [update_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage)?;
    let Some(raw) = raw else { return Ok(None) };
    let intent: RuntimeReplacementIntent = decode(&raw)?;
    intent.validate().map_err(bad)?;
    if id(&intent) != update_id
        || runtime_preparation::read(c, update_id)?.as_ref() != Some(&intent.preparation)
    {
        return Err(bad(
            "Replacement differs from retained preparation/causal graph",
        ));
    }
    Ok(Some(ledger(c, &intent)?))
}
fn insert(c: &Connection, r: &RuntimeReplacementRecord) -> Result<()> {
    r.validate().map_err(bad)?;
    if *r != RuntimeReplacementRecord::planned(r.intent.clone()).map_err(bad)? {
        return Err(bad("Replacement admission must begin Planned"));
    }
    one(c
        .execute(
            "INSERT INTO runtime_replacement_intents VALUES(?1,?2)",
            params![id(&r.intent), encode(&r.intent)?],
        )
        .map_err(storage)?)?;
    one(c
        .execute(
            "INSERT INTO runtime_replacement_records VALUES(?1,0,?2)",
            params![id(&r.intent), encode(r)?],
        )
        .map_err(storage)?)?;
    one(c
        .execute(
            "INSERT INTO runtime_replacement_history VALUES(?1,0,?2)",
            params![id(&r.intent), encode(r)?],
        )
        .map_err(storage)?)?;
    if ledger(c, &r.intent)? != *r {
        return Err(bad("Replacement admission readback differs"));
    }
    Ok(())
}
fn persist(
    c: &Connection,
    old: &RuntimeReplacementRecord,
    next: &RuntimeReplacementRecord,
) -> Result<()> {
    old.advance(next).map_err(bad)?;
    if ledger(c, &old.intent)? != *old {
        return Err(fail(
            JournalErrorCode::RevisionConflict,
            "Replacement revision changed",
        ));
    }
    let raw = encode(next)?;
    one(c.execute("UPDATE runtime_replacement_records SET revision=?1,record=?2 WHERE id=?3 AND revision=?4",params![next.revision as i64,raw,id(&old.intent),old.revision as i64]).map_err(storage)?)?;
    one(c
        .execute(
            "INSERT INTO runtime_replacement_history VALUES(?1,?2,?3)",
            params![id(&old.intent), next.revision as i64, raw],
        )
        .map_err(storage)?)?;
    if ledger(c, &old.intent)? != *next {
        return Err(bad("Replacement append readback differs"));
    }
    Ok(())
}
fn current(
    c: &Connection,
    a: &UpdateAuthority,
    s: &SupervisorRecord,
    intent: &RuntimeReplacementIntent,
) -> Result<()> {
    runtime_preparation::current(c, a, s, &intent.preparation.plan)
}
/// Keep all checked files/directories pinned until admission COMMIT. This is
/// still not consuming custody: the future guard must revalidate before rename.
pub(crate) struct AdmissionPins {
    _files: Vec<crate::artifact::Pinned>,
    _directories: Vec<winbridge_platform::source_files::PinnedDirectory>,
    _backup: crate::state_backup::StateBackupFilePin,
}
#[cfg(windows)]
impl AdmissionPins {
    pub(crate) fn revalidate(&self) -> std::result::Result<(), String> {
        self.revalidate_with(|file| {
            if crate::artifact::inspect_image(Path::new(&file.evidence.path))? != file.evidence {
                return Err("Replacement fixed file/config pin changed".into());
            }
            Ok(())
        })
    }

    pub(crate) fn revalidate_held(&self) -> std::result::Result<(), String> {
        self.revalidate_with(crate::artifact::Pinned::require_current_name)
    }

    pub(crate) fn check_replacement_progress(
        &self,
        state: &RuntimeReplacementState,
    ) -> std::result::Result<(), String> {
        // Only immutable anchors acquired with FILE_SHARE_READ survive across
        // moves. Movable files have separate custody. Hash again at FilesMoved,
        // including the final FilesVerified transaction.
        if matches!(state, RuntimeReplacementState::Replacing { .. }) {
            self.revalidate_held()
        } else {
            self.revalidate()
        }
    }

    fn revalidate_with(
        &self,
        check_file: impl Fn(&crate::artifact::Pinned) -> std::result::Result<(), String>,
    ) -> std::result::Result<(), String> {
        for directory in &self._directories {
            directory.revalidate().map_err(|e| e.to_string())?;
        }
        for file in &self._files {
            check_file(file)?;
        }
        self._backup.revalidate()
    }
}
fn physical(
    c: &Connection,
    s: &SupervisorRecord,
    r: &crate::runtime_preparation::RuntimePreparationRecord,
    guard: &crate::shutdown::ShutdownExitGuard,
    hold_prepared: bool,
) -> Result<AdmissionPins> {
    runtime_preparation::physical(c, &r.plan, guard)?;
    let cfg = crate::preparation::configuration(s).map_err(storage)?;
    if cfg.runtime_directory.canonicalize().map_err(storage)?
        != Path::new(&r.plan.runtime_directory)
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Replacement policy runtime differs",
        ));
    }
    let backup = state_backup::read(c, &r.plan.update_id)?
        .ok_or_else(|| bad("Replacement final backup missing"))?;
    let report = backup
        .report
        .ok_or_else(|| bad("Replacement verified backup report missing"))?;
    let backup_pin =
        crate::state_backup::pin_backup_file(Path::new(&report.backup.path)).map_err(storage)?;
    if backup_pin.evidence() != &report.backup {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Replacement final backup changed",
        ));
    }
    let mut pins = Vec::new();
    for (path, hash) in [
        (Path::new(&s.spec.config_path), &s.spec.config_sha256),
        (
            &cfg.worker_config_path,
            &backup.intent.binding.worker_config.sha256,
        ),
    ] {
        let pin = crate::artifact::pin(path).map_err(storage)?;
        if pin.evidence.sha256 != *hash {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Replacement configuration changed",
            ));
        }
        pins.push(pin);
    }
    if pins[1].evidence != backup.intent.binding.worker_config {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Replacement worker configuration identity differs",
        ));
    }
    let previous = runtime_preimages::read(c, &r.plan.update_id)?;
    let pi = previous
        .intent
        .ok_or_else(|| bad("Replacement preimage intent missing"))?;
    let pr = previous
        .receipt
        .ok_or_else(|| bad("Replacement preimage receipt missing"))?;
    let artifacts = candidate::read(c, &r.plan.update_id)?;
    let payload = Path::new(&r.plan.runtime_directory)
        .join("update")
        .join(&r.plan.update_id)
        .join("candidate/payload");
    let mut dirs = Vec::new();
    for (path, identity) in [
        (
            Path::new(&r.plan.runtime_directory),
            r.plan.runtime_identity.as_str(),
        ),
        (
            r.plan
                .directory()
                .parent()
                .ok_or_else(|| bad("Replacement parent missing"))?,
            r.plan.parent_identity.as_str(),
        ),
        (
            r.plan.directory().as_path(),
            r.directory_identity
                .as_deref()
                .ok_or_else(|| bad("Prepared directory receipt missing"))?,
        ),
        (Path::new(&pi.directory), pr.directory_identity.as_str()),
    ] {
        dirs.push(
            winbridge_platform::source_files::PinnedDirectory::acquire(path, Some(identity))
                .map_err(storage)?,
        );
    }
    dirs.push(
        winbridge_platform::source_files::PinnedDirectory::acquire(
            &payload,
            Some(&artifacts.inspection.payload_directory_identity),
        )
        .map_err(storage)?,
    );
    let batch = r.exchange_batch().map_err(bad)?;
    for image in pr
        .files
        .iter()
        .chain(r.plan.files.iter().filter_map(|f| f.source.as_ref()))
    {
        let pin = crate::artifact::pin(Path::new(&image.path)).map_err(storage)?;
        if pin.evidence != *image {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Replacement prepared/source/previous file changed",
            ));
        }
        pins.push(pin);
    }
    for image in batch.files.iter().map(|f| &f.spec.prepared) {
        let pin = crate::artifact::pin(Path::new(&image.path)).map_err(storage)?;
        if pin.evidence != *image {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Replacement prepared file changed",
            ));
        }
        if hold_prepared {
            pins.push(pin);
        }
    }
    let names = fs::read_dir(r.plan.directory())
        .map_err(storage)?
        .map(|e| e.map(|e| e.file_name()).map_err(storage))
        .collect::<Result<std::collections::HashSet<_>>>()?;
    if names
        != r.plan
            .files
            .iter()
            .map(|f| std::ffi::OsString::from(f.file.name()))
            .collect()
    {
        return Err(fail(
            JournalErrorCode::PreconditionsChanged,
            "Replacement prepared directory contains unexpected entries",
        ));
    }
    Ok(AdmissionPins {
        _files: pins,
        _directories: dirs,
        _backup: backup_pin,
    })
}
impl UpdateJournal {
    /// The only FilesVerified path: physical full set plus terminal replacement
    /// receipt and root CAS are joined under this same writer transaction.
    #[cfg(windows)]
    pub fn finish_runtime_replacement(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        replacement: &RuntimeReplacementRecord,
        guard: &mut crate::runtime_replacement::RuntimeReplacementGuard,
    ) -> Result<UpdateRecord> {
        replacement.validate().map_err(bad)?;
        if !matches!(
            replacement.state,
            RuntimeReplacementState::FilesMoved { .. }
        ) || guard.permit().intent != replacement.intent
        {
            return Err(bad(
                "FilesVerified requires exact completed owned replacement",
            ));
        }
        self.check_directory(a)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        current(&tx, a, s, &replacement.intent)?;
        if read(&tx, id(&replacement.intent))?.as_ref() != Some(replacement) {
            return Err(bad("Final replacement receipt differs"));
        }
        guard
            .require_progress(replacement)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        let mut root = record(&tx, id(&replacement.intent))?;
        let command = winbridge_protocol::update::UpdateCommand {
            idempotency_key: format!("runtime-files-verified-{}", replacement.intent.attempt_id),
            expected_revision: root.revision,
            event: winbridge_protocol::update::UpdateEvent::FilesVerified,
            reason: "Runtime replacement: exact five moved files verified; activation pending"
                .into(),
        };
        supervisor::require_driver(&tx, a, &root.update_id, command.event)?;
        let previous = root.phase;
        root.phase = advance_update(root.phase, command.event).map_err(bad)?;
        root.revision = root
            .revision
            .checked_add(1)
            .filter(|n| *n <= MAX_UPDATE_COUNTER)
            .ok_or_else(|| bad("Replacement root revision exhausted"))?;
        root.updated_at_ms = now_ms()?.max(root.updated_at_ms);
        root.reason = Some(command.reason.clone());
        let raw = encode(&root)?;
        one(tx.execute("UPDATE updates SET record=?1,revision=?2,phase=?3,active=?4 WHERE id=?5 AND revision=?6",
            params![raw,root.revision as i64,encode(&root.phase)?,update_blocks_installation(root.phase),root.update_id,command.expected_revision as i64]).map_err(storage)?)?;
        let transition = UpdateTransition {
            sequence: 0,
            update_id: root.update_id.clone(),
            revision: root.revision,
            previous_phase: Some(previous),
            phase: root.phase,
            occurred_at_ms: root.updated_at_ms,
            owner_epoch: a.epoch(),
            owner_id: a.owner_id().into(),
            command: Some(command.clone()),
        };
        append_transition(&tx, &transition, Some(&encode(&command)?), &raw)?;
        if record(&tx, &root.update_id)? != root {
            return Err(bad("FilesVerified root readback differs"));
        }
        tx.commit().map_err(storage)?;
        Ok(root)
    }
    pub fn require_runtime_replacement_current(
        &self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        expected: &RuntimeReplacementRecord,
        permit: &RuntimeReplacementPermit,
    ) -> Result<()> {
        expected.validate().map_err(bad)?;
        self.check_directory(a)?;
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        current(&tx, a, s, &expected.intent)?;
        if permit.intent != expected.intent
            || read(&tx, id(&expected.intent))?.as_ref() != Some(expected)
        {
            return Err(fail(
                JournalErrorCode::RevisionConflict,
                "Replacement current scope/permit/revision differs",
            ));
        }
        let shutdown = state_backup::read(&tx, id(&expected.intent))?
            .ok_or_else(|| bad("Replacement backup missing"))?
            .intent
            .binding
            .shutdown
            .intent
            .clone();
        if permit.shutdown != shutdown {
            return Err(bad("Replacement original shutdown scope differs"));
        }
        tx.commit().map_err(storage)
    }
    #[cfg(windows)]
    pub(crate) fn replacement_anchors(
        &self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        expected: &RuntimeReplacementRecord,
        permit: &RuntimeReplacementPermit,
        guard: &crate::shutdown::ShutdownExitGuard,
    ) -> Result<AdmissionPins> {
        self.require_runtime_replacement_current(a, s, expected, permit)?;
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        let pins = physical(&tx, s, &expected.intent.preparation, guard, false)?;
        tx.commit().map_err(storage)?;
        Ok(pins)
    }
    pub fn inspect_runtime_replacement(
        directory: &Path,
        update_id: &str,
    ) -> Result<Option<RuntimeReplacementRecord>> {
        check_files(directory)?;
        let mut c = connection(&directory.join("updates.sqlite"), true)?;
        let tx = c.transaction().map_err(storage)?;
        let r = read(&tx, update_id)?;
        tx.commit().map_err(storage)?;
        Ok(r)
    }
    pub fn admit_runtime_replacement(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        guard: Option<&crate::shutdown::ShutdownExitGuard>,
    ) -> Result<RuntimeReplacementAdmission> {
        self.check_directory(a)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        if let Some(saved) = read(&tx, &s.spec.update_id)? {
            return Ok(RuntimeReplacementAdmission::Existing(Box::new(saved)));
        }
        if !cfg!(windows) {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Fresh runtime replacement admission requires native Windows ownership",
            ));
        }
        let prepared = runtime_preparation::read(&tx, &s.spec.update_id)?
            .ok_or_else(|| bad("Replacement preparation missing"))?;
        let intent = RuntimeReplacementIntent {
            schema_version: 1,
            attempt_id: Uuid::new_v4().to_string(),
            admitted_at_ms: now_ms()?,
            preparation: prepared,
        };
        current(&tx, a, s, &intent)?;
        let health = health::read(&tx, &s.spec.update_id)?
            .ok_or_else(|| bad("Replacement health missing"))?;
        crate::health::validate_fresh_success(&health)
            .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        let r = RuntimeReplacementRecord::planned(intent.clone()).map_err(bad)?;
        let _pins = physical(
            &tx,
            s,
            &r.intent.preparation,
            guard.ok_or_else(|| {
                fail(
                    JournalErrorCode::PreconditionsChanged,
                    "Replacement needs original OS custody",
                )
            })?,
            true,
        )?;
        let shutdown = state_backup::read(&tx, id(&intent))?
            .ok_or_else(|| bad("Replacement shutdown missing"))?
            .intent
            .binding
            .shutdown
            .intent
            .clone();
        insert(&tx, &r)?;
        if read(&tx, id(&intent))?.as_ref() != Some(&r) {
            return Err(bad("Replacement causal admission readback differs"));
        }
        tx.commit().map_err(storage)?;
        Ok(RuntimeReplacementAdmission::Fresh(Box::new(
            RuntimeReplacementPermit { intent, shutdown },
        )))
    }
    /// Successful progress requires the original consuming native guard and
    /// actual file locations matching the proposed exact causal prefix.
    #[cfg(windows)]
    pub fn update_runtime_replacement(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        old: &RuntimeReplacementRecord,
        next: RuntimeReplacementRecord,
        guard: &mut crate::runtime_replacement::RuntimeReplacementGuard,
    ) -> Result<RuntimeReplacementRecord> {
        // Validate every callback path/scope before any physical inspection.
        old.advance(&next).map_err(bad)?;
        self.check_directory(a)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        current(&tx, a, s, &old.intent)?;
        if guard.permit().intent != old.intent || read(&tx, id(&old.intent))?.as_ref() != Some(old)
        {
            return Err(fail(
                JournalErrorCode::RevisionConflict,
                "Replacement guard/scope/revision differs",
            ));
        }
        if matches!(next.state, RuntimeReplacementState::Indeterminate { .. }) {
            if let RuntimeReplacementState::Indeterminate { reason, .. } = &next.state {
                guard.stop(reason.clone());
            }
        } else {
            guard
                .require_progress(&next)
                .map_err(|e| fail(JournalErrorCode::PreconditionsChanged, e))?;
        }
        persist(&tx, old, &next)?;
        tx.commit().map_err(storage)?;
        Ok(next)
    }
    /// Recording uncertainty grants no further physical effect or success receipt.
    pub fn mark_runtime_replacement_indeterminate(
        &mut self,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        expected: &RuntimeReplacementRecord,
        permit: &RuntimeReplacementPermit,
        reason: String,
    ) -> Result<RuntimeReplacementRecord> {
        let next = expected.indeterminate(reason).map_err(bad)?;
        self.check_directory(a)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        current(&tx, a, s, &expected.intent)?;
        if permit.intent != expected.intent
            || read(&tx, id(&expected.intent))?.as_ref() != Some(expected)
        {
            return Err(fail(
                JournalErrorCode::RevisionConflict,
                "Replacement permission/attempt/revision differs",
            ));
        }
        persist(&tx, expected, &next)?;
        tx.commit().map_err(storage)?;
        Ok(next)
    }
}
#[cfg(test)]
mod tests;

#[cfg(all(windows, test))]
#[test]
fn replacement_anchors_check_names_between_moves_and_hash_at_boundaries() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("fixed.bin");
    let backup = root.path().join("backup.sqlite");
    std::fs::write(&path, b"fixed").unwrap();
    std::fs::write(&backup, b"backup").unwrap();
    let mut pins = AdmissionPins {
        _directories: vec![],
        _files: vec![crate::artifact::pin(&path).unwrap()],
        _backup: crate::state_backup::pin_backup_file(&backup).unwrap(),
    };
    let moving = RuntimeReplacementState::Replacing {
        directory_identity: "dir".into(),
    };
    let done = RuntimeReplacementState::FilesMoved {
        directory_identity: "dir".into(),
    };
    pins.check_replacement_progress(&moving).unwrap();
    pins.check_replacement_progress(&done).unwrap();
    assert!(std::fs::write(&path, b"other").is_err());
    assert!(std::fs::remove_file(&path).is_err());
    // Corrupt only the test receipt to distinguish a full read from a name check.
    pins._files[0].evidence.sha256.clear();
    pins.check_replacement_progress(&moving).unwrap();
    assert!(pins
        .check_replacement_progress(&RuntimeReplacementState::DirectoryIssued {})
        .is_err());
    assert!(pins.check_replacement_progress(&done).is_err());
    pins._files[0].evidence.file_identity.clear();
    assert!(pins.check_replacement_progress(&moving).is_err());
}
