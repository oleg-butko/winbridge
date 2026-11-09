//! Explicit next-attempt namespace. Serialized lineage is data, never custody.
use super::*;
use serde::{Deserialize, Serialize};

pub const KEEPER_BRIDGE_REENTRY_CONTRACT: u16 = 2;
pub const KEEPER_BRIDGE_REENTRY_MARKER: &[u8] = b"WINBRIDGE_KEEPER_BRIDGE_REENTRY_V2";
pub const UPDATER_BRIDGE_REENTRY_SUPPORT_MARKER: &[u8] =
    b"\0WinBridge.UpdaterBridgeReentrySupport.contract-2\0";

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeReentryTicket {
    pub launch: KeeperBridgeLaunchTicket,
    pub previous: KeeperBridgeClosingBinding,
    pub previous_report_sha256: String,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeCurrentOwner {
    pub owner_id: String,
    pub owner_epoch: u64,
    pub journal_schema: u32,
    /// Last actual SQL-owner closing. A later no-SQL child cannot replace it.
    pub sql_closing: Option<Box<KeeperBridgeClosingReport>>,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeReentryStatus {
    pub launch: KeeperLaunchStatus,
    pub previous: KeeperBridgeClosingBinding,
    pub previous_report_sha256: String,
    pub current_owner: KeeperBridgeCurrentOwner,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeReentryRequest {
    pub keeper_bridge_reentry_version: u16,
    pub request_id: String,
    pub binding: KeeperBinding,
    pub command: KeeperBridgeReentryCommand,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum KeeperBridgeReentryCommand {
    Start {
        ticket: Box<KeeperBridgeReentryTicket>,
    },
    Observe {
        launch_id: String,
        ticket_sha256: String,
    },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeReentryResponse {
    pub keeper_bridge_reentry_version: u16,
    pub request_id: Option<String>,
    pub result: KeeperBridgeReentryResult,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum KeeperBridgeReentryResult {
    Status {
        status: Box<KeeperBridgeReentryStatus>,
    },
    Rejected {
        message: String,
    },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBridgeReentrySupport {
    pub schema_version: u16,
    pub kind: String,
    pub query_contract: u16,
    pub descriptor: crate::ArtifactDescriptor,
    pub process: SupervisorProcess,
    pub build_flavor: UpdaterBuildFlavor,
    pub updater_journal_schema: u32,
    pub reentry_contract: Option<u16>,
}

pub fn keeper_bridge_reentry_ticket_sha256(
    ticket: &KeeperBridgeReentryTicket,
) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut value = serde_json::to_value(ticket).map_err(|e| e.to_string())?;
    value["launch"]["token"] =
        format!("{:x}", Sha256::digest(ticket.launch.token.as_bytes())).into();
    let mut bytes = b"winbridge.keeper.bridge-reentry.v2\n".to_vec();
    bytes.extend(crate::canonical_evidence_json(&value).map_err(|e| e.to_string())?);
    Ok(format!("{:x}", Sha256::digest(bytes)))
}
