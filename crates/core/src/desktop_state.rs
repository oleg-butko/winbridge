//! Local desktop form persistence, independent of worker tasks and platform paths.
use crate::config::{valid_id, Result};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex, MutexGuard,
    },
    time::{SystemTime, UNIX_EPOCH},
};
use winbridge_protocol::{
    CommandDraft, DeliveryDraft, DesktopDraftState, NotificationCursor, NotificationPreferences,
    WorkflowProfile,
};

pub use winbridge_protocol::DESKTOP_STATE_FILE;
const MAX_BYTES: usize = 1024 * 1024;
const MAX_DRAFTS: usize = 128;
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct DesktopDraftStore {
    path: PathBuf,
    // Every writer, including notification cursors, uses this same barrier.
    lock: Mutex<bool>,
}

/// Original in-process write barrier. Keep it until exit or drop it on a
/// failed/expired exit attempt to restore editing. No receipt can recreate it.
#[must_use = "dropping the freeze immediately permits state writes again"]
pub struct DesktopDraftFreeze {
    store: Arc<DesktopDraftStore>,
    snapshot: DesktopDraftState,
    original_file: Option<fs::File>,
}

impl DesktopDraftFreeze {
    pub fn snapshot(&self) -> &DesktopDraftState {
        &self.snapshot
    }
    pub fn path(&self) -> &std::path::Path {
        &self.store.path
    }
    /// The exact file read while draining writers, or None for a virtual
    /// default. A later file at the same name must never be adopted as this one.
    pub fn original_file(&self) -> Option<&fs::File> {
        self.original_file.as_ref()
    }
}

impl Drop for DesktopDraftFreeze {
    fn drop(&mut self) {
        // Poison remains fail-closed: no writer can acquire a poisoned mutex.
        if let Ok(mut guard) = self.store.lock.lock() {
            *guard = false;
        }
    }
}

impl DesktopDraftStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            lock: Mutex::new(false),
        }
    }

    fn write_guard(&self) -> Result<MutexGuard<'_, bool>> {
        let guard = self
            .lock
            .lock()
            .map_err(|_| "desktop state lock poisoned")?;
        if *guard {
            return Err("Desktop state is frozen while preparing interface exit".into());
        }
        Ok(guard)
    }

    /// Call only after the frontend has confirmed every queued save. This
    /// barrier drains writers already holding the store lock, validates the
    /// resulting state and rejects all later writes through this store.
    /// It does not prove frontend saves, disk identity or process exit. Every
    /// in-process writer must share this Arc; another store is not excluded.
    pub fn freeze_for_exit(self: &Arc<Self>) -> Result<DesktopDraftFreeze> {
        let mut guard = self.write_guard()?;
        let (snapshot, original_file) = self.read_snapshot()?;
        *guard = true;
        Ok(DesktopDraftFreeze {
            store: Arc::clone(self),
            snapshot,
            original_file,
        })
    }

    pub fn load(&self) -> Result<DesktopDraftState> {
        let _guard = self
            .lock
            .lock()
            .map_err(|_| "desktop state lock poisoned")?;
        self.read()
    }

    pub fn save(&self, draft: CommandDraft) -> Result<()> {
        validate_draft(&draft)?;
        let _guard = self.write_guard()?;
        let mut state = self.read()?;
        state.drafts.retain(|saved| !same_scope(saved, &draft));
        state.drafts.push(draft);
        if state.drafts.len() > MAX_DRAFTS {
            state.drafts.remove(0);
        }
        self.write_state(&state)
    }

    pub fn save_delivery(&self, draft: DeliveryDraft) -> Result<()> {
        validate_delivery_draft(&draft)?;
        let _guard = self.write_guard()?;
        let mut state = self.read()?;
        state.delivery_drafts.retain(|saved| {
            saved.worker_instance_id != draft.worker_instance_id
                || saved.project_id != draft.project_id
                || saved.workspace_root != draft.workspace_root
        });
        state.delivery_drafts.push(draft);
        if state.delivery_drafts.len() > MAX_DRAFTS {
            state.delivery_drafts.remove(0);
        }
        self.write_state(&state)
    }

    fn write_state(&self, state: &DesktopDraftState) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?;
        if bytes.len() > MAX_BYTES {
            return Err("desktop form state exceeds 1 MiB".into());
        }
        self.write(&bytes)
    }

    pub fn save_workflow(&self, profile: WorkflowProfile) -> Result<()> {
        validate_workflow_profile(&profile)?;
        let _guard = self.write_guard()?;
        let mut state = self.read()?;
        state.workflow_profiles.retain(|p| {
            p.worker_instance_id != profile.worker_instance_id
                || p.project_id != profile.project_id
                || p.workspace_root != profile.workspace_root
                || p.name != profile.name
        });
        if state.workflow_profiles.len() >= MAX_DRAFTS {
            return Err("Profile limit reached (128); existing profiles are preserved".into());
        }
        state.workflow_profiles.push(profile);
        self.write_state(&state)
    }

    pub fn save_preferences(&self, preferences: NotificationPreferences) -> Result<()> {
        crate::notifications::validate(&preferences)?;
        let _guard = self.write_guard()?;
        let mut state = self.read()?;
        state.notification_preferences = preferences;
        self.write_state(&state)
    }

    pub fn save_cursor(&self, cursor: NotificationCursor) -> Result<()> {
        validate_cursor(&cursor)?;
        let _guard = self.write_guard()?;
        let mut state = self.read()?;
        if let Some(saved) = state.notification_cursors.iter_mut().find(|saved| {
            saved.worker_instance_id == cursor.worker_instance_id && saved.node_id == cursor.node_id
        }) {
            // Delayed presenters cannot rewind a durable cursor.
            saved.after_sequence = saved.after_sequence.max(cursor.after_sequence);
        } else {
            if state.notification_cursors.len() >= MAX_DRAFTS {
                return Err(
                    "Notification cursor limit reached (128); existing cursors are preserved"
                        .into(),
                );
            }
            state.notification_cursors.push(cursor);
        }
        self.write_state(&state)
    }

    fn read(&self) -> Result<DesktopDraftState> {
        self.read_snapshot().map(|(state, _)| state)
    }

    fn read_snapshot(&self) -> Result<(DesktopDraftState, Option<fs::File>)> {
        let mut file = match fs::File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok((
                    DesktopDraftState {
                        schema_version: 1,
                        drafts: Vec::new(),
                        delivery_drafts: Vec::new(),
                        workflow_profiles: Vec::new(),
                        notification_preferences: Default::default(),
                        notification_cursors: Vec::new(),
                    },
                    None,
                ));
            }
            Err(error) => return Err(format!("desktop state {}: {error}", self.path.display())),
        };
        let mut bytes = Vec::new();
        (&mut file)
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("desktop state {}: {e}", self.path.display()))?;
        if bytes.len() > MAX_BYTES {
            return Err(format!(
                "desktop state {} exceeds 1 MiB",
                self.path.display()
            ));
        }
        let state: DesktopDraftState = serde_json::from_slice(&bytes)
            .map_err(|e| format!("desktop state {}: {e}", self.path.display()))?;
        if state.schema_version != 1
            || state.drafts.len() > MAX_DRAFTS
            || state.delivery_drafts.len() > MAX_DRAFTS
            || state.workflow_profiles.len() > MAX_DRAFTS
            || state.notification_cursors.len() > MAX_DRAFTS
        {
            return Err(format!(
                "desktop state {}: expected schemaVersion 1 and at most 128 drafts",
                self.path.display()
            ));
        }
        for draft in &state.drafts {
            validate_draft(draft)?;
        }
        for draft in &state.delivery_drafts {
            validate_delivery_draft(draft)?;
        }
        for profile in &state.workflow_profiles {
            validate_workflow_profile(profile)?;
        }
        crate::notifications::validate(&state.notification_preferences)?;
        for cursor in &state.notification_cursors {
            validate_cursor(cursor)?;
        }
        Ok((state, Some(file)))
    }

    fn write(&self, bytes: &[u8]) -> Result<()> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let temporary = self.path.with_extension(format!(
            "{}-{timestamp}-{}.tmp",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&temporary)
            .map_err(|e| format!("desktop state {}: {e}", self.path.display()))?;
        let result = (|| {
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, &self.path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result.map_err(|e| format!("desktop state {}: {e}", self.path.display()))
    }
}

fn validate_cursor(cursor: &NotificationCursor) -> Result<()> {
    if !valid_id(&cursor.worker_instance_id)
        || !valid_id(&cursor.node_id)
        || cursor.after_sequence > i64::MAX as u64
    {
        return Err("Invalid notification cursor scope or sequence".into());
    }
    Ok(())
}

fn validate_workflow_profile(profile: &WorkflowProfile) -> Result<()> {
    if !valid_id(&profile.worker_instance_id)
        || !valid_id(&profile.project_id)
        || profile.workspace_root.is_empty()
        || profile.workspace_root.len() > 65536
        || profile.workspace_root.contains('\0')
        || profile.name.len() > 160
        || profile.name.chars().any(char::is_control)
        || profile.parameters_json.len() > 65536
        || profile.parameters_json.contains('\0')
    {
        return Err("Workflow profile: invalid scope, name or JSON size (64 KiB)".into());
    }
    // Drafts deliberately retain incomplete JSON; execution validates independently.
    Ok(())
}

fn same_scope(left: &CommandDraft, right: &CommandDraft) -> bool {
    left.worker_instance_id == right.worker_instance_id
        && left.project_id == right.project_id
        && left.workspace_root == right.workspace_root
}

fn validate_draft(draft: &CommandDraft) -> Result<()> {
    if !valid_id(&draft.worker_instance_id)
        || !valid_id(&draft.project_id)
        || draft.workspace_root.is_empty()
        || draft.recipe_id.as_ref().is_some_and(|id| !valid_id(id))
        || draft.snapshot_id.as_ref().is_some_and(|id| !valid_id(id))
    {
        return Err("desktop draft: invalid worker/project/recipe scope".into());
    }
    if [
        &draft.workspace_root,
        &draft.executable,
        &draft.arguments_json,
        &draft.working_directory,
    ]
    .iter()
    .any(|value| value.len() > 65536 || value.contains('\0'))
        || draft.timeout_seconds.len() > 32
    {
        return Err("desktop draft: field exceeds size limit or contains NUL".into());
    }
    Ok(())
}

fn validate_delivery_draft(draft: &DeliveryDraft) -> Result<()> {
    if !valid_id(&draft.worker_instance_id)
        || !valid_id(&draft.project_id)
        || draft.workspace_root.is_empty()
        || draft.workspace_root.len() > 65536
        || draft.workspace_root.contains('\0')
        || draft.snapshot_id.as_ref().is_some_and(|id| !valid_id(id))
    {
        return Err("desktop delivery draft: invalid worker/project/root/snapshot scope".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_freeze_blocks_all_writers_and_drop_restores_same_store() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        let store = Arc::new(DesktopDraftStore::new(path.clone()));
        store.save(draft("project")).unwrap();
        let before = fs::read(&path).unwrap();
        let frozen = store.freeze_for_exit().unwrap();
        assert_eq!(frozen.snapshot().drafts, vec![draft("project")]);
        assert_eq!(frozen.path(), path);
        assert!(frozen.original_file().is_some());
        assert_eq!(store.load().unwrap(), *frozen.snapshot());
        assert!(store.freeze_for_exit().is_err());
        let delivery = DeliveryDraft {
            worker_instance_id: "worker-1".into(),
            project_id: "project".into(),
            workspace_root: r"K:\project".into(),
            snapshot_id: None,
        };
        let profile = WorkflowProfile {
            worker_instance_id: "worker-1".into(),
            project_id: "project".into(),
            workspace_root: r"K:\project".into(),
            name: "Привет ✓".into(),
            parameters_json: "{\"unfinished\":".into(),
        };
        let cursor = NotificationCursor {
            worker_instance_id: "worker-1".into(),
            node_id: "windows".into(),
            after_sequence: 99,
        };
        for result in [
            store.save(draft("later")),
            store.save_delivery(delivery.clone()),
            store.save_workflow(profile.clone()),
            store.save_preferences(Default::default()),
            store.save_cursor(cursor.clone()),
        ] {
            assert!(result.unwrap_err().contains("frozen"));
        }
        assert_eq!(fs::read(&path).unwrap(), before);
        drop(frozen);
        store.save(draft("later")).unwrap();
        store.save_delivery(delivery).unwrap();
        store.save_workflow(profile).unwrap();
        store.save_preferences(Default::default()).unwrap();
        store.save_cursor(cursor).unwrap();
        assert_eq!(store.load().unwrap().drafts.len(), 2);
        let second = store.freeze_for_exit().unwrap();
        assert_eq!(second.snapshot().notification_cursors[0].after_sequence, 99);
    }

    #[test]
    fn racing_save_is_either_in_frozen_snapshot_or_rejected_without_a_write() {
        for _ in 0..32 {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join(DESKTOP_STATE_FILE);
            let store = Arc::new(DesktopDraftStore::new(path.clone()));
            store.save(draft("initial")).unwrap();
            let start = Arc::new(std::sync::Barrier::new(2));
            let writer = Arc::clone(&store);
            let writer_start = Arc::clone(&start);
            let racing = std::thread::spawn(move || {
                writer_start.wait();
                writer.save(draft("racing"))
            });
            start.wait();
            let frozen = store.freeze_for_exit().unwrap();
            let saved = racing.join().unwrap().is_ok();
            assert_eq!(
                frozen
                    .snapshot()
                    .drafts
                    .iter()
                    .any(|draft| draft.project_id == "racing"),
                saved
            );
            let on_disk: DesktopDraftState =
                serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
            assert_eq!(on_disk, *frozen.snapshot());
        }
    }

    #[test]
    fn failed_exit_freeze_preserves_invalid_file_and_does_not_lock_writes() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        fs::write(&path, b"incomplete state").unwrap();
        let store = Arc::new(DesktopDraftStore::new(path.clone()));
        assert!(store.freeze_for_exit().is_err());
        assert_eq!(fs::read(&path).unwrap(), b"incomplete state");
        fs::remove_file(&path).unwrap();
        store.save(draft("project")).unwrap();
        assert!(store.freeze_for_exit().is_ok());
    }

    #[test]
    fn exit_freeze_on_missing_state_is_readonly_and_releases_across_threads() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        let store = Arc::new(DesktopDraftStore::new(path.clone()));
        let frozen = store.freeze_for_exit().unwrap();
        assert!(frozen.snapshot().drafts.is_empty());
        assert!(frozen.original_file().is_none());
        assert!(!path.exists());
        let writer = Arc::clone(&store);
        std::thread::spawn(move || assert!(writer.save(draft("other-thread")).is_err()))
            .join()
            .unwrap();
        std::thread::spawn(move || drop(frozen)).join().unwrap();
        store.save(draft("after-release")).unwrap();
    }

    #[test]
    fn freeze_retains_the_actual_read_file_even_if_another_store_replaces_its_name() {
        use std::io::{Seek, SeekFrom};
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        let store = Arc::new(DesktopDraftStore::new(path.clone()));
        store.save(draft("original")).unwrap();
        let before = fs::read(&path).unwrap();
        let freeze = store.freeze_for_exit().unwrap();
        // Another store is outside this in-process write barrier. Physical
        // publication must compare this original file, not just equal content.
        DesktopDraftStore::new(path.clone())
            .save(draft("foreign"))
            .unwrap();
        assert_ne!(fs::read(path).unwrap(), before);
        let mut original = freeze.original_file().unwrap().try_clone().unwrap();
        original.seek(SeekFrom::Start(0)).unwrap();
        let mut bytes = Vec::new();
        original.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, before);
        assert_eq!(freeze.snapshot().drafts, vec![draft("original")]);
    }

    #[test]
    fn preferences_and_monotonic_cursors_preserve_forms_and_legacy_defaults() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        fs::write(&path, br#"{"schemaVersion":1,"drafts":[]}"#).unwrap();
        let store = DesktopDraftStore::new(path.clone());
        assert_eq!(
            store.load().unwrap().notification_preferences,
            NotificationPreferences::default()
        );
        store.save(draft("project")).unwrap();
        let p = NotificationPreferences {
            volume_percent: 0,
            ..Default::default()
        };
        store.save_preferences(p.clone()).unwrap();
        let mut cursor = NotificationCursor {
            worker_instance_id: "worker-1".into(),
            node_id: "windows".into(),
            after_sequence: 9,
        };
        store.save_cursor(cursor.clone()).unwrap();
        cursor.after_sequence = 3;
        store.save_cursor(cursor).unwrap();
        let reopened = DesktopDraftStore::new(path.clone()).load().unwrap();
        assert_eq!(reopened.notification_preferences, p);
        assert_eq!(reopened.notification_cursors[0].after_sequence, 9);
        assert_eq!(reopened.drafts, vec![draft("project")]);
        let before = fs::read(&path).unwrap();
        assert!(store
            .save_preferences(NotificationPreferences {
                volume_percent: 101,
                ..p
            })
            .is_err());
        assert_eq!(fs::read(path).unwrap(), before);
    }

    #[test]
    fn named_profiles_and_incomplete_drafts_are_scoped_and_survive_reopen() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        fs::write(
            &path,
            br#"{"schemaVersion":1,"drafts":[],"deliveryDrafts":[]}"#,
        )
        .unwrap();
        let store = DesktopDraftStore::new(path.clone());
        let mut profile = WorkflowProfile {
            worker_instance_id: "worker-1".into(),
            project_id: "project".into(),
            workspace_root: r"K:\project".into(),
            name: "Netwatch".into(),
            parameters_json: "{\"name\":\"Привет ✓\"}".into(),
        };
        store.save_workflow(profile.clone()).unwrap();
        profile.name.clear();
        profile.parameters_json = "{\n  \"unfinished\": ".into();
        store.save_workflow(profile.clone()).unwrap();
        profile.workspace_root = r"K:\other".into();
        store.save_workflow(profile.clone()).unwrap();
        let mut saved = DesktopDraftStore::new(path.clone()).load().unwrap();
        assert_eq!(saved.workflow_profiles.len(), 3);
        assert_eq!(saved.workflow_profiles.pop().unwrap(), profile);
        let before = fs::read(&path).unwrap();
        profile.parameters_json = "x".repeat(65537);
        assert!(store.save_workflow(profile).is_err());
        assert_eq!(fs::read(path).unwrap(), before);
    }

    fn draft(project: &str) -> CommandDraft {
        CommandDraft {
            worker_instance_id: "worker-1".into(),
            project_id: project.into(),
            workspace_root: r"K:\project with spaces".into(),
            recipe_id: None,
            snapshot_id: None,
            executable: r"K:\project with spaces\fixture.exe".into(),
            arguments_json: "[\"long\", \"Привет ✓\"]".into(),
            working_directory: ".".into(),
            timeout_seconds: "120".into(),
        }
    }

    #[test]
    fn draft_survives_new_store_with_exact_text_and_no_task_submission() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        let store = DesktopDraftStore::new(path.clone());
        assert!(store.load().unwrap().drafts.is_empty());
        let mut saved = draft("project");
        saved.arguments_json = "[\n  \"Привет ✓\", ".into();
        saved.timeout_seconds = String::new();
        store.save(saved.clone()).unwrap();
        drop(store);
        assert_eq!(
            DesktopDraftStore::new(path).load().unwrap().drafts,
            vec![saved]
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn scopes_are_independent_and_updates_replace_only_matching_draft() {
        let root = tempfile::tempdir().unwrap();
        let store = DesktopDraftStore::new(root.path().join(DESKTOP_STATE_FILE));
        let first = draft("first");
        let second = draft("second");
        let mut other_worker = first.clone();
        other_worker.worker_instance_id = "worker-2".into();
        let mut other_root = first.clone();
        other_root.workspace_root = r"K:\other project".into();
        for saved in [&first, &second, &other_worker, &other_root] {
            store.save(saved.clone()).unwrap();
        }
        let mut updated = first.clone();
        updated.executable = "changed.exe".into();
        store.save(updated.clone()).unwrap();
        assert_eq!(
            store.load().unwrap().drafts,
            vec![second, other_worker, other_root, updated]
        );
    }

    #[test]
    fn oversized_existing_file_is_rejected_and_preserved() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        let bytes = vec![b' '; MAX_BYTES + 1];
        fs::write(&path, &bytes).unwrap();
        let store = DesktopDraftStore::new(path.clone());
        assert!(store.load().unwrap_err().contains("exceeds 1 MiB"));
        assert!(store.save(draft("project")).is_err());
        assert_eq!(fs::read(path).unwrap(), bytes);
    }

    #[test]
    fn delivery_and_command_state_survive_updates_and_legacy_file() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        fs::write(&path, br#"{"schemaVersion":1,"drafts":[]}"#).unwrap();
        let store = DesktopDraftStore::new(path.clone());
        assert!(store.load().unwrap().delivery_drafts.is_empty());
        let mut first = DeliveryDraft {
            worker_instance_id: "worker-1".into(),
            project_id: "first".into(),
            workspace_root: r"K:\first".into(),
            snapshot_id: Some("s-first".into()),
        };
        let mut second = first.clone();
        second.project_id = "second".into();
        second.workspace_root = r"K:\second".into();
        store.save_delivery(first.clone()).unwrap();
        store.save(draft("first")).unwrap();
        store.save_delivery(second.clone()).unwrap();
        first.snapshot_id = Some("s-updated".into());
        store.save_delivery(first.clone()).unwrap();
        let reopened = DesktopDraftStore::new(path).load().unwrap();
        assert_eq!(reopened.drafts, vec![draft("first")]);
        assert_eq!(reopened.delivery_drafts, vec![second, first]);
    }

    #[test]
    fn invalid_existing_state_is_preserved_and_oversized_draft_rejected() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(DESKTOP_STATE_FILE);
        let store = DesktopDraftStore::new(path.clone());
        for original in [
            b"{broken".as_slice(),
            br#"{"schemaVersion":2,"drafts":[]}"#,
            br#"{"schemaVersion":1,"drafts":[],"unknown":true}"#,
        ] {
            fs::write(&path, original).unwrap();
            assert!(store.load().is_err());
            assert!(store.save(draft("project")).is_err());
            assert_eq!(fs::read(&path).unwrap(), original);
        }
        fs::remove_file(&path).unwrap();
        let mut huge = draft("project");
        huge.arguments_json = "x".repeat(65537);
        assert!(store.save(huge).is_err());
        assert!(!path.exists());
    }
}
