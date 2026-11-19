//! Old images must not be executed to discover a new desktop flag.
use std::process::Command;

#[test]
fn absent_marker_returns_null_without_executing_inert_image_or_reading_config() {
    let root = tempfile::tempdir().unwrap();
    let image = root.path().join("old-desktop-not-executable");
    let original = b"No desktop lifecycle query marker and no executable code";
    std::fs::write(&image, original).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
        .current_dir(root.path())
        .arg("desktop-support")
        .arg(&image)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap(),
        serde_json::Value::Null
    );
    assert_eq!(std::fs::read(image).unwrap(), original);
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn extra_or_missing_arguments_fail_before_config_and_state_access() {
    let root = tempfile::tempdir().unwrap();
    for args in [
        vec!["desktop-support"],
        vec!["desktop-support", "missing.exe", "extra"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
            .current_dir(root.path())
            .args(args)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr)
            .contains("requires exactly one absolute image path"));
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    }
}

#[test]
fn background_marker_is_detected_without_starting_an_image() {
    let root = tempfile::tempdir().unwrap();
    let image = root.path().join("inert-desktop");
    for (bytes, expected) in [
        (b"Unsupported".as_slice(), false),
        (
            winbridge_protocol::update::DESKTOP_BACKGROUND_START_MARKER,
            true,
        ),
    ] {
        std::fs::write(&image, bytes).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_winbridge-update"))
            .current_dir(root.path())
            .arg("desktop-background-support")
            .arg(&image)
            .output()
            .unwrap();
        assert!(result.status.success(), "{:?}", result);
        assert!(result.stderr.is_empty());
        assert_eq!(
            serde_json::from_slice::<bool>(&result.stdout).unwrap(),
            expected
        );
        assert_eq!(std::fs::read(&image).unwrap(), bytes);
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
