// Installed-update canary: distinct source generation, unchanged fixture behavior.
//! Explicit test executable; writes only into its chosen fixture working directory.
use std::{
    fs::OpenOptions,
    io::{self, Write},
    process::{Command, ExitCode},
    thread,
    time::{Duration, Instant},
};
fn main() -> ExitCode {
    winbridge_build_identity::build_identity();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Candidate identity inspection must not create runs.log or execute a fixture.
    if args
        .first()
        .is_some_and(|arg| matches!(arg.as_str(), "--artifact-info" | "--build-info"))
        && args.len() != 1
    {
        eprintln!("Unsupported identity query arguments; fixture was not run");
        return ExitCode::FAILURE;
    }
    if args == ["--build-info"] {
        println!(
            "{}",
            serde_json::to_string(&winbridge_build_identity::build_identity()).unwrap()
        );
        return ExitCode::SUCCESS;
    }
    if args == ["--artifact-info"] {
        println!(
            "{}",
            serde_json::to_string(&winbridge_build_identity::artifact_descriptor(
                winbridge_protocol::ArtifactRole::Fixture
            ))
            .unwrap()
        );
        return ExitCode::SUCCESS;
    }
    let mode = args.first().map(String::as_str).unwrap_or("success");
    let mut counter = OpenOptions::new()
        .create(true)
        .append(true)
        .open("runs.log")
        .expect("fixture runs.log");
    writeln!(counter, "{} {mode}", std::process::id()).expect("fixture counter");
    println!("fixture pid={} mode={mode}", std::process::id());
    match mode {
        "success" => {
            println!("stdout: success Привет ✓");
            eprintln!("stderr: diagnostic");
            ExitCode::SUCCESS
        }
        "failure" => {
            eprintln!("stderr: deliberate failure");
            ExitCode::from(7)
        }
        "arguments" => {
            println!("{}", serde_json::to_string(&args[1..]).unwrap());
            ExitCode::SUCCESS
        }
        "gate" => {
            let marker_name = |name: &str| {
                !name.is_empty()
                    && name.len() <= 120
                    && name.as_bytes()[0].is_ascii_alphanumeric()
                    && name.as_bytes()[name.len() - 1].is_ascii_alphanumeric()
                    && name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                    && name != "runs.log"
            };
            if args.len() != 3
                || !marker_name(&args[1])
                || !marker_name(&args[2])
                || args[1] == args[2]
            {
                eprintln!("gate requires distinct started/release filenames in its cwd");
                return ExitCode::from(2);
            }
            let release = std::path::Path::new(&args[2]);
            if release.try_exists().unwrap_or(true) {
                eprintln!("Existing/uninspectable release marker preserved; gate not started");
                return ExitCode::from(2);
            }
            // Publish a complete PID. Readers must never observe the empty or
            // partially written file between create_new and writeln/sync_all.
            let pending = format!("{}.pending", args[1]);
            let started = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&pending);
            let Ok(mut started) = started else {
                eprintln!("Existing/unavailable started marker preserved; gate not started");
                return ExitCode::from(2);
            };
            writeln!(started, "{}", std::process::id()).unwrap();
            started.sync_all().unwrap();
            drop(started);
            // Unlike rename on Unix, hard_link refuses to replace an existing
            // marker on both supported platforms. Both names are in this cwd.
            if std::fs::hard_link(&pending, &args[1]).is_err() {
                eprintln!("Started marker not published; preserve existing files");
                return ExitCode::from(2);
            }
            std::fs::remove_file(&pending).unwrap();
            println!("gate started pid={}", std::process::id());
            io::stdout().flush().unwrap();
            let until = Instant::now() + Duration::from_secs(60);
            while !release.is_file() {
                if Instant::now() >= until {
                    eprintln!("gate release timeout; no automatic restart");
                    return ExitCode::from(124);
                }
                thread::sleep(Duration::from_millis(50));
            }
            println!("gate released pid={}", std::process::id());
            ExitCode::SUCCESS
        }
        "flood" => {
            let bytes = [b'x'; 8192];
            for _ in 0..128 {
                io::stdout().write_all(&bytes).unwrap();
                io::stderr().write_all(&bytes).unwrap();
            }
            ExitCode::SUCCESS
        }
        "lines" => {
            for index in 0..20000 {
                println!("line {index:05} Привет ✓ 🚀");
                eprintln!("error {index:05} Привет ✓ 🚀");
            }
            ExitCode::SUCCESS
        }
        "tree" | "tree-parent-exits" => {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.arg("child");
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x08000000); // CREATE_NO_WINDOW for automated gates.
            }
            // tree-parent-exits deliberately leaves a descendant owned by the
            // caller's Windows Job Object, to test root-PID absence during recovery.
            #[allow(clippy::zombie_processes)]
            let mut child = command.spawn().expect("fixture child");
            println!("child pid={}", child.id());
            io::stdout().flush().unwrap();
            if mode == "tree" {
                let _ = child.wait();
            }
            ExitCode::SUCCESS
        }
        "long" | "child" => loop {
            println!("heartbeat pid={}", std::process::id());
            io::stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(100));
        },
        _ => {
            eprintln!("unknown fixture mode {mode}");
            ExitCode::from(2)
        }
    }
}
