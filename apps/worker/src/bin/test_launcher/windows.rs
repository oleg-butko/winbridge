use super::{new_start, Phase, Run};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};
use winbridge_core::config::WorkerConfig;
use winbridge_platform::{
    infrastructure::{job_observation, stamp, PinnedProcess},
    require_safe_path,
};
use winbridge_transport::supervisor as pipe;
use winbridge_update::journal::UpdateJournal;
use windows_sys::Win32::{
    Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH},
    System::Threading::CREATE_NEW_PROCESS_GROUP,
};

const ROOT: &str = r"K:\_proj-26\winbridge";
const INSTANCE: &str = "installed-update-test-203";

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case", tag = "command", deny_unknown_fields)]
enum Request {
    Start { id: u64 },
    Status { id: u64 },
}

#[derive(Deserialize, Serialize)]
struct Reply {
    run: Option<Run>,
    error: Option<String>,
}

struct Launcher {
    receipt: PathBuf,
    run: Option<Run>,
    child: Option<(Child, PinnedProcess)>,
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
    if config.instance_id != INSTANCE
        || config.node_id != "win203-updater-test"
        || config.worker.controller_url.as_deref() != Some("ws://192.168.44.203:1144")
        || config.worker.controller_topology.is_some()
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
        if let (Some(run), Some((_, pin))) = (&mut self.run, &self.child) {
            if run.phase == Phase::Started && pin.exited().unwrap_or(true) {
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
        self.save(run)?;

        let mut child = Command::new(&image)
            .arg("--config")
            .arg(&config_path)
            .arg("serve")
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
        self.child = Some((child, pin));
        run.phase = Phase::Started;
        run.pid = Some(pid);
        self.save(run)
    }

    fn dispatch(&mut self, request: Request) -> Reply {
        self.observe();
        let result = match request {
            Request::Start { id } => self.start(id),
            Request::Status { id } if self.run.is_some_and(|r| r.id == id) => Ok(()),
            Request::Status { .. } => Err(io::Error::other("No current receipt for this run")),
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
                let reply = launcher.dispatch(request);
                let _ = pipe::write(&mut stream, &reply).await;
            }
        }
        [command, pid, id] if matches!(command.as_str(), "start" | "status") => {
            let pid = pid.parse().map_err(io::Error::other)?;
            let id = id.parse().map_err(io::Error::other)?;
            let request = if command == "start" {
                Request::Start { id }
            } else {
                Request::Status { id }
            };
            let reply: Reply = pipe::call(&endpoint, pid, &request).await?;
            println!("{}", serde_json::to_string(&reply)?);
            if let Some(error) = reply.error {
                return Err(io::Error::other(error));
            }
            Ok(())
        }
        _ => Err(io::Error::other(
            "Use serve, start LAUNCHER_PID RUN, or status LAUNCHER_PID RUN",
        )),
    }
}
