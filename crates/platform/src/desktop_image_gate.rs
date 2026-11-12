//! Deny new read/loader opens of one exact Windows image while allowing rename.
//! This does not attest old process exit, saved forms, installation authority or
//! a pathname after rebinding. The caller retains its own scope/directory pins.
use crate::source_files::PinnedDirectory;
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

const MAX_IMAGE_BYTES: u64 = 256 * 1024 * 1024;

/// Original held handle, not reconstructible from its identity/hash evidence.
/// Every ordinary read/execute open is excluded until this object is dropped.
/// Existing mappings/processes require their separate original exit proof.
pub struct DesktopImageExclusion {
    file: File,
    original_directory: PinnedDirectory,
    identity: String,
    bytes: u64,
    sha256: String,
}

fn require_regular(file: &File) -> io::Result<()> {
    let meta = file.metadata()?;
    if !meta.is_file() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other(
            "Regular non-reparse desktop image required",
        ));
    }
    crate::require_single_link_handle(file)
}

impl DesktopImageExclusion {
    /// Expected bytes/identity/hash come from the caller's already verified
    /// image. They select an object; they do not create update/launch permission.
    pub fn acquire(
        path: &Path,
        expected_identity: &str,
        expected_bytes: u64,
        expected_sha256: &str,
    ) -> io::Result<Self> {
        if expected_identity.is_empty()
            || expected_bytes == 0
            || expected_bytes > MAX_IMAGE_BYTES
            || expected_sha256.len() != 64
            || !expected_sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(io::Error::other("Invalid expected desktop image evidence"));
        }
        crate::require_safe_path(path)?;
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Desktop image parent missing"))?;
        let original_directory = PinnedDirectory::acquire(parent, None)?;
        let mut file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        require_regular(&file)?;
        let identity = crate::file_identity(&file)?;
        if identity != expected_identity || file.metadata()?.len() != expected_bytes {
            return Err(io::Error::other("Desktop image identity/length changed"));
        }
        // Read through the held handle: opening another data handle is denied
        // even to this process. No existing artifact pin may overlap acquisition.
        let mut digest = Sha256::new();
        let mut buffer = [0; 64 * 1024];
        let mut bytes = 0;
        loop {
            let count = file.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            bytes += count as u64;
            if bytes > expected_bytes {
                return Err(io::Error::other("Desktop image grew during exclusion"));
            }
            digest.update(&buffer[..count]);
        }
        let sha256 = format!("{:x}", digest.finalize());
        if bytes != expected_bytes || sha256 != expected_sha256 {
            return Err(io::Error::other("Desktop image hash changed"));
        }
        let guard = Self {
            file,
            original_directory,
            identity,
            bytes,
            sha256,
        };
        guard.require_at(path)?;
        Ok(guard)
    }

    /// Observe that a current name still denotes the held object. Attributes
    /// only; this never attempts another read/execute open or grants a move.
    pub fn require_at(&self, path: &Path) -> io::Result<()> {
        self.original_directory.revalidate()?;
        crate::require_safe_path(path)?;
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Desktop image parent missing"))?;
        let pin = PinnedDirectory::acquire(parent, None)?;
        let current = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        for file in [&self.file, &current] {
            require_regular(file)?;
            if crate::file_identity(file)? != self.identity || file.metadata()?.len() != self.bytes
            {
                return Err(io::Error::other("Desktop image name/identity changed"));
            }
        }
        pin.revalidate()?;
        self.original_directory.revalidate()
    }

    pub fn identity(&self) -> &str {
        &self.identity
    }

    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{error::Error as _, path::PathBuf, thread, time::Duration, time::Instant};

    struct Fixture {
        root: PathBuf,
        image: PathBuf,
        identity: String,
        bytes: u64,
        sha256: String,
    }
    impl Fixture {
        fn new() -> Self {
            let root = tempfile::Builder::new()
                .prefix("winbridge-retained-image-exclusion-")
                .tempdir()
                .unwrap()
                .keep();
            std::fs::write(root.join("README.storage.txt"), b"WinBridge retained image exclusion proof. Preserve original PID/Job/context and partial logs. Unknown process exit never authorizes replay or cleanup.\n").unwrap();
            let image = root.join("probe.exe");
            std::fs::copy(std::env::current_exe().unwrap(), &image).unwrap();
            let content = std::fs::read(&image).unwrap();
            let identity = crate::file_identity(&File::open(&image).unwrap()).unwrap();
            Self {
                root,
                image,
                identity,
                bytes: content.len() as u64,
                sha256: format!("{:x}", Sha256::digest(content)),
            }
        }
        fn gate(&self) -> DesktopImageExclusion {
            self.gate_after_sharing(|| {})
        }
        fn gate_after_sharing(&self, mut sharing_observed: impl FnMut()) -> DesktopImageExclusion {
            use std::io::Write as _;
            let mut trace = File::create_new(self.root.join("gate-acquisition.jsonl")).unwrap();
            let started = Instant::now();
            // Original process exit/empty Job does not promise that all other
            // readers or image-section teardown have already released the file.
            // Wait only for this SAME identity/hash, never relaunch the baseline.
            // This is test observation, not an updater deadline or permission.
            let until = started + Duration::from_secs(10);
            loop {
                let result = DesktopImageExclusion::acquire(
                    &self.image,
                    &self.identity,
                    self.bytes,
                    &self.sha256,
                );
                let code = result.as_ref().err().and_then(io::Error::raw_os_error);
                writeln!(
                    trace,
                    "{}",
                    serde_json::json!({
                        "elapsedMs":started.elapsed().as_millis(),"acquired":result.is_ok(),
                        "nativeError":code,"image":self.image,"fileIdentity":self.identity,
                        "imageSha256":self.sha256,"processReplay":false
                    })
                )
                .unwrap();
                match result {
                    Ok(gate) => {
                        trace.sync_all().unwrap();
                        return gate;
                    }
                    Err(_) if code == Some(32) && Instant::now() < until => {
                        sharing_observed();
                        thread::sleep(Duration::from_millis(20));
                    }
                    Err(error) => {
                        trace.sync_all().unwrap();
                        panic!(
                            "Same-image guard unavailable, no process replay; retain {}: {error}",
                            self.root.display()
                        );
                    }
                }
            }
        }
        fn load_suspended_and_retire(&self, image: &Path, phase: &str) -> (bool, Option<i32>) {
            let job = format!(
                "WinBridge-image-exclusion-{}-{}-{phase}",
                std::process::id(),
                self.root.file_name().unwrap().to_string_lossy()
            );
            let command = winbridge_protocol::ResolvedCommand {
                executable: image.to_string_lossy().into(),
                arguments: vec!["--help".into()],
                working_directory: self.root.to_string_lossy().into(),
                timeout_ms: 30000,
            };
            match crate::ManagedChild::prepare_atomic_executable(&command, Some(&job), None) {
                Err(error) => {
                    let code = error
                        .source()
                        .and_then(|source| source.downcast_ref::<io::Error>())
                        .and_then(io::Error::raw_os_error);
                    std::fs::write(self.root.join(format!("{phase}.json")), serde_json::to_vec(&serde_json::json!({
                        "processCreated":false,"noProcessCreated":error.no_process_created,
                        "error":error.to_string(),"nativeError":code,"jobName":job,"image":image,"imageSha256":self.sha256
                    })).unwrap()).unwrap();
                    assert!(error.no_process_created);
                    (false, code)
                }
                Ok((mut child, mut out, mut err)) => {
                    eprintln!(
                        "Image exclusion probe {phase}: original PID {} Job {job}; retained {}",
                        child.id(),
                        self.root.display()
                    );
                    let context = std::fs::write(self.root.join(format!("{phase}.json")), serde_json::to_vec(&serde_json::json!({
                        "processCreated":true,"processId":child.id(),"identity":child.identity(),
                        "jobName":job,"image":image,"imageSha256":self.sha256,"resumeRequested":false
                    })).unwrap());
                    // Never resume this disposable child. Only this original
                    // owner terminates its atomic Job and confirms real exit.
                    let termination = child.terminate_tree();
                    let until = Instant::now() + Duration::from_secs(10);
                    let closed = loop {
                        if matches!(child.try_wait(), Ok(Some(_)))
                            && child.tree_is_empty().unwrap_or(false)
                        {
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
                            "Original process/Job exit unconfirmed; retain {}",
                            self.root.display()
                        );
                    }
                    let mut stdout =
                        File::create_new(self.root.join(format!("{phase}-stdout.log"))).unwrap();
                    let mut stderr =
                        File::create_new(self.root.join(format!("{phase}-stderr.log"))).unwrap();
                    io::copy(&mut out, &mut stdout).unwrap();
                    io::copy(&mut err, &mut stderr).unwrap();
                    context.unwrap();
                    termination.unwrap();
                    std::fs::write(
                        self.root.join(format!("{phase}-retired")),
                        b"original process exited; Job empty; never resumed",
                    )
                    .unwrap();
                    (true, None)
                }
            }
        }
    }

    #[test]
    fn exact_image_blocks_loader_before_and_after_rename_until_original_guard_drops() {
        let f = Fixture::new();
        assert_eq!(
            f.load_suspended_and_retire(&f.image, "baseline"),
            (true, None)
        );
        let gate = f.gate();
        assert_eq!(gate.identity(), f.identity);
        assert_eq!(gate.bytes(), f.bytes);
        assert_eq!(gate.sha256(), f.sha256);
        assert_eq!(File::open(&f.image).unwrap_err().raw_os_error(), Some(32));
        assert_eq!(
            f.load_suspended_and_retire(&f.image, "held"),
            (false, Some(32))
        );
        let moved = f.root.join("moved.exe");
        std::fs::rename(&f.image, &moved).unwrap();
        assert!(gate.require_at(&f.image).is_err());
        gate.require_at(&moved).unwrap();
        assert_eq!(
            f.load_suspended_and_retire(&moved, "moved-held"),
            (false, Some(32))
        );
        drop(gate);
        assert_eq!(
            f.load_suspended_and_retire(&moved, "released"),
            (true, None)
        );
        assert_eq!(
            format!("{:x}", Sha256::digest(std::fs::read(moved).unwrap())),
            f.sha256
        );
    }

    #[test]
    fn busy_read_handle_must_release_before_same_image_guard_can_be_acquired() {
        let f = Fixture::new();
        let reader = File::open(&f.image).unwrap();
        let (release, receive) = std::sync::mpsc::channel();
        let holder = thread::spawn(move || {
            let released = receive.recv_timeout(Duration::from_secs(10));
            drop(reader);
            assert!(
                released.is_ok(),
                "No sharing failure observed before guard acquisition"
            );
        });
        let mut release = Some(release);
        let gate = f.gate_after_sharing(|| {
            if let Some(release) = release.take() {
                release.send(()).unwrap();
            }
        });
        holder.join().unwrap();
        assert_eq!(gate.identity(), f.identity);
        assert_eq!(gate.sha256(), f.sha256);
        let trace = std::fs::read_to_string(f.root.join("gate-acquisition.jsonl")).unwrap();
        let events: Vec<serde_json::Value> = trace
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert!(events
            .iter()
            .any(|row| row["nativeError"] == 32 && row["acquired"] == false));
        assert_eq!(events.last().unwrap()["acquired"], true);
        assert!(events.iter().all(|row| row["processReplay"] == false));
    }

    #[test]
    fn mismatched_identity_length_and_hash_release_every_failed_acquisition() {
        let f = Fixture::new();
        for (identity, bytes, sha256) in [
            ("wrong", f.bytes, f.sha256.as_str()),
            (f.identity.as_str(), f.bytes + 1, f.sha256.as_str()),
            (
                f.identity.as_str(),
                f.bytes,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            (f.identity.as_str(), f.bytes, "invalid"),
        ] {
            assert!(DesktopImageExclusion::acquire(&f.image, identity, bytes, sha256).is_err());
            File::open(&f.image).unwrap();
        }
        f.gate().require_at(&f.image).unwrap();
    }

    #[test]
    fn hardlink_and_rebound_name_never_match_a_held_image() {
        let f = Fixture::new();
        let other = f.root.join("other.exe");
        std::fs::hard_link(&f.image, &other).unwrap();
        assert!(DesktopImageExclusion::acquire(&f.image, &f.identity, f.bytes, &f.sha256).is_err());
        // Separate fresh fixture: the linked case is retained, not cleaned to
        // mint a new permission from previously refused evidence.
        let f = Fixture::new();
        let gate = f.gate();
        let moved = f.root.join("moved.exe");
        std::fs::rename(&f.image, &moved).unwrap();
        std::fs::copy(std::env::current_exe().unwrap(), &f.image).unwrap();
        assert!(gate.require_at(&f.image).is_err());
        gate.require_at(&moved).unwrap();
    }
}
