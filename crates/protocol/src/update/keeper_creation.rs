//! Readonly origin attestation from the original keeper's live launch slot.
//! An attestation DTO alone is never admission, Handoff or process custody.
use super::{KeeperBinding, KeeperLaunchFile, SupervisorProcess};
use serde::{Deserialize, Serialize};
pub const KEEPER_CREATION_CONTRACT: u16 = 1;
pub const KEEPER_CREATION_MARKER: &[u8] = b"WINBRIDGE_KEEPER_CREATION_V1";

macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
 pub struct KeeperCreationRequest {
    pub keeper_creation_version:u16,
    pub request_id:String,
    pub binding:KeeperBinding,
    pub command:KeeperCreationCommand,
 }
 pub struct KeeperCreationResponse {
    pub keeper_creation_version:u16,
    pub request_id:Option<String>,
    pub result:KeeperCreationResult,
 }
 pub struct KeeperCreationEvidence {
    pub session_id:String,
    pub launch_id:String,
    pub ticket_sha256:String,
    pub envelope_sha256:String,
    pub process:SupervisorProcess,
    pub expires_at_ms:u64,
    pub image:KeeperLaunchFile,
    pub config:KeeperLaunchFile,
    pub excluded_job:String,
    pub predecessor:Option<SupervisorProcess>,
 }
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
pub enum KeeperCreationCommand {
    /// Original activated worker only; never reserves/clears a slot.
    Probe {},
    /// Only the exact live child created by the original bridge Start.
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
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum KeeperCreationResult {
    Available {},
    Attested {
        evidence: Box<KeeperCreationEvidence>,
    },
    Rejected {
        message: String,
    },
}
