//! Image-bound bootstrap discovery. Capabilities never authorize a launch.
use super::{SupervisorProcess, UpdaterBuildFlavor};
use crate::ArtifactDescriptor;
use serde::{Deserialize, Serialize};

pub const UPDATER_BOOTSTRAP_SUPPORT_MARKER: &[u8] =
    b"\0WinBridge.UpdaterBootstrapSupport.contract-1\0";

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBootstrapSupport {
    pub schema_version: u16,
    pub kind: String,
    pub query_contract: u16,
    pub descriptor: ArtifactDescriptor,
    pub process: SupervisorProcess,
    pub build_flavor: UpdaterBuildFlavor,
    pub updater_journal_schema: u32,
    pub keeper_launch_contract: Option<u16>,
    /// Original same-SDK admission/Ready/Handoff; not a migration bridge.
    pub same_schema_bootstrap_contract: Option<u16>,
    pub future_schema_bridge_contract: Option<u16>,
}
