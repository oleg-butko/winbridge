//! Actual stateless CLI: no installed config, DB, build or bootstrap effects.
use std::process::{Command, Stdio};

// These tests fork/exec concurrently on Unix. Another query's child can inherit
// a writable fixture-copy descriptor until exec closes it, yielding ETXTBSY for
// the copying thread. Serialize copies AND all subprocess launches in this test
// binary; this does not retry commands, change budgets or serialize the suite.
#[cfg(unix)]
static QUERY_EXECUTION: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn actual_pre_sql_query_is_stateless_image_bound_and_unsupported_by_normal_updater() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let cwd = tempfile::tempdir().unwrap();
    let images = tempfile::tempdir().unwrap();
    let image = images.path().join("winbridge-update.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_winbridge-update"), &image).unwrap();
    let child = Command::new(&image)
        .current_dir(cwd.path())
        .arg("--pre-sql-cleanup-support")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let s: winbridge_protocol::update::UpdaterBridgePreSqlCleanupSupport =
        serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(s.query_contract, 3);
    assert_eq!(s.process.process_id, pid);
    assert_eq!(s.pre_sql_cleanup_contract, None);
    let pin = winbridge_update::artifact::inspect_image(&image).unwrap();
    let checked = winbridge_update::bootstrap_support::inspect_pre_sql_cleanup(&pin, &s.descriptor)
        .unwrap()
        .expect("Actual query marker must survive linker");
    assert_eq!(checked.descriptor, s.descriptor);
    assert_eq!(checked.pre_sql_cleanup_contract, None);
    assert_eq!(std::fs::read_dir(cwd.path()).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(images.path()).unwrap().count(), 1);
}

#[test]
fn pre_sql_extra_and_misordered_query_args_never_load_config() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let cwd = tempfile::tempdir().unwrap();
    for args in [
        [
            "--pre-sql-cleanup-support",
            "--config",
            "missing-config.json",
        ],
        [
            "--config",
            "missing-config.json",
            "--pre-sql-cleanup-support",
        ],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
            .current_dir(cwd.path())
            .args(args)
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let text = String::from_utf8(out.stderr).unwrap();
        assert!(text.contains("Unsupported pre-SQL query arguments"));
        assert!(!text.contains("missing-config"));
        assert_eq!(std::fs::read_dir(cwd.path()).unwrap().count(), 0);
    }
}

#[test]
fn bridge_internal_cli_refuses_untrusted_arguments_without_config_sql_or_token_disclosure() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing-config.json");
    let session = "00000000-0000-4000-8000-000000000001";
    let launch = "00000000-0000-4000-8000-000000000002";
    let secret = "a".repeat(64);
    for args in [
        vec!["bridge-internal", "../escape", launch, &secret],
        vec!["bridge-internal", session, session, &secret],
        vec!["bridge-internal", session, launch, "UNTRUSTED-RAW-TOKEN"],
        vec!["bridge-internal", session, launch, &secret, "extra"],
        vec!["bridge-internal", session, launch, &secret],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
            .current_dir(dir.path())
            .arg("--config")
            .arg(&missing)
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!error.contains(&secret) && !error.contains("UNTRUSTED-RAW-TOKEN"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}

#[test]
fn keeper_launch_arguments_reach_actual_internal_entry_before_any_config_or_sql() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let secret = "a".repeat(64);
    let args = winbridge_update::bootstrap::bridge_internal_arguments(
        "missing-config.json",
        "../not-an-original-session",
        "00000000-0000-4000-8000-000000000002",
        &secret,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
        .current_dir(dir.path())
        .args(args)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("Invalid internal bridge identities/token"),
        "{error}"
    );
    assert!(!error.contains(&secret) && !error.contains("missing-config"));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn actual_bootstrap_query_never_loads_config_or_creates_state() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();
    // Cargo can hard-link its top-level binary to deps. Trusted image pins
    // correctly refuse that layout; use an independent owned fixture copy.
    let images = tempfile::tempdir().unwrap();
    let executable = images.path().join("winbridge-update.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_winbridge-update"), &executable).unwrap();
    let child = Command::new(&executable)
        .current_dir(dir.path())
        .arg("--bootstrap-support")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stderr.is_empty());
    let report: winbridge_protocol::update::UpdaterBootstrapSupport =
        serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report.process.process_id, pid);
    assert_eq!(report.future_schema_bridge_contract, None);
    assert_eq!(
        report.updater_journal_schema,
        winbridge_update::journal::UPDATE_SCHEMA_VERSION
    );
    // Exercise the complete inspector too: marker scan, independent descriptor
    // query, actual probe process binding and owned process-tree cleanup.
    let image = winbridge_update::artifact::inspect_image(&executable).unwrap();
    let inspected = winbridge_update::bootstrap_support::inspect(&image, &report.descriptor)
        .unwrap()
        .expect("Actual query marker must survive compilation");
    assert_eq!(inspected.image, image);
    assert_eq!(inspected.support.descriptor, report.descriptor);
    assert_eq!(inspected.support.future_schema_bridge_contract, None);
    assert!(inspected.read_only && inspected.cleanup_verified);
    assert!(!inspected.journal_bound);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(images.path()).unwrap().count(), 1);
    eprintln!(
        "WinBridge bootstrap support trace {}",
        serde_json::json!({
            "schemaVersion":1,"createdQueryPid":pid,"queryExitCode":out.status.code(),
            "query":report,"inspection":inspected,"cwdEntries":0,"imageEntries":1
        })
    );
}

#[test]
fn extra_query_arguments_fail_before_config_or_any_file_effect() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("missing-config.json");
    let out = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
        .current_dir(dir.path())
        .arg("--bootstrap-support")
        .arg("--config")
        .arg(config)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(error.contains("Unsupported bootstrap query arguments"));
    assert!(!error.contains("missing-config"));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn actual_reentry_query_is_separate_image_bound_and_never_enables_unfinished_entry() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let images = tempfile::tempdir().unwrap();
    let executable = images.path().join("winbridge-update.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_winbridge-update"), &executable).unwrap();
    let child = Command::new(&executable)
        .current_dir(dir.path())
        .arg("--bridge-reentry-support")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let report: winbridge_protocol::update::UpdaterBridgeReentrySupport =
        serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report.process.process_id, pid);
    assert_eq!(report.reentry_contract, None);
    assert_eq!(report.query_contract, 2);
    assert_eq!(
        report.updater_journal_schema,
        winbridge_update::journal::UPDATE_SCHEMA_VERSION
    );
    let image = winbridge_update::artifact::inspect_image(&executable).unwrap();
    let inspected =
        winbridge_update::bootstrap_support::inspect_reentry(&image, &report.descriptor)
            .unwrap()
            .expect("Real V2 query marker must survive compilation");
    assert_eq!(inspected.descriptor, report.descriptor);
    assert_eq!(inspected.reentry_contract, None);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(images.path()).unwrap().count(), 1);
}

#[test]
fn reentry_extra_query_arguments_fail_before_loading_config_or_touching_state() {
    #[cfg(unix)]
    let _query_boundary = QUERY_EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
        .current_dir(dir.path())
        .args([
            "--bridge-reentry-support",
            "--config",
            "missing-config.json",
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(error.contains("Unsupported reentry query arguments"));
    assert!(!error.contains("missing-config"));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}
