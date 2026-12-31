use super::{plan_file, require_idle_predecessor, require_same_journal, Result, RuntimeImage};
use crate::activation::ActivationWriterRecord;
use crate::runtime_replacement::RuntimeReplacementState;
use crate::{
    artifact::{pin, pin_limited, ImageEvidence, Pinned},
    installed_set::pin_installed_set,
    journal::{runtime_rollback, UpdateJournal, UpdateJournalInfo},
    runtime_preimages::pin_saved_runtime,
    shutdown::ShutdownStatePins,
    state_backup::{pin_backup_file, StateBackupFilePin},
    UpdateConfig,
};
use rusqlite::{backup::Backup, Connection, OpenFlags};
use serde::Serialize;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use winbridge_platform::{
    infrastructure::require_process_gone,
    runtime_files::OwnedRuntimeFile,
    source_files::{
        directory_identity, move_directory_new, require_same_volume, sync_parent, PinnedDirectory,
    },
};
use winbridge_protocol::update::WorkerStateBackupReport;
use winbridge_protocol::update::{UpdateRecord, UpdateSourcePin};

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}

struct Move {
    file: OwnedRuntimeFile,
    destination: PathBuf,
    parent_identity: String,
}

impl Move {
    fn acquire(source: ImageEvidence, destination: PathBuf, parent_identity: &str) -> Result<Self> {
        let file = OwnedRuntimeFile::acquire(
            Path::new(&source.path),
            &source.file_identity,
            source.bytes,
            &source.sha256,
        )
        .map_err(err)?;
        Ok(Self {
            file,
            destination,
            parent_identity: parent_identity.into(),
        })
    }
}

fn observe(path: &Path) -> Result<Option<Pinned>> {
    winbridge_platform::require_safe_path(path).map_err(err)?;
    if path.try_exists().map_err(err)? {
        pin(path).map(Some)
    } else {
        Ok(None)
    }
}

fn relocated(original: &ImageEvidence, path: &Path) -> Result<ImageEvidence> {
    let mut result = original.clone();
    result.path = path
        .to_str()
        .ok_or("Runtime file path must be UTF-8")?
        .into();
    Ok(result)
}

fn observe_expected(path: &Path, expected: &ImageEvidence) -> Result<bool> {
    match observe(path)? {
        None => Ok(false),
        Some(actual) if actual.evidence == relocated(expected, path)? => Ok(true),
        _ => Err(format!("Unexpected file at {}", path.display())),
    }
}

fn read_only(path: &Path) -> Result<Connection> {
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut name = path.as_os_str().to_os_string();
        name.push(suffix);
        winbridge_platform::require_safe_path(Path::new(&name)).map_err(err)?;
    }
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)
}

fn require_sealed_snapshot(path: &Path) -> Result<()> {
    for suffix in ["-wal", "-journal"] {
        let mut name = path.as_os_str().to_os_string();
        name.push(suffix);
        let sidecar = Path::new(&name);
        winbridge_platform::require_safe_path(sidecar).map_err(err)?;
        if sidecar.try_exists().map_err(err)? && sidecar.metadata().map_err(err)?.len() != 0 {
            return Err("Archived journal has an unverified write sidecar".into());
        }
    }
    Ok(())
}

fn snapshot(source: &Connection, path: &Path) -> Result<()> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(err)?;
    let mut target =
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(err)?;
    Backup::new(source, &mut target)
        .map_err(err)?
        .run_to_completion(128, Duration::from_millis(10), None)
        .map_err(err)?;
    drop(target);
    file.sync_all().map_err(err)
}

fn write_new_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(err)?;
    let bytes = serde_json::to_vec_pretty(value).map_err(err)?;
    file.write_all(&bytes).map_err(err)?;
    file.sync_all().map_err(err)?;
    sync_parent(path).map_err(err)
}

/// Seal the predecessor while its original updater is idle. The operator keeps
/// this directory with its request so periodic archive rotation cannot substitute it.
pub fn prepare_rollback_checkpoint(
    config: &UpdateConfig,
    key: &str,
    archive: &Path,
    archive_sha256: &str,
    destination: &Path,
) -> Result<serde_json::Value> {
    if config.schema_version != 4 || config.installation.is_none() {
        return Err("Rollback checkpoint requires a Standard installation".into());
    }
    winbridge_core::update::validate_update_key(key)?;
    winbridge_platform::require_safe_path(destination).map_err(err)?;
    winbridge_platform::require_local_disk(destination).map_err(err)?;
    let parent = destination
        .parent()
        .ok_or("Missing rollback checkpoint parent")?;
    let parent = PinnedDirectory::acquire(parent, None).map_err(err)?;
    let runtime = config.runtime_directory.canonicalize().map_err(err)?;
    let state = runtime.join("update-state");
    let scope = crate::installation_scope(config)?;
    let (_lock, info) = runtime_rollback::lock_idle(&state, &scope, key).map_err(err)?;
    let installed = pin_installed_set(&runtime, &info.installation_id, &scope)?;
    let build = &installed.observation().manifest.artifacts[0]
        .descriptor
        .build;
    let manifest = build
        .source_manifest_sha256
        .as_deref()
        .ok_or("Missing installed source manifest")?;
    let verified = crate::archive::verify_archive(archive, archive_sha256, manifest)?;
    if build.source_commit.as_deref() != Some(verified.source.source_commit.as_str())
        || !verified.source.includes_built_ui
    {
        return Err("Rollback archive differs from the installed Standard source".into());
    }
    let source = pin_limited(archive, verified.archive_bytes)?;
    if source.evidence.sha256 != archive_sha256 {
        return Err("Archived source changed during rollback preparation".into());
    }
    parent.revalidate().map_err(err)?;
    fs::create_dir(destination).map_err(err)?;
    let checkpoint = PinnedDirectory::acquire(destination, None).map_err(err)?;
    let source = source.copy_new(&destination.join("source.zip"))?;
    let database = destination.join("updates.sqlite");
    snapshot(&read_only(&state.join("updates.sqlite"))?, &database)?;
    if crate::journal::UpdateJournal::inspect(destination).map_err(err)? != info {
        return Err("Rollback checkpoint does not match the idle journal".into());
    }
    require_sealed_snapshot(&database)?;
    if read_only(&database)?
        .query_row("PRAGMA quick_check", [], |row| row.get::<_, String>(0))
        .map_err(err)?
        != "ok"
    {
        return Err("Rollback checkpoint database failed integrity verification".into());
    }
    let database = pin_backup_file(&database)?;
    installed.revalidate()?;
    checkpoint.revalidate().map_err(err)?;
    let report = serde_json::json!({
        "kind": "standard_rollback_checkpoint",
        "schemaVersion": 1,
        "idempotencyKey": key,
        "journal": info,
        "baselineManifestSha256": manifest,
        "installedManifestSha256": installed.observation().manifest_file.sha256,
        "archiveSha256": source.evidence.sha256,
        "databaseSha256": database.evidence().sha256,
    });
    write_new_json(&destination.join("snapshot.json"), &report)?;
    Ok(report)
}

struct SourceRestore {
    current: PathBuf,
    current_identity: String,
    staged: PathBuf,
    staged_identity: String,
    displaced: PathBuf,
    parent: PinnedDirectory,
    baseline: UpdateSourcePin,
    candidate_manifest: String,
}

struct IdleCheckpoint {
    database: StateBackupFilePin,
    journal: UpdateJournalInfo,
    archive_sha256: Option<String>,
}

fn read_idle_checkpoint(
    state: &Path,
    evidence: &runtime_rollback::RollbackEvidence,
    database: &Path,
    sha256: &str,
    standard: bool,
) -> Result<IdleCheckpoint> {
    let database = pin_backup_file(database)?;
    if database.evidence().sha256 != sha256 {
        return Err("Idle updater archive hash differs".into());
    }
    let path = Path::new(&database.evidence().path);
    if path.file_name().and_then(|name| name.to_str()) != Some("updates.sqlite")
        || path.starts_with(state)
    {
        return Err("Expected a distinct updater archive".into());
    }
    require_sealed_snapshot(path)?;
    let journal =
        UpdateJournal::inspect(path.parent().ok_or("Archive directory missing")?).map_err(err)?;
    if journal.active_update_id.is_some()
        || journal.schema_version != evidence.info.schema_version
        || journal.installation_id != evidence.info.installation_id
        || journal.scope_sha256 != evidence.info.scope_sha256
        || journal.owner_epoch >= evidence.info.owner_epoch
        || journal.last_sequence >= evidence.info.last_sequence
    {
        return Err("Idle updater archive does not precede the original scoped attempt".into());
    }
    let mut receipt_file = pin_limited(&path.with_file_name("snapshot.json"), 64 * 1024)?;
    let receipt: serde_json::Value =
        serde_json::from_slice(&receipt_file.read_verified_bytes(64 * 1024)?).map_err(err)?;
    let request = &evidence.root.request;
    if receipt["journal"] != serde_json::to_value(&journal).map_err(err)?
        || receipt["databaseSha256"] != sha256
        || receipt["baselineManifestSha256"] != request.expected.baseline_manifest_sha256
    {
        return Err(
            "Idle updater archive does not match its original source and journal receipt".into(),
        );
    }
    let archive_sha256 = if standard {
        if receipt["kind"] != "standard_rollback_checkpoint"
            || receipt["schemaVersion"] != 1
            || receipt["idempotencyKey"] != request.idempotency_key
            || receipt["installedManifestSha256"]
                != evidence.replacement.batch.files[4].spec.old.sha256
        {
            return Err("Standard rollback checkpoint belongs to another prepared request".into());
        }
        Some(
            receipt["archiveSha256"]
                .as_str()
                .ok_or("Missing predecessor archive hash")?
                .to_owned(),
        )
    } else {
        None
    };
    require_idle_predecessor(
        &read_only(&state.join("updates.sqlite"))?,
        &read_only(path)?,
        &evidence.root.update_id,
    )?;
    Ok(IdleCheckpoint {
        database,
        journal,
        archive_sha256,
    })
}

impl SourceRestore {
    fn prepare(
        config: &UpdateConfig,
        root: &UpdateRecord,
        previous: &winbridge_protocol::BuildIdentity,
        stage: &Path,
        archive: &Path,
        archive_sha256: &str,
    ) -> Result<Self> {
        let manifest = &root.request.expected.baseline_manifest_sha256;
        if previous.source_manifest_sha256.as_ref() != Some(manifest)
            || manifest == &root.request.source.manifest_sha256
        {
            return Err("Original source must match the prior installed build and differ from the candidate".into());
        }
        let current = config.source_directory.canonicalize().map_err(err)?;
        let parent =
            PinnedDirectory::acquire(current.parent().ok_or("Source parent missing")?, None)
                .map_err(err)?;
        require_same_volume(&current, stage).map_err(err)?;
        crate::verify_source(&current, &root.request.source.manifest_sha256)?;
        let current_identity = directory_identity(&current).map_err(err)?;
        let baseline = UpdateSourcePin {
            archive_name: archive
                .file_name()
                .and_then(std::ffi::OsStr::to_str)
                .ok_or("Expected a local previous source ZIP")?
                .into(),
            archive_sha256: archive_sha256.into(),
            manifest_sha256: manifest.clone(),
            source_commit: previous
                .source_commit
                .clone()
                .ok_or("Previous build source commit missing")?,
        };
        let source_stage = stage.join("source-staged");
        crate::archive::stage_archive(archive, &baseline, &source_stage)?;
        let staged = source_stage.join("source");
        let staged_identity = directory_identity(&staged).map_err(err)?;
        Ok(Self {
            current,
            current_identity,
            staged,
            staged_identity,
            displaced: stage.join("source-displaced"),
            parent,
            baseline,
            candidate_manifest: root.request.source.manifest_sha256.clone(),
        })
    }

    fn apply(&self) -> Result<()> {
        self.parent.revalidate_held_chain().map_err(err)?;
        if directory_identity(&self.current).map_err(err)? != self.current_identity
            || directory_identity(&self.staged).map_err(err)? != self.staged_identity
        {
            return Err("Live or staged source directory changed before restoration".into());
        }
        crate::verify_source(&self.current, &self.candidate_manifest)?;
        crate::verify_source(&self.staged, &self.baseline.manifest_sha256)?;
        move_directory_new(&self.current, &self.displaced).map_err(err)?;
        if directory_identity(&self.displaced).map_err(err)? != self.current_identity {
            return Err("Displaced source directory differs from the frozen plan".into());
        }
        move_directory_new(&self.staged, &self.current).map_err(err)?;
        if directory_identity(&self.current).map_err(err)? != self.staged_identity {
            return Err("Restored source directory differs from the frozen archive".into());
        }
        crate::verify_source(&self.current, &self.baseline.manifest_sha256)?;
        Ok(())
    }
}

/// Restore the old executable set and optionally its verified source archive.
/// Both journals and startup barriers stay in place until lease reconciliation.
#[cfg(feature = "update-validation")]
pub fn restore_runtime_files(
    config: &UpdateConfig,
    id: &str,
    previous_source: Option<(&Path, &str)>,
) -> Result<serde_json::Value> {
    if config.schema_version != 3 || config.installation.is_some() {
        return Err("Runtime file restore validation requires an isolated schema3 fixture".into());
    }
    restore_runtime_files_inner(config, id, previous_source, None, None)
}

struct StandardRestore<'a> {
    inspect_partial: bool,
    snapshot: &'a Path,
    sha256: &'a str,
    check_worker: &'a dyn Fn(&WorkerStateBackupReport) -> Result<()>,
}

/// Observe an offline Standard replacement under the original recovery locks.
/// The report is never consumed as a permit. Rollback must reacquire all pins.
pub fn inspect_partial_replacement(
    config: &UpdateConfig,
    id: &str,
    idle_snapshot: &Path,
    expected_sha256: &str,
    check_worker: impl Fn(&WorkerStateBackupReport) -> Result<()>,
) -> Result<serde_json::Value> {
    if config.schema_version != 4 || config.installation.is_none() {
        return Err("Partial inspection requires a schema4 Standard installation".into());
    }
    restore_runtime_files_inner(
        config,
        id,
        None,
        Some(StandardRestore {
            inspect_partial: true,
            snapshot: idle_snapshot,
            sha256: expected_sha256,
            check_worker: &check_worker,
        }),
        None,
    )
}

#[derive(Clone, Copy)]
enum RecoveryWriter<'a> {
    Unfinalized(&'a ActivationWriterRecord),
    Released(&'a runtime_rollback::ReleasedInspection),
}
impl<'a> RecoveryWriter<'a> {
    fn record(self) -> &'a ActivationWriterRecord {
        match self {
            Self::Unfinalized(w) => w,
            Self::Released(e) => &e.writer,
        }
    }
}

fn restore_runtime_files_inner(
    config: &UpdateConfig,
    id: &str,
    previous_source: Option<(&Path, &str)>,
    standard: Option<StandardRestore<'_>>,
    writer: Option<RecoveryWriter<'_>>,
) -> Result<serde_json::Value> {
    let root = config.runtime_directory.canonicalize().map_err(err)?;
    let state = root.join("update-state");
    let scope = crate::installation_scope(config)?;
    let evidence = lock_recovery(&state, &scope, id, writer)?;
    let inspecting = standard.as_ref().is_some_and(|v| v.inspect_partial);
    if inspecting && evidence.root.phase != winbridge_protocol::update::UpdatePhase::Replacing {
        return Err("Partial inspection requires the original Replacing phase".into());
    }
    let replacement = &evidence.replacement;
    let plan = &replacement.intent.preparation.plan;
    let run = root.join("update").join(id);
    let run_pin = PinnedDirectory::acquire(&run, Some(&plan.parent_identity)).map_err(err)?;
    let stage = run.join("rollback-files");
    winbridge_platform::require_safe_path(&stage).map_err(err)?;
    if stage.try_exists().map_err(err)? {
        return Err(
            "Runtime rollback already issued or staged; inspect the original attempt".into(),
        );
    }
    let root_pin = PinnedDirectory::acquire(&root, Some(&plan.runtime_identity)).map_err(err)?;
    let prepared = plan.directory();
    let prepared_identity = replacement
        .intent
        .preparation
        .directory_identity
        .as_deref()
        .ok_or("Missing prepared runtime directory identity")?;
    let prepared_pin = PinnedDirectory::acquire(&prepared, Some(prepared_identity)).map_err(err)?;
    let previous = pin_saved_runtime(config, id)?;
    let previous_set = previous.observation();
    let backup = &evidence.backup;
    let worker_config = pin(&config.worker_config_path)?;
    if worker_config.evidence != backup.worker_config {
        return Err("Worker configuration changed after shutdown".into());
    }
    let worker = ShutdownStatePins::capture(Path::new(&backup.state.state_directory))
        .and_then(ShutdownStatePins::try_lock)
        .map_err(err)?;
    if worker.observation() != &backup.state {
        return Err("Original worker journal or instance lock changed".into());
    }
    require_process_gone(&backup.shutdown_receipt.process).map_err(err)?;
    require_process_gone(&evidence.supervisor).map_err(err)?;
    if let Some(writer) = writer {
        require_process_gone(&writer.record().command.binding.physical.process).map_err(err)?;
    }
    let checkpoint = pin_backup_file(Path::new(&backup.backup.path))?;
    if checkpoint.evidence() != &backup.backup {
        return Err("Final worker backup differs from its receipt".into());
    }
    let backup_path = Path::new(&backup.backup.path);
    require_sealed_snapshot(backup_path)?;
    let saved_journal = read_only(backup_path)?;
    let worker_state = Path::new(&backup.state.state_directory);
    let mut guard = pin_limited(&worker_state.join("worker-update-guard.json"), 32 * 1024)?;
    let raw_guard = guard.read_verified_bytes(32 * 1024)?;
    let value: serde_json::Value = serde_json::from_slice(&raw_guard).map_err(err)?;
    if value["schemaVersion"] != 1
        || value["spec"]
            != serde_json::to_value(&backup.shutdown_receipt.lease.spec).map_err(err)?
    {
        return Err("Original worker startup guard differs".into());
    }
    let worker_journal = read_only(&worker_state.join("journal.sqlite"))?;
    require_worker_journal(&worker_journal, &saved_journal, writer)?;
    let idle = standard
        .as_ref()
        .map(|standard| {
            (standard.check_worker)(backup)?;
            read_idle_checkpoint(&state, &evidence, standard.snapshot, standard.sha256, true)
        })
        .transpose()?;
    let archive = idle
        .as_ref()
        .map(|checkpoint| -> Result<_> {
            Ok((
                Path::new(&checkpoint.database.evidence().path).with_file_name("source.zip"),
                checkpoint
                    .archive_sha256
                    .as_deref()
                    .ok_or("Missing predecessor archive hash")?,
            ))
        })
        .transpose()?;
    let previous_source = archive
        .as_ref()
        .map(|(path, sha)| (path.as_path(), *sha))
        .or(previous_source);

    // Freeze every move before making the first one. Reverse order returns the
    // original worker last. No move overwrites an existing file.
    let mut moves = Vec::new();
    let mut unchanged = Vec::new();
    let mut files = Vec::new();
    let retained = replacement.intent.retained_directory();
    for record in replacement.batch.files.iter().rev() {
        let spec = &record.spec;
        let live = observe(&spec.installed_path())?;
        let location = match &live {
            None => RuntimeImage::Missing,
            Some(actual) if actual.evidence == spec.old => RuntimeImage::Original,
            Some(actual)
                if actual.evidence == relocated(&spec.prepared, &spec.installed_path())? =>
            {
                RuntimeImage::Candidate
            }
            _ => return Err(format!("Foreign runtime file: {}", spec.file.name())),
        };
        let has_old = observe_expected(&spec.retained_path(), &spec.old)?;
        let has_new = observe_expected(Path::new(&spec.prepared.path), &spec.prepared)?;
        let (return_candidate, return_original) =
            plan_file(&record.state, location, has_old, has_new)?;
        if inspecting {
            files.push(serde_json::json!({
                "file": spec.file, "state": record.state,
                "live": match location {
                    RuntimeImage::Original => "original",
                    RuntimeImage::Candidate => "candidate",
                    RuntimeImage::Missing => "missing",
                },
                "originalRetained": has_old, "candidatePrepared": has_new,
                "returnCandidate": return_candidate, "returnOriginal": return_original,
            }));
        }
        if return_candidate {
            let candidate = live
                .ok_or("Missing live candidate after observation")?
                .evidence
                .clone();
            moves.push(Move::acquire(
                candidate,
                PathBuf::from(&spec.prepared.path),
                prepared_identity,
            )?);
        } else if let Some(live) = live {
            unchanged.push(live);
        }
        if return_original {
            moves.push(Move::acquire(
                relocated(&spec.old, &spec.retained_path())?,
                spec.installed_path(),
                &plan.runtime_identity,
            )?);
        }
    }
    let effective_state = match &replacement.state {
        RuntimeReplacementState::Indeterminate { previous, .. } => previous.as_ref(),
        state => state,
    };
    let retained_pin = match effective_state {
        RuntimeReplacementState::Replacing { directory_identity }
        | RuntimeReplacementState::FilesMoved { directory_identity } => {
            Some(PinnedDirectory::acquire(&retained, Some(directory_identity)).map_err(err)?)
        }
        _ => None,
    };

    if inspecting {
        let (archive, sha) = previous_source.ok_or("Missing Standard source archive")?;
        let request = &evidence.root.request;
        let baseline = &request.expected.baseline_manifest_sha256;
        let prior = &previous_set.manifest.artifacts[0].descriptor.build;
        let verified = crate::archive::verify_archive(archive, sha, baseline)?;
        if prior.source_manifest_sha256.as_ref() != Some(baseline)
            || prior.source_commit.as_deref() != Some(verified.source.source_commit.as_str())
            || !verified.source.includes_built_ui
            || baseline == &request.source.manifest_sha256
        {
            return Err("Source archive differs from the prior Standard build".into());
        }
        crate::verify_source(&config.source_directory, &request.source.manifest_sha256)?;
        checkpoint.revalidate()?;
        worker.revalidate().map_err(err)?;
        guard.require_current_name()?;
        require_worker_journal(&worker_journal, &saved_journal, None)?;
        files.reverse();
        return Ok(serde_json::json!({
            "schemaVersion": 1, "kind": "partial_replacement_inspection",
            "readOnly": true, "grantsAuthority": false, "updateId": id,
            "key": request.idempotency_key, "journal": evidence.info,
            "rootPhase": evidence.root.phase, "rootRevision": evidence.root.revision,
            "replacementAttemptId": replacement.intent.attempt_id,
            "replacementRevision": replacement.revision,
            "originalWorker": backup.shutdown_receipt.process, "supervisor": evidence.supervisor,
            "files": files, "moveCount": moves.len(),
        }));
    }

    fs::create_dir(&stage)
        .map_err(|e| format!("Create rollback stage (existing attempts must be inspected): {e}"))?;
    let _stage_pin = PinnedDirectory::acquire(&stage, None).map_err(err)?;
    let source_restore = previous_source
        .map(|(archive, sha)| {
            SourceRestore::prepare(
                config,
                &evidence.root,
                &previous_set.manifest.artifacts[0].descriptor.build,
                &stage,
                archive,
                sha,
            )
        })
        .transpose()?;
    let worker_snapshot = stage.join("worker-before.sqlite");
    let updater_snapshot = stage.join("updater-before.sqlite");
    snapshot(&worker_journal, &worker_snapshot)?;
    snapshot(
        &read_only(&state.join("updates.sqlite"))?,
        &updater_snapshot,
    )?;
    let worker_snapshot = pin_backup_file(&worker_snapshot)?;
    let updater_snapshot = pin_backup_file(&updater_snapshot)?;
    require_worker_journal(&worker_journal, &saved_journal, writer)?;
    checkpoint.revalidate()?;
    worker.revalidate().map_err(err)?;
    guard.require_current_name()?;
    if let Some(standard) = &standard {
        (standard.check_worker)(backup)?;
    }
    write_new_json(
        &stage.join("intent.json"),
        &serde_json::json!({
            "schemaVersion": 1, "updateId": id, "rootRevision": evidence.root.revision,
            "retainedWriter": writer.map(RecoveryWriter::record),
            "replacementAttemptId": replacement.intent.attempt_id, "replacementRevision": replacement.revision,
            "workerSnapshot": worker_snapshot.evidence(), "updaterSnapshot": updater_snapshot.evidence(),
            "source": source_restore.as_ref().map(|source| serde_json::json!({
                "current": source.current, "currentIdentity": source.current_identity,
                "staged": source.staged, "stagedIdentity": source.staged_identity,
                "displaced": source.displaced, "baseline": source.baseline,
                "candidateManifestSha256": source.candidate_manifest,
            })),
            "moves": moves.iter().map(|action| (action.file.path(), &action.destination)).collect::<Vec<_>>(),
        }),
    )?;
    if let Some(source) = &source_restore {
        source.apply()?;
    }
    let count = moves.len();
    for mut action in moves {
        root_pin.revalidate_held_chain().map_err(err)?;
        run_pin.revalidate_held_chain().map_err(err)?;
        prepared_pin.revalidate_held_chain().map_err(err)?;
        if let Some(retained) = &retained_pin {
            retained.revalidate_held_chain().map_err(err)?;
        }
        action
            .file
            .move_new(&action.destination, &action.parent_identity)
            .map_err(err)?;
    }
    drop(unchanged);
    let installed = pin_installed_set(&root, &previous_set.manifest.installation_id, &scope)?;
    if installed.observation().manifest != previous_set.manifest
        || installed.observation().manifest_file != replacement.batch.files[4].spec.old
        || installed
            .observation()
            .images
            .iter()
            .ne(replacement.batch.files[..4]
                .iter()
                .map(|entry| &entry.spec.old))
    {
        return Err("Restored runtime differs from the original installed set".into());
    }
    require_worker_journal(&worker_journal, &saved_journal, writer)?;
    let report = serde_json::json!({
        "kind": "runtime_files_restored", "schemaVersion": 1, "updateId": id,
        "moves": count, "stage": stage, "installedSet": installed.observation(),
        "sourceManifestSha256": source_restore.as_ref().map(|source| &source.baseline.manifest_sha256),
        "workerStarted": false, "workerLeaseReleased": false,
    });
    write_new_json(&stage.join("verified.json"), &report)?;
    Ok(report)
}

/// Close the original fixture attempt under both locks. The worker callback
/// must check its execution domain and commit only the original lease release,
/// after the journal restore callback succeeds.
#[cfg(feature = "update-validation")]
pub fn finish_fixture_rollback(
    config: &UpdateConfig,
    id: &str,
    idle_snapshot: &Path,
    expected_sha256: &str,
    release: impl FnOnce(&WorkerStateBackupReport, &mut dyn FnMut() -> Result<()>) -> Result<()>,
) -> Result<serde_json::Value> {
    if config.schema_version != 3 || config.installation.is_some() {
        return Err("Offline rollback finalization requires a validation fixture".into());
    }
    finish_rollback(
        config,
        id,
        idle_snapshot,
        expected_sha256,
        false,
        None,
        release,
    )
}

pub fn rollback_interrupted_standard(
    config: &UpdateConfig,
    id: &str,
    idle_snapshot: &Path,
    expected_sha256: &str,
    check_worker: impl Fn(&WorkerStateBackupReport) -> Result<()>,
    release: impl FnOnce(&WorkerStateBackupReport, &mut dyn FnMut() -> Result<()>) -> Result<()>,
) -> Result<serde_json::Value> {
    if config.schema_version != 4 || config.installation.is_none() {
        return Err("Standard rollback requires a schema4 installation".into());
    }
    restore_runtime_files_inner(
        config,
        id,
        None,
        Some(StandardRestore {
            inspect_partial: false,
            snapshot: idle_snapshot,
            sha256: expected_sha256,
            check_worker: &check_worker,
        }),
        None,
    )?;
    finish_rollback(
        config,
        id,
        idle_snapshot,
        expected_sha256,
        true,
        None,
        release,
    )
}

fn finish_rollback(
    config: &UpdateConfig,
    id: &str,
    idle_snapshot: &Path,
    expected_sha256: &str,
    standard: bool,
    writer: Option<RecoveryWriter<'_>>,
    release: impl FnOnce(&WorkerStateBackupReport, &mut dyn FnMut() -> Result<()>) -> Result<()>,
) -> Result<serde_json::Value> {
    let runtime = config.runtime_directory.canonicalize().map_err(err)?;
    let state = runtime.join("update-state");
    let scope = crate::installation_scope(config)?;
    let evidence = lock_recovery(&state, &scope, id, writer)?;
    let plan = &evidence.replacement.intent.preparation.plan;
    let _runtime_pin =
        PinnedDirectory::acquire(&runtime, Some(&plan.runtime_identity)).map_err(err)?;
    let run = runtime.join("update").join(id);
    let _run_pin = PinnedDirectory::acquire(&run, Some(&plan.parent_identity)).map_err(err)?;
    let stage = run.join("rollback-files");
    let _stage_pin = PinnedDirectory::acquire(&stage, None).map_err(err)?;
    let verified = pin_limited(&stage.join("verified.json"), 64 * 1024)?;
    let verified: serde_json::Value =
        serde_json::from_slice(&crate::read(Path::new(&verified.evidence.path), 64 * 1024)?)
            .map_err(err)?;
    let installed = pin_installed_set(&runtime, &evidence.info.installation_id, &scope)?;
    let baseline = &evidence.root.request.expected.baseline_manifest_sha256;
    if verified["kind"] != "runtime_files_restored"
        || verified["updateId"] != id
        || verified["sourceManifestSha256"] != *baseline
        || verified["installedSet"] != serde_json::to_value(installed.observation()).map_err(err)?
        || installed.observation().manifest_file != evidence.replacement.batch.files[4].spec.old
        || installed
            .observation()
            .images
            .iter()
            .ne(evidence.replacement.batch.files[..4]
                .iter()
                .map(|file| &file.spec.old))
    {
        return Err(
            "Verified restoration differs from the original installed files or source".into(),
        );
    }
    let source = crate::verify_source(&config.source_directory, baseline)?;
    if installed.observation().manifest.artifacts[0]
        .descriptor
        .build
        .source_manifest_sha256
        .as_ref()
        != Some(baseline)
    {
        return Err("Restored source differs from original executable provenance".into());
    }
    let backup = &evidence.backup;
    let worker_config = pin(&config.worker_config_path)?;
    if worker_config.evidence != backup.worker_config {
        return Err("Worker configuration differs from its shutdown receipt".into());
    }
    let worker_state = Path::new(&backup.state.state_directory);
    let locked = ShutdownStatePins::capture(worker_state)
        .and_then(ShutdownStatePins::try_lock)
        .map_err(err)?;
    if locked.observation() != &backup.state {
        return Err("Original worker state differs from shutdown receipt".into());
    }
    require_process_gone(&evidence.supervisor).map_err(err)?;
    if let Some(writer) = writer {
        require_process_gone(&writer.record().command.binding.physical.process).map_err(err)?;
    }
    require_process_gone(&backup.shutdown_receipt.process).map_err(err)?;
    let guard_path = worker_state.join("worker-update-guard.json");
    let archived_guard = worker_state.join(format!("worker-update-guard.rollback-{id}.json"));
    let restore_intent = stage.join("finish-intent.json");
    let finish_report = stage.join("finished.json");
    for path in [&archived_guard, &restore_intent, &finish_report] {
        winbridge_platform::require_safe_path(path).map_err(err)?;
        if path.try_exists().map_err(err)? {
            return Err("Fixture rollback already issued; preserve the same attempt".into());
        }
    }
    let mut guard = pin_limited(&guard_path, 32 * 1024)?;
    let guard_value: serde_json::Value =
        serde_json::from_slice(&guard.read_verified_bytes(32 * 1024)?).map_err(err)?;
    if guard_value["schemaVersion"] != 1
        || guard_value["spec"]
            != serde_json::to_value(&backup.shutdown_receipt.lease.spec).map_err(err)?
    {
        return Err("Original startup guard differs from its shutdown receipt".into());
    }

    let prior = read_idle_checkpoint(&state, &evidence, idle_snapshot, expected_sha256, standard)?;
    let final_worker = pin_backup_file(Path::new(&backup.backup.path))?;
    if final_worker.evidence() != &backup.backup {
        return Err("Final worker backup differs".into());
    }
    require_sealed_snapshot(Path::new(&backup.backup.path))?;
    require_worker_journal(
        &read_only(&worker_state.join("journal.sqlite"))?,
        &read_only(Path::new(&backup.backup.path))?,
        writer,
    )?;
    let updater_path = state.join("updates.sqlite");
    let archived = pin_backup_file(&stage.join("updater-before.sqlite"))?;
    require_sealed_snapshot(Path::new(&archived.evidence().path))?;
    let runtime_intent: serde_json::Value =
        serde_json::from_slice(&crate::read(&stage.join("intent.json"), 64 * 1024)?)
            .map_err(err)?;
    if runtime_intent["updateId"] != id
        || runtime_intent["rootRevision"] != evidence.root.revision
        || runtime_intent["replacementAttemptId"] != evidence.replacement.intent.attempt_id
        || runtime_intent["replacementRevision"] != evidence.replacement.revision
        || runtime_intent["updaterSnapshot"]
            != serde_json::to_value(archived.evidence()).map_err(err)?
    {
        return Err(
            "Archived interrupted updater differs from its original rollback intent".into(),
        );
    }
    require_same_journal(
        &read_only(&updater_path)?,
        &read_only(Path::new(&archived.evidence().path))?,
    )?;

    let mut prior_copy = Connection::open_in_memory().map_err(err)?;
    let idle = read_only(Path::new(&prior.database.evidence().path))?;
    Backup::new(&idle, &mut prior_copy)
        .map_err(err)?
        .run_to_completion(128, Duration::from_millis(10), None)
        .map_err(err)?;
    // Preserve fencing and cursor allocation even though the failed attempt's
    // records remain exclusively in the preserved archive.
    prior_copy
        .execute(
            "UPDATE installation SET epoch=?1,owner=?2 WHERE singleton=1",
            rusqlite::params![evidence.info.owner_epoch as i64, plan.owner_id],
        )
        .map_err(err)?;
    prior_copy
        .execute("DELETE FROM sqlite_sequence WHERE name='transitions'", [])
        .map_err(err)?;
    prior_copy
        .execute(
            "INSERT INTO sqlite_sequence(name,seq) VALUES('transitions',?1)",
            [evidence.info.last_sequence as i64],
        )
        .map_err(err)?;
    let expected = UpdateJournalInfo {
        owner_epoch: evidence.info.owner_epoch,
        ..prior.journal
    };
    guard.require_current_name()?;
    let guard_evidence = guard.evidence.clone();
    drop(guard);
    let mut owned_guard = OwnedRuntimeFile::acquire(
        &guard_path,
        &guard_evidence.file_identity,
        guard_evidence.bytes,
        &guard_evidence.sha256,
    )
    .map_err(err)?;
    let mut restored = false;
    release(backup, &mut || {
        if restored {
            return Err("Updater archive was already restored in this attempt".into());
        }
        locked.revalidate().map_err(err)?;
        write_new_json(
            &restore_intent,
            &serde_json::json!({
                "updateId": id, "rootRevision": evidence.root.revision,
                "idleSnapshot": prior.database.evidence(), "archivedUpdater": archived.evidence(),
                "source": source.manifest_sha256,
            }),
        )?;
        let mut destination =
            Connection::open_with_flags(&updater_path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                .map_err(err)?;
        destination
            .execute_batch("PRAGMA synchronous=FULL;")
            .map_err(err)?;
        Backup::new(&prior_copy, &mut destination)
            .map_err(err)?
            .run_to_completion(128, Duration::from_millis(10), None)
            .map_err(err)?;
        drop(destination);
        if UpdateJournal::inspect(&state).map_err(err)? != expected {
            return Err("Restored updater journal readback differs".into());
        }
        require_same_journal(&read_only(&updater_path)?, &prior_copy)?;
        restored = true;
        Ok(())
    })?;
    if !restored || UpdateJournal::inspect(&state).map_err(err)? != expected {
        return Err("Rollback did not verify both journals".into());
    }
    locked.revalidate().map_err(err)?;
    owned_guard
        .move_new(&archived_guard, &backup.state.directory_identity)
        .map_err(err)?;
    let report = serde_json::json!({
        "kind": if matches!(writer,Some(RecoveryWriter::Released(_))) { "released_test_rollback_finished" } else if writer.is_some() { "unfinalized_standard_rollback_finished" } else if standard { "standard_rollback_finished" } else { "fixture_rollback_finished" },
        "retainedWriter": writer.map(RecoveryWriter::record),
        "updateId": id, "archivedGuard": archived_guard,
        "archivedUpdater": archived.evidence(), "workerLeaseReleased": true, "workerStarted": false,
    });
    let mut report = report;
    if let Some(RecoveryWriter::Released(e)) = writer {
        report["releaseAlreadyPersisted"] = true.into();
        report["releaseCommandId"] = e.command.command_id.clone().into();
        report["releaseReissued"] = false.into();
        report["activeConfirmed"] = false.into();
    }
    write_new_json(&finish_report, &report)?;
    Ok(report)
}

/// Inspect the original unfinalized graph while its processes may still be alive.
/// No owner lock, process adoption, lease release or execution grant is created.
pub fn inspect_unfinalized_standard(config: &UpdateConfig, id: &str) -> Result<serde_json::Value> {
    if config.schema_version != 4 || config.installation.is_none() {
        return Err("Unfinalized recovery inspection requires a Standard installation".into());
    }
    let runtime = config.runtime_directory.canonicalize().map_err(err)?;
    let scope = crate::installation_scope(config)?;
    let evidence = runtime_rollback::inspect_unfinalized(&runtime.join("update-state"), &scope, id)
        .map_err(err)?;
    let writer = evidence
        .writer
        .as_ref()
        .ok_or("Original admitted writer missing")?;
    let receipt = super::unfinalized::receipt(writer)?;
    let current_worker = &writer.command.binding.physical.process;
    let backup = &evidence.backup;
    compare_final_backup(config, backup, writer, |tx, prior| {
        super::unfinalized::require_worker_snapshot(tx, prior, writer)
    })?;
    let gone = |process: &winbridge_protocol::update::SupervisorProcess| {
        require_process_gone(process).is_ok()
    };
    Ok(serde_json::json!({
        "schemaVersion": 1, "kind": "unfinalized_standard_recovery_inspection",
        "readOnly": true, "recoveryExecuted": false, "executionAuthorityCreated": false,
        "updateId": id, "installationId": evidence.info.installation_id,
        "scopeSha256": scope, "rootPhase": evidence.root.phase,
        "updaterEpoch": evidence.info.owner_epoch, "noFinalizationDecision": true,
        "userDataMatchesFinalBackup": true, "currentAuthority": receipt.authority,
        "supervisor": evidence.supervisor, "worker": current_worker,
        "supervisorCurrentlyGone": gone(&evidence.supervisor),
        "workerCurrentlyGone": gone(current_worker),
        "originalWorkerCurrentlyGone": gone(&backup.shutdown_receipt.process),
        "note": "Historical inspection only; execution requires a new locked validation with all owned processes gone"
    }))
}

// The new route shares file/source restoration with pre-activation recovery,
// but carries its independently validated writer through BOTH locked stages.
fn lock_recovery(
    state: &Path,
    scope: &str,
    id: &str,
    writer: Option<RecoveryWriter<'_>>,
) -> Result<runtime_rollback::RollbackEvidence> {
    match writer {
        Some(RecoveryWriter::Released(e)) => runtime_rollback::lock_released(state, scope, id, e),
        Some(RecoveryWriter::Unfinalized(writer)) => {
            runtime_rollback::lock_unfinalized(state, scope, id, writer)
        }
        None => runtime_rollback::lock(state, scope, id),
    }
    .map_err(err)
}
fn require_worker_journal(
    current: &Connection,
    saved: &Connection,
    writer: Option<RecoveryWriter<'_>>,
) -> Result<()> {
    match writer {
        Some(RecoveryWriter::Released(e)) => super::released::compare(
            current,
            saved,
            &e.writer,
            &e.command,
            &e.backup.shutdown_receipt.lease,
        ),
        Some(RecoveryWriter::Unfinalized(writer)) => {
            super::unfinalized::require_worker_snapshot(current, saved, writer)
        }
        None => require_same_journal(current, saved),
    }
}

/// Offline rollback of a confirmed readonly activation with NO finalization
/// admission. Never restarts or adopts an original owner. All three processes
/// must have exited, domains must be empty and current journal authority stays.
pub fn rollback_unfinalized_standard(
    config: &UpdateConfig,
    id: &str,
    idle_snapshot: &Path,
    expected_sha256: &str,
    check_worker: impl Fn(
        &WorkerStateBackupReport,
        &winbridge_protocol::update::StateBackupAuthority,
    ) -> Result<()>,
    release: impl FnOnce(
        &WorkerStateBackupReport,
        &winbridge_protocol::update::StateBackupAuthority,
        &mut dyn FnMut() -> Result<()>,
    ) -> Result<()>,
) -> Result<serde_json::Value> {
    if config.schema_version != 4 || config.installation.is_none() {
        return Err("Unfinalized rollback requires a schema4 Standard installation".into());
    }
    let runtime = config.runtime_directory.canonicalize().map_err(err)?;
    let scope = crate::installation_scope(config)?;
    let snapshot = runtime_rollback::inspect_unfinalized(&runtime.join("update-state"), &scope, id)
        .map_err(err)?;
    let writer = snapshot.writer.ok_or("Confirmed original writer missing")?;
    let authority = &super::unfinalized::receipt(&writer)?.authority;
    restore_runtime_files_inner(
        config,
        id,
        None,
        Some(StandardRestore {
            inspect_partial: false,
            snapshot: idle_snapshot,
            sha256: expected_sha256,
            check_worker: &|backup| check_worker(backup, authority),
        }),
        Some(RecoveryWriter::Unfinalized(&writer)),
    )?;
    finish_rollback(
        config,
        id,
        idle_snapshot,
        expected_sha256,
        true,
        Some(RecoveryWriter::Unfinalized(&writer)),
        |backup, restore| release(backup, authority, restore),
    )
}

fn compare_final_backup(
    config: &UpdateConfig,
    backup: &WorkerStateBackupReport,
    writer: &ActivationWriterRecord,
    compare: impl FnOnce(&Connection, &Connection) -> Result<()>,
) -> Result<()> {
    if writer.command.binding.expected_authority != backup.source_authority {
        return Err("Writer predecessor differs from the original final backup authority".into());
    }
    let config_pin = pin(&config.worker_config_path)?;
    if config_pin.evidence != backup.worker_config {
        return Err("Worker configuration changed after shutdown".into());
    }
    let state = crate::shutdown::ShutdownStateObservation::capture(Path::new(
        &backup.state.state_directory,
    ))
    .map_err(err)?;
    if state.observation() != &backup.state {
        return Err("Worker state identity changed after shutdown".into());
    }
    let saved = pin_backup_file(Path::new(&backup.backup.path))?;
    if saved.evidence() != &backup.backup {
        return Err("Original final backup changed".into());
    }
    require_sealed_snapshot(Path::new(&backup.backup.path))?;
    let mut current = read_only(&Path::new(&backup.state.state_directory).join("journal.sqlite"))?;
    let tx = current.transaction().map_err(err)?;
    let prior = read_only(Path::new(&backup.backup.path))?;
    compare(&tx, &prior)?;
    tx.commit().map_err(err)?;
    state.revalidate().map_err(err)?;
    Ok(())
}

/// Historical comparison only. No original owner, lease or keeper is adopted.
pub fn inspect_released_standard(config: &UpdateConfig, id: &str) -> Result<serde_json::Value> {
    if config.schema_version != 4 || config.installation.is_none() {
        return Err("Release inspection requires a Standard installation".into());
    }
    let runtime = config.runtime_directory.canonicalize().map_err(err)?;
    let scope = crate::installation_scope(config)?;
    let e = runtime_rollback::inspect_released(&runtime.join("update-state"), &scope, id)
        .map_err(err)?;
    let binding = &e.command.binding.lifetime_command.binding;
    let prior = &e.backup.shutdown_receipt.lease;
    compare_final_backup(config, &e.backup, &e.writer, |tx, saved| {
        super::released::compare(tx, saved, &e.writer, &e.command, prior)
    })?;
    Ok(serde_json::json!({
        "kind":"released_standard_recovery_inspection","schemaVersion":1,
        "readOnly":true,"executionAuthorityCreated":false,"recoveryExecuted":false,
        "updateId":id,"launchId":binding.launch_id,"commandId":e.command.command_id,
        "installationId":e.command.binding.installation_id,"scopeSha256":scope,
        "userDataMatchesFinalBackup":true,"releaseRevision":prior.revision+1,
        "activeConfirmed":false,"finalization":"indeterminate",
        "supervisor":binding.keeper,"worker":binding.compatibility.identity.process,
        "activationJob":binding.job_name
    }))
}

// This experimental path is intentionally limited to the installed TEST slot.
// There is no Release callback: the exact release is already present.
pub fn rollback_released_test(
    config: &UpdateConfig,
    id: &str,
    idle_snapshot: &Path,
    expected_sha256: &str,
    check_worker: impl Fn(
        &WorkerStateBackupReport,
        &winbridge_protocol::update::StateBackupAuthority,
    ) -> Result<()>,
) -> Result<serde_json::Value> {
    let runtime = config.runtime_directory.canonicalize().map_err(err)?;
    let test = Path::new(r"K:\_proj-26\winbridge\runtime-test-205");
    winbridge_platform::require_safe_path(test).map_err(err)?;
    if config.schema_version != 4
        || config.installation.is_none()
        || runtime != test.canonicalize().map_err(err)?
    {
        return Err("Released rollback is restricted to Standard TEST-205".into());
    }
    let scope = crate::installation_scope(config)?;
    let e = runtime_rollback::inspect_released(&runtime.join("update-state"), &scope, id)
        .map_err(err)?;
    if e.backup.shutdown_receipt.lease.spec.instance_id != "installed-update-test-205" {
        return Err("Wrong TEST instance".into());
    }
    let authority = &super::unfinalized::receipt(&e.writer)?.authority;
    let writer = Some(RecoveryWriter::Released(&e));
    restore_runtime_files_inner(
        config,
        id,
        None,
        Some(StandardRestore {
            inspect_partial: false,
            snapshot: idle_snapshot,
            sha256: expected_sha256,
            check_worker: &|backup| check_worker(backup, authority),
        }),
        writer,
    )?;
    finish_rollback(
        config,
        id,
        idle_snapshot,
        expected_sha256,
        true,
        writer,
        |backup, restore| {
            check_worker(backup, authority)?;
            let path = Path::new(&backup.state.state_directory).join("journal.sqlite");
            let saved = read_only(Path::new(&backup.backup.path))?;
            let current = read_only(&path)?;
            require_worker_journal(&current, &saved, writer)?;
            restore()?;
            require_worker_journal(&current, &saved, writer)?;
            check_worker(backup, authority)
        },
    )
}
