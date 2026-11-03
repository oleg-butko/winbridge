use super::super::readers::inspect;
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, io, thread};
use winbridge_protocol::update::SourceFile;

#[test]
fn readers_are_bounded_joined_and_never_skip_errors_or_spawn_fallback() {
    let inputs: Vec<_> = (0..19).map(|i| (i, PathBuf::from(i.to_string()))).collect();
    for failed_spawn in [None, Some(0), Some(2), Some(3)] {
        for failed_read in [None, Some(0), Some(9)] {
            let calls: [AtomicUsize; 19] = std::array::from_fn(|_| AtomicUsize::new(0));
            let active = AtomicUsize::new(0);
            let max = AtomicUsize::new(0);
            let result = inspect(
                &inputs,
                &|_, p| {
                    let count = active.fetch_add(1, Ordering::AcqRel) + 1;
                    max.fetch_max(count, Ordering::AcqRel);
                    let index: usize = p.to_str().unwrap().parse().unwrap();
                    calls[index].fetch_add(1, Ordering::AcqRel);
                    thread::sleep(std::time::Duration::from_millis(1));
                    active.fetch_sub(1, Ordering::AcqRel);
                    if failed_read == Some(index) {
                        Err(format!("unreadable {index}"))
                    } else {
                        Ok(index.to_string())
                    }
                },
                |index| {
                    if failed_spawn == Some(index) {
                        Err(io::Error::other("fixture spawn failure"))
                    } else {
                        Ok(())
                    }
                },
            );
            assert_eq!(result.is_err(), failed_read.is_some());
            assert!(calls.iter().all(|c| c.load(Ordering::Acquire) == 1));
            assert_eq!(active.load(Ordering::Acquire), 0);
            assert!(max.load(Ordering::Acquire) <= 4);
            if let Ok(hashes) = result {
                assert_eq!(
                    hashes,
                    (0..19).map(|i| (i, i.to_string())).collect::<Vec<_>>()
                );
            }
        }
    }
}

#[test]
fn panic_fails_closed_after_other_chunks_finish_and_empty_input_spawns_nothing() {
    let inputs: Vec<_> = (0..4).map(|i| (i, PathBuf::from(i.to_string()))).collect();
    let done = AtomicUsize::new(0);
    assert!(inspect(
        &inputs,
        &|_, p| {
            if p == Path::new("1") {
                panic!("fixture reader panic");
            }
            thread::sleep(std::time::Duration::from_millis(5));
            done.fetch_add(1, Ordering::AcqRel);
            Ok("ok".to_string())
        },
        |_| Ok(()),
    )
    .unwrap_err()
    .contains("panicked"));
    assert_eq!(done.load(Ordering::Acquire), 3);
    assert!(inspect::<String>(&[], &|_, _| panic!(), |_| panic!())
        .unwrap()
        .is_empty());
}

fn fixture(root: &Path) -> (SourceManifest, String) {
    let mut manifest = SourceManifest {
        schema_version: 1,
        source_commit: "a".repeat(40),
        dirty: false,
        created_at: "2026-11-01T00:00:00Z".into(),
        includes_built_ui: false,
        files: Vec::new(),
    };
    fs::create_dir(root.join("nested")).unwrap();
    for i in 0..9 {
        let name = format!("nested/file-{i}.rs");
        let content = vec![i; 131073 + i as usize];
        fs::write(root.join(&name), &content).unwrap();
        manifest.files.push(SourceFile {
            path: name,
            bytes: content.len() as u64,
            sha256: sha256(&content),
        });
    }
    let bytes = serde_json::to_vec(&manifest).unwrap();
    fs::write(root.join(SOURCE_MANIFEST_NAME), &bytes).unwrap();
    (manifest, sha256(&bytes))
}

#[test]
fn complete_streamed_inventory_matches_reference_and_rejects_changed_missing_unknown_and_types() {
    let root = tempfile::tempdir().unwrap();
    let (manifest, sha) = fixture(root.path());
    let verified = verify_source(root.path(), &sha).unwrap();
    assert_eq!(verified.file_count, 9);
    let inventory = inventory(root.path(), &manifest, false).unwrap();
    for expected in &manifest.files {
        let actual = inventory.iter().find(|f| f.path == expected.path).unwrap();
        assert_eq!(actual.sha256.as_ref(), Some(&expected.sha256));
        assert_eq!(actual.bytes, expected.bytes);
    }
    let first = root.path().join(&manifest.files[0].path);
    let original = fs::read(&first).unwrap();
    let mut stages = Vec::new();
    super::super::verify_source_observed(root.path(), &sha, &mut |stage| stages.push(stage))
        .unwrap();
    assert_eq!(
        stages,
        [
            "source_local_directory_checked",
            "source_manifest_verified",
            "source_inventory_enumerated",
            "source_files_hashed",
            "source_policy_checked"
        ]
    );
    stages.clear();
    // A trace is no digest cache: an equal-size mutation after enumeration must
    // still fail the complete hash/policy check, with no policy-complete event.
    let mut mutation = original.clone();
    mutation[65537] ^= 1;
    assert!(
        super::super::verify_source_observed(root.path(), &sha, &mut |stage| {
            stages.push(stage);
            if stage == "source_inventory_enumerated" {
                fs::write(&first, &mutation).unwrap();
            }
        })
        .is_err()
    );
    assert_eq!(stages.last().copied(), Some("source_files_hashed"));
    fs::write(&first, &original).unwrap();
    let mut changed = original.clone();
    changed[65537] ^= 1; // Equal size; after the first streaming buffer.
    fs::write(&first, changed).unwrap();
    assert!(verify_source(root.path(), &sha).is_err());
    fs::remove_file(&first).unwrap();
    assert!(verify_source(root.path(), &sha).is_err());
    fs::create_dir(&first).unwrap();
    assert!(verify_source(root.path(), &sha).is_err());
    fs::remove_dir(&first).unwrap();
    fs::write(&first, original).unwrap();
    fs::write(root.path().join("unmanaged.rs"), b"preserve").unwrap();
    assert!(verify_source(root.path(), &sha).is_err());
    fs::remove_file(root.path().join("unmanaged.rs")).unwrap();
    let unmanaged = root.path().join("unmanaged.rs");
    fs::write(&unmanaged, b"old file").unwrap();
    let discovered = super::super::enumeration::paths(root.path(), false).unwrap();
    fs::remove_file(&unmanaged).unwrap();
    fs::create_dir(&unmanaged).unwrap();
    fs::write(unmanaged.join("hidden.rs"), b"must not be silently omitted").unwrap();
    assert!(super::super::enumeration::inspect(root.path(), &discovered)
        .unwrap_err()
        .contains("type changed"));
    fs::remove_file(unmanaged.join("hidden.rs")).unwrap();
    fs::remove_dir(&unmanaged).unwrap();
    fs::create_dir(&unmanaged).unwrap();
    let discovered = super::super::enumeration::paths(root.path(), false).unwrap();
    fs::remove_dir(&unmanaged).unwrap();
    fs::write(&unmanaged, b"new file").unwrap();
    assert!(super::super::enumeration::inspect(root.path(), &discovered)
        .unwrap_err()
        .contains("type changed"));
    fs::remove_file(&unmanaged).unwrap();
    assert!(verify_source(root.path(), &sha).is_ok());
    assert!(digest(root.path()).is_err());
}

#[test]
#[cfg(unix)]
fn streamed_hash_refuses_a_symlink_even_when_target_content_is_correct() {
    let root = tempfile::tempdir().unwrap();
    let (manifest, sha) = fixture(root.path());
    let first = root.path().join(&manifest.files[0].path);
    let outside = tempfile::NamedTempFile::new().unwrap();
    fs::copy(&first, outside.path()).unwrap();
    fs::remove_file(&first).unwrap();
    std::os::unix::fs::symlink(outside.path(), &first).unwrap();
    assert!(digest(&first).is_err());
    assert!(verify_source(root.path(), &sha).is_err());
}
