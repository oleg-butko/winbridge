//! Local source moves never overwrite a destination or fall back to copy/delete.
use std::{io, path::Path};

/// Hold one real directory name against rename/delete. Attributes-only access
/// does NOT participate in Windows sharing checks; FILE_LIST_DIRECTORY does.
/// This is a file resource, never an updater or process execution permission.
pub fn pin_directory_handle(path: &Path) -> io::Result<std::fs::File> {
    crate::require_local_path_prefix(path)?;
    crate::require_safe_path(path)?;
    crate::require_local_disk(path)?;
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_READ,
            FILE_SHARE_WRITE,
        };
        options
            .access_mode(FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_dir() {
        return Err(io::Error::other("Expected local directory pin"));
    }
    crate::require_safe_path(path)?;
    Ok(file)
}

/// Retain every ancestor while creating children. Windows handles deny rename/
/// delete of the chain; other platforms additionally detect rebinding on check.
pub struct PinnedDirectory {
    chain: Vec<(std::path::PathBuf, std::fs::File, String)>,
}
impl PinnedDirectory {
    pub fn acquire(path: &Path, expected_identity: Option<&str>) -> io::Result<Self> {
        crate::require_local_path_prefix(path)?;
        crate::require_safe_path(path)?;
        crate::require_local_disk(path)?;
        let path = path.canonicalize()?;
        let mut chain = Vec::new();
        for directory in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
            crate::require_safe_path(directory)?;
            let file = pin_directory_handle(directory)?;
            let id = crate::file_identity(&file)?;
            chain.push((directory.to_path_buf(), file, id));
        }
        let pin = Self { chain };
        pin.revalidate()?;
        if expected_identity.is_some_and(|id| id != pin.identity()) {
            return Err(io::Error::other("Directory identity changed"));
        }
        Ok(pin)
    }
    pub fn identity(&self) -> &str {
        &self
            .chain
            .last()
            .expect("canonical directory includes root")
            .2
    }
    pub fn path(&self) -> &Path {
        &self
            .chain
            .last()
            .expect("canonical directory includes root")
            .0
    }
    /// Windows sharing retains every component name. Validate those original
    /// objects without reopening each full path; still inspect the drive root
    /// name so a changed DOS drive mapping cannot redirect the retained chain.
    #[cfg(windows)]
    pub fn revalidate_held_chain(&self) -> io::Result<()> {
        self.revalidate_held_chain_with_root(directory_identity)
    }

    #[cfg(windows)]
    fn revalidate_held_chain_with_root(
        &self,
        read_root: impl FnOnce(&Path) -> io::Result<String>,
    ) -> io::Result<()> {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        for (_, file, id) in &self.chain {
            let metadata = file.metadata()?;
            if !metadata.is_dir()
                || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
                || crate::file_identity(file)? != *id
            {
                return Err(io::Error::other("Held directory chain changed"));
            }
        }
        let (root, _, expected) = self
            .chain
            .first()
            .ok_or_else(|| io::Error::other("Missing root pin"))?;
        if read_root(root)? != *expected {
            return Err(io::Error::other("Pinned drive root name changed"));
        }
        Ok(())
    }

    pub fn revalidate(&self) -> io::Result<()> {
        for (path, file, id) in &self.chain {
            if !file.metadata()?.is_dir()
                || crate::file_identity(file)? != *id
                || directory_identity(path)? != *id
            {
                return Err(io::Error::other("Pinned directory chain changed"));
            }
        }
        Ok(())
    }
}

pub fn directory_identity(path: &Path) -> io::Result<String> {
    crate::require_local_path_prefix(path)?;
    crate::require_safe_path(path)?;
    crate::require_local_disk(path)?;
    if !path.is_dir() {
        return Err(io::Error::other("Expected a local directory"));
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES,
        };
        options
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .access_mode(FILE_READ_ATTRIBUTES);
    }
    crate::file_identity(&options.open(path)?)
}
pub fn require_same_volume(a: &Path, b: &Path) -> io::Result<()> {
    if directory_identity(a)?.split(':').next() != directory_identity(b)?.split(':').next() {
        return Err(io::Error::other(
            "Source and transaction storage must use the same local filesystem volume",
        ));
    }
    Ok(())
}

pub fn sync_parent(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    std::fs::File::open(
        path.parent()
            .ok_or_else(|| io::Error::other("Missing parent"))?,
    )?
    .sync_all()?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

pub fn move_new(source: &Path, destination: &Path) -> io::Result<()> {
    move_new_path(source, destination, false)
}

#[cfg(windows)]
pub fn move_directory_new(source: &Path, destination: &Path) -> io::Result<()> {
    move_new_path(source, destination, true)
}

fn move_new_path(source: &Path, destination: &Path, directory: bool) -> io::Result<()> {
    for path in [source, destination] {
        crate::require_local_path_prefix(path)?;
        crate::require_safe_path(path)?;
        crate::require_local_disk(path)?;
    }
    if (directory && !source.is_dir()) || (!directory && !source.is_file()) {
        return Err(io::Error::other("Source move has the wrong file type"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
        let from: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
        let to: Vec<u16> = destination
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    #[cfg(target_os = "linux")]
    {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        let from = CString::new(source.as_os_str().as_bytes())?;
        let to = CString::new(destination.as_os_str().as_bytes())?;
        if unsafe {
            libc::renameat2(
                libc::AT_FDCWD,
                from.as_ptr(),
                libc::AT_FDCWD,
                to.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        } != 0
        {
            return Err(io::Error::last_os_error());
        }
        sync_parent(source)?;
        sync_parent(destination)?;
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    return Err(io::Error::other(
        "Atomic no-replace source move unsupported on this platform",
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    fn delete_open(path: &std::path::Path) -> std::io::Result<std::fs::File> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        };
        std::fs::OpenOptions::new()
            .access_mode(0x0001_0000)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
    }
    #[cfg(windows)]
    #[test]
    fn attributes_only_directory_handle_is_not_a_no_delete_pin() {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
        };
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("metadata-only");
        let moved = root.path().join("metadata-only-moved");
        std::fs::create_dir(&path).unwrap();
        let metadata = std::fs::OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(&path)
            .unwrap();
        let id = crate::file_identity(&metadata).unwrap();
        drop(delete_open(&path).expect("Attributes-only sharing does not exclude DELETE"));
        std::fs::rename(&path, &moved).expect("Metadata handle does not freeze the name");
        assert_eq!(super::directory_identity(&moved).unwrap(), id);
    }
    #[cfg(windows)]
    #[test]
    fn directory_chain_pin_excludes_actual_delete_and_rename_at_each_private_ancestor() {
        let root = tempfile::tempdir().unwrap();
        let first = root.path().join("first");
        let second = first.join("second");
        let third = second.join("third");
        std::fs::create_dir_all(&third).unwrap();
        let pin = super::PinnedDirectory::acquire(&third, None).unwrap();
        for (i, path) in [&first, &second, &third].into_iter().enumerate() {
            let blocked = delete_open(path).unwrap_err();
            assert_eq!(blocked.raw_os_error(), Some(32));
            assert!(std::fs::rename(path, root.path().join(format!("displaced-{i}"))).is_err());
            pin.revalidate().unwrap();
            pin.revalidate_held_chain().unwrap();
        }
        // Ordinary child creation/writes and independent listing remain usable.
        std::fs::write(third.join("live-write"), b"allowed").unwrap();
        assert_eq!(std::fs::read_dir(&third).unwrap().count(), 1);
        drop(pin);
        drop(delete_open(&first).unwrap());
        std::fs::rename(&first, root.path().join("released")).unwrap();
    }
    #[cfg(windows)]
    #[test]
    fn held_chain_rechecks_root_name_instead_of_caching_drive_mapping() {
        let root = tempfile::tempdir().unwrap();
        let pin = super::PinnedDirectory::acquire(root.path(), None).unwrap();
        let mut called = false;
        assert!(pin
            .revalidate_held_chain_with_root(|path| {
                called = true;
                assert_eq!(path, pin.chain.first().unwrap().0.as_path());
                Ok("different-root-identity".into())
            })
            .is_err());
        assert!(
            called,
            "A retained root handle alone cannot bind the current drive name"
        );
        pin.revalidate_held_chain().unwrap();
    }
    #[cfg(windows)]
    #[test]
    fn preexisting_delete_handle_prevents_acquiring_a_false_directory_chain_pin() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("parent");
        let child = parent.join("child");
        std::fs::create_dir_all(&child).unwrap();
        let deleter = delete_open(&parent).unwrap();
        assert_eq!(
            super::PinnedDirectory::acquire(&child, None)
                .err()
                .unwrap()
                .raw_os_error(),
            Some(32)
        );
        drop(deleter);
        super::PinnedDirectory::acquire(&child, None)
            .unwrap()
            .revalidate()
            .unwrap();
    }
    #[test]
    fn directory_pin_rejects_wrong_identity_and_denies_or_detects_rebinding() {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("parent").join("child");
        std::fs::create_dir_all(&directory).unwrap();
        let id = super::directory_identity(&directory).unwrap();
        assert!(super::PinnedDirectory::acquire(&directory, Some("wrong-identity")).is_err());
        let pin = super::PinnedDirectory::acquire(&directory, Some(&id)).unwrap();
        pin.revalidate().unwrap();
        let moved = root.path().join("moved");
        let result = std::fs::rename(directory.parent().unwrap(), &moved);
        if cfg!(windows) {
            assert!(result.is_err());
            pin.revalidate().unwrap();
        } else {
            result.unwrap();
            assert!(pin.revalidate().is_err());
        }
    }
    #[test]
    fn existing_destination_is_never_replaced_and_new_move_keeps_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("from");
        let to = dir.path().join("to");
        std::fs::write(&from, b"original").unwrap();
        std::fs::write(&to, b"user edit").unwrap();
        assert!(super::move_new(&from, &to).is_err());
        assert_eq!(std::fs::read(&from).unwrap(), b"original");
        assert_eq!(std::fs::read(&to).unwrap(), b"user edit");
        let fresh = dir.path().join("fresh");
        super::move_new(&from, &fresh).unwrap();
        assert!(!from.exists());
        assert_eq!(std::fs::read(fresh).unwrap(), b"original");
    }
}
