//! V2 readiness observation. Nested V1 fields are data, never V1 authority.
use super::{KeeperBridgeReentryCreationEvidence, UpdaterBridgeReady};
use serde::{Deserialize, Serialize};
pub const UPDATER_BRIDGE_REENTRY_READY_CONTRACT: u16 = 2;
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
    pub struct UpdaterBridgeReentryReady {
        pub bridge_reentry_ready_version: u16,
        pub creation: KeeperBridgeReentryCreationEvidence,
        pub original: UpdaterBridgeReady,
    }
    pub struct UpdaterBridgeReentryReadyRequest {
        pub bridge_reentry_ready_version: u16,
        pub request_id: String,
        pub session_id: String,
        pub launch_id: String,
        pub creation_sha256: String,
        pub token_sha256: String,
    }
    pub struct UpdaterBridgeReentryReadyResponse {
        pub bridge_reentry_ready_version: u16,
        pub request_id: Option<String>,
        pub result: UpdaterBridgeReentryReadyResult,
    }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdaterBridgeReentryReadyResult {
    Ready {
        evidence: Box<UpdaterBridgeReentryReady>,
    },
    Rejected {
        message: String,
    },
}
pub fn updater_bridge_reentry_ready_endpoint_id(launch_id: &str) -> String {
    super::updater_bridge_handoff_endpoint_id(&format!("ready.v2:{launch_id}"))
}
