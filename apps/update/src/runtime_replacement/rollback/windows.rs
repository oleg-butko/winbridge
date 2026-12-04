use super::{plan_file, require_same_journal, Result, RuntimeImage};
use crate::runtime_replacement::RuntimeReplacementState;
use crate::{
    artifact::{pin, pin_limited, ImageEvidence, Pinned},
    installed_set::pin_installed_set,
    journal::runtime_rollback,
    runtime_preimages::pin_saved_runtime,
    shutdown::ShutdownStatePins,
    state_backup::pin_backup_file,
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
pub fn restore_runtime_files(
    config: &UpdateConfig,
    id: &str,
    previous_source: Option<(&Path, &str)>,
) -> Result<serde_json::Value> {
    let root = config.runtime_directory.canonicalize().map_err(err)?;
    let state = root.join("update-state");
    let scope = crate::installation_scope(config)?;
    let evidence = runtime_rollback::lock(&state, &scope, id).map_err(err)?;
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
    let checkpoint = pin_backup_file(Path::new(&backup.backup.path))?;
    if checkpoint.evidence() != &backup.backup {
        return Err("Final worker backup differs from its receipt".into());
    }
    let backup_path = Path::new(&backup.backup.path);
    for suffix in ["-wal", "-journal"] {
        let mut name = backup_path.as_os_str().to_os_string();
        name.push(suffix);
        let sidecar = Path::new(&name);
        winbridge_platform::require_safe_path(sidecar).map_err(err)?;
        if sidecar.try_exists().map_err(err)? && sidecar.metadata().map_err(err)?.len() != 0 {
            return Err("Final worker backup has an unverified write sidecar".into());
        }
    }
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
    require_same_journal(&worker_journal, &saved_journal)?;

    // Freeze every move before making the first one. Reverse order returns the
    // original worker last. No move overwrites an existing file.
    let mut moves = Vec::new();
    let mut unchanged = Vec::new();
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
    require_same_journal(&worker_journal, &saved_journal)?;
    checkpoint.revalidate()?;
    worker.revalidate().map_err(err)?;
    guard.require_current_name()?;
    write_new_json(
        &stage.join("intent.json"),
        &serde_json::json!({
            "schemaVersion": 1, "updateId": id, "rootRevision": evidence.root.revision,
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
    require_same_journal(&worker_journal, &saved_journal)?;
    let report = serde_json::json!({
        "kind": "runtime_files_restored", "schemaVersion": 1, "updateId": id,
        "moves": count, "stage": stage, "installedSet": installed.observation(),
        "sourceManifestSha256": source_restore.as_ref().map(|source| &source.baseline.manifest_sha256),
        "workerStarted": false, "workerLeaseReleased": false,
    });
    write_new_json(&stage.join("verified.json"), &report)?;
    Ok(report)
}
