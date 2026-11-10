//! Cleanup of a created V2 child before ANY SQL attempt. No opening receipt.
//! This separate contract cannot represent a retained/unknown SQL outcome.
use super::{
    KeeperBridgeOwnerStampV2, SupervisorProcess, SupervisorWorkerBinding, UpdaterBridgeAbortBinding,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT: u16 = 2;
pub const UPDATER_BRIDGE_PRE_SQL_CLEANUP_SUPPORT_MARKER: &[u8] =
    b"\0WinBridge.UpdaterBridgePreSqlCleanupSupport.query-3\0";
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
 pub struct UpdaterBridgePreSqlCleanupSupport {
  pub schema_version:u16,
  pub kind:String,
  pub query_contract:u16,
  pub descriptor:crate::ArtifactDescriptor,
  pub process:SupervisorProcess,
  pub build_flavor:super::UpdaterBuildFlavor,
  pub updater_journal_schema:u32,
  pub pre_sql_cleanup_contract:Option<u16>,
 }
 pub struct UpdaterBridgePreSqlCleanupV2Challenge {
  pub challenge_id:String,
  pub closing_id:String,
  pub abort:UpdaterBridgeAbortBinding,
  pub creation_sha256:String,
  pub updater:SupervisorProcess,
  pub updater_journal_schema:u32,
  /// Data from the actual keeper creator, never a newly observed SQL owner.
  pub current_owner:KeeperBridgeOwnerStampV2,
 }
 pub struct UpdaterBridgePreSqlCleanupV2Confirmation {
  pub challenge_sha256:String,
  pub observation_id:String,
  pub observed_at_ms:u64,
  pub worker:SupervisorWorkerBinding,
 }
 pub struct UpdaterBridgePreSqlCleanupV2Request {
  pub bridge_pre_sql_cleanup_v2_version:u16,
  pub request_id:String,
  pub abort:UpdaterBridgeAbortBinding,
  pub creation_sha256:String,
  pub token_sha256:String,
  pub command:UpdaterBridgePreSqlCleanupV2Command,
 }
 pub struct UpdaterBridgePreSqlCleanupV2Response {
  pub bridge_pre_sql_cleanup_v2_version:u16,
  pub request_id:Option<String>,
  pub result:UpdaterBridgePreSqlCleanupV2Result,
 }
}
macro_rules! tagged {($tag:literal;$($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(tag=$tag,rename_all="snake_case",rename_all_fields="camelCase",deny_unknown_fields)] $i
)*};}
tagged! {"action";
 pub enum UpdaterBridgePreSqlCleanupV2Command {
  Prepare {},
  Observe {challenge_sha256:Option<String>},
  Confirm {confirmation:Box<UpdaterBridgePreSqlCleanupV2Confirmation>},
 }
}
tagged! {"kind";
 pub enum UpdaterBridgePreSqlCleanupV2Result {
  Status {challenge:Option<Box<UpdaterBridgePreSqlCleanupV2Challenge>>,confirmation:Option<Box<UpdaterBridgePreSqlCleanupV2Confirmation>>},
  Rejected {message:String},
 }
}
pub fn updater_bridge_pre_sql_cleanup_v2_endpoint_id(launch: &str) -> String {
    super::updater_bridge_handoff_endpoint_id(&format!("pre-sql-cleanup.v2:{launch}"))
}
pub fn updater_bridge_pre_sql_cleanup_v2_sha256(value: &impl Serialize) -> Result<String, String> {
    let mut h = Sha256::new();
    h.update(b"winbridge.bridge.pre-sql-cleanup.v2\n");
    h.update(
        crate::canonical_evidence_json(&serde_json::to_value(value).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?,
    );
    Ok(format!("{:x}", h.finalize()))
}
