//! Live keeper nomination without interpreting an updater journal schema.
use super::{KeeperBinding, KeeperProbeResult};
use serde::{Deserialize, Serialize};

pub const KEEPER_DISCOVERY_CONTRACT: u16 = 1;
pub const KEEPER_DISCOVERY_MARKER: &[u8] = b"WINBRIDGE_KEEPER_DISCOVERY_V1";

/// The caller supplies its sealed Active receipt binding with selection=None.
/// Only the original keeper can supply the selection hash from live custody.
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperDiscoveryRequest {
    pub keeper_discovery_version: u16,
    pub request_id: String,
    pub binding: KeeperBinding,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperDiscoveryResponse {
    pub keeper_discovery_version: u16,
    pub request_id: Option<String>,
    pub result: KeeperProbeResult,
}
