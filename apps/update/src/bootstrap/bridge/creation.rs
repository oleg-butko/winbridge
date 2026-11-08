//! Fresh-side live origin check. No updater SQLite is opened or inspected.
use super::*;

pub(super) fn accept(
    q: &KeeperCreationRequest,
    r: KeeperCreationResponse,
    e: &UpdaterBridgeBootstrap,
    actual: &SupervisorProcess,
) -> Result<KeeperCreationEvidence> {
    need(
        q.keeper_creation_version == KEEPER_CREATION_CONTRACT
            && q.binding == e.keeper
            && uuid(&q.request_id)
            && r.keeper_creation_version == KEEPER_CREATION_CONTRACT
            && r.request_id.as_ref() == Some(&q.request_id),
        "Creation response changed version/original keeper/correlation",
    )?;
    let KeeperCreationCommand::Attest {
        session_id,
        launch_id,
        envelope_sha256,
        token_sha256,
    } = &q.command
    else {
        return Err("Fresh creation attestation expected".into());
    };
    need(
        session_id == &e.session_id
            && launch_id == &e.launch_id
            && hash(envelope_sha256, 64)
            && token_sha256 == &e.token_sha256,
        "Creation request differs from original bootstrap input",
    )?;
    let KeeperCreationResult::Attested { evidence } = r.result else {
        return Err("Original keeper refused created-child attestation; no fallback".into());
    };
    need(
        evidence.session_id == e.session_id
            && evidence.launch_id == e.launch_id
            && hash(&evidence.ticket_sha256, 64)
            && evidence.envelope_sha256 == *envelope_sha256
            && evidence.process == *actual
            && process(actual)
            && actual != &e.worker.process
            && actual != &e.keeper.coordinator
            && actual.host_id == e.worker.process.host_id
            && actual.session_id == e.worker.process.session_id
            && evidence.expires_at_ms == e.startup_deadline_at_ms
            && evidence.image == e.image
            && evidence.config == e.updater_config
            && evidence.excluded_job == e.excluded_job
            && evidence.predecessor == e.predecessor,
        "Creation response changed original input/image/config/process/budget",
    )?;
    Ok(*evidence)
}

#[cfg(windows)]
mod native {
    use super::super::creation_pins::CreationPins;
    use super::*;
    use std::time::Duration;
    use winbridge_transport::supervisor as ipc;
    #[must_use = "Retain original live origin and file/process pins; serialized evidence cannot reconstruct them"]
    pub struct OriginalKeeperCreation {
        envelope: UpdaterBridgeBootstrap,
        evidence: KeeperCreationEvidence,
        pins: CreationPins,
    }
    impl OriginalKeeperCreation {
        pub(in crate::bootstrap::bridge) fn require_abort_peer(&self, pid: u32) -> Result<()> {
            self.require_original_pins()?;
            need(
                pid == self.envelope.worker.process.process_id,
                "Abort requires the original actual worker peer",
            )?;
            self.pins.require_worker(pid)
        }
        pub(in crate::bootstrap::bridge) fn require_actual_worker_peer(
            &self,
            pid: u32,
        ) -> Result<()> {
            self.require_current()?;
            need(
                pid == self.envelope.worker.process.process_id,
                "Ready requires the original actual worker peer",
            )?;
            self.pins.require_worker(pid)
        }
        pub(in crate::bootstrap::bridge) fn runtime_directory(&self) -> &Path {
            self.pins.runtime()
        }
        pub(in crate::bootstrap::bridge) fn worker_authorization_endpoint(&self) -> Result<String> {
            ipc::endpoint(
                &self.pins.runtime().join("update-state"),
                &self.envelope.session_id,
            )
            .map_err(|e| e.to_string())
        }
        pub(in crate::bootstrap::bridge) fn remaining_startup(&self) -> Result<Duration> {
            self.pins.remaining(&self.envelope)
        }
        /// Observation only; this reference is not an admission/Handoff permit.
        pub fn evidence(&self) -> &KeeperCreationEvidence {
            &self.evidence
        }
        pub fn bootstrap(&self) -> &UpdaterBridgeBootstrap {
            &self.envelope
        }
        pub fn require_current(&self) -> Result<()> {
            self.pins
                .require_current(&self.envelope, &self.evidence.process)
        }
        pub(in crate::bootstrap::bridge) fn require_original_pins(&self) -> Result<()> {
            self.pins
                .require_original(&self.envelope, &self.evidence.process)
        }
    }

    /// Only the actual executable at the fixed original helper path may obtain
    /// this object. Creator confirmation uses the actual IPC peer and original
    /// Actor child; neither a claimed parent PID nor saved input is sufficient.
    pub async fn attest_current_bridge_creation(
        runtime: &Path,
        e: &UpdaterBridgeBootstrap,
        envelope_sha256: &str,
        token: &str,
    ) -> Result<OriginalKeeperCreation> {
        validate_bridge_bootstrap(e)?;
        let pins = CreationPins::capture(runtime, e, e, envelope_sha256, token)?;
        let q = KeeperCreationRequest {
            keeper_creation_version: KEEPER_CREATION_CONTRACT,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: e.keeper.clone(),
            command: KeeperCreationCommand::Attest {
                session_id: e.session_id.clone(),
                launch_id: e.launch_id.clone(),
                envelope_sha256: envelope_sha256.into(),
                token_sha256: e.token_sha256.clone(),
            },
        };
        let endpoint = ipc::endpoint(&pins.runtime().join("update-state"), &e.keeper.launch_id)
            .map_err(|e| e.to_string())?;
        let r: KeeperCreationResponse = ipc::call(&endpoint, e.keeper.coordinator.process_id, &q)
            .await
            .map_err(|e| e.to_string())?;
        let evidence = accept(&q, r, e, pins.actual())?;
        let value = OriginalKeeperCreation {
            envelope: e.clone(),
            evidence,
            pins,
        };
        value.require_current()?;
        Ok(value)
    }
}
#[cfg(windows)]
pub use native::{attest_current_bridge_creation, OriginalKeeperCreation};
