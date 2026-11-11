//! Forward bootstrap preparation. No updater SQL or future Root model.
use super::*;
use crate::artifact::{self, Pinned};
use files::{local, verify_build, OutputPin};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};
use winbridge_protocol::{ArtifactDescriptor, ArtifactRole};

/// Managed-build image with actual pinned bootstrap support for bridge1.
/// This is file custody, never original worker/keeper or launch authority.
pub struct ForwardUpdater {
    image: Pinned,
    descriptor: ArtifactDescriptor,
    source: UpdateSourcePin,
    schema: u32,
    flavor: UpdaterBuildFlavor,
}
impl ForwardUpdater {
    pub fn from_managed_build(
        project: &Path,
        image: &Path,
        source: &UpdateSourcePin,
    ) -> Result<Self> {
        let root = local(project)?;
        let path = local(image)?;
        if !root.is_dir() || path == root || !path.starts_with(&root) {
            return Err("Forward updater is outside managed project scope".into());
        }
        let image = artifact::pin(&path)?;
        let queried = artifact::query_image(&path, ArtifactRole::Updater)?;
        verify_build(&queried.descriptor, source)?;
        if queried.image != image.evidence || !queried.cleanup_verified {
            return Err("Forward updater descriptor/image/cleanup changed".into());
        }
        let support = crate::bootstrap_support::inspect(&image.evidence, &queried.descriptor)?
            .ok_or("Forward updater has no bootstrap discovery; no flag fallback")?;
        if support.support.future_schema_bridge_contract != Some(UPDATER_BRIDGE_BOOTSTRAP_CONTRACT)
            || support.support.updater_journal_schema < crate::journal::UPDATE_SCHEMA_VERSION
            || support.support.updater_journal_schema > i32::MAX as u32
            || (support.support.build_flavor == UpdaterBuildFlavor::Validation
                && !cfg!(feature = "update-validation"))
        {
            return Err(
                "Forward updater does not implement the required bridge/schema/flavor".into(),
            );
        }
        Ok(Self {
            image,
            descriptor: queried.descriptor,
            source: source.clone(),
            schema: support.support.updater_journal_schema,
            flavor: support.support.build_flavor,
        })
    }
}

fn launch_file(p: &Pinned) -> KeeperLaunchFile {
    KeeperLaunchFile {
        sha256: p.evidence.sha256.clone(),
        bytes: p.evidence.bytes,
        file_identity: p.evidence.file_identity.clone(),
    }
}
fn same_file(p: &Pinned) -> Result<()> {
    winbridge_platform::require_single_link_handle(&p.file).map_err(|e| e.to_string())?;
    if artifact::pin(Path::new(&p.evidence.path))?.evidence != p.evidence {
        return Err("Original forward bootstrap file changed".into());
    }
    Ok(())
}
fn file_valid(f: &KeeperLaunchFile, max: u64) -> bool {
    hash(&f.sha256, 64) && (1..=max).contains(&f.bytes) && text(&f.file_identity, 512)
}

/// Data consistency only. Does not authenticate a peer, read SQL or grant effects.
pub fn validate_bridge_bootstrap(e: &UpdaterBridgeBootstrap) -> Result<()> {
    winbridge_core::update::validate_update_request(&e.request)?;
    verify_build(&e.updater_descriptor, &e.request.source)?;
    let w = &e.worker;
    let k = &e.keeper;
    #[cfg(windows)]
    need(
        w.endpoint
            == winbridge_transport::supervisor::endpoint(Path::new("."), &w.generation)
                .map_err(|e| e.to_string())?,
        "Forward bootstrap endpoint is not the original generation channel",
    )?;
    let ids = [
        &e.session_id,
        &e.launch_id,
        &k.update_id,
        &k.launch_id,
        &k.generation,
    ];
    need(
        e.contract_version == UPDATER_BRIDGE_BOOTSTRAP_CONTRACT
            && ids.iter().all(|s| uuid(s))
            && (0..ids.len()).all(|i| ((i + 1)..ids.len()).all(|j| ids[i] != ids[j]))
            && uuid(&e.keeper_owner_id)
            && (1..=MAX).contains(&e.keeper_owner_epoch)
            && e.original_journal_schema > 0
            && e.updater_journal_schema >= e.original_journal_schema
            && e.updater_journal_schema <= i32::MAX as u32
            && process(&w.process)
            && process(&k.coordinator)
            && w.process == k.worker
            && w.process != k.coordinator
            && w.process.host_id == k.coordinator.host_id
            && w.process.session_id == k.coordinator.session_id
            && w.context == k.context
            && w.generation == k.generation
            && uuid(&w.context.journal_incarnation)
            && winbridge_core::config::valid_id(&w.context.instance_id)
            && uuid(&k.finalization_command_id)
            && hash(&k.finalization_command_sha256, 64)
            && k.selection_sha256.as_deref().is_some_and(|s| hash(s, 64))
            && text(&k.job_name, 1024)
            && text(&w.endpoint, 1024)
            && !w.build.source_dirty
            && w.build.build_id == e.request.expected.worker_build_id
            && w.config_sha256 == e.request.expected.worker_config_sha256
            && w.build.source_manifest_sha256.as_ref()
                == Some(&e.request.expected.baseline_manifest_sha256)
            && e.worker_config.sha256 == w.config_sha256
            && file_valid(&e.image, 256 * 1024 * 1024)
            && file_valid(&e.updater_config, 65536)
            && file_valid(&e.worker_config, 65536)
            && text(&e.excluded_job, 1024)
            && e.excluded_job != k.job_name
            && hash(&e.token_sha256, 64)
            && e.prepared_at_ms > 0
            && e.prepared_at_ms
                .checked_add(KEEPER_BRIDGE_LAUNCH_STARTUP_MS)
                == Some(e.startup_deadline_at_ms)
            && e.startup_deadline_at_ms <= MAX
            && e.predecessor.as_ref().is_none_or(|p| {
                process(p)
                    && p != &w.process
                    && p != &k.coordinator
                    && p.host_id == w.process.host_id
                    && p.session_id == w.process.session_id
            }),
        "Forward bootstrap request/source/worker/keeper/owner/files/budget rejected",
    )?;
    let files = [
        &e.image.file_identity,
        &e.updater_config.file_identity,
        &e.worker_config.file_identity,
    ];
    need(
        (0..files.len()).all(|i| ((i + 1)..files.len()).all(|j| files[i] != files[j])),
        "Forward bootstrap configuration/image files alias",
    )?;
    need(
        serde_json::to_vec(e).map_err(|e| e.to_string())?.len() <= 65536,
        "Forward bootstrap exceeds input limit",
    )
}

/// Caller metadata must come from its original sealed session. Preparing files
/// alone is not a launch grant. No constructor accepts updater history/Root.
pub struct BridgeFileContext<'a> {
    pub session_id: &'a str,
    pub launch_id: &'a str,
    pub request: &'a UpdateRequest,
    pub worker: &'a SupervisorWorkerBinding,
    pub configurations: &'a BootstrapConfigPins,
    pub domain: &'a DomainIdentity,
    pub keeper_owner_id: &'a str,
    pub keeper_owner_epoch: u64,
}
#[must_use = "Retain original helper/config/output pins and the original worker session"]
pub struct PreparedBridgeFiles {
    session_id: String,
    launch_id: String,
    request: UpdateRequest,
    worker: SupervisorWorkerBinding,
    keeper_owner_id: String,
    keeper_owner_epoch: u64,
    domain: DomainIdentity,
    runtime: PathBuf,
    helper: PathBuf,
    image: Pinned,
    config: Pinned,
    worker_config: Pinned,
    descriptor: ArtifactDescriptor,
    schema: u32,
    flavor: UpdaterBuildFlavor,
    stdout: OutputPin,
    stderr: OutputPin,
    token: String,
    bind_attempted: bool,
    envelope: Option<Pinned>,
    input: Option<UpdaterBridgeBootstrap>,
    ticket: Option<KeeperBridgeLaunchTicket>,
}
impl PreparedBridgeFiles {
    pub fn prepare(
        c: BridgeFileContext<'_>,
        fresh: ForwardUpdater,
        mut original: impl FnMut() -> Result<()>,
        mut copy_guard: impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        original()?;
        c.configurations.require_current()?;
        winbridge_core::update::validate_update_request(c.request)?;
        c.domain.validate().map_err(|e| e.to_string())?;
        let actual = winbridge_platform::infrastructure::stamp(std::process::id())
            .map_err(|e| e.to_string())?;
        #[cfg(windows)]
        need(
            c.worker.endpoint
                == winbridge_transport::supervisor::endpoint(Path::new("."), &c.worker.generation)
                    .map_err(|e| e.to_string())?,
            "Forward worker-control endpoint differs from its actual generation",
        )?;
        need(
            uuid(c.session_id)
                && uuid(c.launch_id)
                && c.session_id != c.launch_id
                && uuid(c.keeper_owner_id)
                && (1..=MAX).contains(&c.keeper_owner_epoch)
                && fresh.source == c.request.source
                && c.worker.process == actual
                && c.worker.config_sha256 == c.request.expected.worker_config_sha256
                && c.worker.build.build_id == c.request.expected.worker_build_id
                && c.worker.build.source_manifest_sha256.as_ref()
                    == Some(&c.request.expected.baseline_manifest_sha256)
                && !c.worker.build.source_dirty
                && c.domain.host_id == actual.host_id
                && c.domain.session_id == actual.session_id,
            "Forward files differ from the original loaded request/domain",
        )?;
        verify_build(&fresh.descriptor, &c.request.source)?;
        need(
            fresh.schema >= crate::journal::UPDATE_SCHEMA_VERSION
                && fresh.schema <= i32::MAX as u32,
            "Forward bootstrap schema cannot downgrade",
        )?;
        let config = artifact::pin(Path::new(&c.configurations.updater_evidence().path))?;
        let worker_config = artifact::pin(Path::new(&c.configurations.worker_evidence().path))?;
        need(
            config.evidence == *c.configurations.updater_evidence()
                && worker_config.evidence == *c.configurations.worker_evidence()
                && worker_config.evidence.sha256 == c.worker.config_sha256,
            "Forward configuration pins changed",
        )?;
        let cfg = crate::load_config(Path::new(&config.evidence.path))?;
        let runtime = local(&cfg.runtime_directory)?;
        need(
            local(&runtime.join("winbridge-update.local.json"))?
                == Path::new(&config.evidence.path)
                && local(&cfg.worker_config_path)? == Path::new(&worker_config.evidence.path)
                && crate::installation_scope(&cfg)? == c.request.expected.scope_sha256,
            "Forward files changed intrinsic installation scope",
        )?;
        crate::verify_source(
            &cfg.source_directory,
            &c.request.expected.baseline_manifest_sha256,
        )?;
        original()?;
        let namespace = runtime.join("update-bridge");
        winbridge_platform::require_safe_path(&namespace).map_err(|e| e.to_string())?;
        if !namespace.exists() {
            fs::create_dir(&namespace).map_err(|e| e.to_string())?;
        }
        let run = namespace.join(c.session_id);
        winbridge_platform::require_safe_path(&run).map_err(|e| e.to_string())?;
        fs::create_dir(&run).map_err(|e| {
            format!(
                "Forward staging preserved at {}; no fresh preparation: {e}",
                run.display()
            )
        })?;
        let helper = run.join("supervisor");
        fs::create_dir(&helper).map_err(|e| e.to_string())?;
        winbridge_platform::source_files::sync_parent(&helper).map_err(|e| e.to_string())?;
        let image = fresh
            .image
            .copy_new_checked(&helper.join("winbridge-update.exe"), &mut copy_guard)?;
        let stdout = OutputPin::create(&helper.join("stdout.log"))?;
        let stderr = OutputPin::create(&helper.join("stderr.log"))?;
        let value = Self {
            session_id: c.session_id.into(),
            launch_id: c.launch_id.into(),
            request: c.request.clone(),
            worker: c.worker.clone(),
            keeper_owner_id: c.keeper_owner_id.into(),
            keeper_owner_epoch: c.keeper_owner_epoch,
            domain: c.domain.clone(),
            runtime,
            helper,
            image,
            config,
            worker_config,
            descriptor: fresh.descriptor,
            schema: fresh.schema,
            flavor: fresh.flavor,
            stdout,
            stderr,
            token: format!(
                "{}{}",
                uuid::Uuid::new_v4().simple(),
                uuid::Uuid::new_v4().simple()
            ),
            bind_attempted: false,
            envelope: None,
            input: None,
            ticket: None,
        };
        value.require_current()?;
        original()?;
        Ok(value)
    }
    pub fn require_current(&self) -> Result<()> {
        for p in [&self.image, &self.config, &self.worker_config]
            .into_iter()
            .chain(self.envelope.iter())
        {
            same_file(p)?;
        }
        self.stdout.current()?;
        self.stderr.current()?;
        let mut ids = vec![
            &self.image.evidence.file_identity,
            &self.config.evidence.file_identity,
            &self.worker_config.evidence.file_identity,
            &self.stdout.identity,
            &self.stderr.identity,
        ];
        if let Some(p) = &self.envelope {
            ids.push(&p.evidence.file_identity);
        }
        need(
            (0..ids.len()).all(|i| ((i + 1)..ids.len()).all(|j| ids[i] != ids[j])),
            "Forward bootstrap files alias",
        )
    }
    /// Write-once input only. Actual Start additionally requires a consuming
    /// original keeper capture and original worker/session checks.
    pub fn write_bootstrap(
        &mut self,
        keeper: &KeeperBinding,
        predecessor: Option<SupervisorProcess>,
        at: u64,
        original: impl FnMut() -> Result<()>,
    ) -> Result<KeeperBridgeLaunchTicket> {
        self.write_bootstrap_encoded(keeper, predecessor, at, original, |e| {
            serde_json::to_vec(e).map_err(|e| e.to_string())
        })
    }
    fn write_bootstrap_encoded(
        &mut self,
        keeper: &KeeperBinding,
        predecessor: Option<SupervisorProcess>,
        at: u64,
        mut original: impl FnMut() -> Result<()>,
        encode: impl FnOnce(&UpdaterBridgeBootstrap) -> Result<Vec<u8>>,
    ) -> Result<KeeperBridgeLaunchTicket> {
        need(
            !self.bind_attempted,
            "Forward bootstrap binding already attempted; retain original files",
        )?;
        self.bind_attempted = true;
        original()?;
        self.require_current()?;
        let deadline = at
            .checked_add(KEEPER_BRIDGE_LAUNCH_STARTUP_MS)
            .filter(|at| *at <= MAX)
            .ok_or("Forward bootstrap deadline overflow")?;
        let e = UpdaterBridgeBootstrap {
            contract_version: UPDATER_BRIDGE_BOOTSTRAP_CONTRACT,
            session_id: self.session_id.clone(),
            launch_id: self.launch_id.clone(),
            request: self.request.clone(),
            worker: self.worker.clone(),
            keeper: keeper.clone(),
            keeper_owner_id: self.keeper_owner_id.clone(),
            keeper_owner_epoch: self.keeper_owner_epoch,
            predecessor: predecessor.clone(),
            original_journal_schema: crate::journal::UPDATE_SCHEMA_VERSION,
            updater_journal_schema: self.schema,
            updater_descriptor: self.descriptor.clone(),
            updater_build_flavor: self.flavor,
            image: launch_file(&self.image),
            updater_config: launch_file(&self.config),
            worker_config: launch_file(&self.worker_config),
            excluded_job: self.domain.job_name.clone(),
            token_sha256: crate::sha256(self.token.as_bytes()),
            prepared_at_ms: at,
            startup_deadline_at_ms: deadline,
        };
        validate_bridge_bootstrap(&e)?;
        self.input = Some(e.clone());
        let bytes = encode(&e)?;
        need(
            bytes.len() <= 65536,
            "Encoded bootstrap exceeds the original input limit",
        )?;
        let path = self.helper.join("bootstrap.json");
        winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        file.write_all(&bytes)
            .and_then(|()| file.flush())
            .and_then(|()| file.sync_all())
            .map_err(|e| e.to_string())?;
        drop(file);
        winbridge_platform::source_files::sync_parent(&path).map_err(|e| e.to_string())?;
        self.envelope = Some(artifact::pin(&path)?);
        need(
            self.envelope.as_ref().unwrap().evidence.sha256 == crate::sha256(&bytes),
            "Forward input changed before read pin",
        )?;
        let ticket = KeeperBridgeLaunchTicket {
            session_id: self.session_id.clone(),
            launch_id: self.launch_id.clone(),
            image: e.image,
            config: e.updater_config,
            envelope: launch_file(self.envelope.as_ref().unwrap()),
            stdout_identity: self.stdout.identity.clone(),
            stderr_identity: self.stderr.identity.clone(),
            token: self.token.clone(),
            excluded_job: self.domain.job_name.clone(),
            predecessor,
            prepared_at_ms: at,
            startup_deadline_at_ms: deadline,
        };
        self.ticket = Some(ticket.clone());
        self.require_current()?;
        original()?;
        Ok(ticket)
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"sessionId":self.session_id,"launchId":self.launch_id,"helperDirectory":self.helper,"runtimeDirectory":self.runtime,
            "bindAttempted":self.bind_attempted,"envelopePinned":self.envelope.is_some(),"ticketPrepared":self.ticket.is_some(),
            "updaterJournalSchema":self.schema,"updaterDescriptor":self.descriptor,"updaterJournalRead":false})
    }
}

mod closing;
mod closing_v2_client;
pub use closing::validate_bridge_closing_observation;
mod creation;
#[cfg(windows)]
mod creation_pins;
mod reentry;
pub use reentry::{
    validate_bridge_reentry_abort, validate_bridge_reentry_bootstrap,
    validate_bridge_reentry_creation, validate_bridge_reentry_ready,
    validate_opening_cleanup_challenge, validate_opening_cleanup_confirmation,
    validate_pre_sql_cleanup_challenge, validate_pre_sql_cleanup_confirmation,
    validate_worker_bridge_reentry_authorization, ForwardReentryUpdater, PreparedReentryFiles,
};
mod ready;
pub use ready::validate_bridge_ready;
mod handoff;
pub use handoff::validate_bridge_handoff_binding;
#[cfg(any(windows, test))]
mod abort;
#[cfg(any(windows, test))]
mod abort_cleanup;
#[cfg(any(windows, test))]
pub use abort_cleanup::{
    validate_bridge_abort_cleanup_challenge, validate_bridge_abort_worker_confirmation,
};
mod control;
pub use control::{validate_bridge_action, validate_bridge_loaded_worker};
#[cfg(any(windows, test))]
mod dispatcher;
#[cfg(windows)]
mod sql_admission;
mod worker_authorization;
#[cfg(windows)]
pub use sql_admission::FreshBridgeAdmission;
#[cfg(windows)]
pub(crate) use sql_admission::OriginalBridgeControlApproval;
#[cfg(windows)]
pub(crate) use sql_admission::{OriginalBridgeAbortApproval, OriginalBridgeAbortCleanupApproval};
pub use worker_authorization::validate_worker_bridge_authorization;
#[cfg(windows)]
pub use worker_authorization::OriginalWorkerAuthorizationAttempt;
mod exchange;
#[cfg(windows)]
pub use self::creation::{attest_current_bridge_creation, OriginalKeeperCreation};
#[cfg(windows)]
mod launch;
#[cfg(windows)]
pub use self::launch::{BridgeAuthorizationView, BridgeLaunchAttempt, BridgeLaunchFailure};
#[cfg(windows)]
pub use self::launch::{OriginalBridgeAbortCleanupView, OriginalBridgeClosingWitness};

#[cfg(windows)]
pub use reentry::{
    begin_reentry_attestation, OriginalKeeperReentryCreation, OriginalReentryAdmission,
    OriginalReentryAttestation, OriginalWorkerReentryAuthorizationAttempt,
    ReentryAttestationFailure, ReentryAuthorizationFailure,
};

#[cfg(windows)]
pub use reentry::{ReentryAuthorizationView, ReentryLaunchAttempt, ReentryLaunchFailure};

#[cfg(test)]
mod tests;

#[cfg(windows)]
pub use self::reentry::{OriginalReentryOpeningCleanupView, OriginalReentryPreSqlCleanupView};
