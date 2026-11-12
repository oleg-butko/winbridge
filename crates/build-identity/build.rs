use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn git(root: &Path, args: &[&str]) -> Option<String> {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn is_build_input(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    !name.starts_with("docs/") && !name.ends_with(".md") && !name.ends_with(".rst")
}
const CODE_PATHS: &[&str] = &[
    ".",
    ":(exclude,icase)docs/**",
    ":(exclude,icase)*.md",
    ":(exclude,icase)*.rst",
];
fn code_revision(root: &Path) -> Option<String> {
    let head = git(root, &["rev-parse", "HEAD"])?;
    let mut args = vec!["log", "-1", "--format=%H", head.as_str(), "--"];
    args.extend_from_slice(CODE_PATHS);
    let revision = git(root, &args)?;
    if revision.is_empty() {
        return Some(head);
    }
    let mut diff = vec![
        "diff",
        "--name-only",
        revision.as_str(),
        head.as_str(),
        "--",
    ];
    diff.extend_from_slice(CODE_PATHS);
    Some(if git(root, &diff)?.is_empty() {
        revision
    } else {
        head
    })
}

fn git_identity(root: &Path) -> Option<(String, bool)> {
    // Git searches ancestors. An imported generation must never inherit the
    // identity of a checkout containing its workspace/cache.
    let top = git(root, &["rev-parse", "--show-toplevel"])?;
    if fs::canonicalize(root).ok()? != fs::canonicalize(top).ok()? {
        return None;
    }
    let commit = code_revision(root)?;
    let mut args = vec!["status", "--porcelain", "--"];
    args.extend_from_slice(CODE_PATHS);
    let dirty = git(root, &args).is_none_or(|s| !s.is_empty())
        || hidden_index_entries(root).unwrap_or(true);
    Some((commit, dirty))
}

fn hidden_index_entries(root: &Path) -> Option<bool> {
    let output = Command::new("git")
        .args(["ls-files", "-v", "-z"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    // Lowercase tags suppress stat checks (assume-unchanged); S/s marks
    // skip-worktree. Status alone cannot attest to these files' actual bytes.
    Some(output.stdout.split(|b| *b == 0).any(|entry| {
        std::str::from_utf8(entry.get(2..).unwrap_or_default()).is_ok_and(is_build_input)
            && entry
                .first()
                .is_some_and(|tag| tag.is_ascii_lowercase() || *tag == b'S')
    }))
}

fn git_files(root: &Path) -> Option<Vec<String>> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    Some(
        String::from_utf8(output.stdout)
            .ok()?
            .split('\0')
            .filter(|name| !name.is_empty() && is_build_input(name))
            .map(str::to_owned)
            .collect(),
    )
}

fn git_metadata_inputs(root: &Path) -> Option<Vec<PathBuf>> {
    // An imported generation must not watch an enclosing checkout's metadata.
    let top = git(root, &["rev-parse", "--show-toplevel"])?;
    if fs::canonicalize(root).ok()? != fs::canonicalize(top).ok()? {
        return None;
    }
    let resolve = |value: String| {
        let path = PathBuf::from(value);
        if path.is_absolute() {
            path
        } else {
            root.join(path)
        }
    };
    let own = resolve(git(root, &["rev-parse", "--absolute-git-dir"])?);
    let common = resolve(git(root, &["rev-parse", "--git-common-dir"])?);
    let mut paths = vec![
        own.join("HEAD"),
        own.join("index"),
        own.join("refs"),
        common.join("refs"),
        common.join("packed-refs"),
    ];
    // Worktrees have a .git pointer file. Their HEAD/index are private, while
    // branch refs and packed-refs live in the common directory.
    if root.join(".git").is_file() {
        paths.push(root.join(".git"));
    }
    // Cargo considers nonexistent inputs perpetually dirty. Existing refs
    // directories detect both new loose refs and pack-refs removing them.
    paths.retain(|path| path.exists());
    paths.sort();
    paths.dedup();
    Some(paths)
}

fn main() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let manifest_path = root.join("winbridge-source-manifest.json");
    let manifest = fs::read(&manifest_path).ok();
    // Watching a nonexistent manifest makes Cargo dirty on every invocation.
    // Exported build trees already contain it; Git checkouts watch code files.
    if manifest.is_some() {
        println!("cargo:rerun-if-changed={}", manifest_path.display());
    } else if let Some(paths) = git_metadata_inputs(&root) {
        for path in paths {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
    let mut commit = String::new();
    let mut dirty = true;
    let mut hash = String::new();
    if let Some(bytes) = manifest {
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).expect("Invalid WinBridge source manifest");
        commit = value["sourceCommit"].as_str().unwrap_or("").into();
        dirty = value["dirty"].as_bool().unwrap_or(true);
        // Never trust archived identity after edits: compare each build input with its manifest.
        for item in value["files"]
            .as_array()
            .expect("Source manifest files missing")
        {
            let path = item["path"].as_str().expect("Source manifest path missing");
            assert!(
                !path.starts_with('/') && !path.split('/').any(|p| p == ".."),
                "Unsafe source manifest path"
            );
            let input = root.join(path);
            println!("cargo:rerun-if-changed={}", input.display());
            let actual = fs::read(input)
                .map(|data| format!("{:x}", Sha256::digest(data)))
                .ok();
            if actual.as_deref() != item["sha256"].as_str() {
                dirty = true;
            }
        }
        hash = format!("{:x}", Sha256::digest(bytes));
    } else if let Some((head, git_dirty)) = git_identity(&root) {
        commit = head;
        dirty = git_dirty;
        if let Some(names) = git_files(&root) {
            for name in names {
                println!("cargo:rerun-if-changed={}", root.join(name).display());
            }
        } else {
            dirty = true;
        }
    }
    println!("cargo:rustc-env=WINBRIDGE_SOURCE_COMMIT={commit}");
    println!("cargo:rustc-env=WINBRIDGE_SOURCE_DIRTY={dirty}");
    println!("cargo:rustc-env=WINBRIDGE_SOURCE_MANIFEST_SHA256={hash}");
    let mut digest = Sha256::new();
    digest.update(b"winbridge.code-build.v1\0");
    digest.update(&commit);
    digest.update(&hash);
    digest.update([u8::from(dirty)]);
    if hash.is_empty() {
        if let Some(names) = git_files(&root) {
            for name in names {
                digest.update(name.as_bytes());
                digest.update([0]);
                if let Ok(bytes) = fs::read(root.join(&name)) {
                    digest.update(bytes);
                }
            }
        }
    }
    println!("cargo:rustc-env=WINBRIDGE_BUILD_ID={:x}", digest.finalize());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_metadata_watchers_cover_private_worktree_state_and_shared_loose_or_packed_refs() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("repo");
        fs::create_dir(&root).unwrap();
        assert!(git(&root, &["init", "--quiet"]).is_some());
        fs::write(root.join("input.rs"), "original").unwrap();
        assert!(git(&root, &["add", "input.rs"]).is_some());
        assert!(git(
            &root,
            &[
                "-c",
                "user.name=Validation",
                "-c",
                "user.email=validation@local",
                "commit",
                "--quiet",
                "-m",
                "original"
            ]
        )
        .is_some());
        let linked = temp.path().join("linked");
        assert!(git(
            &root,
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "linked",
                linked.to_str().unwrap()
            ]
        )
        .is_some());
        let common = root.join(".git");
        let private = PathBuf::from(git(&linked, &["rev-parse", "--absolute-git-dir"]).unwrap());
        let paths = git_metadata_inputs(&linked).unwrap();
        assert!(paths.contains(&private.join("HEAD")));
        assert!(paths.contains(&private.join("index")));
        assert!(paths.contains(&common.join("refs")));
        assert!(paths.contains(&linked.join(".git")));
        assert!(!paths.contains(&common.join("HEAD")));
        assert!(!paths.contains(&common.join("index")));
        assert!(paths.iter().all(|p| p.exists()));
        assert!(!paths.contains(&common.join("packed-refs")));
        assert!(git(&root, &["pack-refs", "--all"]).is_some());
        let paths = git_metadata_inputs(&linked).unwrap();
        assert!(paths.contains(&common.join("packed-refs")));
        // A nested exported generation must not inherit the enclosing refs.
        let generation = root.join("generation");
        fs::create_dir(&generation).unwrap();
        assert!(git_metadata_inputs(&generation).is_none());
        assert!(git_metadata_inputs(temp.path()).is_none());
    }

    #[test]
    fn git_identity_requires_own_checkout_and_preserves_dirty_state() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        for args in [
            vec!["init", "--quiet"],
            vec![
                "-c",
                "user.name=Validation",
                "-c",
                "user.email=validation@local",
                "commit",
                "--allow-empty",
                "--quiet",
                "-m",
                "identity",
            ],
        ] {
            assert!(Command::new("git")
                .args(args)
                .current_dir(root)
                .status()
                .unwrap()
                .success());
        }
        let (commit, dirty) = git_identity(root).unwrap();
        assert_eq!(commit, git(root, &["rev-parse", "HEAD"]).unwrap());
        assert!(!dirty);
        let unicode = " Привет ✓.txt";
        fs::write(root.join(unicode), "build input").unwrap();
        assert!(Command::new("git")
            .args(["add", "--", unicode])
            .current_dir(root)
            .status()
            .unwrap()
            .success());
        assert_eq!(git_files(root), Some(vec![unicode.into()]));
        assert!(Command::new("git")
            .args([
                "-c",
                "user.name=Validation",
                "-c",
                "user.email=validation@local",
                "commit",
                "--quiet",
                "-m",
                "tracked input",
            ])
            .current_dir(root)
            .status()
            .unwrap()
            .success());
        assert!(!git_identity(root).unwrap().1);
        for flag in ["--assume-unchanged", "--skip-worktree"] {
            assert!(Command::new("git")
                .args(["update-index", flag, "--", unicode])
                .current_dir(root)
                .status()
                .unwrap()
                .success());
            fs::write(root.join(unicode), "hidden build edit").unwrap();
            assert_eq!(git(root, &["status", "--porcelain"]), Some(String::new()));
            assert!(git_identity(root).unwrap().1);
            fs::write(root.join(unicode), "build input").unwrap();
            assert!(Command::new("git")
                .args([
                    "update-index",
                    "--no-assume-unchanged",
                    "--no-skip-worktree",
                    "--",
                    unicode
                ])
                .current_dir(root)
                .status()
                .unwrap()
                .success());
        }
        let commit = git(root, &["rev-parse", "HEAD"]).unwrap();
        let generation = root.join("workspaces/project/snapshots/s-example");
        fs::create_dir_all(&generation).unwrap();
        // Plain `git rev-parse HEAD` succeeds here but describes the parent.
        assert_eq!(git(&generation, &["rev-parse", "HEAD"]), Some(commit));
        assert_eq!(git_identity(&generation), None);
        fs::write(generation.join("source.txt"), "untracked source").unwrap();
        assert!(git_identity(root).unwrap().1);
        let unversioned = tempfile::tempdir().unwrap();
        assert_eq!(git_identity(unversioned.path()), None);
    }
}
