//! Same original actor proves its implemented before-source/read-only prefix.
use super::*;
use crate::journal::BridgeAbortCleanupExecution;

/// Minted only while accepting the same actual original peer's confirmation.
pub(crate) struct OriginalBridgeAbortCleanupApproval {
    input: UpdaterBridgeBootstrap,
    creation: KeeperCreationEvidence,
    challenge: UpdaterBridgeAbortCleanupChallenge,
    confirmation: UpdaterBridgeAbortWorkerConfirmation,
}
impl OriginalBridgeAbortCleanupApproval {
    pub(crate) fn into_parts(
        self,
    ) -> (
        UpdaterBridgeBootstrap,
        KeeperCreationEvidence,
        UpdaterBridgeAbortCleanupChallenge,
        UpdaterBridgeAbortWorkerConfirmation,
    ) {
        (self.input, self.creation, self.challenge, self.confirmation)
    }
}
pub(super) struct OriginalCleanup {
    id: String,
    challenge: Option<UpdaterBridgeAbortCleanupChallenge>,
    confirmation: Option<UpdaterBridgeAbortWorkerConfirmation>,
    approval: Option<OriginalBridgeAbortCleanupApproval>,
    bind_attempted: bool,
    execution: Option<BridgeAbortCleanupExecution>,
    first_error: Option<String>,
}
impl OriginalCleanup {
    pub(super) fn worker_confirmation_held(&self) -> bool {
        self.confirmation.is_some()
    }
}
impl FreshBridgeAdmission {
    fn progress_original_cleanup(&mut self) -> Result<()> {
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
        if self
            .abort
            .cleanup
            .as_ref()
            .is_some_and(|s| s.bind_attempted)
        {
            self.drive_original_abort_cleanup()?;
            return Ok(());
        }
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
                        approval: None,
                        bind_attempted: false,
                        execution: None,
                        first_error: None,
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
            let approved = OriginalBridgeAbortCleanupApproval {
                input: self.original.bootstrap().clone(),
                creation: self.original.original_creation().evidence().clone(),
                challenge: challenge.clone(),
                confirmation: *confirmation.clone(),
            };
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
            if state.approval.is_none() && !state.bind_attempted {
                state.approval = Some(approved);
            }
            // WorkerConfirmed below remains worker-only. This separately scoped
            // SQL driver retains uncertainty and all physical resources.
            let _ = self.drive_original_abort_cleanup();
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

    pub(in crate::bootstrap) fn drive_original_abort_cleanup(&mut self) -> Result<()> {
        if self.retirement.is_some() || self.writer_retired {
            return Ok(());
        }
        let result = self.drive_original_abort_cleanup_inner();
        if let Err(error) = &result {
            if let Some(s) = self.abort.cleanup.as_mut() {
                if s.first_error.is_none() {
                    s.first_error = Some(error.chars().take(1000).collect());
                }
            }
        }
        result
    }
    fn drive_original_abort_cleanup_inner(&mut self) -> Result<()> {
        let Some(s) = self
            .abort
            .cleanup
            .as_mut()
            .filter(|s| s.confirmation.is_some())
        else {
            return Ok(());
        };
        let Some(c) = s.challenge.as_ref() else {
            return Err("Original cleanup challenge missing".into());
        };
        if matches!(c.subject, UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {}) {
            // No journal/owner to finalize. Never invent current owner metadata.
            return Ok(());
        }
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
        let j = self
            .journal
            .as_mut()
            .ok_or("Original cleanup journal missing")?;
        if s.execution.is_none() {
            need(
                !s.bind_attempted,
                "Original cleanup binding unconfirmed; no replacement",
            )?;
            s.bind_attempted = true;
            let verified = s
                .approval
                .take()
                .ok_or("Original cleanup peer approval missing")?;
            let intent = self
                .abort
                .intent
                .as_mut()
                .ok_or("Original cleanup intent missing")?;
            s.execution = Some(
                j.authorize_original_bridge_abort_cleanup(intent, verified)
                    .map_err(|e| e.to_string())?,
            );
        }
        let e = s.execution.as_mut().unwrap();
        if e.step_issued() || e.completed() {
            j.observe_original_bridge_abort_cleanup(e)
                .map_err(|e| e.to_string())?;
        } else {
            j.issue_original_bridge_abort_cleanup_step(e)
                .map_err(|e| e.to_string())?;
        }
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)
    }
    pub(in crate::bootstrap::bridge::sql_admission) fn abort_cleanup_diagnostics(
        &self,
    ) -> Option<serde_json::Value> {
        self.abort.cleanup.as_ref().map(|s| {
            serde_json::json!({"challengeHeld":s.challenge.is_some(),
            "workerConfirmed":s.confirmation.is_some(),"bindAttempted":s.bind_attempted,
            "execution":s.execution.as_ref().map(|e|e.diagnostics()),"firstError":s.first_error,
            "physicalResourcesRetained":true})
        })
    }
}

impl FreshBridgeAdmission {
    pub(in crate::bootstrap::bridge::sql_admission) fn original_closing_subject(
        &mut self,
    ) -> Result<Option<KeeperBridgeClosingSubject>> {
        let Some(state) = self
            .abort
            .cleanup
            .as_mut()
            .filter(|s| s.confirmation.is_some())
        else {
            return Ok(None);
        };
        let challenge = state
            .challenge
            .as_ref()
            .ok_or("Original closing challenge missing")?;
        if !self.sql_attempted {
            need(
                matches!(
                    challenge.subject,
                    UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {}
                ) && self.journal.is_none()
                    && self.owner.is_none()
                    && self.migration.is_none()
                    && self.open_failure.is_none()
                    && self.commit.is_none()
                    && self.admission_attempt.is_none()
                    && self.existing.is_none()
                    && self.action.is_none()
                    && self.handoff.is_none()
                    && state.execution.is_none()
                    && !state.bind_attempted,
                "No-SQL closing cannot hide an original issued owner/effect",
            )?;
            return Ok(Some(KeeperBridgeClosingSubject::NoSqlAttempt {
                worker_confirmation_sha256: updater_bridge_abort_cleanup_sha256(
                    state.confirmation.as_ref().unwrap(),
                )?,
            }));
        }
        let Some(execution) = state.execution.as_mut().filter(|e| e.completed()) else {
            return Ok(None);
        };
        need(
            self.open_failure.is_none()
                && self.existing.is_none()
                && self.owner.is_some()
                && self.commit.is_some(),
            "Original closing SQL owner/admission changed",
        )?;
        if let Some(action) = &self.action {
            action.require_abort_before_source()?;
        }
        let subject = self
            .journal
            .as_mut()
            .ok_or("Original closing journal missing")?
            .original_bridge_abort_closing_subject(execution)
            .map_err(|e| e.to_string())?;
        Ok(Some(subject))
    }
    pub(in crate::bootstrap::bridge::sql_admission) fn take_original_cleanup_execution(
        &mut self,
    ) -> Option<BridgeAbortCleanupExecution> {
        self.abort.cleanup.as_mut()?.execution.take()
    }
    pub(in crate::bootstrap::bridge::sql_admission) fn take_original_abort_intent(
        &mut self,
    ) -> Option<crate::journal::BridgeAbortIntentExecution> {
        self.abort.intent.take()
    }
}

impl FreshBridgeAdmission {
    pub(in crate::bootstrap::bridge::sql_admission) fn original_retirement_components_present(
        &self,
    ) -> bool {
        self.abort.intent.is_some()
            && self
                .abort
                .cleanup
                .as_ref()
                .is_some_and(|s| s.execution.is_some())
    }
}
