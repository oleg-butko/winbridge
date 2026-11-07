//! Original worker startup authorization only; never a Root, Handoff or control permit.
use super::{KeeperCreationEvidence, SupervisorWorkerBinding};
use serde::{Deserialize, Serialize};
pub const WORKER_BRIDGE_AUTHORIZATION_CONTRACT: u16 = 1;
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
 pub struct WorkerBridgeAuthorizationRequest {
    pub worker_bridge_authorization_version:u16,
    pub request_id:String,
    pub binding:SupervisorWorkerBinding,
    pub creation:KeeperCreationEvidence,
    pub token_sha256:String,
 }
 pub struct WorkerBridgeAuthorizationEvidence {
    pub worker:SupervisorWorkerBinding,
    pub creation:KeeperCreationEvidence,
    pub keeper_owner_id:String,
    pub keeper_owner_epoch:u64,
    pub original_journal_schema:u32,
 }
 pub struct WorkerBridgeAuthorizationResponse {
    pub worker_bridge_authorization_version:u16,
    pub request_id:Option<String>,
    pub result:WorkerBridgeAuthorizationResult,
 }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkerBridgeAuthorizationResult {
    Authorized {
        evidence: Box<WorkerBridgeAuthorizationEvidence>,
    },
    Rejected {
        message: String,
    },
}
