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
#[must_use = "Retain the same physical pins and observation request after unknown attestation"]
pub struct OriginalReentryAttestation {
    envelope: UpdaterBridgeReentryBootstrap,
    request: KeeperBridgeReentryCreationRequest,
    endpoint: String,
    state: AttestationState,
    pins: CreationPins,
}

enum AttestationState {
    Unissued,
    Issued,
    Observed(Box<KeeperBridgeReentryCreationEvidence>),
}

#[must_use = "Keep the original attempt after a lost or rejected attestation reply"]
pub struct ReentryAttestationFailure {
    pub reason: String,
    original: Box<OriginalReentryAttestation>,
}

impl ReentryAttestationFailure {
    pub fn into_original(self) -> Box<OriginalReentryAttestation> {
        self.original
    }
}

/// Capture read/process pins before any actual keeper IPC. Capture and a lost
/// reply give no startup authority and never reconstruct the V1 creator.
pub fn begin_reentry_attestation(
    runtime: &Path,
    e: &UpdaterBridgeReentryBootstrap,
    envelope_sha256: &str,
    token: &str,
) -> Result<Box<OriginalReentryAttestation>> {
    validate_bridge_reentry_bootstrap(e)?;
    let pins = CreationPins::capture_reentry(runtime, &e.original, e, envelope_sha256, token)?;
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
    Ok(Box::new(OriginalReentryAttestation {
        envelope: e.clone(),
        request: q,
        endpoint,
        state: AttestationState::Unissued,
        pins,
    }))
}

impl OriginalReentryAttestation {
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"requestId":self.request.request_id,
            "issued":!matches!(self.state,AttestationState::Unissued),
            "observed":matches!(self.state,AttestationState::Observed(_)),
            "actualProcess":self.pins.actual(),"updaterJournalRead":false,
            "sqlAttempted":false,"ownerRetained":false,"readySent":false})
    }

    pub async fn observe(
        mut self: Box<Self>,
    ) -> std::result::Result<OriginalKeeperReentryCreation, Box<ReentryAttestationFailure>> {
        let result = async {
            let b = &self.envelope.original;
            self.pins.require_original(b, self.pins.actual())?;
            if !matches!(self.state, AttestationState::Observed(_)) {
                self.state = AttestationState::Issued;
                // Attest observes the existing physical child. The same
                // request may be observed again after an uncertain reply.
                let reply = ipc::call(
                    &self.endpoint,
                    b.keeper.coordinator.process_id,
                    &self.request,
                )
                .await
                .map_err(|error| error.to_string())?;
                let evidence = validate_bridge_reentry_creation(
                    &self.request,
                    reply,
                    &self.envelope,
                    self.pins.actual(),
                )?;
                need(
                    evidence.reentry.launch.phase == KeeperLaunchPhase::Created,
                    "Initial V2 creator observation cannot adopt Ready",
                )?;
                self.state = AttestationState::Observed(Box::new(evidence));
            }
            let AttestationState::Observed(evidence) = &self.state else {
                unreachable!("Actual creator evidence was retained")
            };
            self.pins.require_original(b, &evidence.creation.process)
        }
        .await;
        match result {
            Ok(()) => {
                let AttestationState::Observed(evidence) = self.state else {
                    unreachable!("Successful attestation requires the original observation")
                };
                Ok(OriginalKeeperReentryCreation {
                    envelope: self.envelope,
                    evidence: *evidence,
                    pins: self.pins,
                })
            }
            Err(reason) => Err(Box::new(ReentryAttestationFailure {
                reason,
                original: self,
            })),
        }
    }
}
