//! Actual form-file custody coupled to the original in-process write barrier.
//! This object proves neither renderer drainage nor updater authority/OS exit.
use std::{path::Path, sync::Arc};
use winbridge_core::desktop_state::{DesktopDraftFreeze, DESKTOP_STATE_FILE};
use winbridge_platform::{
    desktop_state_file::{self, PinnedDesktopStateFile},
    source_files::PinnedDirectory,
};
use winbridge_protocol::RuntimeImageEvidence;

pub struct StateRuntime(pub Result<Arc<PinnedDirectory>, String>);
impl StateRuntime {
    pub fn new(runtime: &Path) -> Self {
        Self(
            PinnedDirectory::acquire(runtime, None)
                .map(Arc::new)
                .map_err(|e| e.to_string()),
        )
    }
}

#[must_use = "retain this original object until exit, or drop it to resume editing"]
pub struct SavedDesktopState {
    // Release the Windows deny-write/delete handle BEFORE unlocking writers.
    file: PinnedDesktopStateFile,
    freeze: DesktopDraftFreeze,
}
impl SavedDesktopState {
    pub fn capture(
        runtime: Arc<PinnedDirectory>,
        freeze: DesktopDraftFreeze,
        save_id: &str,
    ) -> Result<Self, String> {
        runtime.revalidate().map_err(|e| e.to_string())?;
        if freeze.path().file_name() != Some(std::ffi::OsStr::new(DESKTOP_STATE_FILE))
            || freeze
                .path()
                .parent()
                .ok_or("State parent missing")?
                .canonicalize()
                .map_err(|e| e.to_string())?
                != runtime.path()
        {
            return Err("State store differs from the original pinned desktop runtime".into());
        }
        let bytes = serde_json::to_vec(freeze.snapshot()).map_err(|e| e.to_string())?;
        let file =
            desktop_state_file::materialize(runtime, freeze.original_file(), &bytes, save_id)
                .map_err(|e| e.to_string())?;
        let saved = Self { file, freeze };
        saved.require_current()?;
        Ok(saved)
    }
    pub fn evidence(&self) -> &RuntimeImageEvidence {
        self.file.evidence()
    }
    pub fn require_current(&self) -> Result<(), String> {
        // Access the retained original freeze, not a second store/snapshot.
        if self.freeze.snapshot().schema_version != 1 {
            return Err("Original desktop state schema changed".into());
        }
        self.file.require_current().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winbridge_core::desktop_state::DesktopDraftStore;
    const SAVE_ID: &str = "ab234567-89ab-4cde-8f01-23456789abcd";

    #[test]
    fn actual_materialized_default_and_original_freeze_live_and_release_together() {
        let root = tempfile::tempdir().unwrap();
        let runtime = StateRuntime::new(root.path()).0.unwrap();
        let store = Arc::new(DesktopDraftStore::new(root.path().join(DESKTOP_STATE_FILE)));
        let freeze = store.freeze_for_exit().unwrap();
        assert!(!root.path().join(DESKTOP_STATE_FILE).exists());
        let saved = SavedDesktopState::capture(runtime, freeze, SAVE_ID).unwrap();
        assert!(saved.evidence().bytes > 0);
        saved.require_current().unwrap();
        assert!(store.save_preferences(Default::default()).is_err());
        #[cfg(windows)]
        assert_eq!(
            std::fs::remove_file(root.path().join(DESKTOP_STATE_FILE))
                .unwrap_err()
                .raw_os_error(),
            Some(32)
        );
        drop(saved);
        store.save_preferences(Default::default()).unwrap();
    }

    #[test]
    fn publication_failure_releases_original_freeze_and_preserves_existing_bytes() {
        let root = tempfile::tempdir().unwrap();
        let runtime = StateRuntime::new(root.path()).0.unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        let store = Arc::new(DesktopDraftStore::new(path.clone()));
        let freeze = store.freeze_for_exit().unwrap();
        std::fs::write(&path, b"appeared after freeze").unwrap();
        assert!(SavedDesktopState::capture(runtime, freeze, SAVE_ID).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"appeared after freeze");
        // Verify the SAME store's barrier is released, independently of its bad file.
        let error = store.save_preferences(Default::default()).unwrap_err();
        assert!(!error.contains("frozen"));
    }

    #[test]
    fn foreign_store_is_refused_before_materializing_any_file() {
        let root = tempfile::tempdir().unwrap();
        let foreign = tempfile::tempdir().unwrap();
        let runtime = StateRuntime::new(root.path()).0.unwrap();
        let store = Arc::new(DesktopDraftStore::new(
            foreign.path().join(DESKTOP_STATE_FILE),
        ));
        assert!(
            SavedDesktopState::capture(runtime, store.freeze_for_exit().unwrap(), SAVE_ID).is_err()
        );
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        assert_eq!(std::fs::read_dir(foreign.path()).unwrap().count(), 0);
        store.save_preferences(Default::default()).unwrap();
    }
}
