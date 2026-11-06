//! Frozen forward launch envelope. No updater Root/SQLite row, path or argv.
//! A capability/status reply is observation, never admission or Handoff.
use super::{KeeperBinding, KeeperLaunchFile, KeeperLaunchStatus, SupervisorProcess};
use serde::{Deserialize, Serialize};

pub const KEEPER_BRIDGE_LAUNCH_CONTRACT: u16 = 1;
pub const KEEPER_BRIDGE_LAUNCH_STARTUP_MS: u64 = 20_000;
pub const KEEPER_BRIDGE_LAUNCH_MARKER: &[u8] = b"WINBRIDGE_KEEPER_BRIDGE_LAUNCH_V1";

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeLaunchTicket {
    pub session_id: String,
    pub launch_id: String,
    pub image: KeeperLaunchFile,
    pub config: KeeperLaunchFile,
    pub envelope: KeeperLaunchFile,
    pub stdout_identity: String,
    pub stderr_identity: String,
    pub token: String,
    pub excluded_job: String,
    pub predecessor: Option<SupervisorProcess>,
    pub prepared_at_ms: u64,
    pub startup_deadline_at_ms: u64,
}
impl std::fmt::Debug for KeeperBridgeLaunchTicket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeeperBridgeLaunchTicket")
            .field("session_id", &self.session_id)
            .field("launch_id", &self.launch_id)
            .field("token", &"<redacted>")
            .finish_non_exhaustive()
    }
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeLaunchRequest {
    pub keeper_bridge_launch_version: u16,
    pub request_id: String,
    pub binding: KeeperBinding,
    pub command: KeeperBridgeLaunchCommand,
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
pub enum KeeperBridgeLaunchCommand {
    Probe {},
    Start {
        ticket: Box<KeeperBridgeLaunchTicket>,
    },
    Observe {
        launch_id: String,
        ticket_sha256: String,
    },
    ConfirmReady {
        launch_id: String,
        ticket_sha256: String,
        process: SupervisorProcess,
    },
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeeperBridgeLaunchResponse {
    pub keeper_bridge_launch_version: u16,
    pub request_id: Option<String>,
    pub result: KeeperBridgeLaunchResult,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum KeeperBridgeLaunchResult {
    Available {
        predecessor: Option<SupervisorProcess>,
    },
    Status {
        status: Box<KeeperLaunchStatus>,
    },
    Rejected {
        message: String,
    },
}
