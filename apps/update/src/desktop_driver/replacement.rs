//! Consume the complete original GUI read cohort under the SAME worker exit proof.
use super::*;
use crate::{
    desktop_session::ExitedDesktopSession,
    runtime_replacement::RuntimeReplacementPermit,
    shutdown::{ShutdownExitGuard, ShutdownIntent},
};

/// No installed-image read handles remain here. Process, directory, config,
/// saved-state and launch-gate resources survive all file ownership transitions.
pub(crate) struct DesktopReplacementCustody {
    shutdown: ShutdownIntent,
    parent: PinnedProcess,
    own_process: PinnedProcess,
    session: ExitedDesktopSession,
    configurations: BootstrapConfigPins,
    launch: Option<DesktopLaunchGate>,
    saved: Option<Pinned>,
    receipt: Option<DesktopSavedReceipt>,
}
impl DesktopReplacementCustody {
    pub(crate) fn require(&self, shutdown: &ShutdownIntent) -> Result<()> {
        if &self.shutdown != shutdown
            || self.parent.identity() != &shutdown.binding.worker.process
            || !self.parent.exited().map_err(|e| e.to_string())?
        {
            return Err("Desktop custody is not the same original exited worker/shutdown".into());
        }
        self.own_process.require_live().map_err(|e| e.to_string())?;
        self.configurations.require_current()?;
        self.session.require_exited()?;
        self.launch
            .as_ref()
            .ok_or("Transferred desktop launch gate missing")?
            .revalidate()
            .map_err(|e| e.to_string())?;
        let saved = self
            .saved
            .as_ref()
            .ok_or("Transferred desktop state pin missing")?;
        let receipt = self
            .receipt
            .as_ref()
            .ok_or("Transferred desktop saved receipt missing")?;
        winbridge_platform::require_single_link_handle(&saved.file).map_err(|e| e.to_string())?;
        if saved.evidence != receipt.state_file
            || artifact::inspect_image(Path::new(&saved.evidence.path))? != saved.evidence
        {
            return Err("Transferred original desktop state changed".into());
        }
        Ok(())
    }
}
impl DesktopQuiescence {
    pub(crate) fn require_replacement(
        &self,
        journal: &UpdateJournal,
        owner: &UpdateAuthority,
        supervisor: &SupervisorRecord,
        original: &ShutdownExitGuard,
        permit: &RuntimeReplacementPermit,
    ) -> Result<()> {
        let shutdown = permit.shutdown_intent();
        // A saved ShutdownIntent is not an exit proof. This check uses the
        // original non-serializable process/state/runtime guard, before any pin
        // closes, and never substitutes a fresh PID lookup for the old parent.
        original.require(shutdown)?;
        journal
            .check_source_authority(owner)
            .map_err(|e| e.to_string())?;
        let b = &self.driver.permit.intent().binding;
        b.require_shutdown_scope(&shutdown.binding)?;
        let root = journal.get(&b.update_id).map_err(|e| e.to_string())?;
        if root.request != self.request
            || root.phase != UpdatePhase::Replacing
            || root.revision <= b.root_revision
            || owner.owner_id() != b.owner_id
            || owner.epoch() != b.owner_epoch
            || &self.driver.supervisor != supervisor
            || journal
                .supervisor(&b.launch_id)
                .map_err(|e| e.to_string())?
                != *supervisor
            || UpdateJournal::inspect_desktop_exit(
                &Path::new(&supervisor.spec.runtime_directory).join("update-state"),
                &b.update_id,
            )
            .map_err(|e| e.to_string())?
            .as_ref()
                != Some(&self.driver.record)
            || self.driver.parent.identity() != &shutdown.binding.worker.process
            || !self.driver.parent.exited().map_err(|e| e.to_string())?
            || self.driver.own_process.identity() != &b.supervisor
            || self.driver.installed.observation() != original.runtime().observation()
        {
            return Err(
                "Original Desktop/worker/shutdown/owner/root cohort differs; retain all pins"
                    .into(),
            );
        }
        self.driver
            .own_process
            .require_live()
            .map_err(|e| e.to_string())?;
        self.driver.configurations.require_current()?;
        self.driver.installed.revalidate()?;
        self.driver.exit_custody()?.require_current()
    }
    /// Infallible ownership split AFTER require_replacement. Callers must retain
    /// the custody and close these read pins with the worker's full installed set
    /// as one cohort, before acquiring any old image DELETE/write ownership.
    pub(crate) fn into_replacement_parts(
        self,
        shutdown: &ShutdownIntent,
    ) -> (DesktopReplacementCustody, PinnedInstalledSet, Pinned) {
        let DesktopDriver {
            parent,
            own_process,
            session,
            installed,
            configurations,
            launch,
            saved,
            saved_receipt,
            ..
        } = *self.driver;
        let (session, image) = session.into_exit_parts();
        (
            DesktopReplacementCustody {
                shutdown: shutdown.clone(),
                parent,
                own_process,
                session,
                configurations,
                launch,
                saved,
                receipt: saved_receipt,
            },
            installed,
            image,
        )
    }
}
