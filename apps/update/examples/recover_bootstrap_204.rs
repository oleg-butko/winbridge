//! One-off, fixed-installation maintenance for root9038. Never installed as a
//! worker/updater and never exposed through worker RPC. --inspect is read-only.
#[cfg(not(windows))]
fn main() {
    eprintln!("This maintenance tool requires Windows; nothing changed");
    std::process::exit(1);
}

#[cfg(windows)]
fn main() {
    // Match the updater CLI: validated historical graphs can exceed the
    // Windows executable's small default main-thread stack.
    let result = std::thread::Builder::new()
        .name("bootstrap-recovery-204".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(native::run)
        .map_err(|error| error.to_string())
        .and_then(|thread| {
            thread
                .join()
                .map_err(|_| "Recovery command panicked; inspect the same attempt".to_string())?
        });
    if let Err(error) = result {
        eprintln!("Recovery stopped: {error}; preserve archive and observe the same root");
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod native {
    use std::{
        fs::{self, File, OpenOptions},
        io::{Read, Write},
        os::windows::{fs::OpenOptionsExt, process::CommandExt},
        path::Path,
        process::{Command, Stdio},
    };
    use winbridge_platform::{
        desktop_launch_gate::DesktopLaunchGate,
        process_identity::{observe_activation_job, ProcessObservation},
    };
    use winbridge_protocol::update::{SupervisorPhase, UpdatePhase};
    use winbridge_update::{
        bootstrap::BootstrapConfigPins, installed_set::pin_installed_set, journal::UpdateJournal,
        shutdown::ShutdownStatePins,
    };

    const ROOT: &str = r"K:\_proj-26\winbridge";
    const UPDATE: &str = "9038f0f0-4134-4e7d-8592-ae0c4e7dccbd";
    const INSTALLATION: &str = "ba610a3a-a384-42cb-913e-e5aac3a7f16c";
    const SCOPE: &str = "2e9ea5f8c20b6a988f76968fb850bf323e390d7fd2800b10a7a2526177bf61f2";
    const SOURCE: &str = "b48f16e11cd2f1f05131c39d6927477790525bca";
    type Result<T> = std::result::Result<T, String>;
    fn err(error: impl std::fmt::Display) -> String {
        error.to_string()
    }
    fn require(value: bool, message: &str) -> Result<()> {
        if value {
            Ok(())
        } else {
            Err(message.into())
        }
    }
    fn digest(path: &Path) -> Result<String> {
        let mut file = File::open(path).map_err(err)?;
        hash(&mut file)
    }
    fn hash(file: &mut File) -> Result<String> {
        use sha2::{Digest, Sha256};
        let mut digest = Sha256::new();
        let mut buffer = [0; 65536];
        loop {
            let length = file.read(&mut buffer).map_err(err)?;
            if length == 0 {
                break;
            }
            digest.update(&buffer[..length]);
        }
        Ok(format!("{:x}", digest.finalize()))
    }
    fn empty(job: &str, host: &str) -> Result<()> {
        match observe_activation_job(job, host) {
            ProcessObservation::Empty(_) => Ok(()),
            value => Err(format!("Original Job is not confirmed empty: {value:?}")),
        }
    }
    fn write_new(path: &Path, value: &impl serde::Serialize) -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(err)?;
        file.write_all(&serde_json::to_vec(value).map_err(err)?)
            .map_err(err)?;
        file.sync_all().map_err(err)
    }
    fn spawn_with_log_files(
        command: &mut Command,
        archive: &Path,
    ) -> std::io::Result<std::process::Child> {
        let stdout = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(archive.join("worker-stdout.log"))?;
        let stderr = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(archive.join("worker-stderr.log"))?;
        command
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(stderr)
            .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
            .spawn()
    }
    // Holding write access with no sharing prevents image mapping/creation.
    // Identity binds this to the original file, without reopening an old PID.
    pub(super) fn exclusive_image(path: &Path, identity: &str, sha: &str) -> Result<File> {
        winbridge_platform::require_safe_path(path).map_err(err)?;
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(path)
            .map_err(err)?;
        winbridge_platform::require_single_link_handle(&file).map_err(err)?;
        require(
            winbridge_platform::file_identity(&file).map_err(err)? == identity,
            "Original image file identity changed",
        )?;
        require(hash(&mut file)? == sha, "Original image bytes changed")?;
        Ok(file)
    }
    pub(super) fn run() -> Result<()> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let (archive, starting) = match args.as_slice() {
            [inspect] if inspect == "--inspect" => (None, false),
            [apply, archive] if apply == "--retire" || apply == "--start" => {
                (Some(Path::new(archive)), apply == "--start")
            }
            _ => return Err("Use --inspect, --retire ARCHIVE or --start ARCHIVE".into()),
        };
        let runtime = Path::new(ROOT).join("runtime");
        let config_path = runtime.join("winbridge-update.local.json");
        let config = winbridge_update::load_config(&config_path)?;
        require(
            config.installation.is_some()
                && config.runtime_directory.canonicalize().map_err(err)?
                    == runtime.canonicalize().map_err(err)?,
            "Different installed runtime/policy",
        )?;
        require(
            winbridge_update::installation_scope(&config)? == SCOPE,
            "Installation scope changed",
        )?;
        let worker = winbridge_core::config::WorkerConfig::load(&config.worker_config_path)?;
        require(
            worker.instance_id == "local-development" && worker.node_id == "windows-host",
            "Different production worker",
        )?;
        let directory = runtime.join("update-state");
        let (info, root) = UpdateJournal::read_snapshot(&directory, Some(UPDATE)).map_err(err)?;
        let root = root.ok_or("Original update missing")?;
        let supervisor = UpdateJournal::inspect_supervisor(&directory, UPDATE).map_err(err)?;
        let reservation = UpdateJournal::inspect_bootstrap(&directory, UPDATE)
            .map_err(err)?
            .ok_or("Original reservation missing")?;
        require(
            info.installation_id == INSTALLATION && info.scope_sha256 == SCOPE,
            "Different updater installation",
        )?;
        let installed = pin_installed_set(&runtime, INSTALLATION, SCOPE)?;
        let artifact = installed
            .observation()
            .manifest
            .artifacts
            .iter()
            .find(|file| file.name == "winbridge-worker.exe")
            .ok_or("Worker image missing")?;
        require(
            artifact.descriptor.build.source_commit.as_deref() == Some(SOURCE)
                && artifact.descriptor.build.build_id == root.request.expected.worker_build_id
                && artifact.descriptor.build.source_manifest_sha256.as_ref()
                    == Some(&root.request.expected.baseline_manifest_sha256),
            "Installed baseline differs from the original worker",
        )?;
        let pins = BootstrapConfigPins::acquire(
            &config_path,
            &supervisor.spec.config_sha256,
            &config.worker_config_path,
            &root.request.expected.worker_config_sha256,
        )?;
        if archive.is_none() {
            println!(
                "{}",
                serde_json::json!({"readOnly":true,"updateId":UPDATE,"phase":root.phase,"revision":root.revision,
                "supervisorPhase":supervisor.phase,"currentEpoch":info.owner_epoch,"parentEpoch":supervisor.spec.parent_epoch,
                "sourceCommit":SOURCE,"activeUpdateId":info.active_update_id,
                "desktopAbsent":directory.join("desktop-launch.lock").is_file() && DesktopLaunchGate::try_acquire(&directory).is_ok(),
                "executionDomainEmpty":matches!(winbridge_platform::execution_domain::observe_domain(&reservation.intent.excluded_domain), ProcessObservation::Empty(_))})
            );
            return Ok(());
        }
        if !starting {
            require(
                root.phase == UpdatePhase::Requested
                    && root.revision == 0
                    && supervisor.phase == SupervisorPhase::Intent
                    && supervisor.revision == 0
                    && supervisor.process.is_none()
                    && info.owner_epoch == supervisor.spec.parent_epoch,
                "Original Requested0/Intent0/owner changed; no owner acquired",
            )?;
        } else {
            require(
                root.phase == UpdatePhase::FailedBeforeCutover
                    && root.revision == 1
                    && supervisor.phase == SupervisorPhase::Stopped
                    && supervisor.revision == 1
                    && info.active_update_id.is_none(),
                "Offline retirement is not confirmed; no cold start",
            )?;
        }
        let archive = archive.unwrap();
        let archives = Path::new(ROOT).join(".winbridge/updater/archives");
        winbridge_platform::require_safe_path(archive).map_err(err)?;
        let archive = archive.canonicalize().map_err(err)?;
        require(
            archive.parent() == Some(archives.canonicalize().map_err(err)?.as_path()),
            "Archive must be a direct child of the installation archives directory",
        )?;
        let archive_pin =
            winbridge_platform::source_files::PinnedDirectory::acquire(&archive, None)
                .map_err(err)?;
        let metadata: serde_json::Value =
            serde_json::from_slice(&fs::read(archive.join("archive-ready.json")).map_err(err)?)
                .map_err(err)?;
        require(
            metadata["updateId"] == UPDATE
                && metadata["installationId"] == INSTALLATION
                && metadata["scopeSha256"] == SCOPE,
            "Different backup scope",
        )?;
        for (name, field) in [
            ("worker.sqlite", "workerBackupSha256"),
            ("updates.sqlite", "updaterBackupSha256"),
        ] {
            let backup = archive.join(name);
            require(
                metadata[field].as_str() == Some(digest(&backup)?.as_str()),
                "Consistent backup bytes changed",
            )?;
            let database = rusqlite::Connection::open_with_flags(
                &backup,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .map_err(err)?;
            let check: String = database
                .query_row("PRAGMA quick_check", [], |row| row.get(0))
                .map_err(err)?;
            require(check == "ok", "Consistent backup integrity check failed")?;
        }
        let desktop = DesktopLaunchGate::try_acquire(&directory)
            .map_err(|e| format!("Save/Exit Desktop first: {e}"))?;
        let state = ShutdownStatePins::capture(&worker.state_directory)
            .and_then(ShutdownStatePins::try_lock)
            .map_err(err)?;
        let database = rusqlite::Connection::open_with_flags(
            worker.state_directory.join("journal.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(err)?;
        let incarnation: String = database
            .query_row(
                "SELECT incarnation FROM journal_authority WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .map_err(err)?;
        require(
            incarnation == reservation.intent.previous.context.journal_incarnation,
            "Worker journal incarnation differs from the original bootstrap",
        )?;
        drop(database);
        let previous =
            UpdateJournal::inspect_supervisor(&directory, &reservation.intent.previous.update_id)
                .map_err(err)?;
        let _keeper_image = exclusive_image(
            Path::new(&previous.spec.image_path),
            &previous.spec.image_identity,
            &previous.spec.image_sha256,
        )?;
        let _candidate_image = exclusive_image(
            Path::new(&supervisor.spec.image_path),
            &supervisor.spec.image_identity,
            &supervisor.spec.image_sha256,
        )?;
        let physical = || -> Result<()> {
            pins.require_current()?;
            installed.revalidate_held_images()?;
            state.revalidate().map_err(err)?;
            desktop.revalidate().map_err(err)?;
            archive_pin.revalidate().map_err(err)?;
            empty(
                &reservation.intent.previous.job_name,
                &reservation.intent.previous.worker.host_id,
            )?;
            match winbridge_platform::execution_domain::observe_domain(
                &reservation.intent.excluded_domain,
            ) {
                ProcessObservation::Empty(_) => Ok(()),
                value => Err(format!("Original execution domain is not empty: {value:?}")),
            }
        };
        physical()?;
        winbridge_update::verify_source(
            &config.source_directory,
            &root.request.expected.baseline_manifest_sha256,
        )?;
        if starting {
            let own = winbridge_platform::infrastructure::stamp(std::process::id()).map_err(err)?;
            require(
                winbridge_platform::infrastructure::job_observation(&own).map_err(err)?
                    == Some(false),
                "Cold production start requires this reviewed helper outside Windows Jobs",
            )?;
            // Release only the offline worker lock. The child's ordinary
            // startup independently reconciles its original completed guard.
            drop(state);
            write_new(
                &archive.join("cold-start-intent.json"),
                &serde_json::json!({"updateId":UPDATE,"sourceCommit":SOURCE,"automaticReplay":false}),
            )?;
            // Regular file handles belong to the child, with no parent pipes.
            let child = spawn_with_log_files(
                Command::new(runtime.join("winbridge-worker.exe"))
                    .arg("--config")
                    .arg(&config.worker_config_path)
                    .arg("serve")
                    .current_dir(&runtime),
                &archive,
            )
            .map_err(|error| format!("Cold start unconfirmed; do not repeat: {error}"))?;
            write_new(
                &archive.join("cold-created-pid.json"),
                &serde_json::json!({"processId":child.id(),"identityConfirmed":false}),
            )
            .map_err(|error| {
                format!(
                    "Worker PID {} created; preserve logs, do not repeat: {error}",
                    child.id()
                )
            })?;
            let process = winbridge_platform::infrastructure::stamp(child.id()).map_err(err)?;
            require(
                winbridge_platform::infrastructure::job_observation(&process).map_err(err)?
                    == Some(false),
                "Created worker Job scope unconfirmed; inspect the same child",
            )?;
            write_new(&archive.join("cold-created-process.json"), &process)?;
            println!(
                "{}",
                serde_json::json!({"kind":"cold_start_accepted","process":process,"updateId":UPDATE,"sourceCommit":SOURCE,"connectedConfirmed":false})
            );
            return Ok(());
        }
        require(
            !archive.join("recovery-write-intent.json").exists(),
            "Native recovery was already issued; inspect the same root",
        )?;
        let mut intent = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(archive.join("recovery-write-intent.json"))
            .map_err(err)?;
        intent.write_all(serde_json::to_string(&serde_json::json!({"updateId":UPDATE,"expectedEpoch":info.owner_epoch,"automaticReplay":false})) .map_err(err)?.as_bytes()).map_err(err)?;
        intent.sync_all().map_err(err)?;
        let mut journal = UpdateJournal::open(&directory, SCOPE).map_err(err)?;
        let authority = journal.acquire_owner().map_err(err)?;
        let retired = journal
            .retire_bootstrap_after_offline_cleanup(&authority, &root, &supervisor, physical)
            .map_err(err)?;
        println!(
            "{}",
            serde_json::json!({"kind":"offline_bootstrap_retired","update":retired,"supervisor":journal.supervisor(UPDATE).map_err(err)?,"workerJournalWritten":false,"runtimeFilesChanged":false})
        );
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::{
            process::{Child, Command, Stdio},
            time::{Duration, Instant},
        };

        struct OwnedChild(Child);
        impl Drop for OwnedChild {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        #[test]
        #[ignore = "Child of the explicit exclusive-image native test only"]
        fn dormant_child() {
            std::thread::sleep(Duration::from_secs(60));
        }
        #[test]
        #[ignore = "Child of the explicit file-output native test only"]
        fn output_child() {
            let gate = std::env::var_os("WINBRIDGE_RECOVERY_OUTPUT_TEST_GATE").unwrap();
            let until = Instant::now() + Duration::from_secs(10);
            while !Path::new(&gate).exists() {
                assert!(
                    Instant::now() < until,
                    "Parent output test did not release its child"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            std::io::stdout()
                .write_all(b"stdout survives parent handle drop\n")
                .unwrap();
            std::io::stderr()
                .write_all(b"stderr survives parent handle drop\n")
                .unwrap();
            fs::write(
                std::env::var_os("WINBRIDGE_RECOVERY_OUTPUT_TEST_MARKER").unwrap(),
                b"done",
            )
            .unwrap();
        }
        #[test]
        fn child_file_output_survives_dropped_parent_stream_handles() {
            let directory = tempfile::tempdir().unwrap();
            let marker = directory.path().join("child-done");
            let gate = directory.path().join("parent-streams-dropped");
            let image = directory.path().join("owned-file-output-child.exe");
            fs::copy(std::env::current_exe().unwrap(), &image).unwrap();
            let child = spawn_with_log_files(
                Command::new(&image)
                    .args([
                        "--ignored",
                        "--nocapture",
                        "--exact",
                        "native::tests::output_child",
                    ])
                    .env("WINBRIDGE_RECOVERY_OUTPUT_TEST_MARKER", &marker)
                    .env("WINBRIDGE_RECOVERY_OUTPUT_TEST_GATE", &gate),
                directory.path(),
            )
            .unwrap();
            let identity = winbridge_platform::infrastructure::stamp(child.id()).unwrap();
            let pin = winbridge_platform::infrastructure::PinnedProcess::live(&identity).unwrap();
            drop(child);
            fs::write(&gate, b"released").unwrap();
            pin.wait_for_exit().unwrap();
            assert!(marker.exists());
            assert!(
                fs::read_to_string(directory.path().join("worker-stdout.log"))
                    .unwrap()
                    .contains("stdout survives")
            );
            assert!(
                fs::read_to_string(directory.path().join("worker-stderr.log"))
                    .unwrap()
                    .contains("stderr survives")
            );
        }
        #[test]
        fn exclusive_image_blocks_execution_and_refuses_a_running_image() {
            let directory = tempfile::tempdir().unwrap();
            let image = directory.path().join("owned-local-only-child.exe");
            fs::copy(std::env::current_exe().unwrap(), &image).unwrap();
            let identity = winbridge_platform::file_identity(&File::open(&image).unwrap()).unwrap();
            let sha = digest(&image).unwrap();
            let mut child = OwnedChild(
                Command::new(&image)
                    .args(["--ignored", "--exact", "native::tests::dormant_child"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap(),
            );
            assert!(
                exclusive_image(&image, &identity, &sha).is_err(),
                "A running image cannot be exclusively pinned for cleanup"
            );
            child.0.kill().unwrap();
            child.0.wait().unwrap();
            let until = Instant::now() + Duration::from_secs(10);
            let held = loop {
                match exclusive_image(&image, &identity, &sha) {
                    Ok(held) => break held,
                    Err(error) if Instant::now() >= until => {
                        panic!("Exited image not released: {error}")
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(20)),
                }
            };
            if let Ok(unexpected) = Command::new(&image)
                .arg("--list")
                .stdout(Stdio::null())
                .spawn()
            {
                drop(OwnedChild(unexpected));
                panic!("An exclusive image pin must prevent a new process mapping");
            }
            drop(held);
            assert!(Command::new(&image)
                .arg("--list")
                .stdout(Stdio::null())
                .status()
                .unwrap()
                .success());
        }
    }
}
