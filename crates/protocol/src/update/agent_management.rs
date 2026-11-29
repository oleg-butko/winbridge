//! Agent management is an explicit command family, separate from readonly
//! extensions and frozen task RPC. The installed manager remains the authority.
use super::{ManagedUpdate, ManagedUpdateView, UpdateInstallationPin};
use crate::RequestContext;
use serde::{Deserialize, Serialize};

pub const AGENT_UPDATE_CONTRACT: &str = "winbridge.installed-update-management";
pub const AGENT_UPDATE_VERSION: u16 = 1;

pub fn agent_update_contract() -> crate::ContractRef {
    crate::ContractRef {
        id: AGENT_UPDATE_CONTRACT.into(),
        version: AGENT_UPDATE_VERSION,
    }
}

#[cfg(feature = "jsonschema")]
pub fn agent_update_schema_sha256() -> String {
    static DIGEST: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    DIGEST
        .get_or_init(|| {
            crate::evidence_sha256(
                &crate::canonical_evidence_json(&serde_json::json!({
                    "contract":agent_update_contract(),
                    "request":schemars::schema_for!(AgentUpdateRequest),
                    "reply":schemars::schema_for!(AgentUpdateReply),
                }))
                .expect("Installed-update DTO schema"),
            )
        })
        .clone()
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AgentUpdateCommand {
    Inspect,
    Start { update: Box<ManagedUpdate> },
    Observe { key: String },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentUpdateRequest {
    pub management_version: u16,
    pub context: RequestContext,
    /// Copied from the observed worker, never silently rebound on Start retry.
    pub expected_worker_generation: String,
    pub command: AgentUpdateCommand,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentUpdateOutcome {
    /// The manager handled the request; inspect error and operation for outcome.
    Responded,
    RejectedBeforeDispatch,
    /// No second Start: inspect the same original key and context.
    Unconfirmed,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentUpdateReply {
    pub management_version: u16,
    pub outcome: AgentUpdateOutcome,
    pub context: Option<RequestContext>,
    /// Actual serving generation; historical observation may survive cutover.
    pub worker_generation: Option<String>,
    pub installation: Option<UpdateInstallationPin>,
    pub operation: Option<ManagedUpdateView>,
    pub error: Option<String>,
}

impl AgentUpdateReply {
    pub fn rejected(message: String) -> Self {
        Self {
            management_version: AGENT_UPDATE_VERSION,
            outcome: AgentUpdateOutcome::RejectedBeforeDispatch,
            context: None,
            worker_generation: None,
            installation: None,
            operation: None,
            error: Some(message),
        }
    }

    pub fn unconfirmed(message: String) -> Self {
        Self {
            outcome: AgentUpdateOutcome::Unconfirmed,
            ..Self::rejected(message)
        }
    }

    pub fn validate_for(&self, request: &AgentUpdateRequest) -> Result<(), String> {
        if self.management_version != AGENT_UPDATE_VERSION {
            return Err("Unsupported installed-update response; no fallback or replay".into());
        }
        match self.outcome {
            AgentUpdateOutcome::Responded => {
                if self.context.as_ref() != Some(&request.context)
                    || !self
                        .worker_generation
                        .as_ref()
                        .is_some_and(|g| !g.is_empty())
                {
                    return Err("Installed-update reply scope differs; observe the original key without replay".into());
                }
            }
            AgentUpdateOutcome::RejectedBeforeDispatch | AgentUpdateOutcome::Unconfirmed => {
                if self.operation.is_some() || self.installation.is_some() || self.error.is_none() {
                    return Err("Unconfirmed/rejected installed-update reply cannot claim an operation result".into());
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum AgentUpdateSessionMessage {
    AgentUpdateRequest {
        id: String,
        request: Box<AgentUpdateRequest>,
    },
    AgentUpdateResponse {
        id: String,
        response: Box<AgentUpdateReply>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn inspect() -> serde_json::Value {
        json!({"managementVersion":1,"context":{"instanceId":"test", "journalIncarnation":"incarnation"},
            "expectedWorkerGeneration":"original-generation","command":{"kind":"inspect"}})
    }

    #[test]
    fn replies_do_not_turn_unknown_outcome_or_another_journal_into_success() {
        let request: AgentUpdateRequest = serde_json::from_value(inspect()).unwrap();
        let mut reply = AgentUpdateReply::unconfirmed("Lost original reply".into());
        assert!(reply.validate_for(&request).is_ok());
        reply.operation = Some(ManagedUpdateView {
            key: "same-key".into(),
            phase: super::super::ManagedUpdatePhase::Historical,
            update: None,
            coordinator: None,
            elapsed_ms: 0,
            error: None,
        });
        assert!(reply.validate_for(&request).is_err());
        reply.operation = None;
        reply.outcome = AgentUpdateOutcome::Responded;
        assert!(reply.validate_for(&request).is_err());
        reply.context = Some(request.context.clone());
        reply.worker_generation = Some("new-serving-generation".into());
        assert!(reply.validate_for(&request).is_ok());
        reply.context.as_mut().unwrap().journal_incarnation = "different".into();
        assert!(reply.validate_for(&request).is_err());
    }

    #[test]
    fn commands_cannot_supply_local_authority_or_installation_policy() {
        for field in [
            "worker",
            "runtimeDirectory",
            "executable",
            "token",
            "installation",
        ] {
            let mut value = inspect();
            value[field] = json!("client supplied");
            assert!(serde_json::from_value::<AgentUpdateRequest>(value).is_err());
        }
        let mut value = inspect();
        value["command"]["kind"] = json!("abort_before_cutover");
        assert!(serde_json::from_value::<AgentUpdateRequest>(value).is_err());
    }

    #[test]
    fn commands_have_explicit_scope_and_are_not_frozen_or_readonly_requests() {
        let request: AgentUpdateRequest = serde_json::from_value(inspect()).unwrap();
        let frame = AgentUpdateSessionMessage::AgentUpdateRequest {
            id: "one".into(),
            request: Box::new(request),
        };
        let bytes = serde_json::to_vec(&frame).unwrap();
        assert!(serde_json::from_slice::<AgentUpdateSessionMessage>(&bytes).is_ok());
        assert!(serde_json::from_slice::<crate::SessionMessage>(&bytes).is_err());
        assert!(serde_json::from_slice::<crate::ExtensionSessionMessage>(&bytes).is_err());
        for field in ["context", "expectedWorkerGeneration"] {
            let mut value = inspect();
            value.as_object_mut().unwrap().remove(field);
            assert!(serde_json::from_value::<AgentUpdateRequest>(value).is_err());
        }
        let duplicated = r#"{"managementVersion":1,"managementVersion":2,"context":{"instanceId":"test","journalIncarnation":"incarnation"},"expectedWorkerGeneration":"g","command":{"kind":"inspect"}}"#;
        assert!(serde_json::from_str::<AgentUpdateRequest>(duplicated).is_err());
    }
}
