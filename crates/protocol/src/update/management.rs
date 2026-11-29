//! Explicit installed-runtime management. No request supplies executable paths,
//! launch tokens, execution authority, native guards or a new installation policy.
use super::*;
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateDesktopMode {
    Headless,
    SaveAndExit,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagedUpdate {
    pub request: UpdateRequest,
    pub desktop: UpdateDesktopMode,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UpdateManagementCommand {
    Inspect,
    Start { update: Box<ManagedUpdate> },
    Observe { key: String },
    AbortBeforeCutover { key: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateManagementRequest {
    pub management_version: u16,
    pub worker: SupervisorWorkerBinding,
    pub command: UpdateManagementCommand,
}

#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ManagedUpdatePhase {
    Admitting,
    BuildingFreshUpdater,
    StartingSupervisor,
    PreparingCandidate,
    PreparingDesktop,
    Continuing,
    Indeterminate,
    Historical,
    Aborted,
}

/// A live observation belongs to this worker generation. Historical data never
/// reconstructs the original supervisor or authorizes another launch.
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagedUpdateView {
    pub key: String,
    pub phase: ManagedUpdatePhase,
    pub update: Option<UpdateRecord>,
    pub coordinator: Option<CoordinatorStatus>,
    pub elapsed_ms: u64,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateManagementReply {
    pub management_version: u16,
    pub worker: SupervisorWorkerBinding,
    pub installation: Option<UpdateInstallationPin>,
    pub operation: Option<ManagedUpdateView>,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn management_cannot_supply_a_policy_native_custody_or_an_executable() {
        let json = serde_json::json!({"request":{"contractVersion":1,"idempotencyKey":"same-key",
            "source":{"archiveName":"snapshot.zip","archiveSha256":"a".repeat(64),"manifestSha256":"b".repeat(64),"sourceCommit":"c".repeat(40)},
            "expected":{"installationId":"installation","scopeSha256":"d".repeat(64),"workerBuildId":"build",
                "workerConfigSha256":"e".repeat(64),"baselineManifestSha256":"f".repeat(64)}},
            "desktop":"headless","reason":"Обновить WinBridge"});
        let original: ManagedUpdate = serde_json::from_value(json.clone()).unwrap();
        for (key, value) in [
            ("runtimeDirectory", serde_json::json!("K:\\other")),
            ("installation", serde_json::json!({"enabled":true})),
            ("exitCustodyHeld", serde_json::json!(true)),
            ("executable", serde_json::json!("other.exe")),
        ] {
            let mut bad = json.clone();
            bad[key] = value;
            assert!(serde_json::from_value::<ManagedUpdate>(bad).is_err());
        }
        let raw = serde_json::to_string(&original).unwrap();
        assert!(serde_json::from_str::<ManagedUpdate>(&raw.replace(
            "\"desktop\":\"headless\"",
            "\"desktop\":\"headless\",\"desktop\":\"save_and_exit\""
        ))
        .is_err());
        assert!(
            serde_json::from_str::<ManagedUpdate>(&raw.replace("headless", "force_kill")).is_err()
        );
        let mut other = original.clone();
        other.desktop = UpdateDesktopMode::SaveAndExit;
        assert_ne!(original, other); // Same key cannot silently change its mode.
    }
}
