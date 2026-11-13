//! Original physical GUI custody after Exit, across the drain root transition.
//! No reconstruction from a journal row, process stamp or serialized receipt.
use super::*;

#[must_use = "retain original GUI, state, launch and installed-image handles"]
pub(crate) struct DesktopQuiescence {
    driver: Box<DesktopDriver>,
    request: UpdateRequest,
}
pub(crate) struct TransferFailure {
    pub(crate) driver: Box<DesktopDriver>,
    pub(crate) error: String,
}
impl DesktopDriver {
    pub(crate) fn into_quiescence(
        mut self: Box<Self>,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
    ) -> std::result::Result<DesktopQuiescence, Box<TransferFailure>> {
        let checked = (|| {
            self.require_scope(journal, owner)?;
            if !self.exit_started
                || !matches!(self.record.delivery, DesktopExitDelivery::Exited { .. })
            {
                return Err("Drain requires the original confirmed desktop Exit".into());
            }
            self.exit_custody()?.require_current()?;
            let root = journal
                .get(&self.permit.intent().binding.update_id)
                .map_err(|e| e.to_string())?;
            Ok(root.request)
        })();
        match checked {
            Ok(request) => {
                // Consuming this driver permanently retires Save/Exit dispatch.
                self.dispatch_valid = false;
                Ok(DesktopQuiescence {
                    driver: self,
                    request,
                })
            }
            Err(error) => Err(Box::new(TransferFailure {
                driver: self,
                error,
            })),
        }
    }
    fn exit_custody(&self) -> Result<OriginalDesktopExitGuard<'_>> {
        Ok(OriginalDesktopExitGuard {
            session: &self.session,
            launch: self.launch.as_ref().ok_or("Original launch gate missing")?,
            state: self.saved.as_ref().ok_or("Original saved file missing")?,
            receipt: self
                .saved_receipt
                .as_ref()
                .ok_or("Original saved receipt missing")?,
        })
    }
}
impl DesktopQuiescence {
    pub(crate) fn require_physical(&self) -> Result<()> {
        self.driver
            .parent
            .require_live()
            .map_err(|e| e.to_string())?;
        self.driver
            .own_process
            .require_live()
            .map_err(|e| e.to_string())?;
        self.driver.configurations.require_current()?;
        self.driver.installed.revalidate()?;
        self.driver.exit_custody()?.require_current()
    }
    pub(crate) fn require_current(
        &self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<()> {
        journal
            .check_source_authority(owner)
            .map_err(|e| e.to_string())?;
        let b = &self.driver.permit.intent().binding;
        let root = journal.get(&b.update_id).map_err(|e| e.to_string())?;
        if owner.owner_id() != b.owner_id
            || owner.epoch() != b.owner_epoch
            || journal
                .supervisor(&b.launch_id)
                .map_err(|e| e.to_string())?
                != self.driver.supervisor
            || root.request != self.request
            || root.revision < b.root_revision
            || !matches!(
                root.phase,
                UpdatePhase::CandidateVerified | UpdatePhase::Draining | UpdatePhase::Quiesced
            )
        {
            return Err("Original desktop quiescence owner/root changed; retain custody".into());
        }
        self.require_physical()
    }
}
