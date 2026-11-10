//! Explicit local-file native fixture trigger. Not compiled in release worker
//! builds. The real resident owner retains the original driver between polls;
//! no saved receipt or input file creates Active/keeper/process authority.
use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Component, PathBuf},
};
use winbridge_update::{bootstrap::FreshUpdater, supervisor::SupervisorHandle};
#[path = "bootstrap_validation/original_session.rs"]
mod original_session;

const ENV: &str = "WINBRIDGE_ACTIVE_BOOTSTRAP_VALIDATE";
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    schema_version: u16,
    project_id: String,
    image: PathBuf,
    worker: SupervisorProcess,
    generation: String,
    request: UpdateRequest,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Phase {
    name: &'static str,
    elapsed_ms: u64,
    data: serde_json::Value,
}
#[derive(Default)]
pub(in crate::local_service) struct BootstrapValidation {
    original_session: original_session::Driver,
    consumed: bool,
    input_path: Option<PathBuf>,
    original: Option<Box<crate::WorkerBootstrap>>,
    supervisor: Option<SupervisorHandle>,
    phases: Vec<Phase>,
    error: Option<String>,
    request: Option<UpdateRequest>,
    diagnostics: Option<serde_json::Value>,
    report_written: bool,
    report_bytes: Option<Vec<u8>>,
}
fn publish(path: &Path, value: &impl Serialize) -> Result<()> {
    winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    if path.try_exists().map_err(|e| e.to_string())? {
        if winbridge_workspace_sync::read_bounded(path, 262144)? == bytes {
            return Ok(());
        }
        return Err("Existing validation output differs; preserve it".into());
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| e.to_string())
}
fn project_path(worker: &Worker, path: &Path) -> Result<()> {
    winbridge_platform::require_local_path_prefix(path).map_err(|e| e.to_string())?;
    winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
    winbridge_platform::require_local_disk(path).map_err(|e| e.to_string())?;
    let canonical = path.canonicalize().map_err(|e| e.to_string())?;
    if !worker.config.projects.iter().any(|p| {
        p.workspace_root
            .canonicalize()
            .is_ok_and(|root| canonical.starts_with(root))
    }) {
        return Err("Bootstrap validation input must be inside a registered project".into());
    }
    Ok(())
}

/// Fixture only: make an updater SQLite reader physically fail while capturing
/// and checking the real Active session. The connection changes no SQL rows;
/// it is closed before legacy admission. This is not a future-schema workflow.
fn original_session_probe(
    worker: &Arc<Worker>,
    request: &UpdateRequest,
) -> Result<(crate::OriginalUpdaterSession, serde_json::Value)> {
    let error = |e: rusqlite::Error| e.to_string();
    worker.active_worker_bootstrap()?.require_request(request)?;
    let runtime = worker
        .runtime_guard
        .try_lock()
        .map_err(|_| "Session probe runtime guard busy")?
        .clone()
        .ok_or("Session probe runtime missing")?;
    let directory = Path::new(&runtime.identity().image.path)
        .parent()
        .ok_or("Session probe runtime directory missing")?;
    let database = directory.join("update-state/updates.sqlite");
    winbridge_platform::require_safe_path(&database).map_err(|e| e.to_string())?;
    let before = worker
        .store()
        .map_err(|e| e.to_string())?
        .state_backup_authority()?;
    let exclusive = rusqlite::Connection::open_with_flags(
        &database,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .map_err(error)?;
    exclusive.busy_timeout(Duration::ZERO).map_err(error)?;
    exclusive
        .execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE;")
        .map_err(error)?;
    let probe = rusqlite::Connection::open_with_flags(
        &database,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(error)?;
    probe.busy_timeout(Duration::ZERO).map_err(error)?;
    let refused: std::result::Result<i64, _> =
        probe.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get(0));
    let reader_code = match refused {
        Err(rusqlite::Error::SqliteFailure(e, _))
            if matches!(
                e.code,
                rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
            ) =>
        {
            e.extended_code & 0xff
        }
        other => {
            return Err(format!(
                "Session probe requires actual excluded SQLite reader: {other:?}"
            ))
        }
    };
    drop(probe);
    let session = worker.original_updater_session(request)?;
    session.require_current()?;
    if worker.original_updater_session(request).is_ok() {
        return Err("Original session slot admitted a second session".into());
    }
    let worker_config = worker
        .config_path
        .try_lock()
        .map_err(|_| "Session probe worker config busy")?
        .clone()
        .ok_or("Session probe worker config missing")?;
    for config in [
        &directory.join("winbridge-update.local.json"),
        &worker_config,
    ] {
        if fs::OpenOptions::new().write(true).open(config).is_ok() {
            return Err("Original session failed to deny config writes".into());
        }
    }
    if session.request() != request
        || worker
            .store()
            .map_err(|e| e.to_string())?
            .state_backup_authority()?
            != before
    {
        return Err("Original session changed request/worker authority".into());
    }
    exclusive
        .execute_batch("ROLLBACK; PRAGMA locking_mode=NORMAL;")
        .map_err(error)?;
    drop(exclusive);
    let readable = rusqlite::Connection::open_with_flags(
        &database,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(error)?;
    readable
        .query_row::<i64, _, _>("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))
        .map_err(error)?;
    drop(readable);
    let proof = serde_json::json!({
        "schemaVersion":1,"kind":"original_updater_session_probe",
        "worker":runtime.identity().process,"generation":worker.generation,
        "context":worker.request_context()?,
        "requestSha256":winbridge_update::sha256(&serde_json::to_vec(
            &serde_json::to_value(request).map_err(|e| e.to_string())?
        ).map_err(|e| e.to_string())?),
        "excludedReaderSqliteCode":reader_code,"capturedUnderExclusiveLock":true,
        "recheckedUnderExclusiveLock":true,"duplicateSessionRefused":true,
        "configWritesDenied":true,"workerAuthorityUnchanged":true,"cleanupVerified":true,
        "updaterAdmissionProved":false,"futureSchemaProved":false
    });
    Ok((session, proof))
}
impl BootstrapValidation {
    pub(super) async fn poll(&mut self, worker: &Arc<Worker>) {
        self.original_session.poll(worker).await;
        if self.original_session.owns_worker()
            || self.report_written
            || worker.activation_read_only()
        {
            return;
        }
        if !self.consumed {
            let Some(path) = std::env::var_os(ENV).map(PathBuf::from) else {
                return;
            };
            if !path.with_extension("ready").is_file() {
                return;
            }
            self.consumed = true;
            let result = self.begin(worker, path).await;
            if let Err(error) = result {
                eprintln!(
                    "Bootstrap validation failed; original state retained where present: {error}"
                );
                self.error = Some(error.chars().take(2000).collect());
            }
        }
        if self.input_path.is_none() {
            return;
        }
        let mut launch_status = None;
        if let Some(original) = self.original.as_mut() {
            if original.start_attempted() {
                match original.observe_launch().await {
                    Ok(status) => launch_status = Some(status),
                    Err(reason) => {
                        // Outcome remains unknown: retain the owner and poll
                        // this same attempt. Never publish a terminal claim.
                        eprintln!("Bootstrap validation observation unconfirmed: {reason}");
                        return;
                    }
                }
            }
        }
        if let Err(reason) = self.report(worker, launch_status) {
            self.error = Some(reason.clone());
            eprintln!("Bootstrap validation report unconfirmed; original owner retained: {reason}");
        }
    }
    fn mark(&mut self, name: &'static str, started: Instant, data: impl Serialize) -> Result<()> {
        self.phases.push(Phase {
            name,
            elapsed_ms: u64::try_from(started.elapsed().as_millis())
                .map_err(|_| "Validation phase clock overflow")?,
            data: serde_json::to_value(data).map_err(|e| e.to_string())?,
        });
        Ok(())
    }
    async fn begin(&mut self, worker: &Arc<Worker>, path: PathBuf) -> Result<()> {
        let build = crate::build_identity();
        if build.source_dirty || build.source_manifest_sha256.is_none() {
            return Err("Bootstrap fixture needs a clean exported validation build".into());
        }
        project_path(worker, &path)?;
        project_path(worker, &path.with_extension("ready"))?;
        let bytes = winbridge_workspace_sync::read_bounded(&path, 65536)?;
        let expected = winbridge_workspace_sync::read_bounded(&path.with_extension("ready"), 128)?;
        if expected != winbridge_update::sha256(&bytes).as_bytes() {
            return Err("Bootstrap trigger SHA differs".into());
        }
        let input: Input = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let actual = winbridge_platform::infrastructure::stamp(std::process::id())
            .map_err(|e| e.to_string())?;
        if input.worker != actual || input.generation != worker.generation {
            // Later generations inherit environment, never this original role.
            return Ok(());
        }
        self.input_path = Some(path);
        self.request = Some(input.request.clone());
        if input.schema_version != 1
            || input.image.as_os_str().is_empty()
            || input
                .image
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err("Invalid bootstrap validation input version/relative image".into());
        }
        let project = worker
            .config
            .projects
            .iter()
            .find(|p| p.id == input.project_id)
            .ok_or("Registered build project missing")?;
        let image = project.workspace_root.join(input.image);
        project_path(worker, &image)?;
        let started = Instant::now();
        let fresh = FreshUpdater::from_managed_build(
            &project.workspace_root,
            &image,
            &input.request.source,
        )?;
        let (session, session_proof) = original_session_probe(worker, &input.request)?;
        self.mark(
            "fresh_updater",
            started,
            serde_json::json!({"queried":true,"originalSession":session_proof}),
        )?;
        let started = Instant::now();
        match worker.prepare_update_from_original_session(session, fresh) {
            Ok(crate::WorkerBootstrapPreparation::Prepared(original)) => {
                self.original = Some(original)
            }
            Ok(crate::WorkerBootstrapPreparation::Existing { .. }) => {
                return Err("Historical request did not create a bootstrap".into())
            }
            Err(failure) => {
                let reason = failure.reason().to_owned();
                self.original = failure.into_original();
                return Err(reason);
            }
        }
        self.mark(
            "prepare",
            started,
            serde_json::json!({"phase":self.original.as_ref().unwrap().phase()}),
        )?;
        let started = Instant::now();
        let admission = self.original.as_mut().unwrap().admit().await;
        let (phase, data) = match &admission {
            Ok(()) => ("admit", serde_json::json!({"knownOriginalCommit":true})),
            Err(reason) => ("admit_failed", serde_json::json!({"reason":reason})),
        };
        self.mark(phase, started, data)?;
        admission?;
        // This private nonce stays on local disk and is never a report field.
        // Parent cleanup can stop the same fixture after caller/worker loss.
        let private = self
            .original
            .as_ref()
            .unwrap()
            .validation_private_client()?;
        publish(
            &self
                .input_path
                .as_ref()
                .unwrap()
                .with_extension("control.private"),
            &private,
        )?;
        let started = Instant::now();
        let status = self.original.as_mut().unwrap().send_start().await?;
        self.mark("start", started, status)?;
        let started = Instant::now();
        let spawned = self.original.as_mut().unwrap().publish_spawned()?;
        self.mark("spawned", started, spawned)?;
        let started = Instant::now();
        self.original.as_mut().unwrap().release_owner()?;
        self.mark(
            "release_owner",
            started,
            serde_json::json!({"writerClosed":true,"ownerReleased":true}),
        )?;
        let started = Instant::now();
        let ready = self
            .original
            .as_mut()
            .unwrap()
            .wait_ready_and_confirm()
            .await?;
        self.mark("ready_confirmed", started, ready)?;
        let started = Instant::now();
        let active = self.original.as_mut().unwrap().handoff().await?;
        self.mark("handoff", started, active)?;
        self.diagnostics = self
            .original
            .as_ref()
            .and_then(|v| v.admission_diagnostics());
        let original = self.original.take().unwrap();
        match original.finish() {
            Ok(handle) => self.supervisor = Some(handle),
            Err(original) => {
                let reason = original
                    .reason()
                    .unwrap_or("Bootstrap finish refused")
                    .to_owned();
                self.original = Some(original);
                return Err(reason);
            }
        }
        Ok(())
    }
    fn report(&mut self, worker: &Worker, launch_status: Option<KeeperLaunchStatus>) -> Result<()> {
        let Some(path) = &self.input_path else {
            return Ok(());
        };
        let passed = self.error.is_none()
            && self
                .supervisor
                .as_ref()
                .is_some_and(|h| h.record.phase == SupervisorPhase::Active);
        if self.report_bytes.is_none() {
            let report = serde_json::json!({
                "schemaVersion":1,"kind":"active_worker_bootstrap_validation","passed":passed,
                "worker":winbridge_platform::infrastructure::stamp(std::process::id()).map_err(|e|e.to_string())?,
                "generation":worker.generation,"context":worker.request_context()?,"build":crate::build_identity(),
                "request":self.request,"phases":self.phases,"error":self.error,
                "originalRetained":self.original.is_some(),"originalPhase":self.original.as_ref().map(|v|v.phase()),
                "admissionDiagnostics":self.original.as_ref().and_then(|v|v.admission_diagnostics()).or_else(||self.diagnostics.clone()),
                "startAttempted":self.supervisor.is_some() || self.original.as_ref().is_some_and(|v|v.start_attempted()),
                "launchStatus":launch_status,"supervisor":self.supervisor.as_ref().map(|h|&h.record),
                "bootstrapCreationProved":passed,"updaterWorkflowProved":false,"installedRuntimeApplied":false,"windowsOpened":false
            });
            self.report_bytes =
                Some(serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?);
        }
        let bytes = self.report_bytes.as_ref().unwrap();
        let result = path.with_extension("result.json");
        if result.try_exists().map_err(|e| e.to_string())? {
            if winbridge_workspace_sync::read_bounded(&result, 262144)? != *bytes {
                return Err("Existing bootstrap report differs; preserve it".into());
            }
        } else {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&result)
                .map_err(|e| e.to_string())?;
            file.write_all(bytes)
                .and_then(|()| file.sync_all())
                .map_err(|e| e.to_string())?;
        }
        let sha = winbridge_update::sha256(bytes);
        publish(
            &path.with_extension("result.ready.json"),
            &serde_json::json!({"schemaVersion":1,"sha256":sha}),
        )?;
        self.report_written = true;
        Ok(())
    }
}
