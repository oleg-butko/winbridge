//! Frozen direct created-child closing report. Observations never grant a launch.
use super::{KeeperBinding, KeeperCreationEvidence, UpdaterBridgeAbortBinding};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const KEEPER_BRIDGE_CLOSING_CONTRACT: u16 = 1;
pub const KEEPER_BRIDGE_CLOSING_MARKER: &[u8] = b"WINBRIDGE_KEEPER_BRIDGE_CLOSING_V1";
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
    pub struct KeeperBridgeClosingBinding {
        pub session_id: String,
        pub launch_id: String,
        pub ticket_sha256: String,
        pub envelope_sha256: String,
        pub abort_request_id: String,
    }
    pub struct KeeperBridgeClosingReport {
        pub closing_id: String,
        pub creation: KeeperCreationEvidence,
        pub abort: UpdaterBridgeAbortBinding,
        /// Historical parent only; NoSqlAttempt makes no current DB-owner claim.
        pub original_owner_id: String,
        pub original_owner_epoch: u64,
        pub original_journal_schema: u32,
        pub token_sha256: String,
        pub subject: KeeperBridgeClosingSubject,
    }
    pub struct KeeperBridgeClosingRequest {
        pub keeper_bridge_closing_version: u16,
        pub request_id: String,
        pub binding: KeeperBinding,
        pub command: KeeperBridgeClosingCommand,
    }
    pub struct KeeperBridgeClosingResponse {
        pub keeper_bridge_closing_version: u16,
        pub request_id: Option<String>,
        pub result: KeeperBridgeClosingResult,
    }
    pub struct KeeperBridgeClosingObservation {
        pub report: KeeperBridgeClosingReport,
        pub report_sha256: String,
        pub normal_exit_observed: bool,
        pub reason: Option<String>,
    }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum KeeperBridgeClosingSubject {
    NoSqlAttempt {
        worker_confirmation_sha256: String,
    },
    BeforeSourceAborted {
        update_id: String,
        owner_id: String,
        owner_epoch: u64,
        updater_journal_schema: u32,
        abort_record_sha256: String,
        root_record_sha256: String,
        worker_confirmation_sha256: String,
    },
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum KeeperBridgeClosingCommand {
    /// Accepted exclusively from the SAME retained created child, never worker relay.
    Report {
        report: Box<KeeperBridgeClosingReport>,
    },
    /// Child observes its issued exact digest; original worker may discover it.
    Observe {
        closing: KeeperBridgeClosingBinding,
        report_sha256: Option<String>,
    },
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum KeeperBridgeClosingResult {
    Status {
        observation: Option<Box<KeeperBridgeClosingObservation>>,
    },
    Rejected {
        message: String,
    },
}
impl KeeperBridgeClosingReport {
    pub fn binding(&self) -> KeeperBridgeClosingBinding {
        KeeperBridgeClosingBinding {
            session_id: self.abort.session_id.clone(),
            launch_id: self.abort.launch_id.clone(),
            ticket_sha256: self.creation.ticket_sha256.clone(),
            envelope_sha256: self.abort.envelope_sha256.clone(),
            abort_request_id: self.abort.request_id.clone(),
        }
    }
}
pub fn keeper_bridge_closing_report_sha256(
    report: &KeeperBridgeClosingReport,
) -> Result<String, String> {
    let mut bytes = b"winbridge.keeper.bridge-closing.v1\n".to_vec();
    let value = serde_json::to_value(report).map_err(|e| e.to_string())?;
    bytes.extend(super::super::canonical_evidence_json(&value).map_err(|e| e.to_string())?);
    Ok(format!("{:x}", Sha256::digest(bytes)))
}
