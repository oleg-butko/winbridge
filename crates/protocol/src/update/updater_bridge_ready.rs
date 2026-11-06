//! Frozen startup observation only. No future Root/SQL model or effect permit.
use super::{KeeperCreationEvidence, SupervisorWorkerBinding, UpdateRequest};
use serde::{Deserialize, Serialize};
pub const UPDATER_BRIDGE_READY_CONTRACT: u16 = 1;

macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
 pub struct UpdaterBridgeReady {
    pub bridge_ready_version:u16,
    pub creation:KeeperCreationEvidence,
    pub worker:SupervisorWorkerBinding,
    pub request:UpdateRequest,
    pub original_owner_id:String,
    pub original_owner_epoch:u64,
    pub from_schema:u32,
    pub to_schema:u32,
    pub owner_id:String,
    pub owner_epoch:u64,
    pub update_id:String,
    pub admitted_at_ms:u64,
 }
 pub struct UpdaterBridgeReadyRequest {
    pub bridge_ready_version:u16,
    pub request_id:String,
    pub session_id:String,
    pub launch_id:String,
    pub token_sha256:String,
 }
 pub struct UpdaterBridgeReadyResponse {
    pub bridge_ready_version:u16,
    pub request_id:Option<String>,
    pub result:UpdaterBridgeReadyResult,
 }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdaterBridgeReadyResult {
    Ready { evidence: Box<UpdaterBridgeReady> },
    Rejected { message: String },
}
