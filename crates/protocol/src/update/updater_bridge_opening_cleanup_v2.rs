//! Separate no-admission opening cleanup. No V1 NoSqlAttempt reinterpretation.
use super::{
    KeeperBridgeOpeningReceiptV2, SupervisorProcess, SupervisorWorkerBinding,
    UpdaterBridgeAbortBinding,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const UPDATER_BRIDGE_OPENING_CLEANUP_V2_CONTRACT: u16 = 2;
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
 pub struct UpdaterBridgeOpeningCleanupV2Challenge {
  pub challenge_id:String,
  pub closing_id:String,
  pub abort:UpdaterBridgeAbortBinding,
  pub creation_sha256:String,
  pub updater:SupervisorProcess,
  pub updater_journal_schema:u32,
  pub opening:KeeperBridgeOpeningReceiptV2,
 }
 pub struct UpdaterBridgeOpeningCleanupV2Confirmation {
  pub challenge_sha256:String,
  pub observation_id:String,
  pub observed_at_ms:u64,
  pub worker:SupervisorWorkerBinding,
 }
 pub struct UpdaterBridgeOpeningCleanupV2Request {
  pub bridge_opening_cleanup_v2_version:u16,
  pub request_id:String,
  pub abort:UpdaterBridgeAbortBinding,
  pub creation_sha256:String,
  pub token_sha256:String,
  pub command:UpdaterBridgeOpeningCleanupV2Command,
 }
 pub struct UpdaterBridgeOpeningCleanupV2Response {
  pub bridge_opening_cleanup_v2_version:u16,
  pub request_id:Option<String>,
  pub result:UpdaterBridgeOpeningCleanupV2Result,
 }
}
macro_rules! tagged {($tag:literal;$($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(tag=$tag,rename_all="snake_case",rename_all_fields="camelCase",deny_unknown_fields)] $i
)*};}
tagged! {"action";
 pub enum UpdaterBridgeOpeningCleanupV2Command {
  Prepare {},
  Observe {challenge_sha256:Option<String>},
  Confirm {confirmation:Box<UpdaterBridgeOpeningCleanupV2Confirmation>},
 }
}
tagged! {"kind";
 pub enum UpdaterBridgeOpeningCleanupV2Result {
  Status {challenge:Option<Box<UpdaterBridgeOpeningCleanupV2Challenge>>,confirmation:Option<Box<UpdaterBridgeOpeningCleanupV2Confirmation>>},
  Rejected {message:String},
 }
}
pub fn updater_bridge_opening_cleanup_v2_endpoint_id(launch: &str) -> String {
    super::updater_bridge_handoff_endpoint_id(&format!("opening-cleanup.v2:{launch}"))
}
pub fn updater_bridge_opening_cleanup_v2_sha256(value: &impl Serialize) -> Result<String, String> {
    let mut h = Sha256::new();
    h.update(b"winbridge.bridge.opening-cleanup.v2\n");
    h.update(
        crate::canonical_evidence_json(&serde_json::to_value(value).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?,
    );
    Ok(format!("{:x}", h.finalize()))
}
