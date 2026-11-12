//! Close the SAME writer before dropping every remaining original authority.
use super::*;

#[must_use = "Close failure retains this exact writer and every ownership reference"]
pub(crate) struct BridgeAbortRetirement {
    journal: Option<UpdateJournal>,
    intent: BridgeAbortIntentExecution,
    cleanup: BridgeAbortCleanupExecution,
    // Keep the final ordinary owner/gates last in declaration/drop order.
    owner: UpdateAuthority,
    first_error: Option<String>,
}
impl BridgeAbortRetirement {
    fn require_exclusive(&self) -> Result<()> {
        let original = &self.cleanup.scope.original;
        let authorities = [
            &self.owner,
            &self.intent.authority,
            &self.cleanup.scope.authority,
        ];
        if !self.intent.known || !self.cleanup.completed()
            || self.owner.bridge_abort_permit.is_some() || self.owner.bridge_action_permit.is_some()
            || authorities.iter().any(|a| !Arc::ptr_eq(&a.lock, &original.lease)
                || !Arc::ptr_eq(&a.bridge_abort, &self.owner.bridge_abort)
                || !Arc::ptr_eq(&a.bridge_action, &self.owner.bridge_action)
                || a.owner_id != self.cleanup.scope.authority.owner_id
                || a.epoch != self.cleanup.scope.authority.epoch
                || a.directory != self.cleanup.scope.authority.directory
                || a.installation_id != self.cleanup.scope.authority.installation_id
                || a.scope_sha256 != self.cleanup.scope.authority.scope_sha256)
            // owner + intent authority + cleanup authority + original gate's lease.
            || Arc::strong_count(&self.owner.lock) != 4
            || Arc::strong_count(&self.owner.bridge_abort) != 3
            || Arc::strong_count(&self.owner.bridge_action) != 3
            // shared gate + intent permit + cleanup permit + cleanup original.
            || Arc::strong_count(original) != 4
        {
            return Err(storage("Original abort has outside authority/attempt/action handles; retain writer and lease"));
        }
        Ok(())
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"writerHeld":self.journal.is_some(),"ownerReferences":Arc::strong_count(&self.owner.lock),
            "firstError":self.first_error,"physicalResourcesRetained":true,"nextOwnerAuthorized":false})
    }
    pub(crate) fn try_retire(mut self: Box<Self>) -> std::result::Result<(), Box<Self>> {
        let checked = (|| {
            self.require_exclusive()?;
            self.journal
                .as_mut()
                .ok_or_else(|| storage("Original writer missing"))?
                .original_bridge_abort_closing_subject(&mut self.cleanup)?;
            self.journal
                .as_mut()
                .expect("Checked original writer")
                .publish_retiring_desktop_status(
                    &self.owner.scope_sha256,
                    &self.cleanup.current.root.update_id,
                    DesktopUpdateState::FailedBeforeCutover,
                )?;
            Ok(())
        })();
        if let Err(error) = checked {
            self.retain_error(error);
            return Err(self);
        }
        let journal = self.journal.take().expect("Checked SAME writer");
        match crate::journal::close::close_sqlite(journal) {
            Ok(()) => {}
            Err(failure) => {
                let (journal, error) = failure.into_parts();
                self.journal = Some(journal);
                self.retain_error(error);
                return Err(self);
            }
        }
        // All fallible work is over, with precisely the original four lease refs.
        // No external refs exist. SQL is closed before the final gates/OS lease.
        drop(self);
        Ok(())
    }
    fn retain_error(&mut self, error: JournalError) {
        if self.first_error.is_none() {
            self.first_error = Some(error.to_string().chars().take(1000).collect());
        }
    }
}
impl UpdateJournal {
    /// Data only; neither this subject nor a saved AbortRecord permits retirement.
    pub(crate) fn original_bridge_abort_closing_subject(
        &mut self,
        execution: &mut BridgeAbortCleanupExecution,
    ) -> Result<KeeperBridgeClosingSubject> {
        let record = self
            .observe_original_bridge_abort_cleanup(execution)?
            .filter(|r| execution.completed() && r.phase == AbortPhase::Completed)
            .ok_or_else(|| storage("Original abort SQL closure is not known/current"))?;
        let snapshot = &execution.current;
        if snapshot.root.phase != UpdatePhase::FailedBeforeCutover
            || snapshot
                .supervisor
                .as_ref()
                .is_some_and(|s| s.phase != SupervisorPhase::Stopped)
        {
            return Err(storage("Original closing root/supervisor is not terminal"));
        }
        Ok(KeeperBridgeClosingSubject::BeforeSourceAborted {
            update_id: record.spec.update_id.clone(),
            owner_id: record.spec.owner_id.clone(),
            owner_epoch: record.spec.owner_epoch,
            updater_journal_schema: UPDATE_SCHEMA_VERSION,
            abort_record_sha256: updater_bridge_abort_cleanup_sha256(&record).map_err(storage)?,
            root_record_sha256: updater_bridge_abort_cleanup_sha256(&snapshot.root)
                .map_err(storage)?,
            worker_confirmation_sha256: updater_bridge_abort_cleanup_sha256(
                &execution.scope.confirmation,
            )
            .map_err(storage)?,
        })
    }
    /// Caller has already acknowledged its direct original-keeper report. This
    /// constructor cannot release anything; try_retire checks actual exclusivity.
    pub(crate) fn prepare_original_bridge_abort_retirement(
        self,
        owner: UpdateAuthority,
        intent: BridgeAbortIntentExecution,
        cleanup: BridgeAbortCleanupExecution,
    ) -> Box<BridgeAbortRetirement> {
        Box::new(BridgeAbortRetirement {
            journal: Some(self),
            owner,
            intent,
            cleanup,
            first_error: None,
        })
    }
}
