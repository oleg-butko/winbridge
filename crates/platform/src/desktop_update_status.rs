//! Read a bounded presentation file without opening either service's journal.
use crate::source_files::PinnedDirectory;
use std::{
    fs,
    io::{self, Read},
    path::Path,
};
use winbridge_protocol::update::{DesktopEarlyUpdateAttempt, DesktopUpdateStatus};

/// Take the publication lock while the caller retains the directory pin.
pub fn lock_publisher(directory: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
        options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    let lock = open_regular(&directory.join("desktop-status.lock"), options)?;
    fs2::FileExt::try_lock_exclusive(&lock)?;
    Ok(lock)
}

pub fn read(directory: &Path) -> io::Result<Option<DesktopUpdateStatus>> {
    let status = read_file::<DesktopUpdateStatus>(
        directory,
        DesktopUpdateStatus::FILE_NAME,
        DesktopUpdateStatus::MAX_BYTES,
    )?;
    if status.as_ref().is_some_and(|value| !value.is_valid()) {
        return Err(io::Error::other("Inconsistent desktop update status"));
    }
    Ok(status)
}

pub fn read_early_attempt(directory: &Path) -> io::Result<Option<DesktopEarlyUpdateAttempt>> {
    let attempt = read_file::<DesktopEarlyUpdateAttempt>(
        directory,
        DesktopEarlyUpdateAttempt::FILE_NAME,
        DesktopEarlyUpdateAttempt::MAX_BYTES,
    )?;
    if attempt.as_ref().is_some_and(|value| !value.is_valid()) {
        return Err(io::Error::other("Inconsistent early update attempt"));
    }
    Ok(attempt)
}

fn read_file<T: serde::de::DeserializeOwned>(
    directory: &Path,
    filename: &str,
    limit: u64,
) -> io::Result<Option<T>> {
    crate::require_local_path_prefix(directory)?;
    crate::require_safe_path(directory)?;
    let path = directory.join(filename);
    match fs::symlink_metadata(&path) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    let pin = PinnedDirectory::acquire(directory, None)?;
    let mut options = fs::OpenOptions::new();
    options.read(true);
    let file = open_regular(&path, options)?;
    if file.metadata()?.len() > limit {
        return Err(io::Error::other("Desktop update status is too large"));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    pin.revalidate()?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other("Desktop update status is too large"));
    }
    Ok(Some(serde_json::from_slice(&bytes)?))
}

/// Remove a stale projection while the publisher lock is held. Never touches
/// either journal, and refuses links/directories just like the reader.
pub fn clear(directory: &Path) -> io::Result<()> {
    clear_file(directory, DesktopUpdateStatus::FILE_NAME)
}

/// The caller retains the publisher lock and matched the original attempt.
pub fn clear_early_attempt(directory: &Path) -> io::Result<()> {
    clear_file(directory, DesktopEarlyUpdateAttempt::FILE_NAME)
}

fn clear_file(directory: &Path, filename: &str) -> io::Result<()> {
    let pin = PinnedDirectory::acquire(directory, None)?;
    let path = directory.join(filename);
    let mut options = fs::OpenOptions::new();
    options.read(true);
    let file = match open_regular(&path, options) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return pin.revalidate(),
        Err(error) => return Err(error),
    };
    pin.revalidate()?;
    fs::remove_file(&path)?;
    drop(file);
    pin.revalidate()?;
    crate::source_files::sync_parent(&path)
}

fn open_regular(path: &Path, mut options: fs::OpenOptions) -> io::Result<fs::File> {
    crate::require_safe_path(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("Reparse point refused"));
        }
    }
    if !metadata.is_file() {
        return Err(io::Error::other(
            "Expected a regular desktop update status file",
        ));
    }
    crate::require_single_link_handle(&file)?;
    Ok(file)
}
