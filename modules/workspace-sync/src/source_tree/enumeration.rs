//! Discover directories with full guards before descent. Complete file metadata
//! checks are joined in bounded batches before any hash or source policy result.
use super::*;
use std::fs;

pub(super) struct Entry {
    path: PathBuf,
    directory: bool,
}

pub(super) fn paths(root: &Path, includes_built_ui: bool) -> Result<Vec<Entry>> {
    let mut pending = vec![root.to_path_buf()];
    let mut entries = Vec::new();
    while let Some(directory) = pending.pop() {
        winbridge_platform::require_safe_path(&directory).map_err(error)?;
        for entry in fs::read_dir(&directory).map_err(error)? {
            let entry = entry.map_err(error)?;
            let path = entry.path();
            let relative = relative(root, &path)?;
            if preserved_source_path(&relative, includes_built_ui) {
                continue;
            }
            validate_source_path(&relative)?;
            let directory = entry.file_type().map_err(error)?.is_dir();
            if directory {
                winbridge_platform::require_safe_path(&path).map_err(error)?;
                if !fs::symlink_metadata(&path).map_err(error)?.is_dir() {
                    return Err("Source entry type changed during enumeration".into());
                }
                pending.push(path.clone());
            }
            entries.push(Entry { path, directory });
            if entries.len() > MAX_SOURCE_FILES * 2 {
                return Err("Source inventory exceeds limit".into());
            }
        }
    }
    Ok(entries)
}

fn relative(root: &Path, path: &Path) -> Result<String> {
    Ok(path
        .strip_prefix(root)
        .map_err(error)?
        .to_str()
        .ok_or("Source path is not UTF-8")?
        .replace(std::path::MAIN_SEPARATOR, "/"))
}

pub(super) fn inspect(root: &Path, entries: &[Entry]) -> Result<Vec<CurrentSourceEntry>> {
    let inputs: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| (i, e.path.clone()))
        .collect();
    let complete = super::readers::inspect(
        &inputs,
        &|index, path| {
            // No cached metadata or ancestor shortcut. Each entry receives the same
            // full path/link/type checks, including unknown files and directories.
            winbridge_platform::require_safe_path(path).map_err(error)?;
            let metadata = fs::symlink_metadata(path).map_err(error)?;
            if !metadata.is_file() && !metadata.is_dir() {
                return Err("Special source entry refused".into());
            }
            // A file may have become a directory since discovery. We did not walk
            // that new subtree; refusing prevents silently hiding unknown contents.
            if metadata.is_dir() != entries[index].directory {
                return Err("Source entry type changed during enumeration".into());
            }
            Ok(CurrentSourceEntry {
                path: relative(root, path)?,
                directory: metadata.is_dir(),
                bytes: metadata.len(),
                sha256: None,
            })
        },
        |_| Ok(()),
    )?;
    Ok(complete.into_iter().map(|(_, entry)| entry).collect())
}
