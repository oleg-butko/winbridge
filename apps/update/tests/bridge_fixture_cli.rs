//! Explicit mock discovery image only. Normal updater discovery stays closed.
#![cfg(feature = "update-validation")]
use std::process::Command;
use winbridge_protocol::{update::*, ArtifactRole};

// Keep fixture copies/execs in one test process ordered on Unix (ETXTBSY).
static EXECUTION: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn fixture(root: &std::path::Path) -> std::path::PathBuf {
    let image = root.join("winbridge-bridge-fixture.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_winbridge-bridge-fixture"), &image).unwrap();
    image
}
#[test]
fn bridge_fixture_discloses_stubbed_discovery_before_configuration_or_sql() {
    let _serial = EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let cwd = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_winbridge-bridge-fixture"))
        .current_dir(cwd.path())
        .arg("--fixture-scope")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let scope: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(scope["kind"], "winbridge_bridge_opening_fixture");
    assert_eq!(scope["discoveryStubbed"], true);
    assert_eq!(scope["publicInstallEnabled"], false);
    assert_eq!(scope["fullWorkflowProved"], false);
    assert_eq!(
        scope["updaterJournalSchema"],
        winbridge_update::journal::UPDATE_SCHEMA_VERSION
    );
    assert_eq!(std::fs::read_dir(cwd.path()).unwrap().count(), 0);
}
#[test]
fn bridge_fixture_queries_are_image_bound_while_normal_updater_remains_unsupported() {
    let _serial = EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let image = fixture(dir.path());
    let queried = winbridge_update::artifact::query_image(&image, ArtifactRole::Updater).unwrap();
    assert!(queried.cleanup_verified);
    let first = winbridge_update::bootstrap_support::inspect(&queried.image, &queried.descriptor)
        .unwrap()
        .unwrap();
    assert_eq!(first.support.future_schema_bridge_contract, Some(1));
    assert_eq!(first.support.build_flavor, UpdaterBuildFlavor::Validation);
    assert!(first.cleanup_verified && first.read_only && !first.journal_bound);
    let second =
        winbridge_update::bootstrap_support::inspect_reentry(&queried.image, &queried.descriptor)
            .unwrap()
            .unwrap();
    assert_eq!(second.reentry_contract, Some(2));
    assert_eq!(second.build_flavor, UpdaterBuildFlavor::Validation);
    let third = winbridge_update::bootstrap_support::inspect_pre_sql_cleanup(
        &queried.image,
        &queried.descriptor,
    )
    .unwrap()
    .unwrap();
    assert_eq!(third.query_contract, 3);
    assert_eq!(third.pre_sql_cleanup_contract, Some(2));
    assert_eq!(third.build_flavor, UpdaterBuildFlavor::Validation);
    for (flag, key) in [
        ("--bootstrap-support", "futureSchemaBridgeContract"),
        ("--bridge-reentry-support", "reentryContract"),
        ("--pre-sql-cleanup-support", "preSqlCleanupContract"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
            .current_dir(dir.path())
            .arg(flag)
            .output()
            .unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        let normal: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert!(normal[key].is_null());
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}
#[test]
fn bridge_fixture_refuses_unsupported_arguments_and_reaches_actual_internal_validator() {
    let _serial = EXECUTION.lock().unwrap_or_else(|p| p.into_inner());
    let cwd = tempfile::tempdir().unwrap();
    let token = "c".repeat(64);
    for args in [
        vec!["--bootstrap-support", "--config", "missing-config.json"],
        vec!["--bridge-reentry-support", "extra"],
        vec!["--pre-sql-cleanup-support", "extra"],
        vec!["--fixture-scope", "extra"],
        vec![
            "--config",
            "missing-config.json",
            "bridge-internal",
            "../invalid",
            "00000000-0000-4000-8000-000000000002",
            &token,
        ],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_winbridge-bridge-fixture"))
            .current_dir(cwd.path())
            .args(args)
            .output()
            .unwrap();
        assert!(!out.status.success() && out.stdout.is_empty());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(!error.contains(&token) && !error.contains("missing-config"));
        assert!(
            error.contains("Unsupported bridge fixture arguments")
                || error.contains("Invalid internal bridge identities/token")
        );
        assert_eq!(std::fs::read_dir(cwd.path()).unwrap().count(), 0);
    }
}
