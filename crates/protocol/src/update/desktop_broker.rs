//! Broker observations do not authorize saving, exiting, or cutover. Original
//! in-memory process/root custody cannot be reconstructed from these DTOs.
use super::{
    desktop_session::canonical_id, DesktopSessionBinding, SupervisorWorkerBinding,
    WorkerUpdateControlCommand, WorkerUpdateControlRequest,
};
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitReserveSpec {
    pub request_id: String,
    pub deadline_at_ms: u64,
    pub origin: WorkerUpdateControlRequest,
}
impl DesktopExitReserveSpec {
    pub fn valid(&self) -> bool {
        canonical_id(&self.request_id)
            && self.deadline_at_ms > 0
            && self.origin.control_version == 1
            && self.origin.command == WorkerUpdateControlCommand::Observe
    }
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum DesktopExitBrokerCommand {
    Reserve {
        spec: Box<DesktopExitReserveSpec>,
    },
    /// Reconcile lost Reserve ACK; absence never creates another attempt.
    Observe {
        spec: Box<DesktopExitReserveSpec>,
    },
    Inspect {
        request_id: String,
        correlation: String,
        session_id: String,
    },
    /// Release only a reservation. This contract cannot dispatch a GUI command.
    Retire {
        request_id: String,
        correlation: String,
    },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitBrokerRequest {
    pub contract_version: u16,
    pub command: DesktopExitBrokerCommand,
}
impl DesktopExitBrokerRequest {
    pub fn valid(&self) -> bool {
        self.contract_version == 1
            && match &self.command {
                DesktopExitBrokerCommand::Reserve { spec }
                | DesktopExitBrokerCommand::Observe { spec } => spec.valid(),
                DesktopExitBrokerCommand::Inspect {
                    request_id,
                    correlation,
                    session_id,
                } => {
                    canonical_id(request_id)
                        && canonical_id(correlation)
                        && canonical_id(session_id)
                }
                DesktopExitBrokerCommand::Retire {
                    request_id,
                    correlation,
                } => canonical_id(request_id) && canonical_id(correlation),
            }
    }
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DesktopExitReservationState {
    Binding,
    Bound,
    Failed,
    Retired,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitReservation {
    pub request: DesktopExitReserveSpec,
    pub correlation: String,
    pub state: DesktopExitReservationState,
    pub desktop: Option<DesktopSessionBinding>,
    pub error: Option<String>,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum DesktopExitBrokerOutcome {
    Observation {
        reservation: Box<DesktopExitReservation>,
    },
    Error {
        message: String,
    },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitBrokerReply {
    pub contract_version: u16,
    pub worker: SupervisorWorkerBinding,
    pub outcome: DesktopExitBrokerOutcome,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broker_callback_refuses_extra_commands_versions_and_noncanonical_correlations() {
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let mut request = DesktopExitBrokerRequest {
            contract_version: 1,
            command: DesktopExitBrokerCommand::Inspect {
                request_id: id.into(),
                correlation: id.into(),
                session_id: id.into(),
            },
        };
        assert!(request.valid());
        let raw = serde_json::to_value(&request).unwrap();
        assert_eq!(raw["command"]["data"]["requestId"], id);
        assert_eq!(raw["command"]["data"]["sessionId"], id);
        assert!(serde_json::from_value::<DesktopExitBrokerRequest>(raw)
            .unwrap()
            .valid());
        request.contract_version = 2;
        assert!(!request.valid());
        request.contract_version = 1;
        request.command = DesktopExitBrokerCommand::Retire {
            request_id: id.into(),
            correlation: id.to_uppercase(),
        };
        assert!(!request.valid());
        for raw in [
            r#"{"contractVersion":1,"command":{"kind":"prepare_exit","data":{}}}"#,
            r#"{"contractVersion":true,"command":{"kind":"retire","data":{"requestId":"ab234567-89ab-4cde-8f01-23456789abcd","correlation":"ab234567-89ab-4cde-8f01-23456789abcd"}}}"#,
            r#"{"contractVersion":1,"command":{"kind":"retire","data":{"requestId":"ab234567-89ab-4cde-8f01-23456789abcd","correlation":"ab234567-89ab-4cde-8f01-23456789abcd","exit":true}}}"#,
        ] {
            assert!(serde_json::from_str::<DesktopExitBrokerRequest>(raw).is_err());
        }
    }
}
