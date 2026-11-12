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

impl DesktopUpdateStatus {
    pub const FILE_NAME: &'static str = "desktop-status.json";
    pub const MAX_BYTES: u64 = 4096;

    pub fn is_valid(&self) -> bool {
        use DesktopUpdateState as State;
        use UpdatePhase as Phase;

        let hexadecimal = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        let id = self.update_id.as_bytes();
        let valid_id = id.len() == 36
            && id.iter().enumerate().all(|(index, &byte)| match index {
                8 | 13 | 18 | 23 => byte == b'-',
                _ => hexadecimal(byte),
            });
        const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;
        self.schema_version == 1
            && valid_id
            && matches!(self.target_source_commit.len(), 40 | 64)
            && self.target_source_commit.bytes().all(hexadecimal)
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
