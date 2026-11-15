//! Explicit image-write-owner → strict read pin under the ORIGINAL launch gate.
//! The exclusive file must close before a read open. This is NOT an atomic
//! conversion or continuous write denial. A retained metadata reference fixes
//! the original FileID across the interval; no launch is allowed before the
//! final no-write/no-delete read pin proves that ID and the approved bytes/hash.
use super::*;
use crate::{desktop_launch_gate::DesktopLaunchGate, runtime_files::RuntimeReadPin};

enum Custody {
    Exclusive(Box<OwnedDesktopImage>),
    Released {
        _identity: File,
        _read: Option<File>,
        _source: PinnedDirectory,
        _runtime: PinnedDirectory,
    },
}
/// Retain this SAME error and the caller's gate/process/update resources.
/// It has no retry, adoption or conversion back to move/launch authority.
pub struct DesktopReadHandoffFailure {
    reason: io::Error,
    custody: Custody,
}
impl DesktopReadHandoffFailure {
    pub fn exclusive_owner_retained(&self) -> bool {
        matches!(self.custody, Custody::Exclusive(_))
    }
    pub fn reason(&self) -> &io::Error {
        &self.reason
    }
    fn exclusive(reason: io::Error, owner: OwnedDesktopImage) -> Self {
        Self {
            reason,
            custody: Custody::Exclusive(Box::new(owner)),
        }
    }
}
impl std::fmt::Debug for DesktopReadHandoffFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut debug = f.debug_struct("DesktopReadHandoffFailure");
        debug
            .field("reason", &self.reason)
            .field("exclusive_owner_retained", &self.exclusive_owner_retained());
        if let Custody::Exclusive(owner) = &self.custody {
            debug.field("path", &owner.path());
        }
        debug.finish_non_exhaustive()
    }
}
impl std::fmt::Display for DesktopReadHandoffFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Original desktop read handoff stopped: {}", self.reason)
    }
}
impl std::error::Error for DesktopReadHandoffFailure {}
impl OwnedDesktopImage {
    /// The caller retains its ORIGINAL exit/config/state/gate resources and a
    /// freshly committed activation permit. This returns file custody only,
    /// never process creation permission. Generic into_read_pin stays forbidden.
    pub fn into_activation_read_pin_checked(
        mut self,
        gate: &DesktopLaunchGate,
        mut checkpoint: impl FnMut() -> io::Result<()>,
    ) -> Result<RuntimeReadPin, Box<DesktopReadHandoffFailure>> {
        let original = (|| {
            gate.revalidate()?;
            checkpoint()?;
            self.revalidate()?;
            let parent = self
                .path()
                .parent()
                .ok_or_else(|| error("Desktop parent missing"))?;
            let runtime = gate.pin_runtime_directory(parent)?;
            // Attribute-only access is deliberate: the exclusive owner still
            // forbids DATA reads. This is an identity anchor, not write denial.
            let reference = OpenOptions::new()
                .access_mode(FILE_READ_ATTRIBUTES)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(self.path())?;
            crate::require_single_link_handle(&reference)?;
            if crate::file_identity(&reference)? != self.identity() {
                return Err(error("Original desktop reference identity changed"));
            }
            checkpoint()?;
            gate.revalidate()?;
            self.revalidate()?;
            Ok((runtime, reference))
        })();
        let (runtime, reference) = match original {
            Ok(value) => value,
            Err(reason) => {
                return Err(Box::new(DesktopReadHandoffFailure::exclusive(reason, self)))
            }
        };
        let Self {
            file,
            original_directory,
        } = self;
        let OwnedRuntimeFile {
            file,
            path,
            identity,
            bytes,
            sha256,
            ..
        } = file;
        drop(file);
        let mut read = None;
        let verified = (|| {
            checkpoint()?;
            gate.revalidate()?;
            runtime.revalidate()?;
            crate::require_safe_path(&path)?;
            let file = OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(&path)?;
            read = Some(file);
            crate::require_single_link_handle(&reference)?;
            let file = read.as_mut().expect("Opened original read pin");
            crate::require_single_link_handle(file)?;
            if crate::file_identity(&reference)? != identity {
                return Err(error("Original desktop reference rebound"));
            }
            crate::runtime_files::read_handoff::exact(file, &path, &identity, bytes, &sha256)?;
            checkpoint()?;
            runtime.revalidate()?;
            gate.revalidate()?;
            Ok(())
        })();
        match verified {
            Ok(()) => Ok(RuntimeReadPin {
                file: read.take().expect("Verified original read pin"),
                path,
                identity,
                bytes,
                sha256,
            }),
            Err(reason) => Err(Box::new(DesktopReadHandoffFailure {
                reason,
                custody: Custody::Released {
                    _identity: reference,
                    _read: read,
                    _source: original_directory,
                    _runtime: runtime,
                },
            })),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture {
        _root: tempfile::TempDir,
        path: PathBuf,
        id: String,
        bytes: Vec<u8>,
        sha: String,
    }
    impl Fixture {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("winbridge-desktop.exe");
            let bytes = b"original approved desktop bytes".to_vec();
            std::fs::write(&path, &bytes).unwrap();
            std::fs::create_dir(root.path().join("update-state")).unwrap();
            let id = crate::file_identity(&File::open(&path).unwrap()).unwrap();
            let sha = format!("{:x}", Sha256::digest(&bytes));
            Self {
                _root: root,
                path,
                id,
                bytes,
                sha,
            }
        }
        fn gate(&self) -> DesktopLaunchGate {
            DesktopLaunchGate::try_acquire(&self.path.parent().unwrap().join("update-state"))
                .unwrap()
        }
        fn owner(&self) -> OwnedDesktopImage {
            OwnedDesktopImage::acquire(&self.path, &self.id, self.bytes.len() as u64, &self.sha)
                .unwrap()
        }
    }
    #[test]
    fn desktop_activation_read_handoff_verifies_same_object_and_keeps_original_gate() {
        let f = Fixture::new();
        let gate = f.gate();
        let mut pin = f
            .owner()
            .into_activation_read_pin_checked(&gate, || Ok(()))
            .unwrap();
        assert_eq!(pin.identity(), f.id);
        pin.revalidate().unwrap();
        assert!(File::open(&f.path).is_ok());
        assert!(OpenOptions::new().write(true).open(&f.path).is_err());
        assert!(std::fs::remove_file(&f.path).is_err());
        assert!(
            crate::desktop_launch_gate::DesktopPresenceLease::try_register(
                &f.path.parent().unwrap().join("update-state")
            )
            .is_err()
        );
        drop(gate);
        assert!(
            crate::desktop_launch_gate::DesktopPresenceLease::try_register(
                &f.path.parent().unwrap().join("update-state")
            )
            .is_ok()
        );
    }
    #[test]
    fn desktop_activation_read_handoff_retains_resources_on_wrong_gate_or_authority_loss() {
        for stop in [0, 1, 3, 4] {
            let f = Fixture::new();
            let gate = f.gate();
            // A gate in the image directory is the same runtime but the wrong
            // registration level; old fixtures accidentally accepted this.
            let other_gate = DesktopLaunchGate::try_acquire(f.path.parent().unwrap()).unwrap();
            let mut point = 0;
            let result = f.owner().into_activation_read_pin_checked(
                if stop == 0 { &other_gate } else { &gate },
                || {
                    point += 1;
                    if point == stop {
                        Err(error("Original authority expired"))
                    } else {
                        Ok(())
                    }
                },
            );
            let failure = match result {
                Err(failure) => failure,
                Ok(_) => panic!("Unexpected grant at {stop}"),
            };
            assert_eq!(
                failure.exclusive_owner_retained(),
                stop < 3,
                "checkpoint {stop}"
            );
            assert!(
                crate::desktop_launch_gate::DesktopPresenceLease::try_register(
                    &f.path.parent().unwrap().join("update-state")
                )
                .is_err()
            );
            if stop < 3 {
                assert!(File::open(&f.path).is_err());
            } else if stop == 4 {
                // Already acquired strict read custody survives the last error.
                assert!(OpenOptions::new().write(true).open(&f.path).is_err());
                assert!(std::fs::remove_file(&f.path).is_err());
            }
            drop(failure);
            assert!(File::open(&f.path).is_ok());
        }
    }
    #[test]
    fn desktop_activation_read_handoff_never_adopts_a_replacement_changed_bytes_or_writer() {
        for fault in 0..3 {
            let f = Fixture::new();
            let gate = f.gate();
            let mut point = 0;
            let mut writer = None;
            let result = f.owner().into_activation_read_pin_checked(&gate, || {
                point += 1;
                if point == 3 {
                    match fault {
                        0 => {
                            std::fs::rename(&f.path, f.path.with_extension("retained"))?;
                            std::fs::write(&f.path, &f.bytes)?;
                        }
                        1 => std::fs::write(&f.path, b"unapproved desktop mutation")?,
                        _ => {
                            writer = Some(
                                OpenOptions::new()
                                    .write(true)
                                    .share_mode(
                                        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                                    )
                                    .open(&f.path)?,
                            )
                        }
                    }
                }
                Ok(())
            });
            let failure = match result {
                Err(failure) => failure,
                Ok(_) => panic!("Foreign file/writer adopted: {fault}"),
            };
            assert!(!failure.exclusive_owner_retained());
            assert!(
                crate::desktop_launch_gate::DesktopPresenceLease::try_register(
                    &f.path.parent().unwrap().join("update-state")
                )
                .is_err()
            );
            if fault == 0 {
                assert_eq!(
                    crate::file_identity(&File::open(f.path.with_extension("retained")).unwrap())
                        .unwrap(),
                    f.id
                );
            }
            drop(writer);
            drop(failure);
        }
    }
}
