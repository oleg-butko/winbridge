//! Native custody conversion, never reconstructed from a saved record.
//! Each native effect requires the exact already-committed intent and one owner.
use super::*;
use crate::{
    desktop_disposition::{DesktopDisposition, ReplacementDesktopCustody},
    desktop_driver::DesktopQuiescence,
    desktop_headless::HeadlessDesktop,
};
use crate::{
    journal::{AdmissionPins, UpdateAuthority, UpdateJournal},
    shutdown::{ExitedStateCustody, ShutdownExitGuard},
};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use winbridge_platform::runtime_files::RuntimeFileValidationTiming;
use winbridge_platform::source_files::PinnedDirectory;
#[path = "file_custody.rs"]
mod file_custody;
use file_custody::{ReadFailure, ReplacementFile};
use winbridge_protocol::update::SupervisorRecord;
#[path = "activation_files.rs"]
mod activation_files;
pub use activation_files::{
    ActivationControllerPreparation, ActivationFilesFailure, ActivationFilesGuard,
    ActivationFinalizationFailure, ActivationFinalizationGuard, ActivationFinalizationPreparation,
    ActivationKeeperAttempt, ActivationKeeperCustody, ActivationLaunchFailure,
    ActivationLifetimePreparation, ActivationProcessGuard, ActivationServicePreparation,
    CoordinatorRetirement, KeeperPredecessor,
};
fn exact_names(
    path: &Path,
    expected: &std::collections::HashSet<std::ffi::OsString>,
) -> Result<()> {
    let actual = std::fs::read_dir(path)
        .map_err(|e| e.to_string())?
        .map(|e| e.map(|e| e.file_name()).map_err(|e| e.to_string()))
        .collect::<Result<std::collections::HashSet<_>>>()?;
    if actual != *expected {
        return Err(
            "Replacement directory contains unexpected/missing entries; preserve all".into(),
        );
    }
    Ok(())
}

pub struct RuntimeReplacementGuard {
    permit: RuntimeReplacementPermit,
    original: Option<ShutdownExitGuard>,
    desktop: Option<DesktopDisposition>,
    desktop_exit: Option<ReplacementDesktopCustody>,
    exited: Option<ExitedStateCustody>,
    anchors: Option<AdmissionPins>,
    old: Vec<ReplacementFile>,
    prepared: Vec<ReplacementFile>,
    retained: Option<PinnedDirectory>,
    directory_attempted: bool,
    error: Option<String>,
    signal: CustodySignal,
    timings: ReplacementTimings,
}

#[derive(Default)]
struct ReplacementTimings {
    journal_read: Duration,
    journal_write: Duration,
    verify_progress: Duration,
    progress_checks: u64,
    verify_record: Duration,
    verify_desktop: Duration,
    verify_worker: Duration,
    verify_directories: Duration,
    verify_inventory: Duration,

    verify_files: RuntimeFileValidationTiming,
    move_files: Duration,
}
/// Failure keeps the very same kernel resources and any partial acquisitions.
/// It cannot be converted back to a fresh permit or retried as a new acquisition.
pub struct RuntimeReplacementFailure {
    pub reason: String,
    pub custody: Box<RuntimeReplacementGuard>,
}
impl std::fmt::Debug for RuntimeReplacementFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeReplacementFailure")
            .field("reason", &self.reason)
            .finish_non_exhaustive()
    }
}
impl std::fmt::Display for RuntimeReplacementFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason)
    }
}
impl std::error::Error for RuntimeReplacementFailure {}
impl RuntimeReplacementGuard {
    /// Consume a freshly admitted permit and the unique ORIGINAL exit guard.
    /// Prepared handles and fixed anchors are acquired before old read pins drop.
    pub fn acquire(
        original: ShutdownExitGuard,
        permit: RuntimeReplacementPermit,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        signal: CustodySignal,
    ) -> std::result::Result<Self, RuntimeReplacementFailure> {
        Self::acquire_inner_owner(original, None, permit, j, a, s, signal)
    }
    /// Original same-process GUI custody joins the same one-use replacement
    /// permit. No mailbox route or automatic Desktop launch is enabled here.
    pub fn acquire_with_desktop(
        original: ShutdownExitGuard,
        desktop: DesktopQuiescence,
        permit: RuntimeReplacementPermit,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        signal: CustodySignal,
    ) -> std::result::Result<Self, RuntimeReplacementFailure> {
        Self::acquire_inner_owner(
            original,
            Some(DesktopDisposition::Exited(Box::new(desktop))),
            permit,
            j,
            a,
            s,
            signal,
        )
    }
    /// Headless uses the same image exclusion and activation handoff as an
    /// exited GUI. It cannot use the legacy ordinary Desktop file owner.
    pub fn acquire_headless(
        original: ShutdownExitGuard,
        desktop: HeadlessDesktop,
        permit: RuntimeReplacementPermit,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        signal: CustodySignal,
    ) -> std::result::Result<Self, RuntimeReplacementFailure> {
        Self::acquire_inner_owner(
            original,
            Some(DesktopDisposition::Headless(Box::new(desktop))),
            permit,
            j,
            a,
            s,
            signal,
        )
    }
    pub(crate) fn acquire_inner_owner(
        original: ShutdownExitGuard,
        desktop: Option<DesktopDisposition>,
        permit: RuntimeReplacementPermit,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        signal: CustodySignal,
    ) -> std::result::Result<Self, RuntimeReplacementFailure> {
        let mut guard = Self {
            permit,
            original: Some(original),
            desktop,
            desktop_exit: None,
            exited: None,
            anchors: None,
            old: Vec::new(),
            prepared: Vec::new(),
            retained: None,
            directory_attempted: false,
            error: None,
            signal,
            timings: ReplacementTimings::default(),
        };
        match guard.acquire_inner(j, a, s) {
            Ok(()) => Ok(guard),
            Err(reason) => {
                guard.stop(reason);
                let reason = guard.error.as_ref().expect("Failure retained").clone();
                Err(RuntimeReplacementFailure {
                    reason,
                    custody: Box::new(guard),
                })
            }
        }
    }
    fn acquire_inner(
        &mut self,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
    ) -> Result<()> {
        let record = RuntimeReplacementRecord::planned(self.permit.intent.clone())?;
        self.check_current(j, a, s, &record)?;
        let original = self
            .original
            .as_ref()
            .ok_or("Original custody missing before conversion")?;
        original.require(self.permit.shutdown_intent())?;
        if let Some(desktop) = &self.desktop {
            desktop.require_replacement(j, a, s, original, &self.permit)?;
        }
        self.signal
            .0
            .store(true, std::sync::atomic::Ordering::Release);
        let retained = self.permit.intent.retained_directory();
        if retained.try_exists().map_err(|e| e.to_string())? {
            return Err("Displaced runtime directory already exists; preserve, never adopt".into());
        }
        self.anchors = Some(
            j.replacement_anchors(a, s, &record, &self.permit, original)
                .map_err(|e| e.to_string())?,
        );
        for file in &record.batch.files {
            self.check_current(j, a, s, &record)?;
            let image = &file.spec.prepared;
            self.prepared.push(
                ReplacementFile::acquire(image, file.spec.file, self.desktop.is_some())
                    .map_err(|e| e.to_string())?,
            );
        }
        self.original
            .as_ref()
            .ok_or("Original custody missing")?
            .require(self.permit.shutdown_intent())?;
        self.anchors
            .as_ref()
            .ok_or("Replacement anchors missing")?
            .revalidate()?;
        self.check_current(j, a, s, &record)?;
        // From this point no failure drops the original process/state/instance
        // locks: either success or the Failure object owns the same resources.
        if let Some(desktop) = &self.desktop {
            desktop.require_replacement(
                j,
                a,
                s,
                self.original.as_ref().ok_or("Original custody missing")?,
                &self.permit,
            )?;
        }
        let original = self
            .original
            .take()
            .ok_or("Original custody already consumed")?;
        let (exited, old_read_pins) = original.into_replacement_parts();
        self.exited = Some(exited);
        let desktop_read_pins = self.desktop.take().map(|desktop| {
            let (custody, installed, image) =
                desktop.into_replacement_parts(self.permit.shutdown_intent());
            self.desktop_exit = Some(custody);
            (installed, image)
        });
        // Close ALL original readers (worker set, GUI driver set and the GUI's
        // separate image pin). No state/process/config/gate resource is dropped.
        drop((old_read_pins, desktop_read_pins));
        for file in &record.batch.files {
            self.check_current(j, a, s, &record)?;
            let image = &file.spec.old;
            self.old.push(
                ReplacementFile::acquire(image, file.spec.file, self.desktop_exit.is_some())
                    .map_err(|e| e.to_string())?,
            );
        }
        self.require_progress(&record)?;
        self.check_current(j, a, s, &record)
    }

    fn check_current(
        &mut self,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        record: &RuntimeReplacementRecord,
    ) -> Result<()> {
        let started = Instant::now();
        let result = j.require_runtime_replacement_current(a, s, record, &self.permit);
        self.timings.journal_read += started.elapsed();
        result.map_err(|e| e.to_string())
    }

    pub(super) fn measure_journal_write<T>(&mut self, write: impl FnOnce(&mut Self) -> T) -> T {
        let started = Instant::now();
        let checked = self.timings.verify_progress;
        let result = write(self);
        // The journal verifies physical custody inside its transaction.
        self.timings.journal_write += started
            .elapsed()
            .saturating_sub(self.timings.verify_progress - checked);
        result
    }

    pub(super) fn report_timing(&self, elapsed: Duration, completed: bool) {
        use std::io::Write;
        let timings = &self.timings;
        let measured = timings.journal_read
            + timings.journal_write
            + timings.verify_progress
            + timings.move_files;
        let _ = writeln!(
            std::io::stderr().lock(),
            "WinBridge runtime replacement timing {}",
            serde_json::json!({
                "schemaVersion": 1, "updateId": self.permit.intent.preparation.plan.update_id,
                "elapsedMs": elapsed.as_millis(), "completed": completed,
                "journalReadMs": timings.journal_read.as_millis(),
                "journalWriteMs": timings.journal_write.as_millis(),
                "progressChecks": timings.progress_checks,
                "verifyRecordMs": timings.verify_record.as_millis(),
                "verifyDesktopMs": timings.verify_desktop.as_millis(),
                "verifyWorkerMs": timings.verify_worker.as_millis(),
                "verifyDirectoriesMs": timings.verify_directories.as_millis(),
                "verifyInventoryMs": timings.verify_inventory.as_millis(),
                "verifyProgressMs": timings.verify_progress.as_millis(),
                "verifyFileNameAndIdentityMs": timings.verify_files.name_and_identity.as_millis(),
                "verifyFileHashMs": timings.verify_files.hash.as_millis(),
                "verifyOtherMs": timings.verify_progress.saturating_sub(
                    timings.verify_files.name_and_identity + timings.verify_files.hash
                ).as_millis(),
                "moveFilesMs": timings.move_files.as_millis(),
                "otherMs": elapsed.saturating_sub(measured).as_millis(),
            })
        );
    }
    pub fn permit(&self) -> &RuntimeReplacementPermit {
        &self.permit
    }
    /// Budget discovery borrows the original moved worker custody. Reopening a
    /// no-delete artifact pin here conflicts with our retained DELETE handle.
    pub(crate) fn worker_startup_timeout(&mut self) -> Result<u64> {
        let image = self
            .permit
            .intent
            .preparation
            .plan
            .manifest
            .artifacts
            .first()
            .filter(|image| image.name == "winbridge-worker.exe")
            .ok_or("Replacement worker descriptor missing")?;
        let Some(ReplacementFile::Ordinary(owner)) = self.prepared.first_mut() else {
            return Err("Original moved worker custody missing".into());
        };
        let bytes = owner
            .read_verified_bytes(image.bytes)
            .map_err(|e| e.to_string())?;
        if crate::sha256(&bytes) != image.sha256 {
            return Err("Owned worker differs from replacement manifest".into());
        }
        Ok(crate::activation::startup_timeout_for_worker_bytes(&bytes))
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub fn stop(&mut self, reason: String) {
        if self.error.is_none() {
            let reason: String = reason
                .chars()
                .filter(|c| !c.is_control())
                .take(900)
                .collect();
            self.error = Some(if reason.is_empty() {
                "Replacement outcome unknown; inspect original attempt".into()
            } else {
                reason
            });
        }
    }
    /// Create only after DirectoryIssued is committed. Even collision consumes
    /// this guard's single directory attempt; never adopt, remove or retry.
    pub fn create_retained_directory(
        &mut self,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        record: &RuntimeReplacementRecord,
    ) -> Result<RuntimeReplacementRecord> {
        let result: Result<RuntimeReplacementRecord> = (|| {
            if !matches!(record.state, RuntimeReplacementState::DirectoryIssued {})
                || self.directory_attempted
            {
                return Err("Retained directory needs original unexecuted saved issue".into());
            }
            self.require_progress(record)?;
            self.check_current(j, a, s, record)?;
            let path = self.permit.intent.retained_directory();
            self.directory_attempted = true;
            std::fs::DirBuilder::new()
                .recursive(false)
                .create(&path)
                .map_err(|e| e.to_string())?;
            winbridge_platform::source_files::sync_parent(&path).map_err(|e| e.to_string())?;
            let retained = PinnedDirectory::acquire(&path, None).map_err(|e| e.to_string())?;
            let identity = retained.identity().to_owned();
            self.retained = Some(retained);
            let next = record.directory_created(identity)?;
            self.require_progress(&next)?;
            self.check_current(j, a, s, record)?;
            Ok(next)
        })();
        if let Err(reason) = &result {
            self.stop(reason.clone());
        }
        result
    }
    /// Only the first incomplete file and its saved RetireIssued/PlaceIssued
    /// decide the native operation. No caller-selected path/index/receipt.
    pub(super) fn execute_next_move(
        &mut self,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        record: &RuntimeReplacementRecord,
    ) -> Result<RuntimeReplacementRecord> {
        let result = self.move_inner(j, a, s, record);
        if let Err(reason) = &result {
            self.stop(reason.clone());
        }
        result
    }
    fn move_inner(
        &mut self,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        s: &SupervisorRecord,
        record: &RuntimeReplacementRecord,
    ) -> Result<RuntimeReplacementRecord> {
        self.require_progress(record)?;
        self.check_current(j, a, s, record)?;
        if !matches!(record.state, RuntimeReplacementState::Replacing { .. }) {
            return Err("File move requires retained-directory receipt".into());
        }
        let i = record
            .batch
            .next_file()?
            .ok_or("Replacement already complete")?;
        let file = &record.batch.files[i];
        let next = match &file.state {
            FileExchangeState::RetireIssued {} => {
                let parent = self
                    .retained
                    .as_ref()
                    .ok_or("Retained directory not owned")?
                    .identity()
                    .to_owned();
                let started = Instant::now();
                let moved = self.old[i].move_new(&file.spec.retained_path(), &parent);
                self.timings.move_files += started.elapsed();
                moved.map_err(|e| e.to_string())?;
                let mut image = file.spec.old.clone();
                image.path = self.old[i]
                    .path()
                    .to_str()
                    .ok_or("Moved old path requires UTF-8")?
                    .into();
                file.retired(image)?
            }
            FileExchangeState::PlaceIssued { .. } => {
                let started = Instant::now();
                let moved = self.prepared[i].move_new(
                    &file.spec.installed_path(),
                    &self.permit.intent.preparation.plan.runtime_identity,
                );
                self.timings.move_files += started.elapsed();
                moved.map_err(|e| e.to_string())?;
                let mut image = file.spec.prepared.clone();
                image.path = self.prepared[i]
                    .path()
                    .to_str()
                    .ok_or("Moved new path requires UTF-8")?
                    .into();
                file.installed(image)?
            }
            _ => return Err("No original saved move intent; observe without replay".into()),
        };
        let next = record.advance_file(i, next)?;
        // The moved handle was verified by move_new. The driver checks the
        // full new prefix inside the transaction that persists this receipt.
        self.check_current(j, a, s, record)?;
        #[cfg(feature = "update-validation")]
        super::validation::hold_before_receipt(record, &next, || {
            self.require_exit_custody()?;
            j.check_source_authority(a).map_err(|e| e.to_string())
        })?;
        Ok(next)
    }
    /// Custody is independent of success: failed acquisition still keeps locks.
    pub fn require_exit_custody(&self) -> Result<()> {
        self.check_desktop()?;
        self.check_worker()
    }
    fn check_desktop(&self) -> Result<()> {
        if let Some(desktop) = &self.desktop_exit {
            desktop.require(self.permit.shutdown_intent())?;
        }
        Ok(())
    }
    fn check_worker(&self) -> Result<()> {
        match (&self.original, &self.exited) {
            (Some(original), None) => original.require_exit_state(self.permit.shutdown_intent()),
            (None, Some(exited)) => exited.require(self.permit.shutdown_intent()),
            _ => Err("Original exit custody was lost or duplicated".into()),
        }
    }
    /// Check current locations against an exact logical prefix, rather than
    /// requiring the whole old runtime to stay installed after its first move.
    pub fn require_progress(&mut self, record: &RuntimeReplacementRecord) -> Result<()> {
        let started = Instant::now();
        let result = self.verify_progress(record);
        self.timings.verify_progress += started.elapsed();
        result
    }

    fn verify_progress(&mut self, record: &RuntimeReplacementRecord) -> Result<()> {
        self.timings.progress_checks += 1;
        let started = Instant::now();
        let result = self.check_record(record);
        self.timings.verify_record += started.elapsed();
        result?;
        let started = Instant::now();
        let result = self.check_desktop();
        self.timings.verify_desktop += started.elapsed();
        result?;
        let started = Instant::now();
        let result = self.check_worker();
        self.timings.verify_worker += started.elapsed();
        result?;
        let started = Instant::now();
        let result = self.check_directories(record);
        self.timings.verify_directories += started.elapsed();
        result?;
        for (i, file) in record.batch.files.iter().enumerate() {
            let (old, new) = match &file.state {
                FileExchangeState::Prepared {} | FileExchangeState::RetireIssued {} => (
                    Path::new(&file.spec.old.path),
                    Path::new(&file.spec.prepared.path),
                ),
                FileExchangeState::Retired { retained }
                | FileExchangeState::PlaceIssued { retained } => (
                    Path::new(&retained.path),
                    Path::new(&file.spec.prepared.path),
                ),
                FileExchangeState::Installed {
                    retained,
                    installed,
                } => (Path::new(&retained.path), Path::new(&installed.path)),
                FileExchangeState::Indeterminate { .. } => {
                    return Err("File outcome indeterminate; no physical effects".into())
                }
            };
            self.old[i]
                .revalidate_timed(&mut self.timings.verify_files)
                .map_err(|e| e.to_string())?;
            self.prepared[i]
                .revalidate_timed(&mut self.timings.verify_files)
                .map_err(|e| e.to_string())?;
            if self.old[i].path() != old
                || self.prepared[i].path() != new
                || self.old[i].identity() != file.spec.old.file_identity
                || self.prepared[i].identity() != file.spec.prepared.file_identity
            {
                return Err(
                    "Owned replacement file path/identity differs from saved prefix".into(),
                );
            }
        }
        let started = Instant::now();
        let result = self.check_inventory(record);
        self.timings.verify_inventory += started.elapsed();
        result?;
        Ok(())
    }
    fn check_record(&self, record: &RuntimeReplacementRecord) -> Result<()> {
        record.validate()?;
        if record.intent != self.permit.intent
            || self.error.is_some()
            || matches!(record.state, RuntimeReplacementState::Indeterminate { .. })
            || self.old.len() != 5
            || self.prepared.len() != 5
        {
            return Err("Replacement scope/terminal outcome or owned set differs".into());
        }
        Ok(())
    }
    fn check_directories(&self, record: &RuntimeReplacementRecord) -> Result<()> {
        self.anchors
            .as_ref()
            .ok_or("Replacement anchors missing")?
            .check_replacement_progress(&record.state)?;
        if let RuntimeReplacementState::Replacing { directory_identity }
        | RuntimeReplacementState::FilesMoved { directory_identity } = &record.state
        {
            let retained = self
                .retained
                .as_ref()
                .ok_or("Retained directory not physically owned")?;
            if retained.identity() != directory_identity {
                return Err("Retained directory receipt differs from original pin".into());
            }
            retained.revalidate().map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    fn check_inventory(&self, record: &RuntimeReplacementRecord) -> Result<()> {
        let remaining = record
            .batch
            .files
            .iter()
            .filter(|f| !matches!(f.state, FileExchangeState::Installed { .. }))
            .map(|f| std::ffi::OsString::from(f.spec.file.name()))
            .collect();
        exact_names(&self.permit.intent.preparation.plan.directory(), &remaining)?;
        let retained = record
            .batch
            .files
            .iter()
            .filter(|f| {
                matches!(
                    f.state,
                    FileExchangeState::Retired { .. }
                        | FileExchangeState::PlaceIssued { .. }
                        | FileExchangeState::Installed { .. }
                )
            })
            .map(|f| std::ffi::OsString::from(f.spec.file.name()))
            .collect();
        if self.retained.is_some() {
            exact_names(&self.permit.intent.retained_directory(), &retained)?;
        } else if self
            .permit
            .intent
            .retained_directory()
            .try_exists()
            .map_err(|e| e.to_string())?
        {
            return Err(
                "Retained directory appeared outside original creation; never adopt".into(),
            );
        }
        Ok(())
    }
}
impl Drop for RuntimeReplacementGuard {
    fn drop(&mut self) {
        self.signal
            .0
            .store(false, std::sync::atomic::Ordering::Release);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_directory_check_rejects_unknown_entries_without_deleting_them() {
        let temp = tempfile::tempdir().unwrap();
        let empty = std::collections::HashSet::new();
        exact_names(temp.path(), &empty).unwrap();
        let sentinel = temp.path().join("sentinel");
        std::fs::write(&sentinel, b"preserve unknown file").unwrap();
        assert!(exact_names(temp.path(), &empty).is_err());
        assert_eq!(std::fs::read(&sentinel).unwrap(), b"preserve unknown file");
        let expected = [std::ffi::OsString::from("sentinel")].into_iter().collect();
        exact_names(temp.path(), &expected).unwrap();
        std::fs::create_dir(temp.path().join("unexpected-directory")).unwrap();
        assert!(exact_names(temp.path(), &expected).is_err());
        assert!(temp.path().join("unexpected-directory").is_dir());
    }
}
