//! Original startup Handoff; no future Root or SQL layout on the old worker.
use super::{KeeperLaunchStatus, UpdaterBridgeReady};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const UPDATER_BRIDGE_HANDOFF_CONTRACT: u16 = 1;
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
 pub struct UpdaterBridgeHandoffBinding {
    pub request_id:String,
    pub session_id:String,
    pub launch_id:String,
    pub ready_sha256:String,
    pub token_sha256:String,
    pub keeper:KeeperLaunchStatus,
 }
 pub struct UpdaterBridgeHandoffRequest {
    pub bridge_handoff_version:u16,
    pub binding:UpdaterBridgeHandoffBinding,
    pub command:UpdaterBridgeHandoffCommand,
 }
 pub struct UpdaterBridgeHandoffReceipt {
    pub binding:UpdaterBridgeHandoffBinding,
    pub ready:UpdaterBridgeReady,
    pub committed_at_ms:u64,
 }
 pub struct UpdaterBridgeHandoffResponse {
    pub bridge_handoff_version:u16,
    pub request_id:Option<String>,
    pub result:UpdaterBridgeHandoffResult,
 }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdaterBridgeHandoffCommand {
    Commit,
    Observe,
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdaterBridgeHandoffResult {
    Committed {
        receipt: Box<UpdaterBridgeHandoffReceipt>,
    },
    Pending {},
    Rejected {
        message: String,
    },
}
fn digest(domain: &[u8], value: &impl Serialize) -> Result<String, String> {
    let value = serde_json::to_value(value).map_err(|e| e.to_string())?;
    let bytes = crate::canonical_evidence_json(&value).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    h.update(domain);
    h.update(bytes);
    Ok(format!("{:x}", h.finalize()))
}
fn endpoint_id(hash: &str) -> String {
    format!(
        "{}-{}-{}-{}-{}",
        &hash[..8],
        &hash[8..12],
        &hash[12..16],
        &hash[16..20],
        &hash[20..32]
    )
}
pub fn updater_bridge_ready_sha256(ready: &UpdaterBridgeReady) -> Result<String, String> {
    digest(b"winbridge.bridge.ready.v1\n", ready)
}
pub fn updater_bridge_handoff_endpoint_id(launch: &str) -> String {
    // Hashing a string cannot fail; the endpoint remains a canonical UUID shape.
    endpoint_id(&format!(
        "{:x}",
        Sha256::digest(
            [
                b"winbridge.bridge.handoff.v1\n".as_slice(),
                launch.as_bytes()
            ]
            .concat()
        )
    ))
}
pub fn updater_bridge_control_endpoint_id(
    binding: &UpdaterBridgeHandoffBinding,
) -> Result<String, String> {
    digest(b"winbridge.bridge.control.v1\n", binding).map(|hash| endpoint_id(&hash))
}
