//! Physical read/process custody shared by V1/V2. This is NOT creator authority.
use super::*;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use winbridge_platform::infrastructure::{self, PinnedProcess};

pub(super) fn clock() -> Result<u64> {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    need(at <= MAX as u128, "Creation clock out of range")?;
    Ok(at as u64)
}
pub(super) struct CreationPins {
    runtime: PathBuf,
    image: Pinned,
    config: Pinned,
    worker_config: Pinned,
    input: Pinned,
    worker: PinnedProcess,
    keeper: PinnedProcess,
    actual: PinnedProcess,
    deadline: Instant,
}
impl CreationPins {
    pub(super) fn capture<T: serde::de::DeserializeOwned + PartialEq>(
        runtime: &Path,
        e: &UpdaterBridgeBootstrap,
        payload: &T,
        envelope_sha256: &str,
        token: &str,
    ) -> Result<Self> {
        Self::capture_inner(runtime, e, payload, envelope_sha256, token, false)
    }

    // A created V2 child can retain the original read/process pins after
    // expiry. require_current still rejects every expired startup operation.
    pub(super) fn capture_reentry<T: serde::de::DeserializeOwned + PartialEq>(
        runtime: &Path,
        e: &UpdaterBridgeBootstrap,
        payload: &T,
        envelope_sha256: &str,
        token: &str,
    ) -> Result<Self> {
        Self::capture_inner(runtime, e, payload, envelope_sha256, token, true)
    }

    fn capture_inner<T: serde::de::DeserializeOwned + PartialEq>(
        runtime: &Path,
        e: &UpdaterBridgeBootstrap,
        payload: &T,
        envelope_sha256: &str,
        token: &str,
        allow_expired: bool,
    ) -> Result<Self> {
        let before = clock()?;
        need(
            before >= e.prepared_at_ms
                && (allow_expired || before < e.startup_deadline_at_ms)
                && hash(envelope_sha256, 64)
                && hash(token, 64)
                && crate::sha256(token.as_bytes()) == e.token_sha256
                && e.updater_journal_schema == crate::journal::UPDATE_SCHEMA_VERSION
                && e.updater_descriptor == crate::artifact_descriptor(ArtifactRole::Updater),
            "Actual fresh build/SDK/token/original startup input rejected",
        )?;
        let deadline =
            Instant::now() + Duration::from_millis(e.startup_deadline_at_ms.saturating_sub(before));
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
        let mut config =
            artifact::pin_limited(&runtime.join("winbridge-update.local.json"), 65536)?;
        let cfg = crate::config_from_bytes(&config.read_verified_bytes(65536)?)?;
        need(
            local(&cfg.runtime_directory)? == runtime
                && crate::installation_scope(&cfg)? == e.request.expected.scope_sha256,
            "Fresh config changed original intrinsic runtime/scope",
        )?;
        let worker_config = artifact::pin(&cfg.worker_config_path)?;
        let mut input = artifact::pin_limited(&helper.join("bootstrap.json"), 65536)?;
        let bytes = input.read_verified_bytes(65536)?;
        let loaded: T = serde_json::from_slice(&bytes)
            .map_err(|_| "Invalid pinned original bootstrap JSON/fields")?;
        need(
            launch_file(&image) == e.image
                && launch_file(&config) == e.updater_config
                && launch_file(&worker_config) == e.worker_config
                && input.evidence.sha256 == envelope_sha256
                && loaded == *payload,
            "Actual fresh image/config/input differs from original keeper ticket",
        )?;
        let actual = infrastructure::stamp(std::process::id()).map_err(|e| e.to_string())?;
        let value = Self {
            runtime,
            image,
            config,
            worker_config,
            input,
            worker: PinnedProcess::live(&e.worker.process).map_err(|e| e.to_string())?,
            keeper: PinnedProcess::live(&e.keeper.coordinator).map_err(|e| e.to_string())?,
            actual: PinnedProcess::live(&actual).map_err(|e| e.to_string())?,
            deadline,
        };
        value.require_original(e, &actual)?;
        Ok(value)
    }
    pub(super) fn runtime(&self) -> &Path {
        &self.runtime
    }
    pub(super) fn actual(&self) -> &SupervisorProcess {
        self.actual.identity()
    }
    pub(super) fn require_worker(&self, pid: u32) -> Result<()> {
        need(
            pid == self.worker.identity().process_id,
            "Requires the actual original worker peer",
        )?;
        self.worker.require_live().map_err(|e| e.to_string())
    }
    pub(super) fn remaining(&self, e: &UpdaterBridgeBootstrap) -> Result<Duration> {
        self.require_current(e, self.actual())?;
        let wall = e
            .startup_deadline_at_ms
            .checked_sub(clock()?)
            .filter(|v| *v > 0)
            .ok_or("Original startup expired")?;
        let monotonic = self
            .deadline
            .checked_duration_since(Instant::now())
            .ok_or("Original monotonic startup expired")?;
        Ok(Duration::from_millis(wall).min(monotonic))
    }
    pub(super) fn require_current(
        &self,
        e: &UpdaterBridgeBootstrap,
        actual: &SupervisorProcess,
    ) -> Result<()> {
        let now = clock()?;
        need(
            now >= e.prepared_at_ms
                && now < e.startup_deadline_at_ms
                && Instant::now() < self.deadline,
            "Original creation startup deadline expired",
        )?;
        self.require_original(e, actual)
    }
    pub(super) fn require_original(
        &self,
        e: &UpdaterBridgeBootstrap,
        actual: &SupervisorProcess,
    ) -> Result<()> {
        for p in [&self.image, &self.config, &self.worker_config, &self.input] {
            same_file(p)?;
        }
        self.worker
            .require_job_membership(&e.keeper.job_name)
            .map_err(|e| e.to_string())?;
        self.keeper
            .require_outside_job(&e.keeper.job_name)
            .map_err(|e| e.to_string())?;
        self.actual
            .require_outside_job(&e.keeper.job_name)
            .map_err(|e| e.to_string())?;
        self.actual
            .require_outside_job(&e.excluded_job)
            .map_err(|e| e.to_string())?;
        need(
            self.actual.identity() == actual,
            "Original actual created process changed",
        )
    }
}
