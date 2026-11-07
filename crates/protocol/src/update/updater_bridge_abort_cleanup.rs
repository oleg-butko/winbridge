//! Frozen original-peer cleanup coordination, never a caller cleanup flag.
use super::{SupervisorProcess, UpdaterBridgeAbortBinding, WorkerUpdateCommand, WorkerUpdateLease};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
    pub struct UpdaterBridgeAbortCleanupChallenge {
        pub challenge_id: String,
        pub abort: UpdaterBridgeAbortBinding,
        pub updater: SupervisorProcess,
        pub subject: UpdaterBridgeAbortCleanupSubject,
    }
    pub struct UpdaterBridgeAbortWorkerConfirmation {
        pub challenge_sha256: String,
        pub observation_id: String,
        pub observed_at_ms: u64,
        pub lease: Option<UpdaterBridgeAbortLeaseRelease>,
    }
    /// One worker-owned spec, not two duplicated records that exceed the frame.
    /// Released phase/spec/accepted time are fixed from the before record.
    pub struct UpdaterBridgeAbortLeaseRelease {
        pub before: WorkerUpdateLease,
        pub command: WorkerUpdateCommand,
        pub released_revision: u64,
        pub released_at_ms: u64,
        pub released_reason: String,
        pub receipt_sha256: String,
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
pub enum UpdaterBridgeAbortCleanupSubject {
    /// This actor never issued SQL/migration. No claim about the current DB owner.
    NoSqlAttempt {},
    /// Opaque identity/digest, not an updater SQL row or schema for the old worker.
    BeforeSource {
        update_id: String,
        owner_id: String,
        owner_epoch: u64,
        updater_journal_schema: u32,
        intent_sha256: String,
    },
}
pub const BRIDGE_ABORT_RELEASE_REASON: &str = "Original bridge abort before source grant";
pub fn updater_bridge_abort_cleanup_sha256(value: &impl Serialize) -> Result<String, String> {
    let value = serde_json::to_value(value).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    hash.update(b"winbridge.bridge.abort.cleanup.v1\n");
    hash.update(crate::canonical_evidence_json(&value).map_err(|e| e.to_string())?);
    Ok(format!("{:x}", hash.finalize()))
}
