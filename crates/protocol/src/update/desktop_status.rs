//! Read-only updater result for presentation when the worker is offline.
use super::UpdatePhase;
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DesktopUpdateState {
    InProgress,
    AwaitingWorkerConfirmation,
    ActivationUnknown,
    /// The original worker was observed Active and that fact was saved.
    WorkerConfirmed,
    Deferred,
    FailedBeforeCutover,
    ManualIntervention,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopUpdateStatus {
    pub schema_version: u16,
    pub update_id: String,
    pub root_revision: u64,
    pub finalization_revision: Option<u64>,
    pub phase: UpdatePhase,
    pub state: DesktopUpdateState,
    pub target_source_commit: String,
    pub updated_at_ms: u64,
}
