//! Separate direct-child closing namespace. Flat data, never SQL/native custody.
use super::{
    KeeperBinding, KeeperBridgeClosingBinding, KeeperCreationEvidence, UpdaterBridgeAbortBinding,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const KEEPER_BRIDGE_CLOSING_V2_CONTRACT: u16 = 2;
pub const KEEPER_BRIDGE_CLOSING_V2_MARKER: &[u8] = b"WINBRIDGE_KEEPER_BRIDGE_CLOSING_V2";
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
    pub struct KeeperBridgeOwnerStampV2 {
        pub owner_id:String,
        pub owner_epoch:u64,
        pub journal_schema:u32,
    }
    pub struct KeeperBridgeOpeningReceiptV2 {
        pub installation_id:String,
        pub scope_sha256:String,
        pub before:KeeperBridgeOwnerStampV2,
        pub current:KeeperBridgeOwnerStampV2,
        pub phase:KeeperBridgeOpeningPhaseV2,
        pub before_history_sha256:String,
        pub current_history_sha256:String,
    }
    pub struct KeeperBridgeClosingV2Report {
        pub closing_id:String,
        pub creation:KeeperCreationEvidence,
        pub origin:KeeperBridgeClosingOriginV2,
        /// Immutable selected parent, distinct from opening.before/current.
        pub original_owner:KeeperBridgeOwnerStampV2,
        pub updater_journal_schema:u32,
        pub abort:UpdaterBridgeAbortBinding,
        pub token_sha256:String,
        pub subject:KeeperBridgeClosingV2Subject,
    }
    pub struct KeeperBridgeClosingV2Request {
        pub keeper_bridge_closing_v2_version:u16,
        pub request_id:String,
        pub binding:KeeperBinding,
        pub command:KeeperBridgeClosingV2Command,
    }
    pub struct KeeperBridgeClosingV2Response {
        pub keeper_bridge_closing_v2_version:u16,
        pub request_id:Option<String>,
        pub result:KeeperBridgeClosingV2Result,
    }
    pub struct KeeperBridgeClosingV2Observation {
        pub report:KeeperBridgeClosingV2Report,
        pub report_sha256:String,
        pub normal_exit_observed:bool,
        pub reason:Option<String>,
    }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeeperBridgeOpeningPhaseV2 {
    Unchanged,
    Migrated,
    Claimed,
}
macro_rules! tagged {($tag:literal;$($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(tag=$tag,rename_all="snake_case",rename_all_fields="camelCase",deny_unknown_fields)] $i
)*};}
tagged! {"kind";
    pub enum KeeperBridgeClosingOriginV2 {
        Initial {},
        Reentry {
            creation_sha256:String,
            previous:KeeperBridgeClosingBinding,
            previous_report_sha256:String,
        },
    }
    pub enum KeeperBridgeClosingV2Subject {
        /// Never changes the keeper's last genuine SQL owner receipt. SQL may
        /// have been inspected, but THIS process issued no owner/data write.
        NoOwnerWrite {
            sql_attempted:bool,
            worker_confirmation_sha256:String,
        },
        OpenedWithoutAdmission {
            opening:KeeperBridgeOpeningReceiptV2,
            worker_confirmation_sha256:String,
        },
        BeforeSourceAborted {
            update_id:String,
            owner:KeeperBridgeOwnerStampV2,
            abort_record_sha256:String,
            root_record_sha256:String,
            worker_confirmation_sha256:String,
        },
    }
    pub enum KeeperBridgeClosingV2Result {
        Status {observation:Option<Box<KeeperBridgeClosingV2Observation>>},
        Rejected {message:String},
    }
}
tagged! {"action";
    pub enum KeeperBridgeClosingV2Command {
        Report {report:Box<KeeperBridgeClosingV2Report>},
        Observe {closing:KeeperBridgeClosingBinding,report_sha256:Option<String>},
    }
}
impl KeeperBridgeClosingV2Report {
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
pub fn keeper_bridge_closing_v2_report_sha256(
    report: &KeeperBridgeClosingV2Report,
) -> Result<String, String> {
    let mut hash = Sha256::new();
    hash.update(b"winbridge.keeper.bridge-closing.v2\n");
    hash.update(
        super::super::canonical_evidence_json(
            &serde_json::to_value(report).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?,
    );
    Ok(format!("{:x}", hash.finalize()))
}
