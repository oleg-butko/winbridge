//! Readonly image-bound discovery, never permission to close or launch desktop.
use super::SupervisorProcess;
use crate::ArtifactDescriptor;
use serde::{Deserialize, Serialize};

pub const DESKTOP_LIFECYCLE_SUPPORT_MARKER: &[u8] =
    b"\0WinBridge.DesktopLifecycleSupport.contract-1\0";
/// A marked image accepts `--background` without displaying its main window.
pub const DESKTOP_BACKGROUND_START_MARKER: &[u8] =
    b"\0WinBridge.DesktopBackgroundStart.contract-1\0";

/// Both original peers must understand the chosen journal window before
/// a freshly built supervisor may select it. These markers grant no authority.
pub const WORKER_SAVE_300_MARKER: &[u8] = b"\0WinBridge.WorkerSaveWindow.300s.v1\0";
pub const WORKER_SAVE_600_MARKER: &[u8] = b"\0WinBridge.WorkerSaveWindow.600s.v1\0";
pub const DESKTOP_SAVE_300_MARKER: &[u8] = b"\0WinBridge.DesktopSaveWindow.300s.v1\0";
pub const DESKTOP_SAVE_600_MARKER: &[u8] = b"\0WinBridge.DesktopSaveWindow.600s.v1\0";

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopLifecycleSupport {
    pub schema_version: u16,
    pub kind: String,
    pub query_contract: u16,
    pub descriptor: ArtifactDescriptor,
    pub process: SupervisorProcess,
    /// Windows runtime lifetime registration. Existing process exit is separate.
    pub launch_lease_contract: Option<u16>,
    /// None until authenticated external save/exit control is implemented.
    pub prepare_exit_contract: Option<u16>,
}
