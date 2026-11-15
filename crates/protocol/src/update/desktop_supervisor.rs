//! Separate original-parent mailbox; legacy SupervisorRequest is unchanged.
use super::desktop_session::canonical_id;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum DesktopSupervisorCommand {
    StartSave { request_id: String, reason: String },
    PrepareHeadless { request_id: String, reason: String },
    RequestExit { request_id: String },
    Observe { request_id: String },
    ObserveSaved { request_id: String },
    ObserveExit { request_id: String },
}
impl DesktopSupervisorCommand {
    pub fn request_id(&self) -> &str {
        match self {
            Self::StartSave { request_id, .. }
            | Self::PrepareHeadless { request_id, .. }
            | Self::RequestExit { request_id }
            | Self::Observe { request_id }
            | Self::ObserveSaved { request_id }
            | Self::ObserveExit { request_id } => request_id,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopSupervisorRequest {
    pub desktop_supervisor_version: u16,
    pub launch_id: String,
    pub expected_revision: u64,
    pub token: String,
    pub command: DesktopSupervisorCommand,
}
impl DesktopSupervisorRequest {
    pub fn valid(&self) -> bool {
        self.desktop_supervisor_version == 1
            && canonical_id(&self.launch_id)
            && canonical_id(self.command.request_id())
            && self.expected_revision > 0
            && self.token.len() == 64
            && self
                .token
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && match &self.command {
                DesktopSupervisorCommand::StartSave { reason, .. }
                | DesktopSupervisorCommand::PrepareHeadless { reason, .. } => {
                    !reason.is_empty()
                        && reason.len() <= 2048
                        && !reason.chars().any(char::is_control)
                }
                _ => true,
            }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DesktopSupervisorPhase {
    PreparingHeadless,
    Headless,
    PreparingSave,
    Saved,
    RequestingExit,
    Exited,
    Indeterminate,
    Historical,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopSupervisorReply {
    pub desktop_supervisor_version: u16,
    pub launch_id: String,
    pub request_id: String,
    pub phase: DesktopSupervisorPhase,
    pub driver_active: bool,
    /// Diagnostic only. The actual borrowed kernel/file/gate guard stays in the
    /// original supervisor; this boolean cannot be submitted as authority.
    pub exit_custody_held: bool,
    pub outbox: Option<serde_json::Value>,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_parent_mailbox_is_strict_and_does_not_extend_legacy_requests() {
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let query = DesktopSupervisorRequest {
            desktop_supervisor_version: 1,
            launch_id: id.into(),
            expected_revision: 3,
            token: "a".repeat(64),
            command: DesktopSupervisorCommand::StartSave {
                request_id: id.into(),
                reason: "Сохранение перед обновлением".into(),
            },
        };
        assert!(query.valid());
        let raw = serde_json::to_string(&query).unwrap();
        for bad in [
            raw.replacen("{", "{\"force\":true,", 1),
            raw.replacen(
                "\"desktopSupervisorVersion\":1",
                "\"desktopSupervisorVersion\":1,\"desktopSupervisorVersion\":1",
                1,
            ),
            raw.replace("start_save", "force_exit"),
        ] {
            assert!(serde_json::from_str::<DesktopSupervisorRequest>(&bad).is_err());
        }
        assert!(serde_json::from_str::<super::super::SupervisorRequest>(&raw).is_err());
    }
}
