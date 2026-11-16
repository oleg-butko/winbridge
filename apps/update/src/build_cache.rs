//! Paths only: a compiler cache is never runtime/install authority.
use serde::Deserialize;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};
#[derive(Debug)]
pub struct ValidationCompilerCache {
    pub test_target: PathBuf,
    pub workspace_target: PathBuf,
    pub desktop_target: PathBuf,
    pub test_lock: PathBuf,
    pub candidate_lock: PathBuf,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Marker {
    schema_version: u16,
    kind: String,
}
pub fn validation_compiler_cache(root: &Path) -> Result<ValidationCompilerCache, String> {
    winbridge_platform::require_safe_path(root).map_err(|e| e.to_string())?;
    winbridge_platform::require_local_disk(root).map_err(|e| e.to_string())?;
    let marker = root.join("cache.json");
    winbridge_platform::require_safe_path(&marker).map_err(|e| e.to_string())?;
    let current = match fs::metadata(&marker) {
        Ok(info) => {
            if !info.is_file() || info.len() > 4096 {
                return Err("Invalid compiler cache marker".into());
            }
            let mut bytes = Vec::new();
            fs::File::open(marker)
                .map_err(|e| e.to_string())?
                .take(4097)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            if bytes.len() > 4096 {
                return Err("Oversized compiler cache marker".into());
            }
            let value: Marker = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            if value.schema_version != 1
                || !matches!(
                    value.kind.as_str(),
                    "winbridge_validation_compiler_cache" | "winbridge_runtime_compiler_cache"
                )
            {
                return Err("Unsupported compiler cache layout".into());
            }
            true
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => return Err(e.to_string()),
    };
    let layout = if current {
        ValidationCompilerCache {
            test_target: root.join("targets/tests"),
            workspace_target: root.join("targets/runtime"),
            desktop_target: root.join("targets/desktop"),
            test_lock: root.join("locks/tests.lock"),
            candidate_lock: root.join("locks/runtime.lock"),
        }
    } else {
        ValidationCompilerCache {
            test_target: root.join("test-build-cache"),
            workspace_target: root.join("winbridge/target"),
            desktop_target: root.join("winbridge/apps/desktop/src-tauri/target"),
            test_lock: root.join("test-build-cache/.winbridge-build-cache.lock"),
            candidate_lock: root.join("update-candidate-cache.lock"),
        }
    };
    for path in [
        &layout.test_target,
        &layout.workspace_target,
        &layout.desktop_target,
    ] {
        winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
        if !path.is_dir() {
            return Err("Compiler cache target missing; initialize it before building".into());
        }
    }
    for path in [&layout.test_lock, &layout.candidate_lock] {
        winbridge_platform::require_safe_path(path)
            .map_err(|e| format!("Compiler cache lease path {}: {e}", path.display()))?;
    }
    Ok(layout)
}

/// Explicit policy-owned runtime cache. Never adopt an unmarked nonempty tree.
/// Existing validation caches retain their original layout and lease paths.
pub fn initialize_runtime_compiler_cache(root: &Path) -> Result<ValidationCompilerCache, String> {
    use std::io::Write;
    winbridge_platform::require_safe_path(root).map_err(|e| e.to_string())?;
    winbridge_platform::require_local_disk(root).map_err(|e| e.to_string())?;
    let marker = root.join("cache.json");
    if !marker.try_exists().map_err(|e| e.to_string())? {
        if root.is_dir()
            && fs::read_dir(root)
                .map_err(|e| e.to_string())?
                .next()
                .is_some()
        {
            return Err(
                "Unmarked nonempty compiler cache preserved; initialize a dedicated cache".into(),
            );
        }
        fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&marker)
            .map_err(|e| e.to_string())?;
        file.write_all(br#"{"schemaVersion":1,"kind":"winbridge_runtime_compiler_cache"}"#)
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
    } else {
        // Validate marker before creating even the known target directories.
        winbridge_platform::require_safe_path(&marker).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        fs::File::open(&marker)
            .map_err(|e| e.to_string())?
            .take(4097)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let value: Marker = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if bytes.len() > 4096
            || value.schema_version != 1
            || !matches!(
                value.kind.as_str(),
                "winbridge_runtime_compiler_cache" | "winbridge_validation_compiler_cache"
            )
        {
            return Err("Unsupported runtime compiler cache marker".into());
        }
    }
    for name in [
        "targets/tests",
        "targets/runtime",
        "targets/desktop",
        "locks",
    ] {
        let path = root.join(name);
        winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
        fs::create_dir_all(path).map_err(|e| e.to_string())?;
    }
    validation_compiler_cache(root)
}

mod mirror;
pub use mirror::{CompilerSourceMirror, RuntimeCompilerLease};

#[cfg(test)]
mod tests {
    use super::*;
    use winbridge_core::update::SOURCE_MANIFEST_NAME;
    use winbridge_protocol::update::{SourceFile, SourceManifest};
    fn source(root: &Path, body: &str) -> String {
        fs::create_dir_all(root).unwrap();
        let bytes = body.as_bytes();
        fs::write(root.join("Cargo.toml"), bytes).unwrap();
        let manifest = SourceManifest {
            schema_version: 1,
            source_commit: "a".repeat(40),
            dirty: false,
            created_at: "2026-11-03T00:00:00Z".into(),
            includes_built_ui: false,
            files: vec![SourceFile {
                path: "Cargo.toml".into(),
                bytes: bytes.len() as u64,
                sha256: crate::sha256(bytes),
            }],
        };
        let bytes = serde_json::to_vec(&manifest).unwrap();
        fs::write(root.join(SOURCE_MANIFEST_NAME), &bytes).unwrap();
        crate::sha256(&bytes)
    }
    fn cache(root: &Path) {
        for p in [
            "targets/tests",
            "targets/runtime",
            "targets/desktop",
            "locks",
        ] {
            fs::create_dir_all(root.join(p)).unwrap();
        }
        fs::write(
            root.join("cache.json"),
            br#"{"schemaVersion":1,"kind":"winbridge_validation_compiler_cache"}"#,
        )
        .unwrap();
    }

    fn compiler_export(root: &Path) -> PathBuf {
        let debug = root.join("targets/runtime/debug");
        fs::create_dir_all(&debug).unwrap();
        debug.join(if cfg!(windows) {
            "winbridge-update.exe"
        } else {
            "winbridge-update"
        })
    }

    #[test]
    fn compiler_export_hardlink_becomes_independent_without_relaxing_image_guards() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("cache");
        cache(&root);
        let export = compiler_export(&root);
        fs::write(&export, b"original compiler output").unwrap();
        let alias = export.with_extension("cargo-alias");
        fs::hard_link(&export, &alias).unwrap();
        assert!(winbridge_platform::require_safe_path(&export).is_err());
        let lease = RuntimeCompilerLease::acquire(&root).unwrap();
        let destination = temp.path().join("helper.exe");
        lease.copy_updater_image(&destination).unwrap();
        winbridge_platform::require_safe_path(&destination).unwrap();
        let original = fs::File::open(&export).unwrap();
        let copied = fs::File::open(&destination).unwrap();
        assert_ne!(
            winbridge_platform::file_identity(&original).unwrap(),
            winbridge_platform::file_identity(&copied).unwrap()
        );
        winbridge_platform::require_single_link_handle(&copied).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"original compiler output");
        drop(original);
        fs::write(alias, b"next build").unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"original compiler output");
        assert!(winbridge_platform::require_safe_path(&export).is_err());
    }

    #[test]
    fn compiler_export_preserves_existing_destination_and_refuses_empty_input() {
        let temp = tempfile::tempdir().unwrap();
        cache(temp.path());
        let export = compiler_export(temp.path());
        let destination = temp.path().join("helper.exe");
        let lease = RuntimeCompilerLease::acquire(temp.path()).unwrap();
        fs::write(&export, b"compiler output").unwrap();
        fs::write(&destination, b"preserve").unwrap();
        assert!(lease.copy_updater_image(&destination).is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"preserve");
        fs::write(&export, []).unwrap();
        let absent = temp.path().join("absent.exe");
        assert!(lease.copy_updater_image(&absent).is_err());
        assert!(!absent.exists());
    }

    #[cfg(windows)]
    #[test]
    fn compiler_export_refuses_an_alias_with_an_open_writer() {
        let temp = tempfile::tempdir().unwrap();
        cache(temp.path());
        let export = compiler_export(temp.path());
        fs::write(&export, b"compiler output").unwrap();
        let alias = export.with_extension("cargo-alias");
        fs::hard_link(&export, &alias).unwrap();
        let writer = fs::OpenOptions::new().write(true).open(alias).unwrap();
        let lease = RuntimeCompilerLease::acquire(temp.path()).unwrap();
        let destination = temp.path().join("helper.exe");
        assert!(lease.copy_updater_image(&destination).is_err());
        assert!(!destination.exists());
        drop(writer);
        lease.copy_updater_image(&destination).unwrap();
        assert_eq!(fs::read(destination).unwrap(), b"compiler output");
    }

    #[cfg(unix)]
    #[test]
    fn compiler_export_refuses_linked_leaf_and_parent() {
        let temp = tempfile::tempdir().unwrap();
        cache(temp.path());
        let export = compiler_export(temp.path());
        let foreign = temp.path().join("foreign");
        fs::write(&foreign, b"preserve").unwrap();
        let lease = RuntimeCompilerLease::acquire(temp.path()).unwrap();
        let destination = temp.path().join("helper.exe");
        std::os::unix::fs::symlink(&foreign, &export).unwrap();
        assert!(lease.copy_updater_image(&destination).is_err());
        fs::remove_file(&export).unwrap();
        fs::remove_dir(export.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(temp.path(), export.parent().unwrap()).unwrap();
        assert!(lease.copy_updater_image(&destination).is_err());
        assert!(!destination.exists());
        assert_eq!(fs::read(foreign).unwrap(), b"preserve");
    }
    #[test]
    fn runtime_cache_has_explicit_ownership_and_preserves_unknown_trees() {
        let root = tempfile::tempdir().unwrap();
        let cache = root.path().join("cache");
        let layout = initialize_runtime_compiler_cache(&cache).unwrap();
        assert!(layout.workspace_target.ends_with("targets/runtime"));
        let marker = fs::read(cache.join("cache.json")).unwrap();
        let lease = RuntimeCompilerLease::acquire(&cache).unwrap();
        assert!(RuntimeCompilerLease::acquire(&cache).is_err());
        assert_eq!(fs::read(cache.join("cache.json")).unwrap(), marker);
        drop(lease);
        initialize_runtime_compiler_cache(&cache).unwrap();
        let unknown = root.path().join("unknown");
        fs::create_dir(&unknown).unwrap();
        fs::write(unknown.join("keep.txt"), b"preserve").unwrap();
        assert!(initialize_runtime_compiler_cache(&unknown).is_err());
        assert_eq!(fs::read(unknown.join("keep.txt")).unwrap(), b"preserve");
        assert!(!unknown.join("cache.json").exists());
        fs::write(
            cache.join("cache.json"),
            br#"{"schemaVersion":99,"kind":"other"}"#,
        )
        .unwrap();
        assert!(initialize_runtime_compiler_cache(&cache).is_err());
    }
    #[cfg(windows)]
    #[test]
    fn compiler_cache_metadata_coexists_with_outer_test_and_runtime_leases() {
        use std::os::windows::fs::OpenOptionsExt;
        let temp = tempfile::tempdir().unwrap();
        cache(temp.path());
        let layout = validation_compiler_cache(temp.path()).unwrap();
        let outer = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(&layout.test_lock)
            .unwrap();
        assert!(fs::File::open(&layout.test_lock).is_err());
        validation_compiler_cache(temp.path()).unwrap();
        let runtime = RuntimeCompilerLease::acquire(temp.path()).unwrap();
        validation_compiler_cache(temp.path()).unwrap();
        assert!(RuntimeCompilerLease::acquire(temp.path()).is_err());
        assert!(fs::File::open(&layout.test_lock).is_err());
        drop(runtime);
        RuntimeCompilerLease::acquire(temp.path()).unwrap();
        drop(outer);
    }

    #[test]
    fn compiler_mirror_reuses_unchanged_file_identity_and_replaces_without_mutating_hardlinks() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("cache");
        cache(&root);
        let input = temp.path().join("input");
        let hash = source(&input, "original");
        let lease = RuntimeCompilerLease::acquire(&root).unwrap();
        let first = lease.mirror(&input, &hash).unwrap();
        assert_eq!(first.copied_files, 2);
        let file = first.source.join("Cargo.toml");
        let handle = fs::File::open(&file).unwrap();
        let identity = winbridge_platform::file_identity(&handle).unwrap();
        let modified = handle.metadata().unwrap().modified().unwrap();
        drop(handle);
        let second = lease.mirror(&input, &hash).unwrap();
        assert_eq!(second.copied_files, 0);
        assert_eq!(second.reused_files, 2);
        // canonicalize() also normalizes Windows' verbatim path prefix; a
        // caller cannot use a different spelling to mirror a tree onto itself.
        #[cfg(windows)]
        let alias = PathBuf::from(first.source.to_string_lossy().trim_start_matches(r"\\?\"));
        #[cfg(not(windows))]
        let alias = first.source.clone();
        assert!(lease.mirror(&alias, &hash).is_err());
        let handle = fs::File::open(&file).unwrap();
        assert_eq!(
            winbridge_platform::file_identity(&handle).unwrap(),
            identity
        );
        assert_eq!(handle.metadata().unwrap().modified().unwrap(), modified);
        drop(handle);
        drop(first);
        drop(second);
        let outside = temp.path().join("outside");
        fs::hard_link(&file, &outside).unwrap();
        let hash = source(&input, "changed");
        assert!(lease.mirror(&input, &hash).is_err());
        assert_eq!(fs::read(&outside).unwrap(), b"original");
        assert_eq!(fs::read(&file).unwrap(), b"original");
        fs::remove_file(&outside).unwrap();
        lease.mirror(&input, &hash).unwrap();
        assert_eq!(fs::read(file).unwrap(), b"changed");
    }
    #[test]
    fn compiler_mirror_repairs_v1_timestamps_once_before_reuse() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("cache");
        cache(&root);
        let input = temp.path().join("input");
        let hash = source(&input, "original");
        let lease = RuntimeCompilerLease::acquire(&root).unwrap();
        let first = lease.mirror(&input, &hash).unwrap();
        let file = first.source.join("Cargo.toml");
        drop(first);
        fs::OpenOptions::new()
            .write(true)
            .open(&file)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH))
            .unwrap();
        let owner = root.join("workspaces/runtime/workspace.json");
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&owner).unwrap()).unwrap();
        value["schemaVersion"] = 1.into();
        fs::write(&owner, serde_json::to_vec(&value).unwrap()).unwrap();
        let repaired = lease.mirror(&input, &hash).unwrap();
        assert_eq!(repaired.copied_files, 2);
        assert!(fs::metadata(&file).unwrap().modified().unwrap() > std::time::UNIX_EPOCH);
        let value: serde_json::Value = serde_json::from_slice(&fs::read(&owner).unwrap()).unwrap();
        assert_eq!(value["schemaVersion"], 2);
        drop(repaired);
        let unchanged = lease.mirror(&input, &hash).unwrap();
        assert_eq!(unchanged.copied_files, 0);
        assert_eq!(unchanged.reused_files, 2);
    }

    #[test]
    fn compiler_mirror_preserves_unknown_files_and_rejects_invalid_inputs_and_owners() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("cache");
        cache(&root);
        let input = temp.path().join("input");
        let hash = source(&input, "original");
        let lease = RuntimeCompilerLease::acquire(&root).unwrap();
        let first = lease.mirror(&input, &hash).unwrap();
        let unknown = first.source.join("manual.json");
        fs::write(&unknown, "preserve").unwrap();
        assert!(lease.mirror(&input, &hash).unwrap_err().contains("Unknown"));
        assert_eq!(fs::read(&unknown).unwrap(), b"preserve");
        fs::remove_file(unknown).unwrap();
        fs::write(input.join("Cargo.toml"), "tampered").unwrap();
        assert!(lease.mirror(&input, &hash).is_err());
        assert_eq!(
            fs::read(first.source.join("Cargo.toml")).unwrap(),
            b"original"
        );
        let hash = source(&input, "original");
        fs::write(root.join("workspaces/runtime/workspace.json"),br#"{"schemaVersion":1,"kind":"winbridge_compiler_source_mirror","role":"runtime","managedFiles":["../outside"]}"#).unwrap();
        assert!(lease.mirror(&input, &hash).is_err());
    }
    #[test]
    fn compiler_layout_rejects_unknown_marker_and_missing_or_linked_targets() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        cache(root);
        assert!(validation_compiler_cache(root).is_ok());
        fs::write(
            root.join("cache.json"),
            br#"{"schemaVersion":2,"kind":"winbridge_validation_compiler_cache"}"#,
        )
        .unwrap();
        assert!(validation_compiler_cache(root).is_err());
        cache(root);
        fs::remove_dir(root.join("targets/tests")).unwrap();
        assert!(validation_compiler_cache(root).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("targets/runtime"), root.join("targets/tests"))
                .unwrap();
            assert!(validation_compiler_cache(root).is_err());
        }
    }
}
