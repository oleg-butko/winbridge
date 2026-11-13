//! Materialized state-file custody only, not a backend freeze, saved GUI ACK or
//! exit authority. The GUI must keep its ORIGINAL DesktopDraftFreeze alongside
//! this pin and pass the file handle read by that freeze (None for virtual data).
use crate::source_files::{self, PinnedDirectory};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use winbridge_protocol::{DesktopDraftState, RuntimeImageEvidence, DESKTOP_STATE_FILE};

const MAX_BYTES: u64 = 1024 * 1024;
fn rejected(message: impl std::fmt::Display) -> io::Error {
    io::Error::other(message.to_string())
}
fn state(bytes: &[u8]) -> io::Result<DesktopDraftState> {
    if bytes.is_empty() || bytes.len() as u64 > MAX_BYTES {
        return Err(rejected("State file is empty or exceeds 1 MiB"));
    }
    let state: DesktopDraftState = serde_json::from_slice(bytes).map_err(rejected)?;
    if state.schema_version != 1 {
        return Err(rejected("Unsupported desktop state schema"));
    }
    Ok(state)
}
fn bytes(file: &mut File) -> io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(0))?;
    let mut result = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut result)?;
    if result.is_empty() || result.len() as u64 > MAX_BYTES {
        return Err(rejected("Materialized state length rejected"));
    }
    Ok(result)
}
fn open(path: &Path, write: bool) -> io::Result<File> {
    crate::require_safe_path(path)?;
    let mut options = OpenOptions::new();
    options.read(true).write(write);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        };
        options
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(rejected("Desktop state must be a regular file"));
    }
    crate::require_single_link_handle(&file)?;
    crate::require_safe_path(path)?;
    Ok(file)
}

/// A Windows handle denies later writes/deletion until dropped. Unix is a
/// development adapter and detects changes when revalidated. Never serialize
/// this object or rebuild it from a RuntimeImageEvidence/PID/history record.
#[must_use = "keep the state-file pin alongside the original backend freeze"]
pub struct PinnedDesktopStateFile {
    // Drop the actual file before releasing the directory pins.
    file: Mutex<File>,
    runtime: Arc<PinnedDirectory>,
    evidence: RuntimeImageEvidence,
}
impl PinnedDesktopStateFile {
    pub fn evidence(&self) -> &RuntimeImageEvidence {
        &self.evidence
    }
    pub fn require_current(&self) -> io::Result<()> {
        self.runtime.revalidate()?;
        let path = Path::new(&self.evidence.path);
        let mut file = self
            .file
            .lock()
            .map_err(|_| rejected("State pin lock poisoned"))?;
        crate::require_single_link_handle(&file)?;
        let current = open(path, false)?;
        if crate::file_identity(&current)? != self.evidence.file_identity
            || crate::file_identity(&file)? != self.evidence.file_identity
        {
            return Err(rejected("Original state file/path was replaced"));
        }
        let actual = bytes(&mut file)?;
        if actual.len() as u64 != self.evidence.bytes
            || format!("{:x}", Sha256::digest(&actual)) != self.evidence.sha256
        {
            return Err(rejected("Original saved state bytes changed"));
        }
        self.runtime.revalidate()
    }
}

/// `expected` is the serialized snapshot of the retained backend freeze, and
/// `original` is THAT freeze's original read handle. Existing files are never
/// rewritten. A virtual default is published create-only through staging.
/// Failure retains any created staging/final file and never acknowledges Save.
pub fn materialize(
    runtime: Arc<PinnedDirectory>,
    original: Option<&File>,
    expected: &[u8],
    save_id: &str,
) -> io::Result<PinnedDesktopStateFile> {
    if save_id.len() != 36
        || !save_id.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
            }
        })
    {
        return Err(rejected("Noncanonical save ID; no filesystem effect"));
    }
    let expected_state = state(expected)?;
    runtime.revalidate()?;
    let path = runtime.path().join(DESKTOP_STATE_FILE);
    let path_text = path
        .to_str()
        .ok_or_else(|| rejected("State path must be UTF-8"))?
        .to_owned();
    crate::require_safe_path(&path)?;
    let identity = if let Some(original) = original {
        crate::require_single_link_handle(original)?;
        crate::file_identity(original)?
    } else {
        if path.try_exists()? {
            return Err(rejected(
                "State appeared after virtual freeze; no adoption/overwrite",
            ));
        }
        let staging: PathBuf = runtime
            .path()
            .join(format!("desktop-state-save-{save_id}.tmp"));
        crate::require_safe_path(&staging)?;
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        (|| {
            let mut file = options.open(&staging)?;
            file.write_all(expected)?;
            file.sync_all()?;
            let identity = crate::file_identity(&file)?;
            drop(file);
            runtime.revalidate()?;
            source_files::move_new(&staging, &path)?;
            Ok::<_, io::Error>(identity)
        })()
        .map_err(|e| {
            rejected(format!(
                "State save {save_id} not confirmed; preserve staging/final files at {}: {e}",
                staging.display()
            ))
        })?
    };
    // Flush THAT actual file after publication, not only a former temporary
    // name. The close/reopen gap is checked by original identity and exact bytes.
    let mut writable = open(&path, true)?;
    if crate::file_identity(&writable)? != identity {
        return Err(rejected(
            "State file differs from original freeze/published default",
        ));
    }
    let actual = bytes(&mut writable)?;
    if state(&actual)? != expected_state {
        return Err(rejected("Materialized state differs from frozen forms"));
    }
    writable.sync_all()?;
    runtime.revalidate()?;
    drop(writable);
    let mut file = open(&path, false)?;
    if crate::file_identity(&file)? != identity || bytes(&mut file)? != actual {
        return Err(rejected(
            "State changed while taking its read pin; no saved ACK",
        ));
    }
    let pin = PinnedDesktopStateFile {
        file: Mutex::new(file),
        runtime,
        evidence: RuntimeImageEvidence {
            path: path_text,
            bytes: actual.len() as u64,
            sha256: format!("{:x}", Sha256::digest(&actual)),
            file_identity: identity,
            query_supported: false,
        },
    };
    pin.require_current()?;
    Ok(pin)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAVE_ID: &str = "ab234567-89ab-4cde-8f01-23456789abcd";
    struct Fixture {
        runtime: Arc<PinnedDirectory>,
        expected: Vec<u8>,
        _root: tempfile::TempDir,
    }
    impl Fixture {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let runtime = Arc::new(PinnedDirectory::acquire(root.path(), None).unwrap());
            let data = DesktopDraftState {
                schema_version: 1,
                drafts: vec![],
                delivery_drafts: vec![],
                workflow_profiles: vec![],
                notification_preferences: Default::default(),
                notification_cursors: vec![],
            };
            Self {
                runtime,
                expected: serde_json::to_vec(&data).unwrap(),
                _root: root,
            }
        }
        fn path(&self) -> PathBuf {
            self.runtime.path().join(DESKTOP_STATE_FILE)
        }
    }
    #[test]
    fn virtual_default_is_materialized_flushed_and_pinned_without_a_gui_or_exit_claim() {
        let f = Fixture::new();
        let pin = materialize(f.runtime.clone(), None, &f.expected, SAVE_ID).unwrap();
        pin.require_current().unwrap();
        assert_eq!(std::fs::read(f.path()).unwrap(), f.expected);
        assert_eq!(pin.evidence.bytes, f.expected.len() as u64);
        assert_eq!(
            pin.evidence.sha256,
            format!("{:x}", Sha256::digest(&f.expected))
        );
        assert!(!pin.evidence.query_supported);
        assert_eq!(std::fs::read_dir(f.runtime.path()).unwrap().count(), 1);
    }
    #[test]
    fn existing_state_keeps_its_original_identity_and_exact_formatting() {
        let f = Fixture::new();
        let mut actual = serde_json::to_vec_pretty(&state(&f.expected).unwrap()).unwrap();
        actual.extend_from_slice(b"\n  ");
        std::fs::write(f.path(), &actual).unwrap();
        let original = File::open(f.path()).unwrap();
        let identity = crate::file_identity(&original).unwrap();
        let pin = materialize(f.runtime.clone(), Some(&original), &f.expected, SAVE_ID).unwrap();
        assert_eq!(pin.evidence.file_identity, identity);
        assert_eq!(std::fs::read(f.path()).unwrap(), actual);
        pin.require_current().unwrap();
    }
    #[test]
    fn appeared_file_is_not_adopted_as_an_original_virtual_default() {
        let f = Fixture::new();
        std::fs::write(f.path(), &f.expected).unwrap();
        assert!(materialize(f.runtime.clone(), None, &f.expected, SAVE_ID).is_err());
        assert_eq!(std::fs::read(f.path()).unwrap(), f.expected);
        assert_eq!(std::fs::read_dir(f.runtime.path()).unwrap().count(), 1);
    }
    #[test]
    fn malformed_save_ids_do_not_create_files_and_partial_staging_is_never_adopted() {
        let f = Fixture::new();
        for id in ["../outside", "", "AB234567-89ab-4cde-8f01-23456789abcd"] {
            assert!(materialize(f.runtime.clone(), None, &f.expected, id).is_err());
        }
        assert_eq!(std::fs::read_dir(f.runtime.path()).unwrap().count(), 0);
        let staging = f
            .runtime
            .path()
            .join(format!("desktop-state-save-{SAVE_ID}.tmp"));
        std::fs::write(&staging, b"partial original save").unwrap();
        let error = materialize(f.runtime.clone(), None, &f.expected, SAVE_ID)
            .err()
            .unwrap();
        assert!(error.to_string().contains(staging.to_str().unwrap()));
        assert_eq!(std::fs::read(staging).unwrap(), b"partial original save");
        assert!(!f.path().exists());
    }
    #[test]
    fn same_bytes_at_replaced_name_do_not_replace_the_original_freeze_file() {
        let f = Fixture::new();
        std::fs::write(f.path(), &f.expected).unwrap();
        let original = File::open(f.path()).unwrap();
        std::fs::rename(f.path(), f.runtime.path().join("original-state-held.json")).unwrap();
        std::fs::write(f.path(), &f.expected).unwrap();
        assert!(materialize(f.runtime.clone(), Some(&original), &f.expected, SAVE_ID).is_err());
        assert_eq!(std::fs::read(f.path()).unwrap(), f.expected);
    }
    #[test]
    fn differing_forms_and_hardlinked_files_are_refused_without_rewriting_them() {
        let f = Fixture::new();
        let mut changed = state(&f.expected).unwrap();
        changed.notification_preferences.volume_percent = 17;
        let actual = serde_json::to_vec(&changed).unwrap();
        std::fs::write(f.path(), &actual).unwrap();
        let original = File::open(f.path()).unwrap();
        assert!(materialize(f.runtime.clone(), Some(&original), &f.expected, SAVE_ID).is_err());
        assert_eq!(std::fs::read(f.path()).unwrap(), actual);
        std::fs::hard_link(f.path(), f.runtime.path().join("state-alias.json")).unwrap();
        assert!(materialize(f.runtime.clone(), Some(&original), &actual, SAVE_ID).is_err());
        assert_eq!(std::fs::read(f.path()).unwrap(), actual);
    }
    #[cfg(windows)]
    #[test]
    fn original_windows_pin_denies_writes_and_deletion_until_released() {
        let f = Fixture::new();
        let pin = materialize(f.runtime.clone(), None, &f.expected, SAVE_ID).unwrap();
        assert_eq!(
            OpenOptions::new()
                .write(true)
                .open(f.path())
                .err()
                .unwrap()
                .raw_os_error(),
            Some(32)
        );
        assert_eq!(
            std::fs::remove_file(f.path()).unwrap_err().raw_os_error(),
            Some(32)
        );
        pin.require_current().unwrap();
        drop(pin);
        std::fs::write(f.path(), &f.expected).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn unix_development_pin_detects_later_writes_instead_of_claiming_windows_exclusion() {
        let f = Fixture::new();
        let pin = materialize(f.runtime.clone(), None, &f.expected, SAVE_ID).unwrap();
        let mut changed = state(&f.expected).unwrap();
        changed.notification_preferences.volume_percent = 19;
        std::fs::write(f.path(), serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(pin.require_current().is_err());
    }
}
