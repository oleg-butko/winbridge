//! Owned read/write/delete handle excludes existing images and new loader opens.
//! The write access performs the OS image-section check; no bytes are written.
//! This object
//! is not an update grant, original GUI exit proof or headless disposition.
use super::*;
use crate::source_files::PinnedDirectory;
#[path = "image_read_handoff.rs"]
mod read_handoff;
pub use read_handoff::DesktopReadHandoffFailure;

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
    /// Acquisition also fails while a foreign image section remains mapped;
    /// denying new opens alone cannot establish that necessary precondition.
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
        self.revalidate_with(OwnedRuntimeFile::revalidate)
    }
    pub fn revalidate_timed(&mut self, timing: &mut RuntimeFileValidationTiming) -> io::Result<()> {
        self.revalidate_with(|file| file.revalidate_timed(timing))
    }
    fn revalidate_with(
        &mut self,
        check_file: impl FnOnce(&mut OwnedRuntimeFile) -> io::Result<()>,
    ) -> io::Result<()> {
        self.original_directory.revalidate()?;
        // Hash through the SAME owned data handle; only attributes are reopened
        // to prove the current name. A new data open would conflict with us.
        check_file(&mut self.file)?;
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
