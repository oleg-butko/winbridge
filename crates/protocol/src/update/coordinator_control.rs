//! Original-parent continuation control. Neither a reply nor saved status grants
//! custody; the original supervisor retains every driver and native resource.
use super::desktop_session::canonical_id;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CoordinatorCommand {
    PrepareCandidate { reason: String },
    Continue { reason: String },
    Observe,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CoordinatorRequest {
    pub coordinator_control_version: u16,
    pub update_id: String,
    pub launch_id: String,
    pub request_id: String,
    pub expected_revision: u64,
    pub token: String,
    pub command: CoordinatorCommand,
}
impl CoordinatorRequest {
    pub fn valid(&self) -> bool {
        self.coordinator_control_version == 1
            && [&self.update_id, &self.launch_id, &self.request_id]
                .into_iter()
                .all(|id| canonical_id(id))
            && self.expected_revision > 0
            && self.token.len() == 64
            && self
                .token
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            && match &self.command {
                CoordinatorCommand::PrepareCandidate { reason }
                | CoordinatorCommand::Continue { reason } => {
                    !reason.is_empty()
                        && reason.len() <= 2048
                        && !reason.chars().any(char::is_control)
                }
                CoordinatorCommand::Observe => true,
            }
    }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoordinatorPhase {
    Historical,
    Running,
    Prepared,
    Indeterminate,
    Completed,
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CoordinatorStatus {
    pub phase: CoordinatorPhase,
    pub stage: Option<String>,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CoordinatorResponse {
    pub coordinator_control_version: u16,
    pub update_id: String,
    pub launch_id: String,
    pub request_id: String,
    pub status: CoordinatorStatus,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuation_control_is_separate_strict_and_contains_no_runtime_paths() {
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let request = CoordinatorRequest {
            coordinator_control_version: 1,
            update_id: id.into(),
            launch_id: id.into(),
            request_id: id.into(),
            expected_revision: 2,
            token: "a".repeat(64),
            command: CoordinatorCommand::Continue {
                reason: "Завершить проверенное обновление".into(),
            },
        };
        assert!(request.valid());
        let raw = serde_json::to_string(&request).unwrap();
        assert!(serde_json::from_str::<super::super::SupervisorRequest>(&raw).is_err());
        for bad in [
            raw.replacen("{", "{\"runtimeDirectory\":\"K:\\\\other\",", 1),
            raw.replace(
                "\"coordinatorControlVersion\":1",
                "\"coordinatorControlVersion\":1,\"coordinatorControlVersion\":1",
            ),
            raw.replace("\"expectedRevision\":2", "\"expectedRevision\":true"),
            raw.replace("continue", "resume_saved"),
        ] {
            assert!(serde_json::from_str::<CoordinatorRequest>(&bad).is_err());
        }
        let mut bad = request;
        bad.token = "A".repeat(64);
        assert!(!bad.valid());
        bad.token = "a".repeat(64);
        bad.command = CoordinatorCommand::Continue {
            reason: "bad\nreason".into(),
        };
        assert!(!bad.valid());
    }
}
