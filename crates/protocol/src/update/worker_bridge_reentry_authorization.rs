//! V2 startup authorization; nested historical metadata grants no V1 authority.
use super::{KeeperBridgeReentryCreationEvidence, SupervisorWorkerBinding};
use serde::{Deserialize, Serialize};

pub const WORKER_BRIDGE_REENTRY_AUTHORIZATION_CONTRACT: u16 = 2;

macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
    pub struct WorkerBridgeReentryAuthorizationRequest {
        pub worker_bridge_reentry_authorization_version: u16,
        pub request_id: String,
        pub binding: SupervisorWorkerBinding,
        pub creation: KeeperBridgeReentryCreationEvidence,
        pub token_sha256: String,
    }
    pub struct WorkerBridgeReentryAuthorizationEvidence {
        pub worker: SupervisorWorkerBinding,
        pub creation: KeeperBridgeReentryCreationEvidence,
    }
    pub struct WorkerBridgeReentryAuthorizationResponse {
        pub worker_bridge_reentry_authorization_version: u16,
        pub request_id: Option<String>,
        pub result: WorkerBridgeReentryAuthorizationResult,
    }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkerBridgeReentryAuthorizationResult {
    Authorized {
        evidence: Box<WorkerBridgeReentryAuthorizationEvidence>,
    },
    Rejected {
        message: String,
    },
}
