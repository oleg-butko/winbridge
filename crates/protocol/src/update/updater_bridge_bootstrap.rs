//! Frozen original-session bootstrap input. No future Root or SQLite layout.
//! File/process metadata alone cannot construct original live custody.
use super::{
    KeeperBinding, KeeperLaunchFile, SupervisorProcess, SupervisorWorkerBinding, UpdateRequest,
    UpdaterBuildFlavor,
};
use crate::ArtifactDescriptor;
use serde::{Deserialize, Serialize};

pub const UPDATER_BRIDGE_BOOTSTRAP_CONTRACT: u16 = 1;

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBridgeBootstrap {
    pub contract_version: u16,
    pub session_id: String,
    pub launch_id: String,
    pub request: UpdateRequest,
    pub worker: SupervisorWorkerBinding,
    pub keeper: KeeperBinding,
    pub keeper_owner_id: String,
    pub keeper_owner_epoch: u64,
    pub predecessor: Option<SupervisorProcess>,
    pub original_journal_schema: u32,
    pub updater_journal_schema: u32,
    pub updater_descriptor: ArtifactDescriptor,
    pub updater_build_flavor: UpdaterBuildFlavor,
    pub image: KeeperLaunchFile,
    pub updater_config: KeeperLaunchFile,
    pub worker_config: KeeperLaunchFile,
    pub excluded_job: String,
    pub token_sha256: String,
    pub prepared_at_ms: u64,
    pub startup_deadline_at_ms: u64,
}
