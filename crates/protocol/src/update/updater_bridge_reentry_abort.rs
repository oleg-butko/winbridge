//! Explicit V2 outer frames. Nested abort V1 metadata is data, never V1 authority.
use super::{
    KeeperBridgeReentryCreationEvidence, UpdaterBridgeAbortRequest, UpdaterBridgeAbortResponse,
};
use serde::{Deserialize, Serialize};
pub const UPDATER_BRIDGE_REENTRY_ABORT_CONTRACT: u16 = 2;
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBridgeReentryAbortRequest {
    pub bridge_reentry_abort_version: u16,
    pub creation_sha256: String,
    pub original: UpdaterBridgeAbortRequest,
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBridgeReentryAbortResponse {
    pub bridge_reentry_abort_version: u16,
    pub creation_sha256: String,
    pub original: UpdaterBridgeAbortResponse,
}
/// Correlation digest only. Serialized evidence cannot manufacture live custody.
pub fn keeper_bridge_reentry_creation_sha256(
    e: &KeeperBridgeReentryCreationEvidence,
) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let value = serde_json::to_value(e).map_err(|e| e.to_string())?;
    let mut bytes = b"winbridge.keeper.bridge-reentry-creation.v2\n".to_vec();
    bytes.extend(crate::canonical_evidence_json(&value).map_err(|e| e.to_string())?);
    Ok(format!("{:x}", Sha256::digest(bytes)))
}
pub fn updater_bridge_reentry_abort_endpoint_id(launch_id: &str) -> String {
    super::updater_bridge_handoff_endpoint_id(&format!("abort.v2:{launch_id}"))
}
