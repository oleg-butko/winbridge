//! Cargo exports can be hard links. Copy under the original cache lease into
//! independent bytes; this is not an executable pin or a helper admission.
use super::{validation_compiler_cache, RuntimeCompilerLease};
use std::{fs, io::Read, path::Path};
use winbridge_platform::source_files::PinnedDirectory;

fn regular(metadata: &fs::Metadata) -> bool {
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes()
            & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
            != 0
        {
            return false;
        }
    }
    true
}

impl RuntimeCompilerLease {
    /// Only the fixed compiler export is a multi-link input. Directory chains
    /// stay pinned; Windows denies writes/deletes through every source alias.
    /// The create-only result still has to pass normal strict image admission.
    pub fn copy_updater_image(&self, destination: &Path) -> Result<(), String> {
        let layout = validation_compiler_cache(&self.root)?;
        let name = if cfg!(windows) {
            "winbridge-update.exe"
        } else {
            "winbridge-update"
        };
        let source = layout.workspace_target.join("debug").join(name);
        let copy = || -> Result<(), String> {
            let source_parent = PinnedDirectory::acquire(source.parent().unwrap(), None)
                .map_err(|e| e.to_string())?;
            let destination_parent = PinnedDirectory::acquire(
                destination
                    .parent()
                    .ok_or("Helper destination parent missing")?,
                None,
            )
            .map_err(|e| e.to_string())?;
            winbridge_platform::require_safe_path(destination).map_err(|e| e.to_string())?;
            let before = fs::symlink_metadata(&source).map_err(|e| e.to_string())?;
            if !regular(&before) {
                return Err("Compiler export is not a regular non-reparse file".into());
            }
            let mut options = fs::OpenOptions::new();
            options.read(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                use windows_sys::Win32::Storage::FileSystem::{
                    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
                };
                options
                    .share_mode(FILE_SHARE_READ)
                    .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
            }
            let mut input = options.open(&source).map_err(|e| e.to_string())?;
            let metadata = input.metadata().map_err(|e| e.to_string())?;
            if !regular(&metadata) || metadata.len() == 0 || metadata.len() > 256 * 1024 * 1024 {
                return Err("Compiler export type/size rejected".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if (before.dev(), before.ino()) != (metadata.dev(), metadata.ino()) {
                    return Err("Compiler export changed while opening".into());
                }
            }
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ);
            }
            let mut output = options.open(destination).map_err(|e| e.to_string())?;
            winbridge_platform::require_single_link_handle(&output).map_err(|e| e.to_string())?;
            let count = std::io::copy(&mut (&mut input).take(metadata.len() + 1), &mut output)
                .map_err(|e| e.to_string())?;
            output.sync_all().map_err(|e| e.to_string())?;
            let after = fs::symlink_metadata(&source).map_err(|e| e.to_string())?;
            if count != metadata.len()
                || !regular(&after)
                || after.len() != metadata.len()
                || after.modified().map_err(|e| e.to_string())?
                    != metadata.modified().map_err(|e| e.to_string())?
            {
                return Err("Compiler export changed during copy".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if (after.dev(), after.ino()) != (metadata.dev(), metadata.ino()) {
                    return Err("Compiler export name rebound during copy".into());
                }
            }
            source_parent.revalidate().map_err(|e| e.to_string())?;
            destination_parent.revalidate().map_err(|e| e.to_string())?;
            winbridge_platform::require_single_link_handle(&output).map_err(|e| e.to_string())?;
            Ok(())
        };
        copy().map_err(|e| {
            format!(
                "Independent compiler export copy {} -> {}: {e}",
                source.display(),
                destination.display()
            )
        })
    }
}
