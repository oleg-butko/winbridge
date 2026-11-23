use super::{new_start, Phase, Run};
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
    update::{SupervisorPhase, UpdatePhase},
    LocalRequest, LocalResponse, RequestContext, WireRequest, WireResponse,
};
use winbridge_transport::supervisor as pipe;
use winbridge_update::journal::{UpdateJournal, UpdateJournalInfo};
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
    Start {
        id: u64,
    },
    Status {
        id: u64,
    },
    Stop {
        id: u64,
        #[serde(default)]
        update_id: Option<String>,
    },
}

#[derive(Deserialize, Serialize)]
struct Reply {
    run: Option<Run>,
    error: Option<String>,
}

struct Launcher {
    receipt: PathBuf,
    run: Option<Run>,
    child: Option<StartedWorker>,
    // Creation has happened, but identity/readiness may still fail. Never drop
    // the only child handle merely because the next inspection returned Err.
    pending_child: Option<Child>,
    stop_attempted: bool,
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
    require_safe_path(path)?;
    let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let bytes = serde_json::to_vec(&run)?;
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

fn test_paths() -> io::Result<(PathBuf, PathBuf, WorkerConfig, UpdateJournalInfo)> {
    let root = Path::new(ROOT);
    let runtime = root.join("runtime-test");
    let image = runtime.join("winbridge-worker.exe");
    let config_path = runtime.join("winbridge-worker.local.json");
    require_safe_path(&image)?;
    require_safe_path(&config_path)?;
    let config = WorkerConfig::load(&config_path).map_err(io::Error::other)?;
    require_safe_path(&config.state_directory)?;
    let state = config.state_directory.canonicalize()?;
    let staging = root.join(r".winbridge\updater\staging");
    require_safe_path(&staging)?;
    if !winbridge_worker::test_launcher_config(&config)
        || !(state.starts_with(runtime.canonicalize()?)
            || state.starts_with(staging.canonicalize()?))
    {
        return Err(io::Error::other(
            "Expected the designated 1144 test installation",
        ));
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
        || journal.active_update_id.is_some()
    {
        return Err(io::Error::other(
            "Test updater scope changed or journal is occupied",
        ));
    }
    Ok((image, config_path, config, journal))
}

fn check_worker_lock(config: &WorkerConfig) -> io::Result<()> {
    let path = config.state_directory.join("worker.lock");
    require_safe_path(&path)?;
    let lock = OpenOptions::new().read(true).write(true).open(path)?;
    fs2::FileExt::try_lock_exclusive(&lock)
}

async fn require_idle(
    config: &WorkerConfig,
    pid: u32,
    context: Option<&RequestContext>,
) -> io::Result<()> {
    let address = winbridge_transport::endpoint(&config.state_directory, &config.instance_id)?;
    let info: WireResponse =
        pipe::call(&address, pid, &WireRequest::Legacy(LocalRequest::Info)).await?;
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
        let (image, config_path, config, journal) = test_paths()?;
        check_worker_lock(&config)?;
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
        if run.phase != Phase::Stopped && self.stop_attempted {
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
        let (_, _, after, journal) = test_paths()?;
        let original = self.child.as_ref().expect("original child retained");
        if after.state_directory.canonicalize()? != original.state
            || journal.installation_id != original.installation_id
        {
            return Err(io::Error::other(
                "Test worker state changed during shutdown",
            ));
        }
        check_worker_lock(&after)?;
        winbridge_worker::ensure_test_worker_idle(&after).map_err(io::Error::other)?;
        run.phase = Phase::Stopped;
        self.save(run)?;
        self.child = None;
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
        let (image, _, config, journal) = test_paths()?;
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
        let (_, _, current, journal) = test_paths()?;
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

    async fn stop_successor(&mut self, id: u64, update_id: &str) -> io::Result<()> {
        let run = self.current_stop(id)?;
        if run.phase == Phase::Stopped {
            return Ok(());
        }
        if !uuid::Uuid::parse_str(update_id).is_ok_and(|value| value.to_string() == update_id) {
            return Err(io::Error::other(
                "Expected the committed Standard update UUID",
            ));
        }
        let original = self
            .child
            .as_ref()
            .ok_or_else(|| io::Error::other("Launcher lost the original child"))?;
        if run.pid != Some(original.process.id()) || !original.pin.exited()? {
            return Err(io::Error::other("Original test worker has not exited"));
        }
        let (image, _, config, journal) = test_paths()?;
        let runtime = image.parent().expect("fixed runtime path");
        let directory = runtime.join("update-state");
        let (snapshot, supervisor, update) =
            UpdateJournal::supervisor_snapshot(&directory, update_id).map_err(io::Error::other)?;
        let activation = UpdateJournal::inspect_activation(&directory, update_id)
            .map_err(io::Error::other)?
            .ok_or_else(|| io::Error::other("No Standard activation record"))?;
        let created = activation
            .created
            .ok_or_else(|| io::Error::other("No successor process record"))?;
        let keeper_stamp = supervisor
            .process
            .ok_or_else(|| io::Error::other("No keeper process record"))?;
        let bound = supervisor.spec.worker.as_ref();
        if journal != snapshot
            || snapshot.installation_id != original.installation_id
            || config.state_directory.canonicalize()? != original.state
            || update.update_id != update_id
            || update.phase != UpdatePhase::Committed
            || supervisor.phase != SupervisorPhase::Keeper
            || bound.map(|worker| &worker.process) != Some(original.pin.identity())
            || bound.map(|worker| &worker.context)
                != Some(&activation.intent.context.worker_context)
            || activation.intent.context.previous_worker != *original.pin.identity()
            || activation.intent.context.supervisor != keeper_stamp
            || activation.intent.source.launch_id != supervisor.spec.launch_id
            || keeper_stamp.host_id != original.pin.identity().host_id
            || keeper_stamp.session_id != original.pin.identity().session_id
            || created.job_name != activation.intent.job_name().map_err(io::Error::other)?
        {
            return Err(io::Error::other(
                "Committed Standard update is not the successor of this test run",
            ));
        }
        let keeper = PinnedProcess::live(&keeper_stamp)?;
        let worker = PinnedProcess::live(&created.process)?;
        let keeper_image = runtime
            .join("update")
            .join(update_id)
            .join("supervisor")
            .join("winbridge-update.exe");
        if !image_matches(&keeper, &keeper_image)? || !image_matches(&worker, &image)? {
            return Err(io::Error::other("Test keeper or successor image differs"));
        }
        keeper.require_outside_job(&created.job_name)?;
        worker.require_job_membership(&created.job_name)?;
        require_idle(
            &config,
            created.process.process_id,
            Some(&activation.intent.context.worker_context),
        )
        .await?;
        if UpdateJournal::inspect(&directory).map_err(io::Error::other)? != snapshot
            || worker.exited()?
        {
            return Err(io::Error::other(
                "Test successor or journal changed before stop",
            ));
        }
        self.accept_stop(run)?;
        terminate_keeper(&keeper)?;
        tokio::time::timeout(Duration::from_secs(15), async {
            loop {
                if keeper.exited()?
                    && worker.exited()?
                    && matches!(
                        observe_activation_job(&created.job_name, &created.process.host_id),
                        ProcessObservation::Empty(_)
                    )
                {
                    return Ok::<_, io::Error>(());
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .map_err(|_| {
            io::Error::other("Timed out confirming test keeper, successor and Job exit")
        })??;
        self.finish_stop(run)
    }

    async fn dispatch(&mut self, request: Request) -> Reply {
        self.observe();
        let result = match request {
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
            } => self.stop_successor(id, &update_id).await,
        };
        Reply {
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
    let endpoint = winbridge_transport::endpoint(Path::new(ROOT), "test-launcher-203")?;
    let args: Vec<_> = std::env::args().skip(1).collect();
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
            let state = Path::new(ROOT).join(r".winbridge\updater\test-launcher-203");
            require_safe_path(&state)?;
            fs::create_dir_all(&state)?;
            let receipt = state.join("run.json");
            let mut run = load_run(&receipt)?;
            if let Some(run) = &mut run {
                if run.phase != Phase::Stopped {
                    // A restarted launcher has no original child handle.
                    run.phase = Phase::Indeterminate;
                }
            }
            let mut launcher = Launcher {
                receipt,
                run,
                child: None,
                pending_child: None,
                stop_attempted: false,
            };
            println!("WinBridge test launcher ready; PID {}", std::process::id());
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
        [command, pid, id, rest @ ..]
            if matches!(
                (command.as_str(), rest.len()),
                ("start" | "status", 0) | ("stop", 0 | 1)
            ) =>
        {
            let pid = pid.parse().map_err(io::Error::other)?;
            let id = id.parse().map_err(io::Error::other)?;
            let request = match command.as_str() {
                "start" => Request::Start { id },
                "stop" => Request::Stop {
                    id,
                    update_id: rest.first().cloned(),
                },
                _ => Request::Status { id },
            };
            let reply: Reply =
                pipe::call_with_timeout(&endpoint, pid, &request, pipe::CONTROL_TIMEOUT).await?;
            println!("{}", serde_json::to_string(&reply)?);
            if let Some(error) = reply.error {
                return Err(io::Error::other(error));
            }
            Ok(())
        }
        _ => Err(io::Error::other(
            "Use serve, start/status LAUNCHER_PID RUN, or stop LAUNCHER_PID RUN [UPDATE_ID]",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn future_size<F: std::future::Future>(_: impl FnOnce() -> F) -> usize {
        std::mem::size_of::<F>()
    }
    #[test]
    fn report_control_future_sizes_without_starting_a_process() {
        let mut launcher = Launcher {
            receipt: PathBuf::new(),
            run: None,
            child: None,
            pending_child: None,
            stop_attempted: false,
        };
        let reference = &mut launcher;
        let dispatch = future_size(move || reference.dispatch(Request::Status { id: 1 }));
        let server = future_size(run);
        println!("launcher future sizes: dispatch={dispatch}, server={server}");
        assert!(
            dispatch < 64 * 1024,
            "oversized dispatch future: {dispatch}"
        );
        assert!(server < 64 * 1024, "oversized server future: {server}");
    }
}
