//! Explicit offline refresh of an idle Standard set. Both live journals stay in place.
use super::*;
use crate::{
    candidate_artifacts::inspect_candidate_files,
    installed_set::{valid_manifest, InstalledArtifact, InstalledSetManifest, MANIFEST_NAME},
    runtime_exchange::RuntimeFile,
    runtime_replacement::file_custody::ReplacementFile,
};
use serde::Deserialize;
use winbridge_platform::desktop_launch_gate::DesktopLaunchGate;
use winbridge_protocol::{update::SupervisorProcess, RequestContext};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IdleStandardRefresh {
    pub schema_version: u16,
    pub operation_id: uuid::Uuid,
    pub original_worker: SupervisorProcess,
    pub context: RequestContext,
    pub worker_config_sha256: String,
    pub updater_config_sha256: String,
    pub original_installed_manifest_sha256: String,
    pub candidate_source: PathBuf,
    pub candidate_stage: PathBuf,
    pub candidate_report_sha256: String,
    pub target_manifest_sha256: String,
    pub staged_source: PathBuf,
}

fn local_directory(path: &Path) -> Result<PathBuf> {
    winbridge_platform::require_safe_path(path).map_err(err)?;
    winbridge_platform::require_local_disk(path).map_err(err)?;
    path.canonicalize().map_err(err)
}

fn verify_snapshot(current: &Connection, archived: &Path) -> Result<()> {
    require_sealed_snapshot(archived)?;
    let saved = read_only(archived)?;
    if saved
        .query_row("PRAGMA quick_check", [], |row| row.get::<_, String>(0))
        .map_err(err)?
        != "ok"
    {
        return Err(format!(
            "Archive failed integrity check: {}",
            archived.display()
        ));
    }
    require_same_journal(current, &saved)
}

fn acquire_images(images: &[ImageEvidence]) -> Result<Vec<ReplacementFile>> {
    images
        .iter()
        .map(|image| {
            let role = if Path::new(&image.path).file_name().and_then(|s| s.to_str())
                == Some("winbridge-desktop.exe")
            {
                RuntimeFile::Desktop
            } else {
                RuntimeFile::Worker
            };
            ReplacementFile::acquire(image, role, true).map_err(err)
        })
        .collect()
}

pub fn refresh_idle_standard(
    updater_config_path: &Path,
    worker_config_path: &Path,
    worker_state: &Path,
    request: &IdleStandardRefresh,
    check_worker_idle: impl FnOnce() -> Result<()>,
) -> Result<serde_json::Value> {
    let updater_config = pin_limited(updater_config_path, 64 * 1024)?;
    let worker_config = pin_limited(worker_config_path, 64 * 1024)?;
    if worker_config.evidence.sha256 != request.worker_config_sha256
        || updater_config.evidence.sha256 != request.updater_config_sha256
    {
        return Err("Offline refresh configuration differs from the selected installation".into());
    }
    let config = &crate::load_config(updater_config_path)?;
    if config.schema_version != 4
        || config.installation.is_none()
        || request.schema_version != 1
        || request.operation_id.is_nil()
    {
        return Err("Offline refresh requires an explicit Standard v1 request".into());
    }
    let runtime = local_directory(&config.runtime_directory)?;
    if runtime.join("winbridge-update.local.json")
        != updater_config_path.canonicalize().map_err(err)?
        || config.worker_config_path.canonicalize().map_err(err)?
            != worker_config_path.canonicalize().map_err(err)?
    {
        return Err("Offline refresh requires the original Standard configuration paths".into());
    }
    let source = local_directory(&config.source_directory)?;
    let staged_source = local_directory(&request.staged_source)?;
    let candidate_source = local_directory(&request.candidate_source)?;
    let candidate_stage = local_directory(&request.candidate_stage)?;
    let root = runtime.parent().ok_or("Runtime parent missing")?;
    let work = root.join(".winbridge").join("updater");
    let staging = local_directory(&work.join("staging"))?;
    let archives = local_directory(&work.join("archives"))?;
    let source_parent = source.parent().ok_or("Installed source parent missing")?;
    let staged_parent = staged_source
        .parent()
        .ok_or("Staged source parent missing")?;
    let overlaps = |a: &Path, b: &Path| a.starts_with(b) || b.starts_with(a);
    if !source.starts_with(root)
        || overlaps(&source, &runtime)
        || overlaps(&source, &archives)
        || !staged_parent.starts_with(&staging)
        || !candidate_source.starts_with(&staging)
        || !candidate_stage.starts_with(&staging)
        || overlaps(&staged_source, &candidate_source)
        || overlaps(&staged_source, &candidate_stage)
        || overlaps(&staged_source, &source)
        || overlaps(&candidate_source, &source)
        || overlaps(&candidate_stage, &source)
        || overlaps(worker_state, &source)
        || overlaps(worker_state, &staged_source)
    {
        return Err(
            "Offline refresh requires distinct installed, staging, and archive paths".into(),
        );
    }
    for path in [&source, &staged_source, &archives] {
        require_same_volume(&runtime, path).map_err(err)?;
    }
    if winbridge_platform::infrastructure::stamp(std::process::id())
        .map_err(err)?
        .host_id
        != request.original_worker.host_id
    {
        return Err("Offline refresh worker identity belongs to a different host".into());
    }
    require_process_gone(&request.original_worker).map_err(err)?;
    let candidate = inspect_candidate_files(
        &candidate_source,
        &request.target_manifest_sha256,
        &candidate_stage,
        &request.candidate_report_sha256,
    )?;
    let staged_identity = directory_identity(&staged_source).map_err(err)?;
    crate::verify_source(&staged_source, &request.target_manifest_sha256)?;
    if !candidate.source.includes_built_ui {
        return Err("Offline refresh requires the exact complete candidate source".into());
    }

    let scope = crate::installation_scope(config)?;
    let updater_state = runtime.join("update-state");
    let (_updater_lock, journal) = runtime_rollback::lock_idle(
        &updater_state,
        &scope,
        &format!("offline-refresh-{}", request.operation_id),
    )
    .map_err(err)?;
    let worker_lock = ShutdownStatePins::capture(worker_state)
        .and_then(ShutdownStatePins::try_lock)
        .map_err(err)?;
    require_process_gone(&request.original_worker).map_err(err)?;
    let _desktop = DesktopLaunchGate::try_acquire(&updater_state).map_err(err)?;
    check_worker_idle()?;
    let installed = pin_installed_set(&runtime, &journal.installation_id, &scope)?;
    let original = installed.observation().clone();
    let original_source_identity = directory_identity(&source).map_err(err)?;
    let original_build = &original.manifest.artifacts[0].descriptor.build;
    let original_hash = original_build
        .source_manifest_sha256
        .as_deref()
        .ok_or("Missing original source stamp")?;
    if original.manifest_file.sha256 != request.original_installed_manifest_sha256
        || original_hash == request.target_manifest_sha256
        || original_build.source_commit.as_deref()
            != Some(
                crate::verify_source(&source, original_hash)?
                    .source_commit
                    .as_str(),
            )
    {
        return Err(
            "Offline refresh original manifest/source differs or target is already installed"
                .into(),
        );
    }
    let manifest = InstalledSetManifest {
        set_id: request.operation_id.to_string(),
        artifacts: candidate
            .artifacts
            .iter()
            .map(|a| InstalledArtifact {
                name: a.name.clone(),
                bytes: a.image.bytes,
                sha256: a.image.sha256.clone(),
                descriptor: a.descriptor.clone(),
            })
            .collect(),
        ..original.manifest.clone()
    };
    valid_manifest(&manifest, &journal.installation_id, &scope)?;

    let archives_pin = PinnedDirectory::acquire(&archives, None).map_err(err)?;
    let archive = archives.join(format!("offline-standard-{}", request.operation_id));
    fs::create_dir(&archive).map_err(err)?;
    let archive_pin = PinnedDirectory::acquire(&archive, None).map_err(err)?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(archive.join(".keep"))
        .map_err(err)?
        .sync_all()
        .map_err(err)?;
    let incoming = archive.join("incoming");
    fs::create_dir(&incoming).map_err(err)?;
    let incoming_pin = PinnedDirectory::acquire(&incoming, None).map_err(err)?;
    let old_source = archive.join("source");
    let source_parent = PinnedDirectory::acquire(source_parent, None).map_err(err)?;
    let staged_parent = PinnedDirectory::acquire(staged_parent, None).map_err(err)?;
    let runtime_pin =
        PinnedDirectory::acquire(&runtime, Some(&original.runtime_identity)).map_err(err)?;
    let updater = read_only(&updater_state.join("updates.sqlite"))?;
    let worker = read_only(&worker_state.join("journal.sqlite"))?;
    let updater_backup = archive.join("updates.sqlite");
    let worker_backup = archive.join("journal.sqlite");
    snapshot(&updater, &updater_backup)?;
    snapshot(&worker, &worker_backup)?;
    verify_snapshot(&updater, &updater_backup)?;
    verify_snapshot(&worker, &worker_backup)?;

    let mut incoming_images = Vec::new();
    for image in &candidate.artifacts {
        let file = pin(Path::new(&image.image.path))?;
        if file.evidence != image.image {
            return Err(format!("Candidate image changed: {}", image.name));
        }
        let copied = file.copy_new(&incoming.join(&image.name))?;
        incoming_images.push(copied.evidence.clone());
    }
    write_new_json(&incoming.join(MANIFEST_NAME), &manifest)?;
    incoming_images.push(pin(&incoming.join(MANIFEST_NAME))?.evidence.clone());
    let mut original_images = original.images.clone();
    original_images.push(original.manifest_file.clone());
    installed.revalidate()?;
    drop(installed);
    let mut retiring = acquire_images(&original_images)?;
    let mut publishing = acquire_images(&incoming_images)?;
    crate::verify_source(&staged_source, &request.target_manifest_sha256)?;
    if directory_identity(&source).map_err(err)? != original_source_identity
        || directory_identity(&staged_source).map_err(err)? != staged_identity
    {
        return Err("Source identity changed before offline refresh".into());
    }
    worker_lock.revalidate().map_err(err)?;
    worker_config.require_current_name()?;
    updater_config.require_current_name()?;
    archives_pin.revalidate().map_err(err)?;
    archive_pin.revalidate().map_err(err)?;
    incoming_pin.revalidate().map_err(err)?;
    runtime_pin.revalidate().map_err(err)?;
    source_parent.revalidate().map_err(err)?;
    staged_parent.revalidate().map_err(err)?;
    let intent = serde_json::json!({
        "schemaVersion": 1, "kind": "idle_standard_refresh_intent", "request": request,
        "runtime": runtime, "archive": archive, "originalSource": source,
        "originalSourceIdentity": original_source_identity, "stagedSourceIdentity": staged_identity,
        "updaterJournal": journal, "originalImages": original_images, "incomingImages": incoming_images,
    });
    write_new_json(&archive.join("intent.json"), &intent)?;

    let publish = || -> Result<serde_json::Value> {
        // Retire the worker before changing any other name. Its replacement
        // becomes visible only after the complete new source and file set.
        for file in &mut retiring {
            let name = file
                .path()
                .file_name()
                .ok_or("Missing installed file name")?;
            file.move_new(&archive.join(name), archive_pin.identity())
                .map_err(err)?;
        }
        move_directory_new(&source, &old_source).map_err(err)?;
        move_directory_new(&staged_source, &source).map_err(err)?;
        crate::verify_source(&source, &request.target_manifest_sha256)?;
        if directory_identity(&old_source).map_err(err)? != original_source_identity
            || directory_identity(&source).map_err(err)? != staged_identity
        {
            return Err("Published source did not match the staged candidate".into());
        }
        let (worker_image, other_images) = publishing
            .split_first_mut()
            .ok_or("Missing candidate worker")?;
        for file in other_images.iter_mut().chain(std::iter::once(worker_image)) {
            let name = file
                .path()
                .file_name()
                .ok_or("Missing candidate file name")?;
            file.move_new(&runtime.join(name), runtime_pin.identity())
                .map_err(err)?;
        }
        drop(retiring);
        drop(publishing);
        let installed = pin_installed_set(&runtime, &journal.installation_id, &scope)?;
        let after = installed.observation();
        if after.manifest != manifest || crate::installation_scope(config)? != scope {
            return Err(
                "Published Standard installation differs from the verified candidate".into(),
            );
        }
        verify_snapshot(&updater, &updater_backup)?;
        verify_snapshot(&worker, &worker_backup)?;
        let report = serde_json::json!({
            "schemaVersion": 1, "kind": "idle_standard_refresh", "operationId": request.operation_id,
            "archive": archive, "installed": after, "journalsPreserved": true,
        });
        write_new_json(&archive.join("completed.json"), &report)?;
        Ok(report)
    };
    publish().map_err(|error| {
        format!(
            "Offline refresh outcome requires inspection at {}: {error}",
            archive.display()
        )
    })
}
