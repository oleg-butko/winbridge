//! The next helper is built before any bounded keeper startup grant. Its
//! compiler/cache owners survive observation failures until this SAME Job exits.
use super::*;
use std::io::{Read, Write};
use winbridge_platform::{ManagedChild, OutputReader};
use winbridge_update::{bootstrap::FreshUpdater, build_cache::*};

fn literal(path: &Path) -> Result<String> {
    let text = path.to_str().ok_or("Build paths must be UTF-8")?;
    let text = text.strip_prefix(r"\\?\").unwrap_or(text);
    Ok(format!("'{}'", text.replace('\'', "''")))
}
fn capture(reader: OutputReader, path: PathBuf) -> Result<std::thread::JoinHandle<Result<()>>> {
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    Ok(std::thread::spawn(move || {
        let mut reader = reader;
        let mut buffer = [0; 16 * 1024];
        let mut retained = 0;
        let mut failure = None;
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    let keep = n.min((16 * 1024 * 1024usize).saturating_sub(retained));
                    if failure.is_none() {
                        if let Err(e) = output.write_all(&buffer[..keep]) {
                            failure = Some(e.to_string());
                        }
                    }
                    retained += keep;
                }
                Err(e) => {
                    failure = Some(e.to_string());
                    break;
                }
            }
        }
        output.sync_all().map_err(|e| e.to_string())?;
        failure.map_or(Ok(()), Err)
    }))
}
pub(super) fn prepare(
    worker: Arc<Worker>,
    reg: Arc<Registration>,
    cfg: winbridge_update::UpdateConfig,
    update: ManagedUpdate,
    directory: PathBuf,
) -> Result<FreshUpdater> {
    worker.require_control_current(&reg)?;
    let policy = cfg
        .installation
        .as_ref()
        .ok_or("Explicit installation policy missing")?;
    let packages = cfg
        .source_packages_directory
        .as_ref()
        .ok_or("Source packages directory missing")?;
    let archive = packages.join(&update.request.source.archive_name);
    let work = directory.join("tmp-fresh-updater");
    let staged = winbridge_update::archive::stage_archive(&archive, &update.request.source, &work)?;
    write_new(&directory.join("helper-source.json"), &staged)?;
    let source = work.join("source");
    let layout = initialize_runtime_compiler_cache(&policy.compiler_cache_directory)?;
    let _lease = RuntimeCompilerLease::acquire(&policy.compiler_cache_directory)?;
    let mirror = _lease.mirror(&source, &update.request.source.manifest_sha256)?;
    let available =
        fs2::available_space(&policy.compiler_cache_directory).map_err(|e| e.to_string())?;
    if available < 6 * 1024 * 1024 * 1024 {
        return Err(format!(
            "Fresh helper build requires 6 GiB free; available={available}; no cache deleted"
        ));
    }
    let build = cfg.build.as_ref().ok_or("Build policy missing")?;
    let script = directory.join("build-fresh-updater.ps1");
    let body = format!(
        "$ErrorActionPreference='Stop'\n$PSNativeCommandUseErrorActionPreference=$false\n$env:CARGO_INCREMENTAL='0'\n$env:WINBRIDGE_BUILD_WORKSPACE={}\n$env:PATH=(Split-Path {} -Parent)+';'+$env:PATH\n& {} build -p winbridge-update --bin winbridge-update --features bundled-sqlite --locked --offline --target-dir {}\nexit $LASTEXITCODE\n",
        literal(&mirror.source)?, literal(&policy.cargo_executable)?, literal(&policy.cargo_executable)?, literal(&layout.workspace_target)?);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&script)
        .map_err(|e| e.to_string())?;
    file.write_all(body.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    drop(file);
    use std::os::windows::fs::OpenOptionsExt;
    let _script = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&script)
        .map_err(|e| e.to_string())?;
    winbridge_platform::require_single_link_handle(&_script).map_err(|e| e.to_string())?;
    let plain = |path: &Path| -> Result<String> {
        let text = path.to_str().ok_or("Build path must be UTF-8")?;
        Ok(text.strip_prefix(r"\\?\").unwrap_or(text).into())
    };
    let command = winbridge_protocol::ResolvedCommand {
        executable: plain(&build.powershell_executable)?,
        arguments: vec![
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-File".into(),
            plain(&script)?,
        ],
        working_directory: mirror.source.to_string_lossy().into(),
        timeout_ms: build.timeout_ms,
    };
    let job = format!("WinBridge-managed-helper-{}", uuid::Uuid::new_v4());
    let digest =
        winbridge_update::sha256(&serde_json::to_vec(&command).map_err(|e| e.to_string())?);
    write_new(
        &directory.join("helper-start.json"),
        &serde_json::json!({
            "source":update.request.source,"command":command,"commandSha256":digest,
            "jobName":job,"availableBytesBefore":available,"compilerSourceMirror":mirror,
            "runtimeApplied":false,"coordinatorCreated":false
        }),
    )?;
    worker.require_control_current(&reg)?;
    let prepared = {
        let domain = worker
            .execution_domain
            .lock()
            .map_err(|_| "Execution domain lock poisoned")?;
        ManagedChild::prepare_atomic_executable(&command, Some(&job), domain.as_ref())
    };
    let (mut child, stdout, stderr) = prepared.map_err(|e| e.to_string())?;
    let identity = child.identity().cloned();
    let readers = (
        capture(stdout, directory.join("helper-stdout.log")),
        capture(stderr, directory.join("helper-stderr.log")),
    );
    // From creation onward do not return/drop the original owner on an error.
    let mut failure = write_new(
        &directory.join("helper-spawned.json"),
        &serde_json::json!({
            "commandSha256":digest,"identity":identity
        }),
    )
    .err();
    if identity.is_none() {
        failure = Some("Original compiler Job identity missing".into());
    }
    let readers_created = readers.0.is_ok() && readers.1.is_ok();
    if !readers_created {
        failure = Some("Compiler output capture unavailable".into());
    }
    if failure.is_none() {
        failure = child.resume().err().map(|e| e.to_string());
    }
    let started = Instant::now();
    let mut progress = Instant::now();
    let mut terminated = false;
    let mut status = None;
    loop {
        match child.try_wait() {
            Ok(Some(exit)) => status = Some(exit),
            Ok(None) => {}
            Err(e) => {
                if failure.is_none() {
                    failure = Some(e.to_string());
                }
            }
        }
        match child.tree_is_empty() {
            Ok(true) if status.is_some() => break,
            Ok(_) => {}
            Err(e) => {
                if failure.is_none() {
                    failure = Some(e.to_string());
                }
            }
        }
        if started.elapsed() >= Duration::from_millis(command.timeout_ms) && failure.is_none() {
            failure =
                Some("Fresh helper build deadline expired; observing original Job cleanup".into());
        }
        if failure.is_some() && !terminated {
            terminated = true;
            if let Err(e) = child.terminate_tree() {
                eprintln!("Original helper termination unconfirmed: {e}");
            }
        }
        if progress.elapsed() >= Duration::from_secs(5) {
            eprintln!(
                "WinBridge helper build {}",
                serde_json::json!({"job":job,"elapsedMs":started.elapsed().as_millis(),"rootExited":status.is_some(),"error":failure,"automaticReplay":false})
            );
            progress = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    for reader in [readers.0, readers.1] {
        match reader {
            Ok(reader) => {
                if let Err(e) = reader
                    .join()
                    .unwrap_or_else(|_| Err("Compiler output reader failed".into()))
                {
                    failure = Some(e);
                }
            }
            Err(e) => failure = Some(e),
        }
    }
    let status = status.ok_or("Original compiler exit was not observed")?;
    write_new(
        &directory.join("helper-cleanup.json"),
        &serde_json::json!({
            "commandSha256":digest,"identity":identity,"processExited":true,"jobEmpty":true,
            "readersJoined":readers_created,"exitCode":status.code(),"terminationAttempted":terminated,"error":failure,
            "elapsedMs":started.elapsed().as_millis(),"availableBytesAfter":fs2::available_space(&policy.compiler_cache_directory).ok()
        }),
    )?;
    if !status.success() || failure.is_some() || terminated {
        return Err(format!(
            "Fresh helper build failed: {failure:?}; exit={:?}; see {}",
            status.code(),
            directory.display()
        ));
    }
    worker.require_control_current(&reg)?;
    winbridge_update::verify_source(&source, &update.request.source.manifest_sha256)?;
    winbridge_update::verify_source(&mirror.source, &update.request.source.manifest_sha256)?;
    let image = work.join("winbridge-update.exe");
    if image.try_exists().map_err(|e| e.to_string())? {
        return Err("Fresh helper destination exists; preserved".into());
    }
    let cached = layout.workspace_target.join("debug/winbridge-update.exe");
    winbridge_platform::require_safe_path(&cached).map_err(|e| e.to_string())?;
    let mut cached = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(cached)
        .map_err(|e| e.to_string())?;
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&image)
        .map_err(|e| e.to_string())?;
    std::io::copy(&mut cached, &mut output)
        .and_then(|_| output.sync_all())
        .map_err(|e| e.to_string())?;
    drop(output);
    FreshUpdater::from_managed_build(&directory, &image, &update.request.source)
}
