//! Original live preparation; an opaque SQL fact and pinned files still do not
//! authorize a keeper CreateProcess without that keeper's own ancestry checks.
use super::*;
use crate::{
    journal::{
        BootstrapReservation, BootstrapReservationAdmission, BootstrapReservationCommit,
        UpdateAuthority, UpdateJournal,
    },
    supervisor::KeeperProbeCapture,
};
use std::time::{SystemTime, UNIX_EPOCH};
#[must_use = "Retain the original admission resources until its outcome is resolved"]
pub struct PreparedBootstrap {
    pub(super) files: PreparedBootstrapFiles,
    pub(super) capture: KeeperProbeCapture,
    pub(super) known: Box<BootstrapReservationCommit>,
    pub(super) diagnostics: BootstrapDiagnostics,
}
pub enum BootstrapPreparation {
    Prepared(Box<PreparedBootstrap>),
    Existing(Box<BootstrapReservation>),
}
#[must_use = "Failed/uncertain admission retains its original pins; do not replay SQL or creation"]
pub struct BootstrapPreparationFailure {
    pub reason: String,
    _files: PreparedBootstrapFiles,
    _capture: KeeperProbeCapture,
    _known: Option<Box<BootstrapReservationCommit>>,
    diagnostics: Option<serde_json::Value>,
}
impl BootstrapPreparationFailure {
    /// Bounded observations, never a grant or enough data to replay admission.
    pub fn diagnostics(&self) -> Option<&serde_json::Value> {
        self.diagnostics.as_ref()
    }
}
impl PreparedBootstrapFiles {
    /// Must be called in the actual worker. `own_state` checks its live mode and
    /// execution-domain witness without waiting for Store locks under SQL locks.
    /// This method does not turn an ancestor's saved PID into an exit fact:
    /// the actual keeper creator must still prove its retained predecessor exited.
    pub fn admit(
        self,
        j: &mut UpdateJournal,
        a: &UpdateAuthority,
        capture: KeeperProbeCapture,
        mut own_state: impl FnMut() -> Result<()>,
    ) -> std::result::Result<BootstrapPreparation, Box<BootstrapPreparationFailure>> {
        let mut trace = PhaseTrace::new("admission", self.launch_id());
        let capture_remaining_at_entry = capture.remaining_budget().as_millis();
        let mut known = None;
        let result = (|| {
            trace.mark("files_check_begin");
            self.require_current()?;
            trace.mark("files_checked");
            capture.require_current()?;
            trace.mark("capture_checked");
            own_state()?;
            trace.mark("own_state_checked");
            let at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_millis();
            if at > winbridge_core::update::MAX_UPDATE_COUNTER as u128 {
                return Err("Bootstrap clock out of range".into());
            }
            let (intent, spec) = self.intent(capture.binding(), at as u64)?;
            match j
                .commit_bootstrap_reservation(a, intent, spec, |_, _| {
                    trace.mark("sql_checkpoint_begin");
                    self.require_current()?;
                    trace.mark("sql_checkpoint_files_checked");
                    capture.require_current()?;
                    trace.mark("sql_checkpoint_capture_checked");
                    own_state()?;
                    trace.mark("sql_checkpoint_own_state_checked");
                    Ok(())
                })
                .map_err(|failure| {
                    let message = failure.to_string();
                    let (_, committed) = failure.into_parts();
                    known = committed;
                    message
                })? {
                BootstrapReservationAdmission::Committed(k) => {
                    trace.mark("known_commit_returned");
                    known = Some(k);
                    Ok(None)
                }
                BootstrapReservationAdmission::Existing(r) => Ok(Some(r)),
            }
        })();
        let mut output = match result {
            Ok(Some(data)) => Ok(BootstrapPreparation::Existing(data)),
            Ok(None) => {
                let attempt = PreparedBootstrap {
                    files: self,
                    capture,
                    known: known.expect("Only the original COMMIT returns Prepared"),
                    diagnostics: BootstrapDiagnostics::default(),
                };
                match attempt.require_current_traced(j, a, own_state, |phase| trace.mark(phase)) {
                    Ok(()) => Ok(BootstrapPreparation::Prepared(Box::new(attempt))),
                    Err(reason) => Err(Box::new(BootstrapPreparationFailure {
                        reason: format!("Bootstrap SQL COMMIT is known; coordinator not created, original pins retained: {reason}"),
                        _files: attempt.files,
                        _capture: attempt.capture,
                        _known: Some(attempt.known),
                        diagnostics: None,
                    })),
                }
            }
            Err(reason) => Err(Box::new(BootstrapPreparationFailure {
                reason,
                _files: self,
                _capture: capture,
                _known: known,
                diagnostics: None,
            })),
        };
        trace.finish(output.is_ok());
        if let Err(failure) = &mut output {
            let mut snapshot = trace.snapshot();
            snapshot["knownOriginalCommit"] = serde_json::json!(failure._known.is_some());
            snapshot["captureRemainingMsAtEntry"] = serde_json::json!(capture_remaining_at_entry);
            snapshot["captureBudgetMs"] =
                serde_json::json!(winbridge_transport::supervisor::TIMEOUT.as_millis());
            failure.diagnostics = Some(snapshot);
        } else if let Ok(BootstrapPreparation::Prepared(attempt)) = &mut output {
            let mut snapshot = trace.snapshot();
            snapshot["knownOriginalCommit"] = serde_json::json!(true);
            snapshot["captureRemainingMsAtEntry"] = serde_json::json!(capture_remaining_at_entry);
            snapshot["captureBudgetMs"] =
                serde_json::json!(winbridge_transport::supervisor::TIMEOUT.as_millis());
            attempt.diagnostics.record("admission", snapshot);
        }
        output
    }
}
impl PreparedBootstrap {
    pub fn reservation(&self) -> &BootstrapReservation {
        self.known.reservation()
    }
    pub fn require_current(
        &self,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        own_state: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.require_current_traced(j, a, own_state, |_| {})
    }
    pub(super) fn require_current_traced(
        &self,
        j: &UpdateJournal,
        a: &UpdateAuthority,
        mut own_state: impl FnMut() -> Result<()>,
        mut checkpoint: impl FnMut(&'static str),
    ) -> Result<()> {
        checkpoint("post_commit_capture_begin");
        self.capture.require_current()?;
        checkpoint("post_commit_capture_checked");
        self.files.require_current()?;
        checkpoint("post_commit_files_checked");
        own_state()?;
        checkpoint("post_commit_own_state_checked");
        j.require_known_bootstrap(a, &self.known)
            .map_err(|e| e.to_string())?;
        checkpoint("post_commit_reservation_checked");
        self.capture.require_current()
    }
}
