//! Handles to existing local state, never a create/migrate/cleanup operation.
use std::{
    fs::{File, OpenOptions},
    io,
    path::{Path, PathBuf},
};
use winbridge_protocol::update::WorkerShutdownState;
#[path = "state_handoff.rs"]
mod handoff;
pub use handoff::{ReleasedShutdownState, ShutdownStateReleaseFailure, ShutdownStateReleasePhase};

pub struct ShutdownStatePins {
    path: PathBuf,
    directory: File,
    #[cfg(windows)]
    directory_chain: winbridge_platform::source_files::PinnedDirectory,
    journal: File,
    instance: File,
    observation: WorkerShutdownState,
}
pub struct LockedShutdownState {
    pins: ShutdownStatePins,
}
/// Readonly inspection cannot acquire the instance lock or turn into a writer.
pub struct ShutdownStateObservation {
    pins: ShutdownStatePins,
}
fn open(path: &Path, directory: bool, write: bool) -> io::Result<File> {
    if directory {
        return winbridge_platform::source_files::pin_directory_handle(path);
    }
    winbridge_platform::require_safe_path(path)?;
    winbridge_platform::require_local_disk(path)?;
    let mut opts = OpenOptions::new();
    opts.read(true).write(write);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
        // Retain names throughout the proof; SQLite can still read/write WAL.
        opts.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    let file = opts.open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(io::Error::other("Unexpected shutdown state file type"));
    }
    winbridge_platform::require_safe_path(path)?;
    Ok(file)
}
impl ShutdownStatePins {
    pub fn capture(path: &Path) -> io::Result<Self> {
        Self::capture_with(path, true)
    }
    fn capture_with(path: &Path, lock_write: bool) -> io::Result<Self> {
        winbridge_platform::require_local_path_prefix(path)?;
        winbridge_platform::require_safe_path(path)?;
        winbridge_platform::require_local_disk(path)?;
        let path = path.canonicalize()?;
        let directory = open(&path, true, false)?;
        let directory_identity = winbridge_platform::file_identity(&directory)?;
        #[cfg(windows)]
        let directory_chain = winbridge_platform::source_files::PinnedDirectory::acquire(
            &path,
            Some(&directory_identity),
        )?;
        let journal = open(&path.join("journal.sqlite"), false, false)?;
        // Missing worker.lock is an error, never a reason to create a new lock.
        let instance = open(&path.join("worker.lock"), false, lock_write)?;
        let observation = WorkerShutdownState {
            state_directory: path
                .to_str()
                .ok_or_else(|| io::Error::other("Shutdown state path must be UTF-8"))?
                .into(),
            directory_identity,
            journal_identity: winbridge_platform::file_identity(&journal)?,
            lock_identity: winbridge_platform::file_identity(&instance)?,
        };
        if observation.directory_identity == observation.journal_identity
            || observation.directory_identity == observation.lock_identity
            || observation.journal_identity == observation.lock_identity
        {
            return Err(io::Error::other(
                "Shutdown state identities must be distinct",
            ));
        }
        let pins = Self {
            path,
            directory,
            #[cfg(windows)]
            directory_chain,
            journal,
            instance,
            observation,
        };
        pins.revalidate()?;
        Ok(pins)
    }
    pub fn observation(&self) -> &WorkerShutdownState {
        &self.observation
    }
    pub fn revalidate(&self) -> io::Result<()> {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
            // Initial capture verified the complete names. The ancestor chain
            // and both file handles deny DELETE sharing throughout custody,
            // including ReleasedShutdownState. SQLite writes remain allowed.
            self.directory_chain.revalidate_held_chain()?;
            if self.directory_chain.path() != self.path.as_path()
                || self.directory_chain.identity() != self.observation.directory_identity
            {
                return Err(io::Error::other("State directory chain differs"));
            }
            for (file, expected, directory) in [
                (&self.directory, &self.observation.directory_identity, true),
                (&self.journal, &self.observation.journal_identity, false),
                (&self.instance, &self.observation.lock_identity, false),
            ] {
                let metadata = file.metadata()?;
                if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
                    || (if directory {
                        !metadata.is_dir()
                    } else {
                        !metadata.is_file()
                    })
                    || winbridge_platform::file_identity(file)? != *expected
                {
                    return Err(io::Error::other("Held shutdown state object changed"));
                }
            }
        }
        #[cfg(not(windows))]
        {
            for (path, held, expected, directory) in [
                (
                    self.path.clone(),
                    &self.directory,
                    &self.observation.directory_identity,
                    true,
                ),
                (
                    self.path.join("journal.sqlite"),
                    &self.journal,
                    &self.observation.journal_identity,
                    false,
                ),
                (
                    self.path.join("worker.lock"),
                    &self.instance,
                    &self.observation.lock_identity,
                    false,
                ),
            ] {
                // open validates the path before and after obtaining the new
                // handle. The retained handle and current name must both match.
                if winbridge_platform::file_identity(held)? != *expected
                    || winbridge_platform::file_identity(&open(&path, directory, false)?)?
                        != *expected
                {
                    return Err(io::Error::other(
                        "Shutdown state path or held file was rebound",
                    ));
                }
            }
        }
        Ok(())
    }
    /// The caller must separately prove exact process exit. This guard alone
    /// neither stops a worker nor grants runtime replacement/startup authority.
    pub fn try_lock(self) -> io::Result<LockedShutdownState> {
        self.revalidate()?;
        fs2::FileExt::try_lock_exclusive(&self.instance)?;
        self.revalidate()?;
        Ok(LockedShutdownState { pins: self })
    }
}
impl LockedShutdownState {
    pub fn observation(&self) -> &WorkerShutdownState {
        self.pins.observation()
    }
    pub fn revalidate(&self) -> io::Result<()> {
        self.pins.revalidate()
    }
}
impl ShutdownStateObservation {
    pub fn capture(path: &Path) -> io::Result<Self> {
        Ok(Self {
            pins: ShutdownStatePins::capture_with(path, false)?,
        })
    }
    pub fn observation(&self) -> &WorkerShutdownState {
        self.pins.observation()
    }
    pub fn revalidate(&self) -> io::Result<()> {
        self.pins.revalidate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[cfg(windows)]
    #[test]
    fn empty_state_directory_pin_itself_excludes_rename_without_child_file_assistance() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("empty-state");
        let moved = root.path().join("moved-state");
        fs::create_dir(&path).unwrap();
        let pin = open(&path, true, false).unwrap();
        assert!(fs::rename(&path, &moved).is_err());
        drop(pin);
        fs::rename(&path, &moved).unwrap();
    }
    #[test]
    fn state_pin_never_creates_files_and_existing_owner_blocks_lock_until_release() {
        let root = tempfile::tempdir().unwrap();
        assert!(ShutdownStatePins::capture(root.path()).is_err());
        assert!(!root.path().join("journal.sqlite").exists());
        fs::write(
            root.path().join("journal.sqlite"),
            b"not read as SQLite by this adapter",
        )
        .unwrap();
        assert!(ShutdownStatePins::capture(root.path()).is_err());
        assert!(!root.path().join("worker.lock").exists());
        let owner = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(root.path().join("worker.lock"))
            .unwrap();
        fs2::FileExt::try_lock_exclusive(&owner).unwrap();
        let pins = ShutdownStatePins::capture(root.path()).unwrap();
        let expected = pins.observation().clone();
        assert!(pins.try_lock().is_err());
        drop(owner);
        let guard = ShutdownStatePins::capture(root.path())
            .unwrap()
            .try_lock()
            .unwrap();
        assert_eq!(guard.observation(), &expected);
        guard.revalidate().unwrap();
        // Acquiring the same name again must not bypass the held instance lock.
        assert!(ShutdownStatePins::capture(root.path())
            .unwrap()
            .try_lock()
            .is_err());
        drop(guard);
        ShutdownStatePins::capture(root.path())
            .unwrap()
            .try_lock()
            .unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn state_pin_rejects_rebound_names_and_linked_state() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        for name in ["journal.sqlite", "worker.lock"] {
            fs::write(root.path().join(name), b"").unwrap();
        }
        for name in ["journal.sqlite", "worker.lock"] {
            let pins = ShutdownStatePins::capture(root.path()).unwrap();
            let original = root.path().join(name);
            let moved = root.path().join(format!("{name}.original"));
            fs::rename(&original, &moved).unwrap();
            fs::write(&original, b"").unwrap();
            assert!(pins.revalidate().is_err());
            assert!(pins.try_lock().is_err());
            fs::remove_file(&original).unwrap();
            fs::rename(moved, original).unwrap();
        }
        let alias = root.path().with_extension("alias");
        symlink(root.path(), &alias).unwrap();
        assert!(ShutdownStatePins::capture(&alias).is_err());
        fs::remove_file(alias).unwrap();
        fs::hard_link(
            root.path().join("worker.lock"),
            root.path().join("alias.lock"),
        )
        .unwrap();
        assert!(ShutdownStatePins::capture(root.path()).is_err());
    }
    #[cfg(windows)]
    #[test]
    fn state_pin_blocks_windows_rename_until_all_observation_handles_are_dropped() {
        let root = tempfile::tempdir().unwrap();
        for name in ["journal.sqlite", "worker.lock"] {
            fs::write(root.path().join(name), b"").unwrap();
        }
        let pins = ShutdownStatePins::capture(root.path()).unwrap();
        for name in ["journal.sqlite", "worker.lock"] {
            assert!(fs::rename(
                root.path().join(name),
                root.path().join(format!("{name}.moved"))
            )
            .is_err());
        }
        pins.revalidate().unwrap();
        drop(pins);
        fs::rename(
            root.path().join("worker.lock"),
            root.path().join("worker.lock.moved"),
        )
        .unwrap();
    }
    #[cfg(windows)]
    #[test]
    fn state_pin_keeps_ancestor_names_and_allows_live_journal_writes() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("parent");
        let state = parent.join("state");
        fs::create_dir_all(&state).unwrap();
        for name in ["journal.sqlite", "worker.lock"] {
            fs::write(state.join(name), b"fixture").unwrap();
        }
        let pins = ShutdownStatePins::capture(&state).unwrap();
        let moved = root.path().join("moved");
        assert!(fs::rename(&parent, &moved).is_err());
        fs::write(
            state.join("journal.sqlite"),
            b"live data changes are permitted",
        )
        .unwrap();
        pins.revalidate().unwrap();
        drop(pins);
        fs::rename(&parent, &moved).unwrap();
        assert_eq!(
            fs::read(moved.join("state/journal.sqlite")).unwrap(),
            b"live data changes are permitted"
        );
    }
    /// Opt-in readonly probe of the designated TEST state; no lock acquisition,
    /// SQLite connection, mutation, task dispatch or process control.
    #[cfg(windows)]
    #[test]
    #[ignore = "requires the retained runtime-test-204 state"]
    fn native_state_pin_idle_cost() {
        use std::time::Instant;
        let path = std::env::var_os("WINBRIDGE_STATE_PIN_BENCHMARK").expect("explicit TEST path");
        let path = std::path::PathBuf::from(path).canonicalize().unwrap();
        assert_eq!(
            path,
            std::path::Path::new(r"K:\_proj-26\winbridge\runtime-test-204\state")
                .canonicalize()
                .unwrap()
        );
        let capture = Instant::now();
        let pin = ShutdownStateObservation::capture(&path).unwrap();
        let capture_ms = capture.elapsed().as_secs_f64() * 1000.0;
        let before = winbridge_platform::infrastructure::current_thread_cpu_time().unwrap();
        let started = Instant::now();
        for _ in 0..64 {
            pin.revalidate().unwrap();
        }
        let elapsed = started.elapsed();
        let after = winbridge_platform::infrastructure::current_thread_cpu_time().unwrap();
        println!(
            "STATE_PIN_BENCHMARK {}",
            serde_json::json!({
                "schemaVersion":1,"readOnly":true,"iterations":64,"captureMs":capture_ms,
                "wallMs":elapsed.as_secs_f64()*1000.0,
                "kernelMs":(after.0-before.0).as_secs_f64()*1000.0,
                "userMs":(after.1-before.1).as_secs_f64()*1000.0,
                "state":pin.observation(),
            })
        );
    }
}
