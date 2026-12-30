//! Flat activation source binding. Metadata grants no launch, state access or custody.
//! The future ledger/driver must acquire fresh authority and the original guard.
use crate::{
    artifact::ImageEvidence,
    runtime_exchange::FileExchangeState,
    runtime_replacement::{RuntimeReplacementRecord, RuntimeReplacementState},
};
use serde::{Deserialize, Serialize};
use winbridge_core::update::MAX_UPDATE_COUNTER;
use winbridge_protocol::ArtifactDescriptor;
type Result<T> = std::result::Result<T, String>;

/// Includes the current graph checks on both sides of normal IPC.
/// Each query is also limited by the caller's remaining deadline.
#[cfg(windows)]
pub(crate) const READ_ONLY_OBSERVATION_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(90);
#[cfg(any(windows, test))]
pub(crate) const OBSERVATION_REPLY_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(
    winbridge_protocol::update::ACTIVATION_OBSERVATION_REPLY_WAIT_MS,
);
mod lifecycle;
pub use lifecycle::*;
pub mod channel;
pub mod controller;
#[cfg(any(windows, test))]
pub(crate) mod controller_probe;
mod controller_view;
pub mod finalization;
pub mod finalization_observation;
#[cfg(any(windows, test))]
pub(crate) mod finalization_probe;
mod finalization_view;
pub mod finalization_wire;
pub(crate) use finalization_view::view as finalization_view;
pub mod lifetime;
#[cfg(all(feature = "update-validation", any(windows, test)))]
pub(crate) mod lifetime_ready_loss;
mod lifetime_view;
pub mod resident_observation;
#[cfg(any(windows, test))]
pub(crate) mod resident_probe;
pub(crate) use lifetime_view::view as lifetime_view;
#[cfg(any(windows, test))]
pub(crate) mod lifetime_probe;
pub(crate) use controller_view::view as controller_view;
mod process_view;
pub mod service;
mod service_view;
pub(crate) use service_view::view as service_view;
#[cfg(any(windows, test))]
pub(crate) mod service_probe;
pub mod writer;
mod writer_record;
mod writer_view;
pub(crate) use process_view::state_view;
pub(crate) use process_view::view as process_view;
pub use writer_record::{ActivationWriterRecord, ActivationWriterState};
#[cfg(test)]
pub(crate) use writer_view::fixture as writer_view_fixture;
pub(crate) use writer_view::view as writer_view;
#[cfg(any(windows, test))]
mod owner_stack;
#[cfg(windows)]
pub(crate) use owner_stack::on_original_io;
mod timing;
#[doc(hidden)]
pub use timing::{
    ActivationTiming, ContinuationTiming, FinalizationScanTiming, LifetimeReceiverTiming,
};

/// Default for newly admitted attempts. A persisted attempt keeps its original
/// deadline across all phases and observations; this never renews an old grant.
pub const STARTUP_TIMEOUT_MS: u64 = 1_200_000;
/// Upper bound for newly admitted startup windows, shared by writer validators.
pub const MAX_STARTUP_TIMEOUT_MS: u64 = STARTUP_TIMEOUT_MS;
/// Old runtime SDKs accept at most five minutes. Absence never probes a new flag.
pub const LEGACY_STARTUP_TIMEOUT_MS: u64 = 300_000;
pub const STARTUP_BUDGET_MARKER: &str = "winbridge.worker.activation-startup.1:max600000";
pub const STARTUP_BUDGET_MARKER_V2: &str = "winbridge.worker.activation-startup.2:max1200000";
#[cfg(any(windows, test))]
pub(crate) fn startup_timeout_for_worker_bytes(bytes: &[u8]) -> u64 {
    if memchr::memmem::find(bytes, STARTUP_BUDGET_MARKER_V2.as_bytes()).is_some() {
        STARTUP_TIMEOUT_MS
    } else if memchr::memmem::find(bytes, STARTUP_BUDGET_MARKER.as_bytes()).is_some() {
        600_000
    } else {
        LEGACY_STARTUP_TIMEOUT_MS
    }
}

/// Fresh metadata preparation retains authentication material only in memory.
/// It grants no launch or instance-lock transfer; there is no JSON constructor.
pub struct ActivationPreparation {
    pub(crate) record: ActivationRecord,
    pub(crate) channel_nonce: String,
    #[cfg(windows)]
    pub(crate) deadline: std::time::Instant,
}
impl ActivationPreparation {
    pub fn record(&self) -> &ActivationRecord {
        &self.record
    }
    /// For the future trusted private-channel driver only; never publish/log it.
    pub fn channel_nonce(&self) -> &str {
        &self.channel_nonce
    }
    #[cfg(windows)]
    pub(crate) fn require_live_window(&self) -> Result<()> {
        if std::time::Instant::now() >= self.deadline {
            return Err(
                "Activation preparation deadline expired; no new execution or adoption".into(),
            );
        }
        Ok(())
    }
}
pub enum ActivationPreparationAdmission {
    Prepared(Box<ActivationPreparation>),
    Existing(Box<ActivationRecord>),
}
/// A single readonly updater snapshot. The receipt is the frozen expected
/// worker-journal data, not a permission to acquire state or start a writer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivationStateSnapshot {
    pub record: ActivationRecord,
    pub shutdown_receipt: winbridge_protocol::update::WorkerShutdownReceipt,
}
pub struct ActivationWriterPermit {
    pub(crate) record: ActivationWriterRecord,
}
impl ActivationWriterPermit {
    pub fn record(&self) -> &ActivationWriterRecord {
        &self.record
    }
}
pub enum ActivationWriterAdmission {
    Issued(Box<ActivationWriterPermit>),
    Existing(Box<ActivationWriterRecord>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivationWriterSnapshot {
    pub activation: ActivationRecord,
    pub writer: ActivationWriterRecord,
    pub shutdown_receipt: winbridge_protocol::update::WorkerShutdownReceipt,
}
/// Data for an already authenticated same-child receiver, never a startup grant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivationServiceSnapshot {
    pub writer: ActivationWriterSnapshot,
    pub service: service::ActivationServiceRecord,
}
#[cfg(windows)]
pub use crate::runtime_replacement::{
    ActivationControllerPreparation, ActivationFilesFailure, ActivationFilesGuard,
    ActivationFinalizationFailure, ActivationFinalizationGuard, ActivationFinalizationPreparation,
    ActivationKeeperAttempt, ActivationKeeperCustody, ActivationLaunchFailure,
    ActivationLifetimePreparation, ActivationProcessGuard, ActivationServicePreparation,
    CoordinatorRetirement,
};

pub(crate) fn view(
    value: Option<&ActivationRecord>,
) -> winbridge_protocol::update::ActivationPreparationView {
    use winbridge_protocol::update::{
        ActivationPreparationPhase as Phase, ActivationPreparationView,
    };
    let phase = match value.map(|v| &v.state) {
        None => Phase::NotPrepared,
        Some(ActivationState::Prepared {}) => Phase::Prepared,
        Some(ActivationState::Indeterminate { .. } | ActivationState::CreationFailed { .. }) => {
            Phase::Indeterminate
        }
        Some(_) => Phase::Progressed,
    };
    let reason = value.and_then(|v| match &v.state {
        ActivationState::Indeterminate { reason, .. }
        | ActivationState::CreationFailed { reason } => Some(reason.clone()),
        _ => None,
    });
    ActivationPreparationView {
        phase,
        attempt_id: value.map(|v| v.intent.attempt_id.clone()),
        revision: value.map(|v| v.revision),
        set_id: value.map(|v| v.intent.source.set_id.clone()),
        replacement_sha256: value.map(|v| v.intent.source.replacement_sha256.clone()),
        worker: value.map(|v| v.intent.source.worker.clone()),
        worker_config_sha256: value.map(|v| v.intent.context.worker_config.sha256.clone()),
        prepared_at_ms: value.map(|v| v.intent.admitted_at_ms),
        physical_custody_held: false,
        reason,
    }
}

#[cfg(test)]
pub(crate) use lifecycle::tests::{fixture as activation_fixture, stages as activation_stages};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivationSource {
    pub schema_version: u16,
    pub update_id: String,
    pub replacement_attempt_id: String,
    pub replacement_revision: u64,
    pub replacement_sha256: String,
    pub owner_id: String,
    pub owner_epoch: u64,
    pub launch_id: String,
    /// Expected VerifyingLocal edge, not evidence that the root reached it.
    pub parent_revision: u64,
    pub installation_id: String,
    pub scope_sha256: String,
    pub set_id: String,
    pub runtime_directory: String,
    pub runtime_identity: String,
    pub updater_config_sha256: String,
    pub shutdown_sha256: String,
    pub backup_sha256: String,
    pub manifest: ImageEvidence,
    pub worker: ImageEvidence,
    pub worker_descriptor: ArtifactDescriptor,
}

fn digest(record: &RuntimeReplacementRecord) -> Result<String> {
    let value = serde_json::to_value(record).map_err(|e| e.to_string())?;
    let mut bytes = b"winbridge.activation.replacement.v1\n".to_vec();
    bytes.extend(winbridge_protocol::canonical_evidence_json(&value).map_err(|e| e.to_string())?);
    Ok(crate::sha256(&bytes))
}
impl ActivationSource {
    /// Pure capture from terminal data. Does not observe files, current root,
    /// live owner or OS resources, and deliberately returns no execution permit.
    pub fn from_files_moved(record: &RuntimeReplacementRecord) -> Result<Self> {
        record.validate()?;
        if !matches!(record.state, RuntimeReplacementState::FilesMoved { .. }) {
            return Err("Activation source requires the complete manifest-last replacement".into());
        }
        let installed = |index: usize| match &record.batch.files[index].state {
            FileExchangeState::Installed { installed, .. } => Ok(installed.clone()),
            _ => Err("Activation source has an incomplete installed file".to_string()),
        };
        let plan = &record.intent.preparation.plan;
        Ok(Self {
            schema_version: 1,
            update_id: plan.update_id.clone(),
            replacement_attempt_id: record.intent.attempt_id.clone(),
            replacement_revision: record.revision,
            replacement_sha256: digest(record)?,
            owner_id: plan.owner_id.clone(),
            owner_epoch: plan.owner_epoch,
            launch_id: plan.launch_id.clone(),
            parent_revision: plan
                .parent_revision
                .checked_add(1)
                .filter(|n| *n <= MAX_UPDATE_COUNTER)
                .ok_or("Activation parent revision exhausted")?,
            installation_id: plan.manifest.installation_id.clone(),
            scope_sha256: plan.manifest.scope_sha256.clone(),
            set_id: plan.manifest.set_id.clone(),
            runtime_directory: plan.runtime_directory.clone(),
            runtime_identity: plan.runtime_identity.clone(),
            updater_config_sha256: plan.config_sha256.clone(),
            shutdown_sha256: plan.proofs.shutdown_sha256.clone(),
            backup_sha256: plan.proofs.backup_sha256.clone(),
            manifest: installed(4)?,
            worker: installed(0)?,
            worker_descriptor: plan.manifest.artifacts[0].descriptor.clone(),
        })
    }
    /// Compare with the retained immutable replacement, not a newer executable's
    /// interpretation of capability support. Historical binding stays historical.
    pub fn validate(&self, record: &RuntimeReplacementRecord) -> Result<()> {
        if *self != Self::from_files_moved(record)? {
            return Err("Activation source differs from exact replacement/owner/generation".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
