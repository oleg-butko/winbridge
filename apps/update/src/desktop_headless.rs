//! Explicit no-GUI custody. Absence of a pipe/PID is never the admission proof.
//! Only a pinned image advertising the registration contract plus the original
//! exclusive launch gate can establish this mode. It grants no save/exit/send.
use crate::{
    bootstrap::BootstrapConfigPins,
    installed_set::{pin_installed_set, PinnedInstalledSet},
    journal::{UpdateAuthority, UpdateJournal},
    runtime_replacement::RuntimeReplacementPermit,
    shutdown::{ShutdownExitGuard, ShutdownIntent},
};
use std::path::Path;
use winbridge_platform::{
    desktop_launch_gate::DesktopLaunchGate,
    infrastructure::{self, PinnedProcess},
};
use winbridge_protocol::update::*;
type Result<T> = std::result::Result<T, String>;

#[must_use = "retain the original headless launch/config/process/image custody"]
pub struct HeadlessDesktop {
    supervisor: SupervisorRecord,
    request: UpdateRequest,
    revision: u64,
    parent: PinnedProcess,
    own_process: PinnedProcess,
    installed: PinnedInstalledSet,
    configurations: BootstrapConfigPins,
    gate: DesktopLaunchGate,
}

pub(crate) struct HeadlessReplacementCustody {
    shutdown: ShutdownIntent,
    parent: PinnedProcess,
    own_process: PinnedProcess,
    configurations: BootstrapConfigPins,
    gate: DesktopLaunchGate,
}

impl HeadlessDesktop {
    /// Called in the original supervisor before drain, never after an uncertain
    /// Save/Exit. Failing acquisition has no worker or journal mutation.
    pub fn admit(
        journal: &UpdateJournal,
        owner: &UpdateAuthority,
        supervisor: &SupervisorRecord,
    ) -> Result<Self> {
        journal
            .check_source_authority(owner)
            .map_err(crate::error)?;
        let own = infrastructure::stamp(std::process::id()).map_err(crate::error)?;
        if supervisor.phase != SupervisorPhase::Active
            || supervisor.process.as_ref() != Some(&own)
            || supervisor.owner_id.as_deref() != Some(owner.owner_id())
            || supervisor.owner_epoch != Some(owner.epoch())
        {
            return Err("Headless admission requires the original Active supervisor/owner".into());
        }
        let root = journal
            .headless_desktop_snapshot(owner, supervisor)
            .map_err(crate::error)?;
        if root.phase != UpdatePhase::CandidateVerified {
            return Err("Headless disposition must precede drain".into());
        }
        let cfg = crate::preparation::configuration(supervisor)?;
        let directory = cfg.runtime_directory.join("update-state");
        let worker = supervisor
            .spec
            .worker
            .as_ref()
            .ok_or("Headless worker binding missing")?;
        if supervisor.spec.parent != worker.process {
            return Err("Headless supervisor belongs to another original worker".into());
        }
        let configurations = BootstrapConfigPins::acquire(
            Path::new(&supervisor.spec.config_path),
            &supervisor.spec.config_sha256,
            &cfg.worker_config_path,
            &worker.config_sha256,
        )?;
        let installed = pin_installed_set(
            &cfg.runtime_directory,
            &root.request.expected.installation_id,
            &root.request.expected.scope_sha256,
        )?;
        winbridge_platform::require_safe_path(Path::new(&supervisor.spec.runtime_directory))
            .map_err(crate::error)?;
        if cfg.runtime_directory.canonicalize().map_err(crate::error)?
            != Path::new(&supervisor.spec.runtime_directory)
                .canonicalize()
                .map_err(crate::error)?
        {
            return Err("Headless configuration belongs to another runtime".into());
        }
        let baseline = UpdateJournal::inspect_runtime_baseline(&directory, &root.update_id)
            .map_err(crate::error)?
            .receipt
            .ok_or("Headless verified baseline missing")?;
        if installed.observation() != &baseline.installed
            || baseline.loaded_worker.process != worker.process
            || baseline.loaded_worker.descriptor.build != worker.build
        {
            return Err("Headless installed images differ from the original baseline".into());
        }
        // A registration contract is required even when no endpoint is present.
        // Never send an unknown flag to a legacy image without its query marker.
        let observed = installed.observation();
        let support = crate::desktop_support::inspect(
            &observed.images[2],
            &observed.manifest.artifacts[2].descriptor,
        )?
        .ok_or("Desktop registration support unknown; headless admission refused")?;
        if support.support.launch_lease_contract != Some(1) {
            return Err("Desktop cannot establish exclusive headless launch custody".into());
        }
        let parent = PinnedProcess::live(&worker.process).map_err(crate::error)?;
        let own_process = PinnedProcess::live(&own).map_err(crate::error)?;
        // A live cooperating GUI owns a shared registration for its entire
        // lifetime. A startup racing this open either wins and refuses us, or
        // loses and must exit before reading GUI state.
        let gate = DesktopLaunchGate::try_acquire(&directory)
            .map_err(|e| format!("Desktop is registered or launch custody is unavailable: {e}"))?;
        let custody = Self {
            supervisor: supervisor.clone(),
            request: root.request,
            revision: root.revision,
            parent,
            own_process,
            installed,
            configurations,
            gate,
        };
        custody.require_current(journal, owner)?;
        Ok(custody)
    }

    fn require_scope(
        &self,
        journal: &UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<UpdateRecord> {
        journal
            .check_source_authority(owner)
            .map_err(crate::error)?;
        let root = journal
            .headless_desktop_snapshot(owner, &self.supervisor)
            .map_err(crate::error)?;
        if root.request != self.request
            || root.revision < self.revision
            || self.supervisor.owner_id.as_deref() != Some(owner.owner_id())
            || self.supervisor.owner_epoch != Some(owner.epoch())
        {
            return Err("Original headless scope changed; no GUI/history fallback".into());
        }
        self.own_process.require_live().map_err(crate::error)?;
        self.configurations.require_current()?;
        self.gate.revalidate().map_err(crate::error)?;
        self.installed.revalidate()?;
        Ok(root)
    }

    pub(crate) fn require_current(
        &self,
        journal: &UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<()> {
        let root = self.require_scope(journal, owner)?;
        if !matches!(
            root.phase,
            UpdatePhase::CandidateVerified | UpdatePhase::Draining | UpdatePhase::Quiesced
        ) {
            return Err("Original headless disposition is outside the pre-shutdown phase".into());
        }
        self.require_physical()
    }

    pub(crate) fn require_physical(&self) -> Result<()> {
        self.parent.require_live().map_err(crate::error)?;
        self.own_process.require_live().map_err(crate::error)?;
        self.configurations.require_current()?;
        self.gate.revalidate().map_err(crate::error)?;
        self.installed.revalidate()
    }

    pub(crate) fn require_replacement(
        &self,
        journal: &UpdateJournal,
        owner: &UpdateAuthority,
        supervisor: &SupervisorRecord,
        original: &ShutdownExitGuard,
        permit: &RuntimeReplacementPermit,
    ) -> Result<()> {
        let shutdown = permit.shutdown_intent();
        original.require(shutdown)?;
        let root = self.require_scope(journal, owner)?;
        let binding = &shutdown.binding;
        if &self.supervisor != supervisor
            || root.phase != UpdatePhase::Replacing
            || root.revision <= self.revision
            || binding.update_id != root.update_id
            || binding.launch_id != self.supervisor.spec.launch_id
            || binding.owner_id != owner.owner_id()
            || binding.owner_epoch != owner.epoch()
            || self.supervisor.spec.worker.as_ref() != Some(&binding.worker)
            || self.parent.identity() != &binding.worker.process
            || !self.parent.exited().map_err(crate::error)?
            || self.installed.observation() != original.runtime().observation()
        {
            return Err(
                "Headless custody differs from the original exited worker/replacement".into(),
            );
        }
        Ok(())
    }

    pub(crate) fn into_replacement_parts(
        self,
        shutdown: &ShutdownIntent,
    ) -> (HeadlessReplacementCustody, PinnedInstalledSet) {
        (
            HeadlessReplacementCustody {
                shutdown: shutdown.clone(),
                parent: self.parent,
                own_process: self.own_process,
                configurations: self.configurations,
                gate: self.gate,
            },
            self.installed,
        )
    }
}

impl HeadlessReplacementCustody {
    pub(crate) fn gate(&self) -> &DesktopLaunchGate {
        &self.gate
    }
    pub(crate) fn require(&self, shutdown: &ShutdownIntent) -> Result<()> {
        if &self.shutdown != shutdown
            || self.parent.identity() != &shutdown.binding.worker.process
            || !self.parent.exited().map_err(crate::error)?
        {
            return Err("Original headless shutdown custody changed".into());
        }
        self.own_process.require_live().map_err(crate::error)?;
        self.configurations.require_current()?;
        self.gate.revalidate().map_err(crate::error)
    }
}
