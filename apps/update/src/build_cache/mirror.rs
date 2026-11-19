//! Compiler-owned buffers under an original cache lease, never updater authority.
use super::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs::{File, OpenOptions},
    io::{Read, Write},
};
use winbridge_core::update::{validate_source_path, SOURCE_MANIFEST_NAME};
#[path = "image.rs"]
mod image;

pub struct RuntimeCompilerLease {
    root: PathBuf,
    file: File,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompilerSourceMirror {
    pub source: PathBuf,
    pub copied_files: usize,
    pub reused_files: usize,
    pub source_manifest_sha256: String,
    pub source_verified_before: bool,
    pub source_verified_after: bool,
    #[serde(skip)]
    _pins: Vec<File>,
    #[serde(skip)]
    _directory: Option<winbridge_platform::source_files::PinnedDirectory>,
}
impl std::fmt::Debug for CompilerSourceMirror {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompilerSourceMirror")
            .field("source", &self.source)
            .finish_non_exhaustive()
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Owner {
    schema_version: u16,
    kind: String,
    role: String,
    managed_files: BTreeSet<String>,
}
fn bounded(path: &Path) -> Result<Vec<u8>, String> {
    winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| e.to_string())?
        .take(4 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("Oversized compiler cache metadata".into());
    }
    Ok(bytes)
}
fn safe(root: &Path, name: &str) -> Result<PathBuf, String> {
    if name != SOURCE_MANIFEST_NAME {
        validate_source_path(name)?;
    }
    let path = root.join(name);
    winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
    Ok(path)
}
fn atomic(workspace: &Path, path: &Path, bytes: &[u8]) -> Result<(), String> {
    winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
    let temp = workspace.join(format!("copy-{}.pending", uuid::Uuid::new_v4()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    drop(file);
    winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
    fs::rename(temp, path).map_err(|e| e.to_string())
}
impl RuntimeCompilerLease {
    pub fn acquire(root: &Path) -> Result<Self, String> {
        let layout = validation_compiler_cache(root)?;
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(0);
        }
        let file = options
            .open(&layout.candidate_lock)
            .map_err(|e| format!("Compiler cache busy/unavailable: {e}"))?;
        fs2::FileExt::try_lock_exclusive(&file).map_err(|e| e.to_string())?;
        Ok(Self {
            root: root.canonicalize().map_err(|e| e.to_string())?,
            file,
        })
    }
    pub fn mirror(&self, source: &Path, expected: &str) -> Result<CompilerSourceMirror, String> {
        let _ = &self.file;
        let verified = crate::verify_source(source, expected)?;
        let (manifest, _) = winbridge_workspace_sync::source_tree::read_manifest(source)?;
        if manifest.dirty {
            return Err("Clean compiler source required".into());
        }
        if !self.root.join("cache.json").is_file() {
            return Ok(CompilerSourceMirror {
                source: source.into(),
                copied_files: 0,
                reused_files: 0,
                source_manifest_sha256: expected.into(),
                source_verified_before: true,
                source_verified_after: true,
                _pins: vec![],
                _directory: None,
            });
        }
        let workspace = self.root.join("workspaces/runtime");
        let destination = workspace.join("source");
        let owner = workspace.join("workspace.json");
        winbridge_platform::require_safe_path(&workspace).map_err(|e| e.to_string())?;
        let canonical_source = source.canonicalize().map_err(|e| e.to_string())?;
        if canonical_source.starts_with(&workspace) || workspace.starts_with(&canonical_source) {
            return Err("Compiler source/mirror overlap".into());
        }
        let mut refresh_timestamps = false;
        let old = if owner.try_exists().map_err(|e| e.to_string())? {
            let saved: Owner =
                serde_json::from_slice(&bounded(&owner)?).map_err(|e| e.to_string())?;
            if !matches!(saved.schema_version, 1 | 2)
                || saved.kind != "winbridge_compiler_source_mirror"
                || saved.role != "runtime"
            {
                return Err("Compiler workspace owner differs".into());
            }
            refresh_timestamps = saved.schema_version == 1;
            saved.managed_files
        } else {
            if workspace.is_dir()
                && fs::read_dir(&workspace)
                    .map_err(|e| e.to_string())?
                    .next()
                    .is_some()
            {
                return Err("Unowned compiler workspace preserved".into());
            }
            BTreeSet::new()
        };
        let desired: BTreeSet<String> = manifest
            .files
            .iter()
            .map(|e| e.path.clone())
            .chain([SOURCE_MANIFEST_NAME.into()])
            .collect();
        let known: BTreeSet<String> = old.union(&desired).cloned().collect();
        for name in &known {
            safe(&destination, name)?;
        }
        if destination.is_dir() {
            let mut pending = vec![destination.clone()];
            while let Some(directory) = pending.pop() {
                winbridge_platform::require_safe_path(&directory).map_err(|e| e.to_string())?;
                for item in fs::read_dir(directory).map_err(|e| e.to_string())? {
                    let path = item.map_err(|e| e.to_string())?.path();
                    winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
                    if path.is_dir() {
                        pending.push(path);
                    } else {
                        let name = path
                            .strip_prefix(&destination)
                            .map_err(|e| e.to_string())?
                            .to_str()
                            .ok_or("Non UTF-8 compiler workspace")?
                            .replace('\\', "/");
                        if !known.contains(&name)
                            && !name
                                .to_ascii_lowercase()
                                .starts_with("apps/desktop/src-tauri/gen/")
                        {
                            return Err("Unknown compiler workspace file preserved".into());
                        }
                    }
                }
            }
        }
        fs::create_dir_all(&workspace).map_err(|e| e.to_string())?;
        let mut state = Owner {
            schema_version: if refresh_timestamps { 1 } else { 2 },
            kind: "winbridge_compiler_source_mirror".into(),
            role: "runtime".into(),
            managed_files: known,
        };
        atomic(
            &workspace,
            &owner,
            &serde_json::to_vec(&state).map_err(|e| e.to_string())?,
        )?;
        fs::create_dir_all(&destination).map_err(|e| e.to_string())?;
        for name in old.difference(&desired) {
            let path = safe(&destination, name)?;
            if path.is_file() {
                fs::remove_file(path).map_err(|e| e.to_string())?;
            }
        }
        let mut result = CompilerSourceMirror {
            source: destination.clone(),
            copied_files: 0,
            reused_files: 0,
            source_manifest_sha256: expected.into(),
            source_verified_before: verified.manifest_sha256 == expected,
            source_verified_after: false,
            _pins: vec![],
            _directory: None,
        };
        for name in &desired {
            let from = safe(source, name)?;
            let to = safe(&destination, name)?;
            let bytes = fs::read(&from).map_err(|e| e.to_string())?;
            if !refresh_timestamps
                && to.is_file()
                && fs::read(&to).map_err(|e| e.to_string())? == bytes
            {
                result.reused_files += 1;
                continue;
            }
            if to.is_dir() {
                fs::remove_dir(&to).map_err(|e| e.to_string())?;
            }
            fs::create_dir_all(to.parent().ok_or("Compiler path parent missing")?)
                .map_err(|e| e.to_string())?;
            atomic(&workspace, &to, &bytes)?;
            result.copied_files += 1;
        }
        crate::verify_source(source, expected)?;
        crate::verify_source(&destination, expected)?;
        result._directory = Some(
            winbridge_platform::source_files::PinnedDirectory::acquire(&destination, None)
                .map_err(|e| e.to_string())?,
        );
        for name in &desired {
            let mut options = OpenOptions::new();
            options.read(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.share_mode(1);
            }
            result._pins.push(
                options
                    .open(safe(&destination, name)?)
                    .map_err(|e| e.to_string())?,
            );
        }
        crate::verify_source(&destination, expected)?;
        if refresh_timestamps {
            state.schema_version = 2;
            atomic(
                &workspace,
                &owner,
                &serde_json::to_vec(&state).map_err(|e| e.to_string())?,
            )?;
        }
        result.source_verified_after = true;
        Ok(result)
    }
}
