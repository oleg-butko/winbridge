#[path = "package_windows.rs"]
mod package_windows;

use super::{
    missing_process_recovery_allowed, new_start, recovery_phase_advertised,
    successor_phase_allowed, successor_predecessor, Phase, Run,
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Duration,
};
use winbridge_core::config::WorkerConfig;
use winbridge_platform::{
    infrastructure::{job_observation, stamp, PinnedProcess},
    process_identity::{observe_activation_job, ProcessObservation},
    require_safe_path,
};
use winbridge_protocol::{
    update::UpdatePhase, LocalRequest, LocalResponse, RequestContext, WireRequest, WireResponse,
};
use winbridge_transport::supervisor as pipe;
use winbridge_update::journal::{UpdateJournal, UpdateJournalInfo};
use winbridge_worker::test_launcher::TestSlot;
use windows_sys::Win32::{
    Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH},
    System::{
        Console::{GenerateConsoleCtrlEvent, GetConsoleProcessList, CTRL_BREAK_EVENT},
        Threading::{OpenProcess, TerminateProcess, CREATE_NEW_PROCESS_GROUP, PROCESS_TERMINATE},
    },
};

const ROOT: &str = r"K:\_proj-26\winbridge";

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case", tag = "command", deny_unknown_fields)]
enum Request {
    RunPackage {
        operation_id: uuid::Uuid,
        manifest_path: String,
        manifest_sha256: String,
    },
    PackageStatus {
        operation_id: uuid::Uuid,
    },
    Start {
        id: u64,
    },
    Status {
        id: u64,
    },
    Recover {
        id: u64,
        update_id: String,
    },
    RecoverPartial {
        id: u64,
        update_id: uuid::Uuid,
    },
    RecoverCreationFailed {
        id: u64,
        update_id: String,
    },
    TrackSuccessor {
        id: u64,
        update_id: String,
    },
    Stop {
        id: u64,
        #[serde(default)]
        update_id: Option<String>,
    },
}

#[derive(Deserialize, Serialize)]
struct Reply {
    #[serde(default, rename = "servicePackageVersion")]
    service_package_version: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    operation: Option<super::package::Receipt>,
    #[serde(default, rename = "recoveryVersion")]
    recovery_version: u16,
    #[serde(default, rename = "creationFailureRecoveryVersion")]
    creation_failure_recovery_version: u16,
    #[serde(default, rename = "partialReplacementRecoveryVersion")]
    partial_replacement_recovery_version: u16,
    #[serde(default, rename = "recoveryRootPhases")]
    recovery_root_phases: Vec<winbridge_protocol::update::UpdatePhase>,
    #[serde(default, rename = "successorTrackingVersion")]
    successor_tracking_version: u16,
    #[serde(default, rename = "trackedUpdates")]
    tracked_updates: Vec<uuid::Uuid>,
    run: Option<Run>,
    error: Option<String>,
}

struct Launcher {
    packages: package_windows::Packages,
    slot: TestSlot,
    receipt: PathBuf,
    run: Option<Run>,
    child: Option<StartedWorker>,
    // Creation has happened, but identity/readiness may still fail. Never drop
    // the only child handle merely because the next inspection returned Err.
    pending_child: Option<Child>,
    stop_attempted: bool,
    successors: Vec<TrackedSuccessor>,
}

struct TrackedSuccessor {
    update_id: uuid::Uuid,
    worker: PinnedProcess,
    keeper: PinnedProcess,
    job_name: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SuccessorAction {
    Track,
    Stop,
    Recover,
    RecoverCreationFailed,
}

struct StartedWorker {
    process: Child,
    pin: PinnedProcess,
    state: PathBuf,
    installation_id: String,
}

fn outside_job(pin: &PinnedProcess) -> io::Result<()> {
    if job_observation(pin.identity())? != Some(false) {
        return Err(io::Error::other(
            "Test launcher and its worker must start outside Windows Jobs",
        ));
    }
    Ok(())
}

fn image_matches(pin: &PinnedProcess, expected: &Path) -> io::Result<bool> {
    let actual = pin.image_path()?;
    require_safe_path(&actual)?;
    Ok(actual.canonicalize()? == expected.canonicalize()?)
}

fn process_missing(error: &io::Error) -> bool {
    // OpenProcess reports ERROR_INVALID_PARAMETER for an absent PID. Access
    // denied, identity mismatch and any other unknown outcome stay errors.
    error.kind() == io::ErrorKind::NotFound
        || error.raw_os_error()
            == Some(windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER as i32)
}

fn load_run(path: &Path) -> io::Result<Option<Run>> {
    require_safe_path(path)?;
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(io::Error::other),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn persist(path: &Path, run: Run) -> io::Result<()> {
    persist_json(path, &run)
}

fn persist_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    require_safe_path(path)?;
    let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let bytes = serde_json::to_vec(value)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    let source: Vec<u16> = temporary.as_os_str().encode_wide().chain(Some(0)).collect();
    let dest: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // The new receipt is flushed before atomically replacing its predecessor.
    if unsafe {
        MoveFileExW(
            source.as_ptr(),
            dest.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn test_paths(
    slot: TestSlot,
    prepare_state: bool,
) -> io::Result<(PathBuf, PathBuf, WorkerConfig, UpdateJournalInfo)> {
    test_paths_with_update(slot, prepare_state, None)
}

fn test_paths_with_update(
    slot: TestSlot,
    prepare_state: bool,
    recovering: Option<&str>,
) -> io::Result<(PathBuf, PathBuf, WorkerConfig, UpdateJournalInfo)> {
    let root = Path::new(ROOT);
    let runtime = root.join(slot.runtime_name());
    let image = runtime.join("winbridge-worker.exe");
    let config_path = runtime.join("winbridge-worker.local.json");
    require_safe_path(&image)?;
    require_safe_path(&config_path)?;
    let config = WorkerConfig::load(&config_path).map_err(io::Error::other)?;
    if !slot.matches(&config) {
        return Err(io::Error::other(format!(
            "Expected test slot {} with controller {}",
            slot.name(),
            slot.controller_url()
        )));
    }
    let journal =
        UpdateJournal::inspect(&runtime.join("update-state")).map_err(io::Error::other)?;
    let updater_config = runtime.join("winbridge-update.local.json");
    require_safe_path(&updater_config)?;
    let updater = winbridge_update::load_config(&updater_config).map_err(io::Error::other)?;
    if updater.runtime_directory.canonicalize()? != runtime.canonicalize()?
        || updater.worker_config_path.canonicalize()? != config_path.canonicalize()?
        || winbridge_update::installation_scope(&updater).map_err(io::Error::other)?
            != journal.scope_sha256
        || match recovering {
            Some(id) => journal.active_update_id.as_deref() != Some(id),
            None => journal.active_update_id.is_some(),
        }
    {
        return Err(io::Error::other(
            "Test updater scope changed or journal is occupied",
        ));
    }
    require_safe_path(&config.state_directory)?;
    if prepare_state && !config.state_directory.try_exists()? {
        // A fresh installation may not have opened its worker journal yet.
        // Create only an immediate child of this already verified runtime;
        // never create an arbitrary directory supplied by the config.
        let parent = config
            .state_directory
            .parent()
            .ok_or_else(|| io::Error::other("Test state parent missing"))?;
        if parent.canonicalize()? != runtime.canonicalize()? {
            return Err(io::Error::other(
                "Fresh test state must be inside its runtime",
            ));
        }
        fs::create_dir(&config.state_directory)?;
        require_safe_path(&config.state_directory)?;
    }
    let state = config.state_directory.canonicalize()?;
    let staging = root.join(r".winbridge\updater\staging");
    require_safe_path(&staging)?;
    if !(state.starts_with(runtime.canonicalize()?) || state.starts_with(staging.canonicalize()?)) {
        return Err(io::Error::other(
            "Expected the designated 1144 test installation",
        ));
    }
    Ok((image, config_path, config, journal))
}

fn check_worker_lock(config: &WorkerConfig, allow_new: bool) -> io::Result<()> {
    let path = config.state_directory.join("worker.lock");
    require_safe_path(&path)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(allow_new)
        .truncate(false)
        .open(path)?;
    fs2::FileExt::try_lock_exclusive(&lock)
}

async fn require_idle(
    config: &WorkerConfig,
    pid: u32,
    context: Option<&RequestContext>,
) -> io::Result<()> {
    let address = winbridge_transport::endpoint(&config.state_directory, &config.instance_id)?;
    let info: WireResponse =
        winbridge_transport::call_pinned(&address, pid, &WireRequest::Legacy(LocalRequest::Info))
            .await?;
    if !matches!(info, WireResponse::Legacy(reply) if matches!(*reply,
        LocalResponse::Info { ref info } if info.instance_id == config.instance_id
            && info.active_task_count == Some(0) && info.update_coordination.is_none()
            && context.is_none_or(|context| info.fenced_requests.as_ref()
                .is_some_and(|fenced| &fenced.context == context))))
    {
        return Err(io::Error::other(
            "Test worker is busy or local readiness is unconfirmed",
        ));
    }
    winbridge_worker::ensure_test_worker_idle(config).map_err(io::Error::other)
}

fn terminate_keeper(pin: &PinnedProcess) -> io::Result<()> {
    // The retained process handle prevents reuse of this PID while opening
    // the second handle with termination rights.
    let raw = unsafe { OpenProcess(PROCESS_TERMINATE, 0, pin.identity().process_id) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    if pin.exited()? || unsafe { TerminateProcess(handle.as_raw_handle(), 1) } == 0 {
        return Err(io::Error::other("Could not stop the retained test keeper"));
    }
    Ok(())
}

impl Launcher {
    fn save(&mut self, run: Run) -> io::Result<()> {
        persist(&self.receipt, run)?;
        self.run = Some(run);
        Ok(())
    }

    fn observe(&mut self) {
        if let (Some(run), Some(child)) = (&mut self.run, &self.child) {
            if run.phase == Phase::Started && child.pin.exited().unwrap_or(true) {
                run.phase = Phase::Indeterminate;
            }
        }
    }

    fn start(&mut self, id: u64) -> io::Result<()> {
        let Some(mut run) = new_start(self.run, id).map_err(io::Error::other)? else {
            return Ok(());
        };
        let (image, config_path, config, journal) = test_paths(self.slot, true)?;
        check_worker_lock(&config, true)?;
        let state = config.state_directory.canonicalize()?;
        self.save(run)?;

        self.pending_child = Some(
            Command::new(&image)
                .arg("--config")
                .arg(&config_path)
                .arg("serve-test-launcher")
                .current_dir(image.parent().expect("fixed runtime path"))
                .creation_flags(CREATE_NEW_PROCESS_GROUP)
                .stdin(Stdio::null())
                .spawn()?,
        );
        let child = self.pending_child.as_mut().expect("created child retained");
        let pid = child.id();
        run.pid = Some(pid);
        // Keep Indeterminate until all checks pass, including on disk.
        self.save(run)?;
        let pin = PinnedProcess::live(&stamp(pid)?)?;
        outside_job(&pin)?;
        let child = self.pending_child.as_mut().expect("created child retained");
        if child.try_wait()?.is_some() || !image_matches(&pin, &image)? {
            return Err(io::Error::other("Test worker image differs after launch"));
        }
        self.child = Some(StartedWorker {
            process: self.pending_child.take().expect("verified child retained"),
            pin,
            state,
            installation_id: journal.installation_id,
        });
        self.stop_attempted = false;
        run.phase = Phase::Started;
        run.pid = Some(pid);
        self.save(run)
    }

    fn current_stop(&self, id: u64) -> io::Result<Run> {
        let run = self
            .run
            .filter(|r| r.id == id)
            .ok_or_else(|| io::Error::other("No current receipt for this run"))?;
        if !matches!(run.phase, Phase::Stopped | Phase::Recovered) && self.stop_attempted {
            return Err(io::Error::other(
                "Previous stop outcome requires inspection",
            ));
        }
        Ok(run)
    }

    fn accept_stop(&mut self, mut run: Run) -> io::Result<()> {
        run.phase = Phase::Indeterminate;
        self.save(run)?;
        self.stop_attempted = true;
        Ok(())
    }

    fn finish_stop(&mut self, mut run: Run) -> io::Result<()> {
        let (_, _, after, journal) = test_paths(self.slot, false)?;
        let original = self.child.as_ref().expect("original child retained");
        if after.state_directory.canonicalize()? != original.state
            || journal.installation_id != original.installation_id
        {
            return Err(io::Error::other(
                "Test worker state changed during shutdown",
            ));
        }
        check_worker_lock(&after, false)?;
        winbridge_worker::ensure_test_worker_idle(&after).map_err(io::Error::other)?;
        run.phase = Phase::Stopped;
        self.save(run)?;
        self.child = None;
        self.successors.clear();
        Ok(())
    }

    async fn stop(&mut self, id: u64) -> io::Result<()> {
        let run = self.current_stop(id)?;
        if run.phase == Phase::Stopped {
            return Ok(());
        }
        if run.phase != Phase::Started {
            return Err(io::Error::other(
                "Test worker exit or ownership requires inspection",
            ));
        }
        let (image, _, config, journal) = test_paths(self.slot, false)?;
        let child = self
            .child
            .as_ref()
            .ok_or_else(|| io::Error::other("Launcher lost the original child"))?;
        let pid = child.process.id();
        if run.pid != Some(pid)
            || child.pin.exited()?
            || config.state_directory.canonicalize()? != child.state
            || journal.installation_id != child.installation_id
            || !image_matches(&child.pin, &image)?
        {
            return Err(io::Error::other("Original test worker or state changed"));
        }
        require_idle(&config, pid, None).await?;
        let (_, _, current, journal) = test_paths(self.slot, false)?;
        if current.state_directory.canonicalize()? != child.state
            || journal.installation_id != child.installation_id
            || child.pin.exited()?
        {
            return Err(io::Error::other("Original test worker or state changed"));
        }
        self.accept_stop(run)?;
        // A nonzero process group addresses only this launcher-owned child.
        if unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, pid) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let child = &mut self
            .child
            .as_mut()
            .expect("original child retained")
            .process;
        let status = tokio::time::timeout(Duration::from_secs(15), async {
            loop {
                if let Some(status) = child.try_wait()? {
                    return Ok::<_, io::Error>(status);
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .map_err(|_| io::Error::other("Timed out waiting for the original test worker"))??;
        if !status.success() {
            return Err(io::Error::other(format!(
                "Original test worker exited with {status}"
            )));
        }
        self.finish_stop(run)
    }

    // Before activation there is no new activation Job. Nothing may be
    // terminated here. Every retained link must already have exited.
    fn recover_partial(&mut self, id: u64, update: uuid::Uuid) -> io::Result<()> {
        if self.slot != TestSlot::Agent205 {
            return Err(io::Error::other(
                "Partial recovery is restricted to TEST-205",
            ));
        }
        let mut run = self.current_stop(id)?;
        if run.phase == Phase::Recovered && run.recovered_update_id == Some(update) {
            return Ok(());
        }
        if run.phase != Phase::Indeterminate
            || self.pending_child.is_some()
            || self.successors.iter().any(|link| link.update_id == update)
        {
            return Err(io::Error::other(
                "Expected an interrupted untracked TEST replacement",
            ));
        }
        let original = self
            .child
            .as_ref()
            .ok_or_else(|| io::Error::other("Original child handle unavailable"))?;
        if run.pid != Some(original.process.id()) || !original.pin.exited()? {
            return Err(io::Error::other("Original TEST worker exit unconfirmed"));
        }
        let uid = update.to_string();
        let (image, _, config, journal) = test_paths_with_update(self.slot, false, Some(&uid))?;
        let runtime = image.parent().expect("fixed runtime path");
        if original.installation_id != journal.installation_id
            || original.state != config.state_directory.canonicalize()?
            || !original.state.starts_with(runtime.canonicalize()?)
        {
            return Err(io::Error::other(
                "Partial recovery installation or state changed",
            ));
        }
        let predecessor = self
            .successors
            .last()
            .map_or(&original.pin, |link| &link.worker);
        let _locks = UpdateJournal::lock_partial_replacement(
            &runtime.join("update-state"),
            &journal,
            &uid,
            &original.state,
            predecessor.identity(),
        )
        .map_err(io::Error::other)?;
        winbridge_worker::ensure_test_worker_recovery_idle(&config, &uid)
            .map_err(io::Error::other)?;
        for link in &self.successors {
            if !link.worker.exited()?
                || !link.keeper.exited()?
                || !matches!(
                    observe_activation_job(&link.job_name, &link.worker.identity().host_id),
                    ProcessObservation::Empty(_)
                )
            {
                return Err(io::Error::other(
                    "Retained TEST worker, keeper or Job still present",
                ));
            }
        }
        run.phase = Phase::Recovered;
        run.recovered_update_id = Some(update);
        self.save(run)?;
        self.child = None;
        self.successors.clear();
        Ok(())
    }

    async fn stop_successor(
        &mut self,
        id: u64,
        update_id: &str,
        action: SuccessorAction,
    ) -> io::Result<()> {
        let failed_creation = action == SuccessorAction::RecoverCreationFailed;
        let recovery = failed_creation || action == SuccessorAction::Recover;
        let run = self.current_stop(id)?;
        if recovery && run.phase == Phase::Recovered {
            return if run
                .recovered_update_id
                .is_some_and(|old| old.to_string() == update_id)
            {
                Ok(())
            } else {
                Err(io::Error::other("Recovery run is bound to another update"))
            };
        }
        if action == SuccessorAction::Stop && run.phase == Phase::Stopped {
            return Ok(());
        }
        if action == SuccessorAction::Track
            && matches!(run.phase, Phase::Stopped | Phase::Recovered)
        {
            return Err(io::Error::other("Cannot track a closed test run"));
        }
        if !uuid::Uuid::parse_str(update_id).is_ok_and(|value| value.to_string() == update_id) {
            return Err(io::Error::other(
                "Expected the original Standard update UUID",
            ));
        }
        let original = self
            .child
            .as_ref()
            .ok_or_else(|| io::Error::other("Launcher lost the original child"))?;
        if run.pid != Some(original.process.id()) || !original.pin.exited()? {
            return Err(io::Error::other("Original test worker has not exited"));
        }
        let update_uuid = uuid::Uuid::parse_str(update_id).map_err(io::Error::other)?;
        let tracked_ids: Vec<_> = self.successors.iter().map(|link| link.update_id).collect();
        let predecessor_index =
            successor_predecessor(&tracked_ids, update_uuid).map_err(io::Error::other)?;
        let predecessor = match predecessor_index {
            Some(index) => {
                let link = &self.successors[index];
                if !link.worker.exited()?
                    || !link.keeper.exited()?
                    || !matches!(
                        observe_activation_job(&link.job_name, &link.worker.identity().host_id),
                        ProcessObservation::Empty(_)
                    )
                {
                    return Err(io::Error::other(
                        "Retained predecessor worker, keeper and Job have not exited",
                    ));
                }
                &link.worker
            }
            None => &original.pin,
        };
        let (image, _, config, journal) =
            test_paths_with_update(self.slot, false, recovery.then_some(update_id))?;
        let runtime = image.parent().expect("fixed runtime path");
        let directory = runtime.join("update-state");
        let (snapshot, supervisor, update) =
            UpdateJournal::supervisor_snapshot(&directory, update_id).map_err(io::Error::other)?;
        let activation = if failed_creation {
            UpdateJournal::inspect_failed_creation(&directory, &snapshot, update_id)
                .map_err(io::Error::other)?
        } else {
            Box::new(
                UpdateJournal::inspect_activation(&directory, update_id)
                    .map_err(io::Error::other)?
                    .ok_or_else(|| io::Error::other("No Standard activation record"))?,
            )
        };
        let created = activation.created.as_ref();
        let job_name = activation.intent.job_name().map_err(io::Error::other)?;
        if failed_creation {
            if created.is_some()
                || tracked_ids.contains(&update_uuid)
                || supervisor.owner_id.as_deref()
                    != Some(activation.intent.source.owner_id.as_str())
                || supervisor.owner_epoch != Some(snapshot.owner_epoch)
                || activation.intent.source.owner_epoch != snapshot.owner_epoch
                || !matches!(
                    observe_activation_job(&job_name, &original.pin.identity().host_id),
                    ProcessObservation::Empty(_)
                )
            {
                return Err(io::Error::other(
                    "Failed creation requires the original owner and an empty Job",
                ));
            }
        } else if created.is_none_or(|v| v.job_name != job_name) {
            return Err(io::Error::other("No matching successor process record"));
        }
        let keeper_stamp = supervisor
            .process
            .clone()
            .ok_or_else(|| io::Error::other("No keeper process record"))?;
        if let Some(retained) = self
            .successors
            .last()
            .filter(|link| link.update_id == update_uuid)
        {
            if Some(retained.worker.identity()) != created.map(|v| &v.process)
                || retained.keeper.identity() != &keeper_stamp
                || retained.job_name != job_name
            {
                return Err(io::Error::other("Tracked successor identity changed"));
            }
        }
        let bound = supervisor.spec.worker.as_ref();
        if journal != snapshot
            || snapshot.installation_id != original.installation_id
            || config.state_directory.canonicalize()? != original.state
            || update.update_id != update_id
            || !successor_phase_allowed(
                recovery,
                update.phase,
                supervisor.phase,
                snapshot.active_update_id.as_deref(),
                update_id,
            )
            || bound.map(|worker| &worker.process) != Some(predecessor.identity())
            || bound.map(|worker| &worker.context)
                != Some(&activation.intent.context.worker_context)
            || activation.intent.context.previous_worker != *predecessor.identity()
            || activation.intent.context.supervisor != keeper_stamp
            || activation.intent.source.launch_id != supervisor.spec.launch_id
            || keeper_stamp.host_id != original.pin.identity().host_id
            || keeper_stamp.session_id != original.pin.identity().session_id
        {
            return Err(io::Error::other(
                "Standard update is not the eligible successor of this exact test run",
            ));
        }
        let mut missing_owner_lock = None;
        let keeper = match PinnedProcess::live(&keeper_stamp) {
            Ok(keeper) => Some(keeper),
            Err(error)
                if missing_process_recovery_allowed(
                    recovery,
                    matches!(
                        observe_activation_job(&job_name, &keeper_stamp.host_id),
                        ProcessObservation::Empty(_)
                    ),
                    process_missing(&error),
                ) =>
            {
                check_worker_lock(&config, false)?;
                let lock = OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(directory.join("owner.lock"))?;
                fs2::FileExt::try_lock_exclusive(&lock)?;
                missing_owner_lock = Some(lock);
                None
            }
            Err(error) => return Err(error),
        };
        let worker = match created.map(|v| PinnedProcess::live(&v.process)) {
            None => None,
            Some(Ok(worker)) => Some(worker),
            Some(Err(error))
                if missing_process_recovery_allowed(
                    recovery,
                    matches!(
                        observe_activation_job(&job_name, &keeper_stamp.host_id),
                        ProcessObservation::Empty(_)
                    ),
                    process_missing(&error),
                ) =>
            {
                // No PID-based kill or cold adoption. The exact live original
                // owner is retained below; its existing Job must already be empty.
                check_worker_lock(&config, false)?;
                None
            }
            Some(Err(error)) => return Err(error),
        };
        let keeper_image = runtime
            .join("update")
            .join(update_id)
            .join("supervisor")
            .join("winbridge-update.exe");
        if let Some(keeper) = &keeper {
            if !image_matches(keeper, &keeper_image)? {
                return Err(io::Error::other("Test keeper image differs"));
            }
            if failed_creation {
                // No activation Job may ever have existed. Check that the
                // original supervisor is standalone without opening that Job.
                outside_job(keeper)?;
            } else {
                keeper.require_outside_job(&job_name)?;
            }
        }
        if let Some(worker) = &worker {
            if !image_matches(worker, &image)? {
                return Err(io::Error::other("Test successor image differs"));
            }
            worker.require_job_membership(&job_name)?;
        }
        if recovery {
            if !config
                .state_directory
                .canonicalize()?
                .starts_with(runtime.canonicalize()?)
            {
                return Err(io::Error::other(
                    "Recovery requires test state inside its runtime",
                ));
            }
            winbridge_worker::ensure_test_worker_recovery_idle(&config, update_id)
                .map_err(io::Error::other)?;
        } else {
            require_idle(
                &config,
                created
                    .ok_or_else(|| io::Error::other("Missing successor"))?
                    .process
                    .process_id,
                Some(&activation.intent.context.worker_context),
            )
            .await?;
        }
        if UpdateJournal::supervisor_snapshot(&directory, update_id).map_err(io::Error::other)?
            != (snapshot.clone(), supervisor.clone(), update.clone())
            || (failed_creation
                && UpdateJournal::inspect_failed_creation(&directory, &snapshot, update_id)
                    .map_err(io::Error::other)?
                    != activation)
            || match &worker {
                Some(worker) => worker.exited()?,
                None => !matches!(
                    observe_activation_job(&job_name, &keeper_stamp.host_id),
                    ProcessObservation::Empty(_)
                ),
            }
        {
            return Err(io::Error::other(
                "Test successor or journal changed before stop",
            ));
        }
        if action == SuccessorAction::Track {
            if keeper
                .as_ref()
                .is_none_or(|pin| pin.exited().unwrap_or(true))
            {
                return Err(io::Error::other("Keeper exited before tracking"));
            }
            if self
                .successors
                .last()
                .is_none_or(|link| link.update_id != update_uuid)
            {
                self.successors.push(TrackedSuccessor {
                    update_id: update_uuid,
                    worker: worker
                        .ok_or_else(|| io::Error::other("Cannot track a missing worker"))?,
                    keeper: keeper
                        .ok_or_else(|| io::Error::other("Cannot track a missing keeper"))?,
                    job_name,
                });
            }
            return Ok(());
        }
        self.accept_stop(run)?;
        if let Some(keeper) = &keeper {
            terminate_keeper(keeper)?;
        }
        tokio::time::timeout(Duration::from_secs(15), async {
            loop {
                if match &keeper {
                    Some(keeper) => keeper.exited()?,
                    None => true,
                } && match &worker {
                    Some(worker) => worker.exited()?,
                    None => true,
                } && matches!(
                    observe_activation_job(&job_name, &keeper_stamp.host_id),
                    ProcessObservation::Empty(_)
                ) {
                    return Ok::<_, io::Error>(());
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .map_err(|_| {
            io::Error::other("Timed out confirming test keeper, successor and Job exit")
        })??;
        if recovery {
            let (_, _, after, current) = test_paths_with_update(self.slot, false, Some(update_id))?;
            if current != snapshot
                || after.state_directory.canonicalize()? != config.state_directory.canonicalize()?
            {
                return Err(io::Error::other(
                    "Recovery scope changed; preserve the unresolved journals",
                ));
            }
            check_worker_lock(&after, false)?;
            let owner_lock = OpenOptions::new()
                .read(true)
                .write(true)
                .open(directory.join("owner.lock"))?;
            // A missing owner was already fenced with this lock before the
            // receipt changed; do not acquire a second competing file lock.
            if missing_owner_lock.is_none() {
                fs2::FileExt::try_lock_exclusive(&owner_lock)?;
            }
            winbridge_worker::ensure_test_worker_recovery_idle(&after, update_id)
                .map_err(io::Error::other)?;
            if failed_creation
                && UpdateJournal::inspect_failed_creation(&directory, &current, update_id)
                    .map_err(io::Error::other)?
                    != activation
            {
                return Err(io::Error::other("Creation failure changed after stop"));
            }
            let mut recovered = run;
            recovered.phase = Phase::Recovered;
            recovered.recovered_update_id =
                Some(uuid::Uuid::parse_str(update_id).map_err(io::Error::other)?);
            self.save(recovered)?;
            self.child = None;
            self.successors.clear();
            // Do not clear the update lease, change root phase or manufacture a
            // successful updater result. The caller can archive the closed runtime.
            Ok(())
        } else {
            self.finish_stop(run)
        }
    }

    async fn dispatch(&mut self, request: Request) -> Reply {
        self.observe();
        let package_request = match &request {
            Request::RunPackage {
                operation_id,
                manifest_path,
                manifest_sha256,
            } => {
                Some(
                    self.packages
                        .start(self.slot, *operation_id, manifest_path, manifest_sha256),
                )
            }
            Request::PackageStatus { operation_id } => Some(self.packages.status(*operation_id)),
            _ => None,
        };
        if let Some(result) = package_request {
            let (operation, error) = match result {
                Ok(r) => (Some(r), None),
                Err(e) => (None, Some(e.to_string())),
            };
            if matches!(&request, Request::RunPackage { .. }) {
                eprintln!(
                    "WinBridge SERVICE slot {}: {:?}; {}",
                    self.slot.name(),
                    operation,
                    error
                        .as_deref()
                        .unwrap_or("accepted/observed; inspect package-status and logs")
                );
            }
            return Reply {
                service_package_version: 1,
                operation,
                recovery_version: 2,
                creation_failure_recovery_version: 1,
                partial_replacement_recovery_version: u16::from(self.slot == TestSlot::Agent205),
                recovery_root_phases: vec![
                    UpdatePhase::VerifyingLocal,
                    UpdatePhase::AwaitingController,
                ],
                successor_tracking_version: 1,
                tracked_updates: self.successors.iter().map(|l| l.update_id).collect(),
                run: self.run,
                error,
            };
        }
        let operation = match &request {
            Request::Start { id } => Some(("start", *id)),
            Request::Stop {
                id,
                update_id: None,
            } => Some(("stop", *id)),
            Request::Stop {
                id,
                update_id: Some(_),
            } => Some(("stop successor", *id)),
            Request::RecoverPartial { id, .. } => Some(("release interrupted replacement", *id)),
            Request::RecoverCreationFailed { id, .. } => Some(("recover failed creation", *id)),
            Request::Recover { id, .. } => Some(("recover failed successor", *id)),
            Request::TrackSuccessor { id, .. } => Some(("track committed successor", *id)),
            Request::Status { .. } | Request::RunPackage { .. } | Request::PackageStatus { .. } => {
                None
            }
        };
        let timer = std::time::Instant::now();
        if let Some((action, id)) = operation {
            eprintln!(
                "WinBridge TEST slot {}: {action} run {id} requested",
                self.slot.name()
            );
        }
        let result = match request {
            Request::RunPackage { .. } | Request::PackageStatus { .. } => unreachable!(),
            Request::Start { id } => self.start(id),
            Request::Status { id } if self.run.is_some_and(|r| r.id == id) => Ok(()),
            Request::Status { .. } => Err(io::Error::other("No current receipt for this run")),
            Request::Stop {
                id,
                update_id: None,
            } => self.stop(id).await,
            Request::Stop {
                id,
                update_id: Some(update_id),
            } => {
                self.stop_successor(id, &update_id, SuccessorAction::Stop)
                    .await
            }
            Request::RecoverPartial { id, update_id } => self.recover_partial(id, update_id),
            Request::RecoverCreationFailed { id, update_id } => {
                self.stop_successor(id, &update_id, SuccessorAction::RecoverCreationFailed)
                    .await
            }
            Request::Recover { id, update_id } => {
                self.stop_successor(id, &update_id, SuccessorAction::Recover)
                    .await
            }
            Request::TrackSuccessor { id, update_id } => {
                self.stop_successor(id, &update_id, SuccessorAction::Track)
                    .await
            }
        };
        if let Some((action, id)) = operation {
            eprintln!(
                "WinBridge TEST slot {}: {action} run {id}; receipt {:?}; elapsed {} ms; {}",
                self.slot.name(),
                self.run,
                timer.elapsed().as_millis(),
                result
                    .as_ref()
                    .err()
                    .map_or("ok; see receipt".to_owned(), |error| format!(
                        "error: {error}"
                    ))
            );
        }
        Reply {
            service_package_version: 1,
            operation: None,
            recovery_version: 2,
            creation_failure_recovery_version: 1,
            partial_replacement_recovery_version: u16::from(self.slot == TestSlot::Agent205),
            recovery_root_phases: vec![
                UpdatePhase::VerifyingLocal,
                UpdatePhase::AwaitingController,
            ],
            successor_tracking_version: 1,
            tracked_updates: self.successors.iter().map(|link| link.update_id).collect(),
            run: self.run,
            error: result.err().map(|error| error.to_string()),
        }
    }
}

#[tokio::main(flavor = "current_thread")]
pub(super) async fn main() -> Result<(), String> {
    run().await.map_err(|error| error.to_string())
}

async fn run() -> io::Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let slot = if args.first().is_some_and(|arg| arg == "--slot") {
        let slot = args
            .get(1)
            .and_then(|arg| TestSlot::parse(arg))
            .ok_or_else(|| io::Error::other("Use --slot 203, 204 or 205"))?;
        args.drain(..2);
        slot
    } else {
        TestSlot::Agent203
    };
    let namespace = slot.namespace();
    let endpoint = winbridge_transport::endpoint(Path::new(ROOT), &namespace)?;
    match args.as_slice() {
        [serve] if serve == "serve" => {
            outside_job(&PinnedProcess::live(&stamp(std::process::id())?)?)?;
            let mut console_process = 0;
            if unsafe { GetConsoleProcessList(&mut console_process, 1) } == 0 {
                return Err(io::Error::other(
                    "Start the test launcher in its own Windows console",
                ));
            }
            let mut listener = pipe::Listener::bind(&endpoint)?;
            let state = Path::new(ROOT).join(r".winbridge\updater").join(&namespace);
            require_safe_path(&state)?;
            fs::create_dir_all(&state)?;
            let receipt = state.join("run.json");
            let mut run = load_run(&receipt)?;
            if let Some(run) = &mut run {
                if !matches!(run.phase, Phase::Stopped | Phase::Recovered) {
                    // A restarted launcher has no original child handle.
                    run.phase = Phase::Indeterminate;
                }
            }
            let packages = package_windows::Packages::load(state.join("operations"))?;
            let mut launcher = Launcher {
                packages,
                slot,
                receipt,
                run,
                child: None,
                pending_child: None,
                stop_attempted: false,
                successors: Vec::new(),
            };
            println!("WinBridge test launcher ready; PID {}; slot {}; runtime {}; controller {}; service packages v1",
                std::process::id(), slot.name(), Path::new(ROOT).join(slot.runtime_name()).display(), slot.controller_url());
            loop {
                let (mut stream, _) = match listener.accept().await {
                    Ok(peer) => peer,
                    Err(error) if error.kind() == io::ErrorKind::ConnectionAborted => continue,
                    Err(error) => return Err(error),
                };
                let Ok(request) = pipe::read::<Request>(&mut stream).await else {
                    continue;
                };
                let reply = launcher.dispatch(request).await;
                let _ = pipe::write(&mut stream, &reply).await;
            }
        }
        [command, pid, id, rest @ ..] if matches!((command.as_str(),rest.len()),("run-package",2)|("package-status",0)) => {
            let pid=pid.parse().map_err(io::Error::other)?;
            let operation_id=uuid::Uuid::parse_str(id).map_err(io::Error::other)?;
            // Capability check is read-only, including against an older launcher.
            let probe:Reply=pipe::call_with_timeout(&endpoint,pid,&Request::Status{id:0},pipe::CONTROL_TIMEOUT).await?;
            if probe.service_package_version != 1 {return Err(io::Error::other("Restart the updated launcher; service operation was not sent"));}
            let request=if command=="run-package" {Request::RunPackage{operation_id,manifest_path:rest[0].clone(),manifest_sha256:rest[1].clone()}} else {Request::PackageStatus{operation_id}};
            let reply:Reply=pipe::call_with_timeout(&endpoint,pid,&request,pipe::CONTROL_TIMEOUT).await?;
            println!("{}",serde_json::to_string(&reply)?);
            if let Some(error)=reply.error {return Err(io::Error::other(error));}
            Ok(())
        }
        [inspect, id] if inspect == "inspect-recovery" => {
            let (_, _, config, journal) = test_paths_with_update(slot, false, Some(id))?;
            let directory = Path::new(ROOT).join(slot.runtime_name()).join("update-state");
            let (_, supervisor, update) = UpdateJournal::supervisor_snapshot(&directory, id).map_err(io::Error::other)?;
            let activation = UpdateJournal::inspect_activation(&directory, id)
                .map_err(io::Error::other)?.ok_or_else(|| io::Error::other("No activation"))?;
            let (successor, job_name, successor_state) = match activation.created {
                Some(created) => {
                    let state = match PinnedProcess::live(&created.process) {
                        Ok(_) => "live",
                        Err(error) if process_missing(&error) => "missing",
                        Err(_) => "unknown",
                    };
                    (Some(created.process), created.job_name, state)
                }
                None => {
                    let failed = UpdateJournal::inspect_failed_creation(&directory, &journal, id)
                        .map_err(io::Error::other)?;
                    (None, failed.intent.job_name().map_err(io::Error::other)?, "not_created")
                }
            };
            let job_state = match observe_activation_job(&job_name, &activation.intent.context.supervisor.host_id) {
                ProcessObservation::Empty(_) => "empty",
                ProcessObservation::Occupied(_) => "occupied",
                ProcessObservation::Unknown(_) => "unknown",
            };
            // Fixed public metadata only: never print bootstrap/control secrets.
            println!("{}", serde_json::to_string(&serde_json::json!({
                "kind":"test_recovery_inspection","readOnly":true,"grantsAuthority":false,
                "journal":journal,"updateId":update.update_id,"rootPhase":update.phase,
                "key":update.request.idempotency_key,"supervisorProcess":supervisor.process,
                "supervisorPhase":supervisor.phase,"launchId":supervisor.spec.launch_id,
                "originalWorker":supervisor.spec.worker.map(|worker| worker.process),
                "successor":successor,"jobName":job_name,
                "jobState":job_state,"successorState":successor_state,
                "quiescent":winbridge_worker::ensure_test_worker_recovery_idle(&config, id).is_ok(),
                "stateDirectory":config.state_directory,
            }))?);
            Ok(())
        }
        [command, pid, id, rest @ ..]
            if matches!(
                (command.as_str(), rest.len()),
                ("start" | "status", 0) | ("stop", 0 | 1) | ("recover" | "recover-partial" | "recover-creation-failed" | "track-successor", 1)
            ) =>
        {
            let pid = pid.parse().map_err(io::Error::other)?;
            let id = id.parse().map_err(io::Error::other)?;
            let request = match command.as_str() {
                "start" => Request::Start { id },
                "recover-partial" => Request::RecoverPartial { id, update_id: rest[0].parse().map_err(io::Error::other)? },
                "recover-creation-failed" => Request::RecoverCreationFailed { id, update_id: rest[0].clone() },
                "recover" => Request::Recover { id, update_id: rest[0].clone() },
                "track-successor" => Request::TrackSuccessor { id, update_id: rest[0].clone() },
                "stop" => Request::Stop {
                    id,
                    update_id: rest.first().cloned(),
                },
                _ => Request::Status { id },
            };
            if matches!(&request, Request::RecoverPartial { .. } | Request::Recover { .. } | Request::RecoverCreationFailed { .. } | Request::TrackSuccessor { .. }) {
                let status: Reply = pipe::call_with_timeout(&endpoint, pid, &Request::Status { id }, pipe::CONTROL_TIMEOUT).await?;
                if (matches!(&request, Request::RecoverPartial { .. }) && (slot != TestSlot::Agent205 || status.partial_replacement_recovery_version != 1))
                    || (matches!(&request, Request::RecoverCreationFailed { .. }) && status.creation_failure_recovery_version != 1)
                    || (matches!(&request, Request::Recover { .. }) && status.recovery_version != 2)
                    || (matches!(&request, Request::TrackSuccessor { .. }) && status.successor_tracking_version != 1) {
                    return Err(io::Error::other("Running launcher requires an update; operation was not sent"));
                }
                if let Request::Recover { update_id, .. } | Request::RecoverCreationFailed { update_id, .. } = &request {
                    let (_, _, _, journal) = test_paths_with_update(slot, false, Some(update_id))?;
                    let directory = Path::new(ROOT).join(slot.runtime_name()).join("update-state");
                    let (current, _, update) = UpdateJournal::supervisor_snapshot(&directory, update_id)
                        .map_err(io::Error::other)?;
                    if current != journal || !recovery_phase_advertised(&status.recovery_root_phases, update.phase) {
                        return Err(io::Error::other("Running launcher does not support this recovery phase; update the launcher. No recovery operation was sent"));
                    }
                }
            }
            let timeout = if matches!(request, Request::RecoverCreationFailed { .. } | Request::RecoverPartial { .. }) {
                Duration::from_secs(600)
            } else {
                pipe::CONTROL_TIMEOUT
            };
            let reply: Reply =
                pipe::call_with_timeout(&endpoint, pid, &request, timeout).await?;
            println!("{}", serde_json::to_string(&reply)?);
            if let Some(error) = reply.error {
                return Err(io::Error::other(error));
            }
            Ok(())
        }
        _ => Err(io::Error::other(
            "Use [--slot 203|204|205] serve, start/status LAUNCHER_PID RUN, stop LAUNCHER_PID RUN [UPDATE_ID], recover/recover-creation-failed/recover-partial/track-successor LAUNCHER_PID RUN UPDATE_ID; run-package LAUNCHER_PID OPERATION_UUID MANIFEST_PATH SHA256; package-status LAUNCHER_PID OPERATION_UUID; inspect-recovery UPDATE_ID is readonly",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn confirmed_recovery_is_observable_but_unknown_stop_cannot_be_replayed() {
        let directory = tempfile::tempdir().unwrap();
        let mut launcher = Launcher {
            packages: package_windows::Packages::load(directory.path().join("operations")).unwrap(),
            slot: TestSlot::Agent204,
            receipt: PathBuf::new(),
            run: Some(Run {
                id: 8,
                phase: Phase::Indeterminate,
                pid: Some(1234),
                recovered_update_id: None,
            }),
            child: None,
            pending_child: None,
            stop_attempted: true,
            successors: Vec::new(),
        };
        let update = uuid::Uuid::new_v4();
        let recover = |id: u64, update: uuid::Uuid| Request::RecoverCreationFailed {
            id,
            update_id: update.to_string(),
        };
        assert!(launcher.current_stop(8).is_err());
        assert!(launcher.dispatch(recover(8, update)).await.error.is_some());
        launcher.run.as_mut().unwrap().phase = Phase::Recovered;
        assert!(launcher.current_stop(8).is_ok());
        assert!(launcher.current_stop(7).is_err());
        assert!(launcher.dispatch(recover(8, update)).await.error.is_some());
        launcher.run.as_mut().unwrap().recovered_update_id = Some(update);
        assert!(launcher.dispatch(recover(7, update)).await.error.is_some());
        assert!(launcher
            .dispatch(recover(8, uuid::Uuid::new_v4()))
            .await
            .error
            .is_some());
        let replay = launcher.dispatch(recover(8, update)).await;
        assert_eq!(replay.creation_failure_recovery_version, 1);
        assert!(replay.error.is_none());
        assert_eq!(replay.run.unwrap().phase, Phase::Recovered);
    }

    #[tokio::test]
    async fn partial_recovery_requires_205_and_live_custody_or_the_exact_completed_receipt() {
        let directory = tempfile::tempdir().unwrap();
        let mut launcher = Launcher {
            packages: package_windows::Packages::load(directory.path().join("operations")).unwrap(),
            slot: TestSlot::Agent204,
            receipt: directory.path().join("run.json"),
            run: Some(Run {
                id: 22,
                phase: Phase::Indeterminate,
                pid: Some(1234),
                recovered_update_id: None,
            }),
            child: None,
            pending_child: None,
            stop_attempted: false,
            successors: Vec::new(),
        };
        let update_id = uuid::Uuid::new_v4();
        let recover = || Request::RecoverPartial { id: 22, update_id };
        let wrong_slot = launcher.dispatch(recover()).await;
        assert_eq!(wrong_slot.partial_replacement_recovery_version, 0);
        assert!(wrong_slot.error.is_some());
        launcher.slot = TestSlot::Agent205;
        let cold = launcher.dispatch(recover()).await;
        assert_eq!(cold.partial_replacement_recovery_version, 1);
        assert!(cold.error.unwrap().contains("handle unavailable"));
        assert!(!launcher.receipt.exists());
        let receipt = launcher.run.as_mut().unwrap();
        receipt.phase = Phase::Recovered;
        receipt.recovered_update_id = Some(update_id);
        assert!(launcher.dispatch(recover()).await.error.is_none());
        assert!(launcher
            .dispatch(Request::RecoverPartial { id: 21, update_id })
            .await
            .error
            .is_some());
        assert!(launcher
            .dispatch(Request::RecoverPartial {
                id: 22,
                update_id: uuid::Uuid::new_v4()
            })
            .await
            .error
            .is_some());
        assert!(!launcher.receipt.exists());
    }

    #[test]
    fn missing_pid_is_not_access_denied_or_identity_mismatch() {
        assert!(process_missing(&io::Error::from_raw_os_error(87)));
        assert!(process_missing(&io::Error::new(
            io::ErrorKind::NotFound,
            "exited"
        )));
        assert!(!process_missing(&io::Error::from_raw_os_error(5)));
        assert!(!process_missing(&io::Error::other(
            "Exact process birth differs"
        )));
    }

    #[test]
    fn legacy_launcher_reply_has_no_recovery_capability() {
        let reply: Reply =
            serde_json::from_str(r#"{"run":{"id":8,"phase":"started","pid":1234},"error":null}"#)
                .unwrap();
        assert_eq!(reply.recovery_version, 0);
        assert_eq!(reply.creation_failure_recovery_version, 0);
        assert_eq!(reply.partial_replacement_recovery_version, 0);
        assert_eq!(reply.successor_tracking_version, 0);
        assert!(reply.tracked_updates.is_empty());
    }
}
