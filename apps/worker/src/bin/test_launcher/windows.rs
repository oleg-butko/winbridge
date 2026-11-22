use super::{new_start, Phase, Run};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Duration,
};
use winbridge_core::config::WorkerConfig;
use winbridge_platform::{
    infrastructure::{job_observation, stamp, PinnedProcess},
    require_safe_path,
};
use winbridge_protocol::{LocalRequest, LocalResponse, WireRequest, WireResponse};
use winbridge_transport::supervisor as pipe;
use winbridge_update::journal::UpdateJournal;
use windows_sys::Win32::{
    Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH},
    System::{
        Console::{GenerateConsoleCtrlEvent, GetConsoleProcessList, CTRL_BREAK_EVENT},
        Threading::CREATE_NEW_PROCESS_GROUP,
    },
};

const ROOT: &str = r"K:\_proj-26\winbridge";

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case", tag = "command", deny_unknown_fields)]
enum Request {
    Start { id: u64 },
    Status { id: u64 },
    Stop { id: u64 },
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
}

struct StartedWorker {
    process: Child,
    pin: PinnedProcess,
    state: PathBuf,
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

fn test_paths() -> io::Result<(PathBuf, PathBuf, WorkerConfig)> {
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
    Ok((image, config_path, config))
}

fn check_worker_lock(config: &WorkerConfig) -> io::Result<()> {
    let path = config.state_directory.join("worker.lock");
    require_safe_path(&path)?;
    let lock = OpenOptions::new().read(true).write(true).open(path)?;
    fs2::FileExt::try_lock_exclusive(&lock)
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
        let (image, config_path, config) = test_paths()?;
        check_worker_lock(&config)?;
        let state = config.state_directory.canonicalize()?;
        self.save(run)?;

        let mut child = Command::new(&image)
            .arg("--config")
            .arg(&config_path)
            .arg("serve-test-launcher")
            .current_dir(image.parent().expect("fixed runtime path"))
            .creation_flags(CREATE_NEW_PROCESS_GROUP)
            .stdin(Stdio::null())
            .spawn()?;
        let pid = child.id();
        let pin = PinnedProcess::live(&stamp(pid)?)?;
        outside_job(&pin)?;
        if child.try_wait()?.is_some() || !image_matches(&pin, &image)? {
            return Err(io::Error::other("Test worker image differs after launch"));
        }
        self.child = Some(StartedWorker {
            process: child,
            pin,
            state,
        });
        run.phase = Phase::Started;
        run.pid = Some(pid);
        self.save(run)
    }

    async fn stop(&mut self, id: u64) -> io::Result<()> {
        let mut run = self
            .run
            .filter(|r| r.id == id)
            .ok_or_else(|| io::Error::other("No current receipt for this run"))?;
        if run.phase == Phase::Stopped {
            return Ok(());
        }
        if run.phase != Phase::Started {
            return Err(io::Error::other(
                "Test worker exit or ownership requires inspection",
            ));
        }
        let (image, _, config) = test_paths()?;
        let child = self
            .child
            .as_ref()
            .ok_or_else(|| io::Error::other("Launcher lost the original child"))?;
        let pid = child.process.id();
        if run.pid != Some(pid)
            || child.pin.exited()?
            || config.state_directory.canonicalize()? != child.state
            || !image_matches(&child.pin, &image)?
        {
            return Err(io::Error::other("Original test worker or state changed"));
        }
        let address = winbridge_transport::endpoint(&config.state_directory, &config.instance_id)?;
        let info: WireResponse =
            pipe::call(&address, pid, &WireRequest::Legacy(LocalRequest::Info)).await?;
        if !matches!(info, WireResponse::Legacy(reply) if matches!(*reply,
            LocalResponse::Info { ref info } if info.instance_id == config.instance_id
                && info.active_task_count == Some(0) && info.update_coordination.is_none()))
        {
            return Err(io::Error::other(
                "Test worker is busy or local readiness is unconfirmed",
            ));
        }
        winbridge_worker::ensure_test_worker_idle(&config).map_err(io::Error::other)?;
        let (_, _, current) = test_paths()?;
        if current.state_directory.canonicalize()? != child.state || child.pin.exited()? {
            return Err(io::Error::other("Original test worker or state changed"));
        }
        run.phase = Phase::Indeterminate;
        self.save(run)?;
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
        let (_, _, after) = test_paths()?;
        if after.state_directory.canonicalize()?
            != self.child.as_ref().expect("original child retained").state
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

    async fn dispatch(&mut self, request: Request) -> Reply {
        self.observe();
        let result = match request {
            Request::Start { id } => self.start(id),
            Request::Status { id } if self.run.is_some_and(|r| r.id == id) => Ok(()),
            Request::Status { .. } => Err(io::Error::other("No current receipt for this run")),
            Request::Stop { id } => self.stop(id).await,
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
        [command, pid, id] if matches!(command.as_str(), "start" | "status" | "stop") => {
            let pid = pid.parse().map_err(io::Error::other)?;
            let id = id.parse().map_err(io::Error::other)?;
            let request = match command.as_str() {
                "start" => Request::Start { id },
                "stop" => Request::Stop { id },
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
            "Use serve or start/status/stop LAUNCHER_PID RUN",
        )),
    }
}
