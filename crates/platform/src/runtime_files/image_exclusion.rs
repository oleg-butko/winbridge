//! Owned rename handle which also excludes new data/loader opens. This object
//! is not an update grant, original GUI exit proof or headless disposition.
use super::*;
use crate::source_files::PinnedDirectory;
mod read_transfer;
pub use read_transfer::DesktopReadTransferFailure;

/// Retain through old/new image moves. No Clone, serialization, conversion to a
/// generic read pin or pathname-only move. Caller retains its separate original
/// process/state/launch-gate and updater ownership resources throughout.
#[must_use = "retain the exact image exclusion and any failed move context"]
pub struct OwnedDesktopImage {
    file: OwnedRuntimeFile,
    original_directory: PinnedDirectory,
}
impl OwnedDesktopImage {
    /// All existing data read pins must already have been handed off under the
    /// caller's original physical custody. A failure grants no retry/permission.
    /// This constructor never closes someone else's pin or infers process exit.
    pub fn acquire(path: &Path, identity: &str, bytes: u64, sha256: &str) -> io::Result<Self> {
        let parent = path
            .parent()
            .ok_or_else(|| error("Desktop image parent missing"))?;
        let original_directory = PinnedDirectory::acquire(parent, None)?;
        let file = OwnedRuntimeFile::acquire_with_sharing(
            path,
            identity,
            bytes,
            sha256,
            ReadSharing::Excluded,
        )?;
        let mut owner = Self {
            original_directory,
            file,
        };
        owner.revalidate()?;
        Ok(owner)
    }
    pub fn path(&self) -> &Path {
        self.file.path()
    }
    pub fn identity(&self) -> &str {
        self.file.identity()
    }
    pub fn revalidate(&mut self) -> io::Result<()> {
        self.original_directory.revalidate()?;
        // Hash through the SAME owned data handle; only attributes are reopened
        // to prove the current name. A new data open would conflict with us.
        self.file.revalidate()?;
        self.original_directory.revalidate()
    }
    /// The shared one-use OS move implementation keeps this very same handle
    /// and sharing restriction before/after the rename, including every error.
    pub fn move_new(&mut self, destination: &Path, parent_identity: &str) -> io::Result<()> {
        self.revalidate()?;
        self.file.move_new(destination, parent_identity)?;
        self.revalidate()
    }
}

#[cfg(test)]
#[path = "image_exclusion_tests.rs"]
mod tests;
