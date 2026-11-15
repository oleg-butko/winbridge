//! Physical launch exclusion for cooperating desktop binaries. This is not an
//! update grant, a saved-forms receipt, or proof that an old process has exited.
use crate::source_files::PinnedDirectory;
use std::{
    fs::{File, OpenOptions},
    io,
    path::{Path, PathBuf},
};

const FILE_NAME: &str = "desktop-launch.lock";

struct HeldLease {
    directory: PinnedDirectory,
    path: PathBuf,
    file: File,
    identity: String,
}

/// Keep this alive from before reading desktop state until process exit.
/// Only binaries that implement this registration cooperate with the gate.
pub struct DesktopPresenceLease(HeldLease);

/// Keep this alive across cutover. It only excludes cooperating registrations:
/// callers must separately prove compatibility, save completion and actual exit.
pub struct DesktopLaunchGate(HeldLease);

fn open(path: &Path, create: bool) -> io::Result<File> {
    crate::require_safe_path(path)?;
    let mut options = OpenOptions::new();
    options
        .read(true)
        .write(true)
        .create(create)
        .truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE,
        };
        // Other holders may open the same file, but cannot replace its name.
        options
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() || file.metadata()?.len() != 0 {
        return Err(io::Error::other("Expected an empty regular desktop lease"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if file.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("Reparse desktop lease refused"));
        }
    }
    crate::require_single_link_handle(&file)?;
    Ok(file)
}

impl HeldLease {
    fn acquire(directory: &Path, exclusive: bool) -> io::Result<Self> {
        let pin = PinnedDirectory::acquire(directory, None)?;
        let path = directory.join(FILE_NAME);
        let file = open(&path, true)?;
        if exclusive {
            fs2::FileExt::try_lock_exclusive(&file)?;
        } else {
            fs2::FileExt::try_lock_shared(&file)?;
        }
        let identity = crate::file_identity(&file)?;
        let lease = Self {
            directory: pin,
            path,
            file,
            identity,
        };
        lease.revalidate()?;
        Ok(lease)
    }

    fn revalidate(&self) -> io::Result<()> {
        self.directory.revalidate()?;
        crate::require_single_link_handle(&self.file)?;
        let current = open(&self.path, false)?;
        if crate::file_identity(&self.file)? != self.identity
            || crate::file_identity(&current)? != self.identity
        {
            return Err(io::Error::other("Desktop lease path/identity changed"));
        }
        self.directory.revalidate()
    }
}

impl DesktopPresenceLease {
    pub fn try_register(directory: &Path) -> io::Result<Self> {
        HeldLease::acquire(directory, false).map(Self)
    }

    pub fn revalidate(&self) -> io::Result<()> {
        self.0.revalidate()
    }
}

impl DesktopLaunchGate {
    pub fn try_acquire(directory: &Path) -> io::Result<Self> {
        HeldLease::acquire(directory, true).map(Self)
    }

    pub fn revalidate(&self) -> io::Result<()> {
        self.0.revalidate()
    }

    #[cfg(windows)]
    pub(crate) fn pin_runtime_directory(&self, path: &Path) -> io::Result<PinnedDirectory> {
        self.revalidate()?;
        let pin = PinnedDirectory::acquire(path, None)?;
        // Desktop registration lives below the installed images. The original
        // gate pins this entire ancestor chain against replacement.
        if pin.path().join("update-state") != self.0.directory.path() {
            return Err(io::Error::other(
                "Desktop handoff belongs to another launch runtime",
            ));
        }
        self.revalidate()?;
        pin.revalidate()?;
        Ok(pin)
    }
}

#[cfg(test)]
#[test]
#[ignore = "Owned child helper only; requires a fresh explicit lease probe cwd"]
fn process_presence_probe() {
    let root = std::env::current_dir().unwrap();
    assert_eq!(
        std::fs::read(root.join("lease-probe-input")).unwrap(),
        b"WinBridge desktop lease process probe v1"
    );
    let _lease = DesktopPresenceLease::try_register(&root).unwrap();
    std::fs::write(root.join("lease-probe-ready"), b"registered").unwrap();
    // Parent observes this same process, then terminates its original owned Job.
    std::thread::sleep(std::time::Duration::from_secs(30));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registrations_block_cutover_until_every_original_handle_is_released() {
        let root = tempfile::tempdir().unwrap();
        let first = DesktopPresenceLease::try_register(root.path()).unwrap();
        let second = DesktopPresenceLease::try_register(root.path()).unwrap();
        assert!(DesktopLaunchGate::try_acquire(root.path()).is_err());
        drop(first);
        assert!(DesktopLaunchGate::try_acquire(root.path()).is_err());
        second.revalidate().unwrap();
        drop(second);
        DesktopLaunchGate::try_acquire(root.path())
            .unwrap()
            .revalidate()
            .unwrap();
    }

    #[test]
    fn held_gate_excludes_new_registrations_and_release_keeps_the_same_lock_file() {
        let root = tempfile::tempdir().unwrap();
        let gate = DesktopLaunchGate::try_acquire(root.path()).unwrap();
        let identity =
            crate::file_identity(&File::open(root.path().join(FILE_NAME)).unwrap()).unwrap();
        assert!(DesktopPresenceLease::try_register(root.path()).is_err());
        assert!(DesktopLaunchGate::try_acquire(root.path()).is_err());
        gate.revalidate().unwrap();
        drop(gate);
        let presence = DesktopPresenceLease::try_register(root.path()).unwrap();
        assert_eq!(presence.0.identity, identity);
        presence.revalidate().unwrap();
    }

    #[test]
    fn non_owned_destinations_are_preserved_without_registration() {
        for directory in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join(FILE_NAME);
            if directory {
                std::fs::create_dir(&path).unwrap();
            } else {
                std::fs::write(&path, b"manual state").unwrap();
            }
            assert!(DesktopPresenceLease::try_register(root.path()).is_err());
            assert!(DesktopLaunchGate::try_acquire(root.path()).is_err());
            if directory {
                assert!(path.is_dir());
            } else {
                assert_eq!(std::fs::read(path).unwrap(), b"manual state");
            }
        }
        let root = tempfile::tempdir().unwrap();
        let outside = root.path().join("outside");
        std::fs::write(&outside, b"").unwrap();
        std::fs::hard_link(&outside, root.path().join(FILE_NAME)).unwrap();
        assert!(DesktopPresenceLease::try_register(root.path()).is_err());
        assert!(DesktopLaunchGate::try_acquire(root.path()).is_err());
        assert_eq!(std::fs::read(outside).unwrap(), b"");
    }

    #[test]
    fn replacement_is_denied_on_windows_and_detected_on_development_unix() {
        let root = tempfile::tempdir().unwrap();
        let gate = DesktopLaunchGate::try_acquire(root.path()).unwrap();
        let path = root.path().join(FILE_NAME);
        let result = std::fs::rename(&path, root.path().join("moved"));
        if cfg!(windows) {
            assert!(result.is_err());
            gate.revalidate().unwrap();
        } else {
            result.unwrap();
            std::fs::write(path, b"").unwrap();
            assert!(gate.revalidate().is_err());
        }
    }

    #[test]
    fn original_owned_process_exit_releases_presence_without_an_unlock_command() {
        use sha2::{Digest, Sha256};
        use std::{thread, time::Duration, time::Instant};

        // Keep context/logs even after failure; never erase an unknown child.
        let root = tempfile::Builder::new()
            .prefix("winbridge-retained-desktop-lease-process-")
            .tempdir()
            .unwrap()
            .keep();
        std::fs::write(
            root.join("README.storage.txt"),
            b"WinBridge retained lease process proof. Contains image/PID/Job context and partial logs. Do not remove until original process/tree exit has been reviewed. An absent success marker does not authorize reuse or deletion.\n",
        )
        .unwrap();
        std::fs::write(
            root.join("lease-probe-input"),
            b"WinBridge desktop lease process probe v1",
        )
        .unwrap();
        let image = std::env::current_exe().unwrap();
        let image_sha256 = format!("{:x}", Sha256::digest(std::fs::read(&image).unwrap()));
        let job = format!(
            "WinBridge-desktop-lease-{}-{}",
            std::process::id(),
            root.file_name().unwrap().to_string_lossy()
        );
        let command = winbridge_protocol::ResolvedCommand {
            executable: image.to_string_lossy().into(),
            arguments: vec![
                "--ignored".into(),
                "--exact".into(),
                "desktop_launch_gate::process_presence_probe".into(),
                "--nocapture".into(),
            ],
            working_directory: root.to_string_lossy().into(),
            timeout_ms: 30000,
        };
        let stdout = File::create_new(root.join("child-stdout.log")).unwrap();
        let stderr = File::create_new(root.join("child-stderr.log")).unwrap();
        std::fs::write(
            root.join("input.json"),
            serde_json::to_vec(&serde_json::json!({
                "image":image,"imageSha256":image_sha256,"jobName":job,
                "command":command,"updateAuthorityGranted":false
            }))
            .unwrap(),
        )
        .unwrap();
        let (mut child, mut out, mut err) =
            crate::ManagedChild::prepare_atomic_executable(&command, Some(&job), None)
                .unwrap_or_else(|error| panic!("Retained {}: {error}", root.display()));
        let out = thread::spawn(move || std::io::copy(&mut out, &mut { stdout }));
        let err = thread::spawn(move || std::io::copy(&mut err, &mut { stderr }));
        let admitted = (|| -> io::Result<()> {
            std::fs::write(
                root.join("process.json"),
                serde_json::to_vec(&serde_json::json!({
                    "pid":child.id(),"identity":child.identity(),"jobName":job
                }))?,
            )?;
            child.resume()?;
            let until = Instant::now() + Duration::from_secs(10);
            loop {
                if std::fs::read(root.join("lease-probe-ready"))
                    .ok()
                    .as_deref()
                    == Some(b"registered")
                {
                    break;
                }
                if child.try_wait()?.is_some() || Instant::now() >= until {
                    return Err(io::Error::other("Owned registration did not become ready"));
                }
                thread::sleep(Duration::from_millis(10));
            }
            if DesktopLaunchGate::try_acquire(&root).is_ok() {
                return Err(io::Error::other(
                    "Live registered child did not exclude gate",
                ));
            }
            Ok(())
        })();
        // On every outcome, reconcile the same owned process and complete Job.
        let termination = child.terminate_tree();
        let until = Instant::now() + Duration::from_secs(10);
        let closed = loop {
            if matches!(child.try_wait(), Ok(Some(_))) && child.tree_is_empty().unwrap_or(false) {
                break true;
            }
            if Instant::now() >= until {
                break false;
            }
            thread::sleep(Duration::from_millis(10));
        };
        if !closed {
            child.close_unconfirmed();
            panic!(
                "Owned exit unconfirmed; retain {} and do not reuse the probe",
                root.display()
            );
        }
        out.join().unwrap().unwrap();
        err.join().unwrap().unwrap();
        termination.unwrap();
        admitted.unwrap_or_else(|error| panic!("Retained {}: {error}", root.display()));
        DesktopLaunchGate::try_acquire(&root)
            .unwrap()
            .revalidate()
            .unwrap();
        std::fs::write(
            root.join("owned-exit-confirmed"),
            b"process exited; Job empty",
        )
        .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlink_never_registers_or_changes_its_target() {
        let root = tempfile::tempdir().unwrap();
        let outside = root.path().join("outside");
        std::fs::write(&outside, b"outside state").unwrap();
        std::os::unix::fs::symlink(&outside, root.path().join(FILE_NAME)).unwrap();
        assert!(DesktopPresenceLease::try_register(root.path()).is_err());
        assert!(DesktopLaunchGate::try_acquire(root.path()).is_err());
        assert_eq!(std::fs::read(outside).unwrap(), b"outside state");
    }
}
