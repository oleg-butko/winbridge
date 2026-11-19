//! Read-only updater result for presentation when the worker is offline.
use super::UpdatePhase;
use serde::{Deserialize, Serialize};

pub const DESKTOP_EARLY_ATTEMPT_MARKER: &[u8] = b"\0WinBridge.Desktop.EarlyAttempt.v1\0";
pub const DESKTOP_ROOTED_ATTEMPT_MARKER: &[u8] = b"\0WinBridge.Desktop.RootedAttempt.v1\0";

fn hexadecimal(byte: u8) -> bool {
    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
}

fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => hexadecimal(byte),
        })
}

fn valid_commit(commit: &str) -> bool {
    matches!(commit.len(), 40 | 64) && commit.bytes().all(hexadecimal)
}

const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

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

impl DesktopUpdateStatus {
    pub const FILE_NAME: &'static str = "desktop-status.json";
    pub const MAX_BYTES: u64 = 4096;

    pub fn needs_attempt_diagnosis(&self) -> bool {
        matches!(
            self.state,
            DesktopUpdateState::InProgress
                | DesktopUpdateState::AwaitingWorkerConfirmation
                | DesktopUpdateState::ActivationUnknown
                | DesktopUpdateState::ManualIntervention
        )
    }

    pub fn is_valid(&self) -> bool {
        use DesktopUpdateState as State;
        use UpdatePhase as Phase;

        self.schema_version == 1
            && valid_id(&self.update_id)
            && valid_commit(&self.target_source_commit)
            && self.root_revision <= MAX_SAFE_INTEGER
            && self.updated_at_ms <= MAX_SAFE_INTEGER
            && self
                .finalization_revision
                .is_none_or(|value| value <= MAX_SAFE_INTEGER)
            && match (self.phase, self.state, self.finalization_revision) {
                (Phase::Committed, State::AwaitingWorkerConfirmation, None | Some(0)) => true,
                (Phase::Committed, State::ActivationUnknown | State::WorkerConfirmed, Some(n)) => {
                    n > 0
                }
                (Phase::Deferred, State::Deferred, None)
                | (Phase::FailedBeforeCutover, State::FailedBeforeCutover, None)
                | (Phase::ManualIntervention, State::ManualIntervention, None) => true,
                (
                    Phase::Committed
                    | Phase::Deferred
                    | Phase::FailedBeforeCutover
                    | Phase::ManualIntervention,
                    _,
                    _,
                ) => false,
                (_, State::InProgress, None) => true,
                _ => false,
            }
    }
}

/// A persisted management error before the result can be confirmed. The key
/// identifies the diagnostic lookup. A known journal root is included separately.
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopEarlyUpdateAttempt {
    pub schema_version: u16,
    pub attempt_id: String,
    pub key: String,
    pub target_source_commit: String,
    pub detail: String,
    pub reported_at_ms: u64,
    #[cfg_attr(feature = "typescript", ts(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<DesktopUpdateStatus>,
    /// Display this warning only while the underlying journal presentation
    /// is the one that preceded it. Clock adjustments do not change ordering.
    pub previous_outcome: Option<DesktopUpdateStatus>,
}

impl DesktopEarlyUpdateAttempt {
    pub const FILE_NAME: &'static str = "desktop-early-attempt.json";
    pub const MAX_BYTES: u64 = 8192;

    pub fn is_valid(&self) -> bool {
        self.schema_version == 1
            && valid_id(&self.attempt_id)
            && valid_commit(&self.target_source_commit)
            && (1..=128).contains(&self.key.len())
            && !self.key.chars().any(char::is_control)
            && (1..=2048).contains(&self.detail.len())
            && !self.detail.chars().any(char::is_control)
            && (1..=MAX_SAFE_INTEGER).contains(&self.reported_at_ms)
            && self.update.as_ref().is_none_or(|update| {
                update.is_valid()
                    && update.needs_attempt_diagnosis()
                    && update.target_source_commit == self.target_source_commit
            })
            && self
                .previous_outcome
                .as_ref()
                .is_none_or(DesktopUpdateStatus::is_valid)
    }
}
