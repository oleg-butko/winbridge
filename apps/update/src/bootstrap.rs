//! Journal-only delegation data. This is NOT a wire request or a spawn permit.
//! Old keepers must never deserialize an entire future updater Root/SQLite model.
//! The live factory/one-shot journal admission and minimal wire bridge follow.
use serde::{Deserialize, Serialize};
use winbridge_platform::execution_domain::DomainIdentity;
use winbridge_protocol::{update::*, BuildIdentity};

type Result<T> = std::result::Result<T, String>;
mod bridge_command;
pub use bridge_command::{bridge_internal_arguments, BRIDGE_INTERNAL_OPERATION};
mod bridge_entry;
pub use bridge_entry::run_internal as run_bridge_internal;
mod configs;
pub use configs::BootstrapConfigPins;
const MAX: u64 = winbridge_core::update::MAX_UPDATE_COUNTER;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BootstrapFile {
    pub sha256: String,
    pub bytes: u64,
    pub file_identity: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BootstrapIntent {
    pub schema_version: u16,
    pub previous: KeeperBinding,
    pub update: UpdateRecord,
    pub launch_id: String,
    pub parent_owner_id: String,
    pub parent_epoch: u64,
    pub updater_build: BuildIdentity,
    pub image: BootstrapFile,
    pub config: BootstrapFile,
    pub stdout_identity: String,
    pub stderr_identity: String,
    pub token_sha256: String,
    pub excluded_domain: DomainIdentity,
    pub prepared_at_ms: u64,
}
fn need(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn hash(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn uuid(s: &str) -> bool {
    uuid::Uuid::parse_str(s).is_ok_and(|v| v.to_string() == s)
}
fn text(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && !s.chars().any(char::is_control)
}
fn process(p: &SupervisorProcess) -> bool {
    p.process_id != 0
        && hash(&p.host_id, 64)
        && p.birth
            .parse::<u64>()
            .is_ok_and(|v| v > 0 && v.to_string() == p.birth)
}
impl BootstrapFile {
    fn validate(&self) -> Result<()> {
        need(
            hash(&self.sha256, 64)
                && self.bytes > 0
                && self.bytes <= MAX
                && text(&self.file_identity, 512),
            "Invalid bootstrap file evidence",
        )
    }
}
impl BootstrapIntent {
    /// Data validation only. A successful result grants no process/Job/lock.
    pub fn validate(&self) -> Result<()> {
        need(
            serde_json::to_vec(self).map_err(|e| e.to_string())?.len() <= 32768,
            "Bootstrap intent exceeds record limit",
        )?;
        let ids = [
            &self.previous.update_id,
            &self.previous.launch_id,
            &self.update.update_id,
            &self.launch_id,
        ];
        need(
            ids.iter().all(|id| uuid(id))
                && (0..ids.len()).all(|i| ((i + 1)..ids.len()).all(|j| ids[i] != ids[j])),
            "Bootstrap update/launch identities alias or are invalid",
        )?;
        need(
            self.schema_version == 1
                && self.update.phase == UpdatePhase::Requested
                && self.update.revision == 0
                && self.update.request.contract_version == 1
                && self.update.reason.is_none()
                && self.update.updated_at_ms == self.update.accepted_at_ms,
            "Bootstrap needs a new Requested root",
        )?;
        need(
            process(&self.previous.worker)
                && process(&self.previous.coordinator)
                && self.previous.worker.process_id != self.previous.coordinator.process_id,
            "Bootstrap logical worker/physical keeper invalid or alias",
        )?;
        need(
            uuid(&self.previous.generation)
                && uuid(&self.previous.finalization_command_id)
                && hash(&self.previous.finalization_command_sha256, 64)
                && self
                    .previous
                    .selection_sha256
                    .as_deref()
                    .is_some_and(|v| hash(v, 64))
                && text(&self.previous.job_name, 1024),
            "Bootstrap has no complete historical keeper identity",
        )?;
        need(
            winbridge_core::config::valid_id(&self.previous.context.instance_id)
                && uuid(&self.previous.context.journal_incarnation),
            "Bootstrap worker context invalid",
        )?;
        need(
            uuid(&self.parent_owner_id)
                && self.parent_epoch > 0
                && self.parent_epoch <= MAX
                && self.prepared_at_ms >= self.update.updated_at_ms
                && self.update.updated_at_ms >= self.update.accepted_at_ms
                && self.prepared_at_ms <= MAX,
            "Bootstrap owner/time invalid",
        )?;
        let source = &self.update.request.source;
        need(
            hash(&source.source_commit, 40)
                && hash(&source.manifest_sha256, 64)
                && hash(&source.archive_sha256, 64)
                && text(&source.archive_name, 255)
                && !source.archive_name.contains(['/', '\\', ':'])
                && source.archive_name != "."
                && source.archive_name != "..",
            "Bootstrap source pin invalid",
        )?;
        let expected = &self.update.request.expected;
        need(
            uuid(&expected.installation_id)
                && hash(&expected.scope_sha256, 64)
                && hash(&expected.worker_config_sha256, 64)
                && hash(&expected.baseline_manifest_sha256, 64)
                && text(&expected.worker_build_id, 128)
                && text(&self.update.request.idempotency_key, 256),
            "Bootstrap installation preconditions invalid",
        )?;
        need(
            !self.updater_build.source_dirty
                && self.updater_build.source_commit.as_ref() == Some(&source.source_commit)
                && self.updater_build.source_manifest_sha256.as_ref()
                    == Some(&source.manifest_sha256)
                && text(&self.updater_build.version, 128)
                && text(&self.updater_build.build_id, 128),
            "Bootstrap updater is not from the requested clean source",
        )?;
        self.image.validate()?;
        self.config.validate()?;
        // config is the UPDATER config, not the loaded worker config. Their hashes
        // are intentionally not equated; live validation pins each fixed file.
        let files = [
            &self.image.file_identity,
            &self.config.file_identity,
            &self.stdout_identity,
            &self.stderr_identity,
        ];
        need(
            (0..files.len()).all(|i| ((i + 1)..files.len()).all(|j| files[i] != files[j])),
            "Bootstrap files alias",
        )?;
        need(
            hash(&self.token_sha256, 64)
                && text(&self.stdout_identity, 512)
                && text(&self.stderr_identity, 512)
                && self.stdout_identity != self.stderr_identity
                && self.image.file_identity != self.config.file_identity,
            "Bootstrap control/output identities invalid or alias",
        )?;
        self.excluded_domain.validate().map_err(|e| e.to_string())?;
        need(
            self.excluded_domain.host_id == self.previous.worker.host_id
                && self.excluded_domain.session_id == self.previous.worker.session_id,
            "Bootstrap task domain belongs to another host/session",
        )
    }
    /// Historical correlation only; never adopt a saved selection as live custody.
    pub fn validate_against(&self, selection: &crate::journal::KeeperSelection) -> Result<()> {
        self.validate()?;
        selection.validate().map_err(|e| e.to_string())?;
        let crate::activation::finalization::ActivationFinalizationState::Confirmed { receipt } =
            &selection.finalization.state
        else {
            return Err("Bootstrap parent not confirmed".into());
        };
        let b = &selection.finalization.command.binding;
        let old = &b.lifetime_command.binding;
        let expected = keeper_binding_from_receipt(
            old.update_id.clone(),
            old.launch_id.clone(),
            old.keeper.clone(),
            old.job_name.clone(),
            receipt,
            Some(selection.sha256().map_err(|e| e.to_string())?),
        );
        let current = &self.update.request.expected;
        need(
            self.update.accepted_at_ms >= selection.selected.updated_at_ms
                && self.previous == expected
                && current.installation_id == b.installation_id
                && current.scope_sha256 == b.scope_sha256
                && current.worker_build_id
                    == receipt.compatibility.identity.descriptor.build.build_id
                && current.worker_config_sha256 == receipt.compatibility.worker_config_sha256
                && current.baseline_manifest_sha256 == b.source_manifest_sha256
                && selection
                    .selected
                    .owner_epoch
                    .is_some_and(|v| self.parent_epoch > v)
                && selection.selected.owner_id.as_ref() != Some(&self.parent_owner_id),
            "Bootstrap changed historical keeper/current worker/installation/owner",
        )
    }
    /// A canonical key for immutable data, not a launch authorization.
    pub fn sha256(&self) -> Result<String> {
        self.validate()?;
        let mut bytes = b"winbridge.keeper.bootstrap-intent.v1\n".to_vec();
        bytes.extend(
            winbridge_protocol::canonical_evidence_json(
                &serde_json::to_value(self).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?,
        );
        Ok(crate::sha256(&bytes))
    }
    /// Names only: runtime scope and safe filesystem pins belong to a live owner.
    pub fn helper_components(&self) -> Result<[&str; 4]> {
        self.validate()?;
        Ok([
            "update",
            &self.update.update_id,
            "supervisor",
            "winbridge-update.exe",
        ])
    }
}
#[cfg(windows)]
pub use bridge::{ReentryAuthorizationView, ReentryLaunchAttempt, ReentryLaunchFailure};

#[cfg(test)]
#[path = "bootstrap/tests.rs"]
pub(crate) mod tests;

#[cfg(any(windows, test))]
mod files;
#[cfg(any(windows, test))]
pub use files::{FreshUpdater, PreparedBootstrapFiles};
#[cfg(any(windows, test))]
mod bridge;
#[cfg(windows)]
pub use bridge::{attest_current_bridge_creation, OriginalKeeperCreation};
#[cfg(any(windows, test))]
pub use bridge::{
    validate_bridge_abort_cleanup_challenge, validate_bridge_abort_worker_confirmation,
    validate_bridge_action, validate_bridge_bootstrap, validate_bridge_closing_observation,
    validate_bridge_handoff_binding, validate_bridge_loaded_worker, validate_bridge_ready,
    validate_opening_cleanup_challenge, validate_opening_cleanup_confirmation,
    validate_worker_bridge_authorization, BridgeFileContext, ForwardUpdater, PreparedBridgeFiles,
};
#[cfg(windows)]
pub use bridge::{
    BridgeAuthorizationView, BridgeLaunchAttempt, BridgeLaunchFailure, FreshBridgeAdmission,
    OriginalBridgeAbortCleanupView, OriginalBridgeClosingWitness,
    OriginalWorkerAuthorizationAttempt,
};

#[cfg(windows)]
mod admission;
#[cfg(windows)]
pub use admission::{BootstrapPreparation, BootstrapPreparationFailure, PreparedBootstrap};
#[cfg(windows)]
pub(crate) use bridge::OriginalBridgeControlApproval;
#[cfg(windows)]
pub(crate) use bridge::{OriginalBridgeAbortApproval, OriginalBridgeAbortCleanupApproval};

#[cfg(any(windows, test))]
mod launch;
#[cfg(windows)]
pub(crate) use launch::BootstrapSpawnedProcess;
#[cfg(windows)]
pub use launch::{
    BootstrapLaunchAttempt, BootstrapLaunchFailure, BootstrapOwnerReleaseFailure, BootstrapSession,
};

/// Process-wide hash deltas are diagnostics, never freshness/authority evidence.
#[cfg(any(windows, test))]
struct PhaseTrace {
    phase: &'static str,
    launch_id: String,
    started: std::time::Instant,
    hashes: [u64; 3],
    outcome: &'static str,
    checkpoints: Vec<serde_json::Value>,
}
#[cfg(any(windows, test))]
impl PhaseTrace {
    fn new(phase: &'static str, launch_id: &str) -> Self {
        Self {
            phase,
            launch_id: launch_id.into(),
            started: std::time::Instant::now(),
            hashes: crate::artifact::hash_counters(),
            outcome: "interrupted_or_unfinished",
            checkpoints: Vec::new(),
        }
    }
    fn finish(&mut self, success: bool) {
        self.outcome = if success { "ok" } else { "failed" };
    }
    fn sample(&self, checkpoint: &'static str) -> serde_json::Value {
        let current = crate::artifact::hash_counters();
        serde_json::json!({
            "checkpoint":checkpoint,"elapsedMs":self.started.elapsed().as_millis(),
            "processHashCallsDelta":current[0].saturating_sub(self.hashes[0]),
            "processHashBytesDelta":current[1].saturating_sub(self.hashes[1]),
            "processHashNsDelta":current[2].saturating_sub(self.hashes[2])
        })
    }
    fn mark(&mut self, checkpoint: &'static str) {
        // Original one-shot admission only; diagnostics cannot grow with idle
        // polling, grant authority or refresh the capture/startup clocks.
        if self.checkpoints.len() < 32 {
            self.checkpoints.push(self.sample(checkpoint));
        }
    }
    fn admission_snapshot(&self, known: bool, remaining_ms: u128) -> serde_json::Value {
        let mut view = self.snapshot();
        view["knownOriginalCommit"] = serde_json::json!(known);
        view["captureRemainingMsAtEntry"] = serde_json::json!(remaining_ms);
        view["captureBudgetMs"] =
            serde_json::json!(crate::supervisor::KeeperProbeCapture::BUDGET.as_millis());
        view
    }
    fn snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "phase":self.phase,"outcome":self.outcome,"checkpoints":self.checkpoints,
            "final":self.sample("return"),"processWideCounters":true
        })
    }
}
#[cfg(any(windows, test))]
impl Drop for PhaseTrace {
    fn drop(&mut self) {
        let current = crate::artifact::hash_counters();
        let delta: Vec<_> = current
            .into_iter()
            .zip(self.hashes)
            .map(|(n, old)| n.wrapping_sub(old))
            .collect();
        eprintln!(
            "WinBridge bootstrap {}",
            serde_json::json!({"event":"bootstrap_phase","phase":self.phase,"launchId":self.launch_id,"outcome":self.outcome,"elapsedMs":self.started.elapsed().as_millis(),"processHashCallsDelta":delta[0],"processHashBytesDelta":delta[1],"processHashNsDelta":delta[2],"checkpoints":self.checkpoints})
        );
    }
}

/// Keep completed original phase observations with the live owner. Stderr has
/// only a bounded tail and cannot carry earlier phases into a later failure.
/// Repeated calls preserve the first result; this data never authorizes work.
#[cfg(any(windows, test))]
#[derive(Default)]
struct BootstrapDiagnostics(std::collections::BTreeMap<&'static str, serde_json::Value>);
#[cfg(any(windows, test))]
impl BootstrapDiagnostics {
    fn record(&mut self, phase: &'static str, snapshot: serde_json::Value) {
        if self.0.len() < 8 {
            self.0.entry(phase).or_insert(snapshot);
        }
    }
    fn snapshot(&self) -> serde_json::Value {
        serde_json::json!({"phases":self.0,"processWideCounters":true,"authorityEvidence":false})
    }
}

#[cfg(windows)]
pub use bridge::{
    attest_current_bridge_reentry_creation, OriginalKeeperReentryCreation,
    OriginalReentryAdmission, OriginalWorkerReentryAuthorizationAttempt,
    ReentryAuthorizationFailure,
};
#[cfg(any(windows, test))]
pub use bridge::{
    validate_bridge_reentry_abort, validate_bridge_reentry_bootstrap,
    validate_bridge_reentry_creation, validate_bridge_reentry_ready,
    validate_worker_bridge_reentry_authorization, ForwardReentryUpdater, PreparedReentryFiles,
};

#[cfg(windows)]
pub use bridge::OriginalReentryOpeningCleanupView;

#[cfg(test)]
mod diagnostic_tests {
    use super::*;
    #[test]
    fn a_later_failure_keeps_original_completed_phase_timings_bounded() {
        let mut stored = BootstrapDiagnostics::default();
        let mut admission = PhaseTrace::new("admission", "diagnostic-fixture");
        for _ in 0..40 {
            admission.mark("physical_checkpoint");
        }
        admission.finish(true);
        let accepted = admission.admission_snapshot(true, 4500);
        assert_eq!(accepted["captureBudgetMs"], 6000);
        assert_eq!(accepted["captureRemainingMsAtEntry"], 4500);
        assert_eq!(accepted["knownOriginalCommit"], true);
        let failed = admission.admission_snapshot(false, 0);
        assert_eq!(failed["captureBudgetMs"], accepted["captureBudgetMs"]);
        assert_eq!(failed["knownOriginalCommit"], false);
        stored.record("admission", accepted.clone());
        let mut start = PhaseTrace::new("start", "diagnostic-fixture");
        start.mark("expired_before_start");
        start.finish(false);
        stored.record("start", start.snapshot());
        stored.record("admission", serde_json::json!({"outcome":"replacement"}));
        let view = stored.snapshot();
        assert_eq!(view["phases"]["admission"], accepted);
        assert_eq!(
            view["phases"]["admission"]["checkpoints"]
                .as_array()
                .unwrap()
                .len(),
            32
        );
        assert_eq!(view["phases"]["start"]["outcome"], "failed");
        assert_eq!(view["authorityEvidence"], false);
        for phase in ["a", "b", "c", "d", "e", "f", "overflow"] {
            stored.record(phase, serde_json::Value::Null);
        }
        let bounded = stored.snapshot();
        assert_eq!(bounded["phases"].as_object().unwrap().len(), 8);
        assert_eq!(bounded["phases"]["admission"], accepted);
        assert!(bounded["phases"].get("overflow").is_none());
    }
}
