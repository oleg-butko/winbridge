//! Fixture evidence only: hold an existing retired lock without a SQL owner claim.
use fs2::FileExt;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub struct RetiredOwnerProbe {
    file: fs::File,
    path: PathBuf,
    identity: String,
    length: u64,
}
impl RetiredOwnerProbe {
    pub fn acquire(path: &Path) -> io::Result<Self> {
        winbridge_platform::require_safe_path(path)?;
        let file = fs::OpenOptions::new().read(true).write(true).open(path)?;
        winbridge_platform::require_single_link_handle(&file)?;
        let identity = winbridge_platform::file_identity(&file)?;
        let length = file.metadata()?.len();
        file.try_lock_exclusive()?;
        let probe = Self {
            file,
            path: path.to_path_buf(),
            identity,
            length,
        };
        probe.revalidate()?;
        Ok(probe)
    }
    pub fn identity(&self) -> &str {
        &self.identity
    }
    pub fn revalidate(&self) -> io::Result<()> {
        winbridge_platform::require_safe_path(&self.path)?;
        let current = fs::File::open(&self.path)?;
        winbridge_platform::require_single_link_handle(&current)?;
        if winbridge_platform::file_identity(&current)? != self.identity
            || winbridge_platform::file_identity(&self.file)? != self.identity
            || current.metadata()?.len() != self.length
            || self.file.metadata()?.len() != self.length
        {
            return Err(io::Error::other(
                "Retired owner lock identity/length changed",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_lock_is_exclusive_and_bytes_are_not_changed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("owner.lock");
        fs::write(&path, b"original-lock-sentinel").unwrap();
        let probe = RetiredOwnerProbe::acquire(&path).unwrap();
        let second = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        assert!(second.try_lock_exclusive().is_err());
        assert!(!probe.identity().is_empty());
        probe.revalidate().unwrap();
        drop(probe);
        second.try_lock_exclusive().unwrap();
        drop(second);
        assert_eq!(fs::read(path).unwrap(), b"original-lock-sentinel");
    }
    #[test]
    fn missing_lock_is_not_created_and_existing_owner_is_not_adopted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("owner.lock");
        assert!(RetiredOwnerProbe::acquire(&path).is_err());
        assert!(!path.exists());
        fs::write(&path, []).unwrap();
        let owner = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        owner.try_lock_exclusive().unwrap();
        assert!(RetiredOwnerProbe::acquire(&path).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn replacement_cannot_reuse_the_old_locked_identity() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("owner.lock");
        fs::write(&path, b"same bytes").unwrap();
        let probe = RetiredOwnerProbe::acquire(&path).unwrap();
        fs::rename(&path, dir.path().join("retained.lock")).unwrap();
        fs::write(&path, b"same bytes").unwrap();
        assert!(probe.revalidate().is_err());
    }
    #[cfg(unix)]
    #[test]
    fn unsafe_symlink_is_rejected_without_modifying_its_target() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.lock");
        let alias = dir.path().join("owner.lock");
        fs::write(&real, b"original").unwrap();
        std::os::unix::fs::symlink(&real, &alias).unwrap();
        assert!(RetiredOwnerProbe::acquire(&alias).is_err());
        assert_eq!(fs::read(real).unwrap(), b"original");
    }
}
