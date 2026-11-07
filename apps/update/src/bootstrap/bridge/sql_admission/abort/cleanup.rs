//! Same original actor proves its implemented before-source/read-only prefix.
use super::*;
pub(super) struct OriginalCleanup {
    id: String,
    challenge: Option<UpdaterBridgeAbortCleanupChallenge>,
    confirmation: Option<UpdaterBridgeAbortWorkerConfirmation>,
}
impl FreshBridgeAdmission {
    fn progress_original_cleanup(&mut self) -> Result<()> {
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
        let subject = if !self.sql_attempted {
            need(
                self.journal.is_none()
                    && self.owner.is_none()
                    && self.migration.is_none()
                    && self.open_failure.is_none()
                    && self.admission_attempt.is_none()
                    && self.commit.is_none()
                    && self.action.is_none()
                    && self.handoff.is_none(),
                "No-SQL cleanup cannot hide an issued owner/effect",
            )?;
            UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {}
        } else {
            let Some(execution) = self.abort.intent.as_mut().filter(|e| e.known()) else {
                return Ok(());
            };
            if let Some(action) = &self.action {
                action.require_abort_before_source()?;
            }
            let Some(record) = self
                .journal
                .as_mut()
                .ok_or("Original abort journal missing")?
                .observe_original_bridge_abort_intent(execution)
                .map_err(|e| e.to_string())?
            else {
                return Ok(());
            };
            let digest = updater_bridge_abort_cleanup_sha256(&record)?;
            UpdaterBridgeAbortCleanupSubject::BeforeSource {
                update_id: record.spec.update_id,
                owner_id: record.spec.owner_id,
                owner_epoch: record.spec.owner_epoch,
                updater_journal_schema: UPDATE_SCHEMA_VERSION,
                intent_sha256: digest,
            }
        };
        let original = self.original.original_creation();
        let c = UpdaterBridgeAbortCleanupChallenge {
            challenge_id: self.abort.cleanup.as_ref().unwrap().id.clone(),
            abort: self
                .abort
                .latch
                .binding()
                .ok_or("Original abort latch missing")?
                .clone(),
            updater: original.evidence().process.clone(),
            subject,
        };
        super::super::super::abort_cleanup::validate_bridge_abort_cleanup_challenge(
            original.bootstrap(),
            original.evidence(),
            &c.abort,
            &c,
        )?;
        original.require_abort_peer(original.bootstrap().worker.process.process_id)?;
        need(
            self.abort
                .cleanup
                .as_ref()
                .unwrap()
                .challenge
                .as_ref()
                .is_none_or(|held| held == &c),
            "Original cleanup subject/root/owner changed; no cached grant",
        )?;
        // Same generated id was retained BEFORE the snapshot and before any ACK.
        self.abort.cleanup.as_mut().unwrap().challenge = Some(c);
        Ok(())
    }
    pub(super) fn handle_original_cleanup(
        &mut self,
        q: &UpdaterBridgeAbortRequest,
    ) -> Result<UpdaterBridgeAbortResult> {
        need(
            self.abort.latch.binding() == Some(&q.binding),
            "Cleanup requires the SAME original latched abort",
        )?;
        match &q.command {
            UpdaterBridgeAbortCommand::PrepareCleanup {} => {
                if self.abort.cleanup.is_none() {
                    self.abort.cleanup = Some(OriginalCleanup {
                        id: uuid::Uuid::new_v4().to_string(),
                        challenge: None,
                        confirmation: None,
                    });
                }
            }
            UpdaterBridgeAbortCommand::ObserveCleanup {}
            | UpdaterBridgeAbortCommand::ConfirmWorker { .. } => {
                need(
                    self.abort.cleanup.is_some(),
                    "Cleanup observation cannot create an unissued challenge",
                )?;
            }
            _ => return Err("Not an original cleanup command".into()),
        }
        self.progress_original_cleanup()?;
        let Some(challenge) = self.abort.cleanup.as_ref().unwrap().challenge.as_ref() else {
            return Ok(UpdaterBridgeAbortResult::Pending {
                binding: q.binding.clone(),
            });
        };
        if let UpdaterBridgeAbortCommand::ConfirmWorker { confirmation } = &q.command {
            super::super::super::abort_cleanup::validate_bridge_abort_worker_confirmation(
                self.original.bootstrap(),
                challenge,
                confirmation,
            )?;
            if let Some(release) = &confirmation.lease {
                // Read only OUR fixed pinned config; never a path from the frame.
                let cfg = crate::load_config(
                    &self
                        .original
                        .runtime_directory()
                        .join("winbridge-update.local.json"),
                )?;
                let expected = cfg
                    .source_directory
                    .canonicalize()
                    .map_err(|e| e.to_string())?;
                need(
                    Path::new(&release.before.spec.source_directory) == expected.as_path(),
                    "Worker lease source differs from original pinned config",
                )?;
            }
            self.original
                .original_creation()
                .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
            let state = self.abort.cleanup.as_mut().unwrap();
            need(
                state
                    .confirmation
                    .as_ref()
                    .is_none_or(|w| w == confirmation.as_ref()),
                "Original worker confirmation changed",
            )?;
            // BEFORE response/await. This confirms worker data only; SQL cleanup,
            // final abort and physical lease/process retirement remain separate.
            state.confirmation = Some(*confirmation.clone());
        }
        let state = self.abort.cleanup.as_ref().unwrap();
        Ok(match &state.confirmation {
            Some(confirmation) => UpdaterBridgeAbortResult::WorkerConfirmed {
                confirmation: Box::new(confirmation.clone()),
            },
            None => UpdaterBridgeAbortResult::CleanupPrepared {
                challenge: Box::new(state.challenge.as_ref().unwrap().clone()),
            },
        })
    }
}
