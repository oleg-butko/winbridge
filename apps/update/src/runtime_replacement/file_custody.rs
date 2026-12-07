//! A desktop move keeps its image exclusion; it cannot use the generic read handoff.
use crate::{artifact::ImageEvidence, runtime_exchange::RuntimeFile};
use std::{io, path::Path};
use winbridge_platform::desktop_launch_gate::DesktopLaunchGate;
use winbridge_platform::runtime_files::{
    DesktopReadHandoffFailure, OwnedDesktopImage, OwnedRuntimeFile, RuntimeFileValidationTiming,
    RuntimeReadHandoffFailure, RuntimeReadPin,
};

pub(super) enum ReplacementFile {
    Ordinary(OwnedRuntimeFile),
    Desktop(OwnedDesktopImage),
}
pub(super) enum ReadFailure {
    Ordinary(RuntimeReadHandoffFailure),
    Desktop(Box<DesktopReadHandoffFailure>),
    MissingGate(Box<OwnedDesktopImage>),
}
impl std::fmt::Display for ReadFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ordinary(error) => error.fmt(f),
            Self::Desktop(error) => error.fmt(f),
            Self::MissingGate(owner) => write!(
                f,
                "Original desktop launch transfer is required; image exclusion retained: {}",
                owner.path().display()
            ),
        }
    }
}
impl ReplacementFile {
    pub(super) fn acquire(
        image: &ImageEvidence,
        role: RuntimeFile,
        desktop_custody: bool,
    ) -> io::Result<Self> {
        let path = Path::new(&image.path);
        if role == RuntimeFile::Desktop && desktop_custody {
            OwnedDesktopImage::acquire(path, &image.file_identity, image.bytes, &image.sha256)
                .map(Self::Desktop)
        } else {
            OwnedRuntimeFile::acquire(path, &image.file_identity, image.bytes, &image.sha256)
                .map(Self::Ordinary)
        }
    }
    pub(super) fn path(&self) -> &Path {
        match self {
            Self::Ordinary(owner) => owner.path(),
            Self::Desktop(owner) => owner.path(),
        }
    }
    pub(super) fn identity(&self) -> &str {
        match self {
            Self::Ordinary(owner) => owner.identity(),
            Self::Desktop(owner) => owner.identity(),
        }
    }
    pub(super) fn revalidate(&mut self) -> io::Result<()> {
        match self {
            Self::Ordinary(owner) => owner.revalidate(),
            Self::Desktop(owner) => owner.revalidate(),
        }
    }
    pub(super) fn revalidate_timed(
        &mut self,
        timing: &mut RuntimeFileValidationTiming,
    ) -> io::Result<()> {
        match self {
            Self::Ordinary(owner) => owner.revalidate_timed(timing),
            Self::Desktop(owner) => owner.revalidate_timed(timing),
        }
    }
    pub(super) fn move_new(&mut self, path: &Path, parent: &str) -> io::Result<()> {
        match self {
            Self::Ordinary(owner) => owner.move_new(path, parent),
            Self::Desktop(owner) => owner.move_new(path, parent),
        }
    }
    pub(super) fn into_read_pin_checked(
        self,
        gate: Option<&DesktopLaunchGate>,
        checkpoint: impl FnMut() -> io::Result<()>,
    ) -> Result<RuntimeReadPin, ReadFailure> {
        match self {
            Self::Ordinary(owner) => owner
                .into_read_pin_checked(checkpoint)
                .map_err(ReadFailure::Ordinary),
            Self::Desktop(owner) => match gate {
                Some(gate) => owner
                    .into_activation_read_pin_checked(gate, checkpoint)
                    .map_err(ReadFailure::Desktop),
                None => Err(ReadFailure::MissingGate(Box::new(owner))),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::{File, OpenOptions},
        os::windows::fs::OpenOptionsExt,
    };
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

    fn fixture(root: &Path, role: RuntimeFile) -> ImageEvidence {
        let path = root.join(role.name());
        let bytes = format!("exact original {:?} bytes", role).into_bytes();
        std::fs::write(&path, &bytes).unwrap();
        ImageEvidence {
            path: path.canonicalize().unwrap().to_str().unwrap().into(),
            file_identity: winbridge_platform::file_identity(&File::open(&path).unwrap()).unwrap(),
            bytes: bytes.len() as u64,
            sha256: crate::sha256(&bytes),
            query_supported: false,
        }
    }
    fn read_pin(image: &ImageEvidence) -> File {
        OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&image.path)
            .unwrap()
    }
    #[test]
    fn replacement_cannot_acquire_old_set_until_every_original_read_cohort_is_closed() {
        let root = tempfile::tempdir().unwrap();
        let roles = [
            RuntimeFile::Worker,
            RuntimeFile::Fixture,
            RuntimeFile::Desktop,
            RuntimeFile::Updater,
            RuntimeFile::Manifest,
        ];
        let images: Vec<_> = roles
            .iter()
            .map(|role| fixture(root.path(), *role))
            .collect();
        let worker: Vec<_> = images.iter().map(read_pin).collect();
        let driver: Vec<_> = images.iter().map(read_pin).collect();
        let session_image = read_pin(&images[2]);
        for (image, role) in images.iter().zip(roles) {
            assert!(ReplacementFile::acquire(image, role, true).is_err());
        }
        drop(worker);
        for (image, role) in images.iter().zip(roles) {
            assert!(ReplacementFile::acquire(image, role, true).is_err());
        }
        drop(driver);
        assert!(ReplacementFile::acquire(&images[2], RuntimeFile::Desktop, true).is_err());
        drop(session_image);
        let mut owners: Vec<_> = images
            .iter()
            .zip(roles)
            .map(|(image, role)| ReplacementFile::acquire(image, role, true).unwrap())
            .collect();
        let mut timing = RuntimeFileValidationTiming::default();
        for owner in &mut owners {
            owner.revalidate_timed(&mut timing).unwrap();
        }
        assert!(matches!(owners[2], ReplacementFile::Desktop(_)));
        assert!(File::open(&images[2].path).is_err());
        assert!(OpenOptions::new()
            .write(true)
            .open(&images[0].path)
            .is_err());
        assert!(std::fs::remove_file(&images[4].path).is_err());
    }
    #[test]
    fn desktop_read_handoff_failure_keeps_same_image_exclusion_and_never_downgrades() {
        let root = tempfile::tempdir().unwrap();
        let image = fixture(root.path(), RuntimeFile::Desktop);
        let owner = ReplacementFile::acquire(&image, RuntimeFile::Desktop, true).unwrap();
        let result = owner.into_read_pin_checked(None, || panic!("Generic handoff must not run"));
        let failure = match result {
            Err(error) => error,
            Ok(_) => panic!("Desktop exclusion lost"),
        };
        assert!(failure
            .to_string()
            .contains("Original desktop launch transfer"));
        assert!(File::open(&image.path).is_err());
        assert!(std::fs::remove_file(&image.path).is_err());
        drop(failure);
        assert!(File::open(&image.path).is_ok());
    }
}
