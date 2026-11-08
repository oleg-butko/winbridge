//! Actual V2 fresh process only. No updater SQLite or V1 authority constructor.
use super::super::creation_pins::CreationPins;
use super::*;
use winbridge_transport::supervisor as ipc;
mod admission;
mod authorization;
pub use self::admission::OriginalReentryAdmission;
pub use self::authorization::{
    OriginalWorkerReentryAuthorizationAttempt, ReentryAuthorizationFailure,
};

#[must_use = "Retain the same actual V2 creator/file/process pins after uncertain authorization"]
pub struct OriginalKeeperReentryCreation {
    envelope: UpdaterBridgeReentryBootstrap,
    evidence: KeeperBridgeReentryCreationEvidence,
    pins: CreationPins,
}
impl OriginalKeeperReentryCreation {
    pub fn bootstrap(&self) -> &UpdaterBridgeReentryBootstrap {
        &self.envelope
    }
    /// Data only; cannot construct a SQL/worker/Handoff permission.
    pub fn evidence(&self) -> &KeeperBridgeReentryCreationEvidence {
        &self.evidence
    }
    pub fn require_current(&self) -> Result<()> {
        self.pins
            .require_current(&self.envelope.original, &self.evidence.creation.process)
    }
}
/// Successful actual keeper IPC is necessary before constructing this opaque
/// view. V1 capture/authorization is never invoked with the nested V1 metadata.
pub async fn attest_current_bridge_reentry_creation(
    runtime: &Path,
    e: &UpdaterBridgeReentryBootstrap,
    envelope_sha256: &str,
    token: &str,
) -> Result<OriginalKeeperReentryCreation> {
    validate_bridge_reentry_bootstrap(e)?;
    let pins = CreationPins::capture(runtime, &e.original, e, envelope_sha256, token)?;
    let b = &e.original;
    let q = KeeperBridgeReentryCreationRequest {
        keeper_bridge_reentry_creation_version: KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b.keeper.clone(),
        command: KeeperBridgeReentryCreationCommand::Attest {
            session_id: b.session_id.clone(),
            launch_id: b.launch_id.clone(),
            envelope_sha256: envelope_sha256.into(),
            token_sha256: b.token_sha256.clone(),
        },
    };
    let endpoint = ipc::endpoint(&pins.runtime().join("update-state"), &b.keeper.launch_id)
        .map_err(|e| e.to_string())?;
    let response = ipc::call(&endpoint, b.keeper.coordinator.process_id, &q)
        .await
        .map_err(|e| e.to_string())?;
    let evidence = validate_bridge_reentry_creation(&q, response, e, pins.actual())?;
    let original = OriginalKeeperReentryCreation {
        envelope: e.clone(),
        evidence,
        pins,
    };
    original.require_current()?;
    Ok(original)
}
