//! Frozen control messages. No updater SQL/Root, caller paths or command argv.
use super::{RuntimeBaselineView, UpdateRequest, UpdaterBridgeHandoffBinding};
use crate::LoadedWorkerIdentity;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const UPDATER_BRIDGE_CONTROL_CONTRACT: u16 = 1;
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
    pub struct UpdaterBridgeActionBinding {
        pub action_id: String,
        pub handoff_request_id: String,
        pub session_id: String,
        pub launch_id: String,
        pub update_id: String,
        pub owner_id: String,
        pub owner_epoch: u64,
        pub root_revision: u64,
        pub family: UpdaterBridgeActionFamily,
        pub input_sha256: String,
    }
    pub struct UpdaterBridgeActionApproval {
        pub action: UpdaterBridgeActionBinding,
        pub loaded_worker: LoadedWorkerIdentity,
        pub approved_at_ms: u64,
    }
    pub struct UpdaterBridgeControlResponse {
        pub bridge_control_version: u16,
        pub handoff_request_id: String,
        pub result: UpdaterBridgeControlResult,
    }
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdaterBridgeActionFamily {
    RuntimeBaseline,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBridgeControlRequest {
    pub bridge_control_version: u16,
    pub handoff: UpdaterBridgeHandoffBinding,
    pub token: String,
    pub command: UpdaterBridgeControlCommand,
}
impl std::fmt::Debug for UpdaterBridgeControlRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdaterBridgeControlRequest")
            .field("bridge_control_version", &self.bridge_control_version)
            .field("handoff", &self.handoff)
            .field("token", &"[redacted]")
            .field("command", &self.command)
            .finish()
    }
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdaterBridgeControlCommand {
    Propose {},
    Approve {
        action: Box<UpdaterBridgeActionBinding>,
        #[serde(rename = "loadedWorker")]
        loaded_worker: Box<LoadedWorkerIdentity>,
    },
    Observe {
        action: Box<UpdaterBridgeActionBinding>,
    },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdaterBridgeControlResult {
    Proposed {
        action: Box<UpdaterBridgeActionBinding>,
    },
    Approved {
        approval: Box<UpdaterBridgeActionApproval>,
    },
    /// The original capture returned an error. This is not a confirmed rollback
    /// or permission to capture again; only that same attempt may be observed.
    BaselineUnconfirmed {
        approval: Box<UpdaterBridgeActionApproval>,
        message: String,
    },
    BaselineCaptured {
        approval: Box<UpdaterBridgeActionApproval>,
        baseline: RuntimeBaselineView,
    },
    Rejected {
        message: String,
    },
}

pub fn updater_bridge_baseline_input_sha256(request: &UpdateRequest) -> Result<String, String> {
    let value = serde_json::to_value(request).map_err(|e| e.to_string())?;
    let bytes = crate::canonical_evidence_json(&value).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    hash.update(b"winbridge.bridge.action.runtime-baseline.v1\n");
    hash.update(bytes);
    Ok(format!("{:x}", hash.finalize()))
}
