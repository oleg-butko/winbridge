//! Separate intent-aware broker inspection. Neither this reply nor a caller's
//! request recreates the original GUI, supervisor, worker or SQLite authority.
use super::{
    desktop_session::canonical_id, DesktopSessionBinding, SupervisorProcess,
    SupervisorWorkerBinding,
};
use crate::RuntimeImageEvidence;
use serde::{Deserialize, Serialize};

/// One original Save/Exit budget, including broker authorization and physical
/// exit. Never renew it on observation or retry. Old shorter intents stay valid.
pub const DESKTOP_PREPARATION_WINDOW_MS: u64 = 120_000;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DesktopControlAction {
    PrepareSave,
    Observe,
    ReleaseBeforeExit,
    ExitSaved,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopControlInspection {
    pub contract_version: u16,
    pub request_id: String,
    pub correlation: String,
    pub session_id: String,
    pub intent_sha256: String,
    pub action: DesktopControlAction,
}
impl DesktopControlInspection {
    pub fn valid(&self) -> bool {
        self.contract_version == 2
            && [&self.request_id, &self.correlation, &self.session_id]
                .into_iter()
                .all(|s| canonical_id(s))
            && self.intent_sha256.len() == 64
            && self
                .intent_sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }
}

/// Projected ONLY from a strictly validated committed outbox under the original
/// live reservation. GUI compares its incoming action/binding to this reply.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopControlAuthorization {
    pub request: DesktopControlInspection,
    pub update_id: String,
    pub launch_id: String,
    pub owner_id: String,
    pub owner_epoch: u64,
    pub root_revision: u64,
    pub reason: String,
    pub admitted_at_ms: u64,
    pub deadline_at_ms: u64,
    /// Original committed command issue time, never observation time.
    pub issued_at_ms: Option<u64>,
    pub worker: SupervisorWorkerBinding,
    pub supervisor: SupervisorProcess,
    pub desktop: DesktopSessionBinding,
    pub saved_state: Option<RuntimeImageEvidence>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum DesktopControlInspectionOutcome {
    Authorized {
        authorization: Box<DesktopControlAuthorization>,
    },
    Error {
        message: String,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopControlInspectionReply {
    pub contract_version: u16,
    pub worker: SupervisorWorkerBinding,
    pub outcome: DesktopControlInspectionOutcome,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopGuiRequest {
    pub contract_version: u16,
    pub inspection: DesktopControlInspection,
    pub worker: SupervisorWorkerBinding,
}
impl DesktopGuiRequest {
    pub fn valid(&self) -> bool {
        self.contract_version == 1 && self.inspection.valid()
    }
    /// The action may change for Observe/Exit; all original attempt identity
    /// fields remain immutable. Neither equality nor this DTO is authority.
    pub fn same_attempt(&self, other: &Self) -> bool {
        let a = &self.inspection;
        let b = &other.inspection;
        self.contract_version == other.contract_version
            && self.worker == other.worker
            && a.request_id == b.request_id
            && a.correlation == b.correlation
            && a.session_id == b.session_id
            && a.intent_sha256 == b.intent_sha256
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopSavedReceipt {
    pub schema_version: u16,
    pub request_id: String,
    pub intent_sha256: String,
    pub desktop: DesktopSessionBinding,
    pub state_file: RuntimeImageEvidence,
    pub saved_at_ms: u64,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DesktopGuiPhase {
    WaitingFrontend,
    Freezing,
    Saved,
    Released,
    Failed,
    ExitRequested,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopGuiObservation {
    pub contract_version: u16,
    pub request_id: String,
    pub intent_sha256: String,
    pub session_id: String,
    pub phase: DesktopGuiPhase,
    pub reason: String,
    pub deadline_at_ms: u64,
    pub saved: Option<DesktopSavedReceipt>,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum DesktopGuiReply {
    Observation {
        observation: Box<DesktopGuiObservation>,
    },
    Error {
        message: String,
    },
}

/// Routing is deliberately separate from validation. Typed parsers consume the
/// ORIGINAL bytes so duplicate version/command fields remain errors.
pub enum DesktopBrokerFrame {
    Observation(super::DesktopExitBrokerRequest),
    Control(DesktopControlInspection),
}
pub fn parse_desktop_broker_frame(bytes: &[u8]) -> Result<DesktopBrokerFrame, serde_json::Error> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Route {
        contract_version: u16,
    }
    match serde_json::from_slice::<Route>(bytes)?.contract_version {
        2 => serde_json::from_slice(bytes).map(DesktopBrokerFrame::Control),
        _ => serde_json::from_slice(bytes).map(DesktopBrokerFrame::Observation),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control_routing_preserves_strict_original_bytes_and_legacy_refusals() {
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let request = DesktopControlInspection {
            contract_version: 2,
            request_id: id.into(),
            correlation: id.into(),
            session_id: id.into(),
            intent_sha256: "a".repeat(64),
            action: DesktopControlAction::PrepareSave,
        };
        assert!(request.valid());
        let raw = serde_json::to_string(&request).unwrap();
        assert!(matches!(
            parse_desktop_broker_frame(raw.as_bytes()).unwrap(),
            DesktopBrokerFrame::Control(_)
        ));
        for altered in [
            raw.replacen(
                "\"contractVersion\":2",
                "\"contractVersion\":2,\"contractVersion\":2",
                1,
            ),
            raw.replacen(
                "\"action\":\"prepare_save\"",
                "\"action\":\"prepare_save\",\"action\":\"observe\"",
                1,
            ),
            raw.replacen("{", "{\"endpoint\":\"foreign\",", 1),
            raw.replace("prepare_save", "force_exit"),
        ] {
            assert!(parse_desktop_broker_frame(altered.as_bytes()).is_err());
        }
        let mut bad = request.clone();
        bad.contract_version = 1;
        assert!(!bad.valid());
        bad = request.clone();
        bad.intent_sha256 = "A".repeat(64);
        assert!(!bad.valid());
        bad = request;
        bad.correlation = id.to_uppercase();
        assert!(!bad.valid());
        // Existing hello/broker v1 never accepts a control action by fallback.
        assert!(
            parse_desktop_broker_frame(br#"{"contractVersion":1,"action":"prepare_save"}"#)
                .is_err()
        );
    }
}
