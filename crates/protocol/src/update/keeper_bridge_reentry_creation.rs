//! Separate V2 creator evidence. Nested V1 metadata never grants V1 authority.
use super::*;
use serde::{Deserialize, Serialize};

pub const KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT: u16 = 2;
pub const KEEPER_BRIDGE_REENTRY_CREATION_MARKER: &[u8] =
    b"WINBRIDGE_KEEPER_BRIDGE_REENTRY_CREATION_V2";

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBridgeReentryBootstrap {
    pub reentry_version: u16,
    pub original: UpdaterBridgeBootstrap,
    pub previous: KeeperBridgeClosingBinding,
    pub previous_report_sha256: String,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeReentryCreationRequest {
    pub keeper_bridge_reentry_creation_version: u16,
    pub request_id: String,
    pub binding: KeeperBinding,
    pub command: KeeperBridgeReentryCreationCommand,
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
pub enum KeeperBridgeReentryCreationCommand {
    Probe {},
    Attest {
        session_id: String,
        launch_id: String,
        envelope_sha256: String,
        token_sha256: String,
    },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeReentryCreationEvidence {
    pub original_owner_id: String,
    pub original_owner_epoch: u64,
    pub original_journal_schema: u32,
    pub reentry: KeeperBridgeReentryStatus,
    pub creation: KeeperCreationEvidence,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeReentryCreationResponse {
    pub keeper_bridge_reentry_creation_version: u16,
    pub request_id: Option<String>,
    pub result: KeeperBridgeReentryCreationResult,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum KeeperBridgeReentryCreationResult {
    Available {},
    Attested {
        evidence: Box<KeeperBridgeReentryCreationEvidence>,
    },
    Rejected {
        message: String,
    },
}
