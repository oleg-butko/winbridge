//! Original-session abort intent. Pending never proves cleanup or lease release.
use super::{UpdaterBridgeAbortCleanupChallenge, UpdaterBridgeAbortWorkerConfirmation};
use serde::{Deserialize, Serialize};

pub const UPDATER_BRIDGE_ABORT_CONTRACT: u16 = 1;
macro_rules! dto {($($i:item)*)=>{$(
 #[cfg_attr(feature="jsonschema",derive(schemars::JsonSchema))]
 #[cfg_attr(feature="typescript",derive(ts_rs::TS))]
 #[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="camelCase",deny_unknown_fields)] $i
)*};}
dto! {
    pub struct UpdaterBridgeAbortBinding {
        pub request_id: String,
        pub session_id: String,
        pub launch_id: String,
        pub envelope_sha256: String,
    }
    pub struct UpdaterBridgeAbortResponse {
        pub bridge_abort_version: u16,
        pub request_id: Option<String>,
        pub result: UpdaterBridgeAbortResult,
    }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdaterBridgeAbortRequest {
    pub bridge_abort_version: u16,
    pub binding: UpdaterBridgeAbortBinding,
    pub token: String,
    pub command: UpdaterBridgeAbortCommand,
}
impl std::fmt::Debug for UpdaterBridgeAbortRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdaterBridgeAbortRequest")
            .field("bridge_abort_version", &self.bridge_abort_version)
            .field("binding", &self.binding)
            .field("token", &"[redacted]")
            .field("command", &self.command)
            .finish()
    }
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdaterBridgeAbortCommand {
    Request {},
    Observe {},
    PrepareCleanup {},
    ObserveCleanup {},
    ConfirmWorker {
        confirmation: Box<UpdaterBridgeAbortWorkerConfirmation>,
    },
}
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdaterBridgeAbortResult {
    /// Original intent is latched. Physical resources/barriers remain retained.
    Pending {
        binding: UpdaterBridgeAbortBinding,
    },
    CleanupPrepared {
        challenge: Box<UpdaterBridgeAbortCleanupChallenge>,
    },
    WorkerConfirmed {
        confirmation: Box<UpdaterBridgeAbortWorkerConfirmation>,
    },
    Rejected {
        message: String,
    },
}

/// A separate fixed namespace, available before Ready/Handoff/admission.
pub fn updater_bridge_abort_endpoint_id(launch_id: &str) -> String {
    super::updater_bridge_handoff_endpoint_id(&format!("abort.v1:{launch_id}"))
}
