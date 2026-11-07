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
    use super::*;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use winbridge_platform::infrastructure::{self, PinnedProcess};
    use winbridge_transport::supervisor as ipc;
    fn clock() -> Result<u64> {
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis();
        need(t <= MAX as u128, "Creation clock out of range")?;
        Ok(t as u64)
    }
    #[must_use = "Retain original live origin and file/process pins; serialized evidence cannot reconstruct them"]
    pub struct OriginalKeeperCreation {
        runtime: PathBuf,
        envelope: UpdaterBridgeBootstrap,
        evidence: KeeperCreationEvidence,
        image: Pinned,
        config: Pinned,
        worker_config: Pinned,
        input: Pinned,
        worker: PinnedProcess,
        keeper: PinnedProcess,
        actual: PinnedProcess,
        deadline: Instant,
    }
    impl OriginalKeeperCreation {
        pub(in crate::bootstrap::bridge) fn require_abort_peer(&self, pid: u32) -> Result<()> {
            self.require_original_pins()?;
            need(
                pid == self.worker.identity().process_id,
                "Abort requires the original actual worker peer",
            )?;
            self.worker.require_live().map_err(|e| e.to_string())
        }
        pub(in crate::bootstrap::bridge) fn require_actual_worker_peer(
            &self,
            pid: u32,
        ) -> Result<()> {
            self.require_current()?;
            need(
                pid == self.worker.identity().process_id,
                "Ready requires the original actual worker peer",
            )?;
            self.worker.require_live().map_err(|e| e.to_string())
        }
        pub(in crate::bootstrap::bridge) fn runtime_directory(&self) -> &Path {
            &self.runtime
        }
        pub(in crate::bootstrap::bridge) fn worker_authorization_endpoint(&self) -> Result<String> {
            ipc::endpoint(
                &self.runtime.join("update-state"),
                &self.envelope.session_id,
            )
            .map_err(|e| e.to_string())
        }
        pub(in crate::bootstrap::bridge) fn remaining_startup(&self) -> Result<Duration> {
            self.require_current()?;
            let wall = self
                .envelope
                .startup_deadline_at_ms
                .checked_sub(clock()?)
                .filter(|n| *n > 0)
                .ok_or("Original startup expired")?;
            let monotonic = self
                .deadline
                .checked_duration_since(Instant::now())
                .ok_or("Original monotonic startup expired")?;
            Ok(Duration::from_millis(wall).min(monotonic))
        }
        /// Observation only; this reference is not an admission/Handoff permit.
        pub fn evidence(&self) -> &KeeperCreationEvidence {
            &self.evidence
        }
        pub fn bootstrap(&self) -> &UpdaterBridgeBootstrap {
            &self.envelope
        }
        pub fn require_current(&self) -> Result<()> {
            let now = clock()?;
            need(
                now >= self.envelope.prepared_at_ms
                    && now < self.envelope.startup_deadline_at_ms
                    && Instant::now() < self.deadline,
                "Original creation startup deadline expired",
            )?;
            self.require_original_pins()
        }
        pub(in crate::bootstrap::bridge) fn require_original_pins(&self) -> Result<()> {
            for pin in [&self.image, &self.config, &self.worker_config, &self.input] {
                same_file(pin)?;
            }
            self.worker
                .require_job_membership(&self.envelope.keeper.job_name)
                .map_err(|e| e.to_string())?;
            self.keeper
                .require_outside_job(&self.envelope.keeper.job_name)
                .map_err(|e| e.to_string())?;
            self.actual
                .require_outside_job(&self.envelope.keeper.job_name)
                .map_err(|e| e.to_string())?;
            self.actual
                .require_outside_job(&self.envelope.excluded_job)
                .map_err(|e| e.to_string())?;
            need(
                self.actual.identity() == &self.evidence.process,
                "Original actual created process changed",
            )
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
        let before = clock()?;
        need(
            before >= e.prepared_at_ms
                && before < e.startup_deadline_at_ms
                && hash(envelope_sha256, 64)
                && hash(token, 64)
                && crate::sha256(token.as_bytes()) == e.token_sha256
                && e.updater_journal_schema == crate::journal::UPDATE_SCHEMA_VERSION
                && e.updater_descriptor == crate::artifact_descriptor(ArtifactRole::Updater),
            "Actual fresh build/SDK/token/original startup input rejected",
        )?;
        let deadline = Instant::now() + Duration::from_millis(e.startup_deadline_at_ms - before);
        let runtime = local(runtime)?;
        let helper = runtime
            .join("update-bridge")
            .join(&e.session_id)
            .join("supervisor");
        let actual_path = local(&std::env::current_exe().map_err(|e| e.to_string())?)?;
        need(
            actual_path == local(&helper.join("winbridge-update.exe"))?,
            "Current process is not the original fixed helper executable",
        )?;
        let image = artifact::pin(&actual_path)?;
        let config = artifact::pin(&runtime.join("winbridge-update.local.json"))?;
        let cfg = crate::load_config(Path::new(&config.evidence.path))?;
        need(
            local(&cfg.runtime_directory)? == runtime
                && crate::installation_scope(&cfg)? == e.request.expected.scope_sha256,
            "Fresh config changed original intrinsic runtime/scope",
        )?;
        let worker_config = artifact::pin(&cfg.worker_config_path)?;
        let input_path = helper.join("bootstrap.json");
        need(
            fs::metadata(&input_path).map_err(|e| e.to_string())?.len() <= 65536,
            "Original bootstrap input exceeds bound",
        )?;
        let input = artifact::pin(&input_path)?;
        let loaded: UpdaterBridgeBootstrap =
            serde_json::from_slice(&fs::read(&input_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        need(
            launch_file(&image) == e.image
                && launch_file(&config) == e.updater_config
                && launch_file(&worker_config) == e.worker_config
                && input.evidence.sha256 == envelope_sha256
                && loaded == *e,
            "Actual fresh image/config/input differs from original keeper ticket",
        )?;
        let actual = infrastructure::stamp(std::process::id()).map_err(|e| e.to_string())?;
        let worker = PinnedProcess::live(&e.worker.process).map_err(|e| e.to_string())?;
        let keeper = PinnedProcess::live(&e.keeper.coordinator).map_err(|e| e.to_string())?;
        let actual_pin = PinnedProcess::live(&actual).map_err(|e| e.to_string())?;
        worker
            .require_job_membership(&e.keeper.job_name)
            .map_err(|e| e.to_string())?;
        keeper
            .require_outside_job(&e.keeper.job_name)
            .map_err(|e| e.to_string())?;
        actual_pin
            .require_outside_job(&e.keeper.job_name)
            .map_err(|e| e.to_string())?;
        actual_pin
            .require_outside_job(&e.excluded_job)
            .map_err(|e| e.to_string())?;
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
        let endpoint = ipc::endpoint(&runtime.join("update-state"), &e.keeper.launch_id)
            .map_err(|e| e.to_string())?;
        let r: KeeperCreationResponse = ipc::call(&endpoint, e.keeper.coordinator.process_id, &q)
            .await
            .map_err(|e| e.to_string())?;
        let evidence = accept(&q, r, e, &actual)?;
        let value = OriginalKeeperCreation {
            runtime,
            envelope: e.clone(),
            evidence,
            image,
            config,
            worker_config,
            input,
            worker,
            keeper,
            actual: actual_pin,
            deadline,
        };
        value.require_current()?;
        Ok(value)
    }
}
#[cfg(windows)]
pub use native::{attest_current_bridge_creation, OriginalKeeperCreation};
