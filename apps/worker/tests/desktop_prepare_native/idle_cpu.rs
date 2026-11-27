//! Paired GUI measurements under exact independent Jobs. No network or updater.
use super::*;
use std::{os::windows::process::CommandExt, process::Command, thread};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Image {
    path: PathBuf,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct IdleGate {
    root: PathBuf,
    powershell: PathBuf,
    window_probe: PathBuf,
    worker: Image,
    baseline: Image,
    candidate: Image,
}

fn copy_image(image: &Image, destination: &Path) {
    winbridge_platform::require_safe_path(&image.path).unwrap();
    winbridge_platform::require_local_disk(&image.path).unwrap();
    let data = fs::read(&image.path).unwrap();
    assert_eq!(winbridge_update::sha256(&data), image.sha256);
    use std::io::Write;
    fs::File::create_new(destination)
        .unwrap()
        .write_all(&data)
        .unwrap();
}

struct Owned {
    process: ManagedChild,
    job: String,
    output: [thread::JoinHandle<Vec<u8>>; 2],
}

fn start(at: &Path, executable: &Path, arguments: Vec<String>, role: &str) -> Owned {
    let name = format!("WinBridge-desktop-idle-{}", uuid::Uuid::new_v4());
    let (mut process, out, err) = ManagedChild::prepare_atomic_executable(
        &ResolvedCommand {
            executable: executable.to_str().unwrap().into(),
            arguments,
            working_directory: at.to_str().unwrap().into(),
            timeout_ms: 180_000,
        },
        Some(&name),
        None,
    )
    .unwrap();
    write(
        &at.join(format!("{role}-process.json")),
        &json!({"pid":process.id(),"job":name,"identity":process.identity()}),
    );
    let output = [capture(out), capture(err)];
    process.resume().unwrap();
    Owned {
        process,
        job: name,
        output,
    }
}

fn stop(owned: Owned, at: &Path, role: &str) {
    let Owned {
        mut process,
        job,
        output,
    } = owned;
    let stop = process.terminate_tree();
    let until = Instant::now() + Duration::from_secs(5);
    let mut confirmed = false;
    while Instant::now() < until {
        if process.try_wait().is_ok_and(|s| s.is_some())
            && process.tree_is_empty().is_ok_and(|empty| empty)
        {
            confirmed = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    write(
        &at.join(format!("{role}-cleanup.json")),
        &json!({"confirmed":confirmed,"job":job,"stopError":stop.err().map(|e|e.to_string())}),
    );
    if !confirmed {
        process.close_unconfirmed();
        panic!("Original {role} Job cleanup unconfirmed; preserve this run");
    }
    for (reader, stream) in output.into_iter().zip(["stdout", "stderr"]) {
        fs::write(
            at.join(format!("{role}-{stream}.log")),
            reader.join().unwrap(),
        )
        .unwrap();
    }
}

fn run_owned<T>(
    mut owned: Owned,
    at: &Path,
    role: &str,
    sample: impl FnOnce(&mut ManagedChild) -> T,
) -> T {
    use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
    let result = catch_unwind(AssertUnwindSafe(|| sample(&mut owned.process)));
    stop(owned, at, role);
    result.unwrap_or_else(|error| resume_unwind(error))
}

fn window(gate: &IdleGate, pid: u32, action: &str) -> serde_json::Value {
    let output = Command::new(&gate.powershell)
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-NonInteractive", "-File"])
        .arg(&gate.window_probe)
        .arg(pid.to_string())
        .arg(action)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Window {action}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn wait_ready(process: &mut ManagedChild, log: &Path) {
    let until = Instant::now() + Duration::from_secs(45);
    loop {
        assert!(
            process.try_wait().unwrap().is_none(),
            "Desktop exited before readiness"
        );
        let rows: Vec<serde_json::Value> = fs::read_to_string(log)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|row| row["pid"] == process.id())
            .collect();
        if rows.iter().any(|row| row["event"] == "ui.heartbeat")
            && rows.iter().any(|row| {
                row["event"] == "native.background.tray"
                    && row["details"]["mainVisible"] == false
                    && row["details"]["pendingCount"] == 0
            })
        {
            return;
        }
        assert!(
            Instant::now() < until,
            "Desktop tray or renderer did not become ready"
        );
        thread::sleep(Duration::from_millis(100));
    }
}

fn measure(
    gate: &IdleGate,
    desktop: &mut ManagedChild,
    worker: &mut ManagedChild,
    mode: &str,
) -> serde_json::Value {
    // Read-only census outside the timed interval. A console host may belong
    // to the worker Job: include its CPU instead of assuming exactly one PID.
    let census = Command::new(&gate.powershell)
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(format!("@(Get-CimInstance Win32_Process -Filter 'ProcessId={} OR ParentProcessId={}' | Select-Object ProcessId,ParentProcessId,Name,ExecutablePath) | ConvertTo-Json -Compress", worker.id(), worker.id()))
        .output().unwrap();
    assert!(census.status.success(), "Worker census failed");
    let worker_census: serde_json::Value = serde_json::from_slice(&census.stdout).unwrap();
    let before_window = window(gate, desktop.id(), mode);
    let (dk, du, da, dt) = desktop.tree_cpu_ticks().unwrap();
    let (wk, wu, wa, wt) = worker.tree_cpu_ticks().unwrap();
    let sample_start_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let start = Instant::now();
    thread::sleep(Duration::from_secs(22));
    let (dck, dcu, dca, dct) = desktop.tree_cpu_ticks().unwrap();
    let (wck, wcu, wca, wct) = worker.tree_cpu_ticks().unwrap();
    let wall_ms = start.elapsed().as_millis();
    let sample_end_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let after_window = window(gate, desktop.id(), mode);
    let worker_exit = worker.try_wait().unwrap().map(|status| status.to_string());
    // Preserve the measured boundary even when a membership assertion fails.
    // Counts include descendants and must not be inferred from a generic panic.
    write(
        &gate
            .root
            .join(format!("sample-{}-{mode}.json", desktop.id())),
        &json!({"mode":mode,"wallMs":wall_ms,"startedAtMs":sample_start_at_ms,"finishedAtMs":sample_end_at_ms,"desktop":desktop.identity(),
            "worker":worker.identity(),"workerExit":worker_exit,"workerCensus":worker_census,"beforeWindow":before_window,"afterWindow":after_window,
            "desktopBefore":{"active":da,"total":dt},"desktopAfter":{"active":dca,"total":dct},
            "workerBefore":{"active":wa,"total":wt},"workerAfter":{"active":wca,"total":wct},
            "desktopKernelTicks":dck.checked_sub(dk),"desktopUserTicks":dcu.checked_sub(du),
            "workerKernelTicks":wck.checked_sub(wk),"workerUserTicks":wcu.checked_sub(wu)}),
    );
    assert!(desktop.try_wait().unwrap().is_none());
    assert!(
        da > 1 && da == dca && dt == dct,
        "Desktop/WebView process set changed: active {da}->{dca}, total {dt}->{dct}"
    );
    assert!(
        worker_exit.is_none() && wa > 0 && wa == wca && wt == wct,
        "Isolated worker process set changed: active {wa}->{wca}, total {wt}->{wct}"
    );
    json!({"mode":mode,"wallMs":wall_ms,"startedAtMs":sample_start_at_ms,"finishedAtMs":sample_end_at_ms,"desktopProcesses":da,"workerProcesses":wa,"workerTotalProcesses":wt,"workerExit":worker_exit,"beforeWindow":before_window,"afterWindow":after_window,
      "desktopKernelTicks":dck.checked_sub(dk).unwrap(),"desktopUserTicks":dcu.checked_sub(du).unwrap(),
      "workerKernelTicks":wck.checked_sub(wk).unwrap(),"workerUserTicks":wcu.checked_sub(wu).unwrap()})
}

#[test]
#[ignore = "Explicit isolated Desktop CPU benchmark, no installed runtime/network"]
fn desktop_idle_cpu_pair() {
    let input = PathBuf::from(
        std::env::var_os("WINBRIDGE_DESKTOP_IDLE_INPUT").expect("Explicit CPU benchmark input"),
    );
    let gate: IdleGate = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    assert_eq!(gate.root.file_name().unwrap(), "desktop-idle-case");
    for path in [&gate.root, &gate.window_probe, &gate.powershell] {
        winbridge_platform::require_safe_path(path).unwrap();
        winbridge_platform::require_local_disk(path).unwrap();
    }
    fs::create_dir(&gate.root).unwrap();
    let project = gate.root.join("project");
    fs::create_dir(&project).unwrap();
    let worker_config = gate.root.join("winbridge-worker.local.json");
    let worker_exe = gate.root.join("winbridge-worker.exe");
    copy_image(&gate.worker, &worker_exe);
    write(
        &worker_config,
        &json!({"schemaVersion":1,"instanceId":format!("desktop-idle-{}",uuid::Uuid::new_v4()),
        "nodeId":"desktop-idle","stateDirectory":gate.root.join("state"),"worker":{"keepRunningOnUiExit":true},
        "projects":[{"id":"fixture","workspaceRoot":project,"allowDirectCommands":false,"maxConcurrentMutations":1,"recipes":[]}]}),
    );
    let worker = start(
        &gate.root,
        &worker_exe,
        vec![
            "--config".into(),
            worker_config.to_str().unwrap().into(),
            "serve".into(),
        ],
        "worker",
    );
    let trials = run_owned(worker, &gate.root, "worker", |worker| {
        [("baseline", &gate.baseline), ("candidate", &gate.candidate)]
            .map(|(name, image)| trial(&gate, worker, &worker_config, name, image))
    });
    fs::remove_file(worker_exe).unwrap();
    write(
        &gate.root.join("desktop-idle.json"),
        &json!({"schemaVersion":1,"kind":"desktop_idle_cpu_pair","passed":true,
                  "workerSha256":gate.worker.sha256,"workerJobEmpty":true,"trials":trials}),
    );
}

fn trial(
    gate: &IdleGate,
    worker: &mut ManagedChild,
    worker_config: &Path,
    name: &str,
    image: &Image,
) -> serde_json::Value {
    let runtime = gate.root.join(name);
    fs::create_dir(&runtime).unwrap();
    let desktop_exe = runtime.join("winbridge-desktop.exe");
    copy_image(image, &desktop_exe);
    write(
        &runtime.join("winbridge-desktop.local.json"),
        &json!({"schemaVersion":1,
            "workerConfigPath":worker_config,"reportDirectory":runtime.join("diagnostics")}),
    );
    // CreateProcess inherits this fixture process's environment. Keep each
    // WebView2 profile in its own owned runtime, even with a working UI open.
    let profile = runtime.join("webview2");
    let previous_profile = std::env::var_os("WEBVIEW2_USER_DATA_FOLDER");
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &profile);
    let desktop = start(
        &runtime,
        &desktop_exe,
        vec!["--background".into()],
        "desktop",
    );
    if let Some(previous) = previous_profile {
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", previous);
    } else {
        std::env::remove_var("WEBVIEW2_USER_DATA_FOLDER");
    }
    let samples = run_owned(desktop, &runtime, "desktop", |desktop| {
        wait_ready(desktop, &runtime.join("logs/desktop.jsonl"));
        assert!(profile.is_dir(), "Owned WebView2 profile was not created");
        thread::sleep(Duration::from_secs(3));
        let hidden = measure(gate, desktop, worker, "hidden");
        window(gate, desktop.id(), "reveal");
        thread::sleep(Duration::from_secs(3));
        [hidden, measure(gate, desktop, worker, "visible")]
    });
    fs::remove_file(desktop_exe).unwrap();
    if let Err(error) = fs::remove_dir_all(&profile) {
        eprintln!("Owned profile retained after Job cleanup: {error}");
    }
    json!({"variant":name,"sha256":image.sha256,"samples":samples,"ownedJobEmpty":true})
}
