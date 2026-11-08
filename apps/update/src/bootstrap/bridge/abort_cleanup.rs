//! Frozen consistency only. Actual original pins/peer/actor mint permissions.
use super::*;

pub fn validate_bridge_abort_cleanup_challenge(
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    abort: &UpdaterBridgeAbortBinding,
    c: &UpdaterBridgeAbortCleanupChallenge,
) -> Result<()> {
    super::abort::validate_binding(e, &creation.envelope_sha256, abort)?;
    need(
        uuid(&c.challenge_id)
            && c.challenge_id != abort.request_id
            && c.challenge_id != e.session_id
            && c.challenge_id != e.launch_id
            && c.abort == *abort
            && c.updater == creation.process,
        "Cleanup challenge changed original abort/input/created process/correlation",
    )?;
    match &c.subject {
        UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {} => Ok(()),
        UpdaterBridgeAbortCleanupSubject::BeforeSource {
            update_id,
            owner_id,
            owner_epoch,
            updater_journal_schema,
            intent_sha256,
        } => {
            let epoch = e.keeper_owner_epoch.checked_add(
                if e.original_journal_schema == e.updater_journal_schema {
                    1
                } else {
                    2
                },
            );
            need(
                uuid(update_id)
                    && update_id != &e.keeper.update_id
                    && uuid(owner_id)
                    && owner_id != &e.keeper_owner_id
                    && Some(*owner_epoch) == epoch
                    && *owner_epoch <= MAX
                    && *updater_journal_schema == e.updater_journal_schema
                    && hash(intent_sha256, 64),
                "Cleanup challenge changed actual admission owner/schema/root/intent",
            )
        }
    }
}
pub fn validate_bridge_abort_worker_confirmation(
    e: &UpdaterBridgeBootstrap,
    c: &UpdaterBridgeAbortCleanupChallenge,
    w: &UpdaterBridgeAbortWorkerConfirmation,
) -> Result<()> {
    need(
        w.challenge_sha256 == updater_bridge_abort_cleanup_sha256(c)?
            && uuid(&w.observation_id)
            && w.observation_id != c.challenge_id
            && w.observed_at_ms >= e.prepared_at_ms
            && w.observed_at_ms <= MAX,
        "Worker confirmation changed original cleanup challenge/nonce/time",
    )?;
    let Some(r) = &w.lease else {
        return Ok(());
    };
    let UpdaterBridgeAbortCleanupSubject::BeforeSource {
        update_id,
        owner_id,
        owner_epoch,
        ..
    } = &c.subject
    else {
        return Err("No-SQL actor cannot claim a worker lease release".into());
    };
    let b = &r.before;
    let s = &b.spec;
    let q = &r.command;
    need(
        b.phase == WorkerUpdatePhase::SourcePending
            && b.revision == 0
            && s.update_id == *update_id
            && s.updater_owner_id == *owner_id
            && s.updater_epoch == *owner_epoch
            && s.instance_id == e.worker.context.instance_id
            && s.journal_incarnation == e.worker.context.journal_incarnation
            && s.worker_generation == e.worker.generation
            && s.baseline_manifest_sha256 == e.request.expected.baseline_manifest_sha256
            && s.target_manifest_sha256 == e.request.source.manifest_sha256
            && !s.source_directory.is_empty()
            && s.source_directory.len() <= 4096
            && s.projects.len() <= 128
            && s.projects
                .iter()
                .all(|p| winbridge_core::config::valid_id(p))
            && s.projects.windows(2).all(|p| p[0] < p[1])
            && b.accepted_at_ms >= e.prepared_at_ms
            && b.accepted_at_ms <= b.updated_at_ms
            && b.updated_at_ms <= r.released_at_ms
            && r.released_at_ms <= w.observed_at_ms
            && q.command_id == format!("abort-release-{}", update_id)
            && q.expected_revision == b.revision
            && q.action == WorkerUpdateAction::Release
            && q.source_manifest_sha256.is_none()
            && q.reason == BRIDGE_ABORT_RELEASE_REASON
            && r.released_reason == q.reason
            && r.released_revision == b.revision + 1,
        "Worker confirmation is not this original before-source lease/CAS release",
    )?;
    let after = WorkerUpdateLease {
        phase: WorkerUpdatePhase::Released,
        revision: r.released_revision,
        updated_at_ms: r.released_at_ms,
        reason: r.released_reason.clone(),
        ..b.clone()
    };
    need(
        r.receipt_sha256 == updater_bridge_abort_cleanup_sha256(&after)?,
        "Worker release receipt digest changed",
    )
}

#[derive(Default)]
pub(super) struct CleanupClient {
    issued: bool,
    challenge: Option<UpdaterBridgeAbortCleanupChallenge>,
    confirmation: Option<UpdaterBridgeAbortWorkerConfirmation>,
    confirmed: bool,
}
impl CleanupClient {
    pub(super) fn prepare(&mut self) -> Result<UpdaterBridgeAbortCommand> {
        need(
            !self.issued,
            "Original cleanup preparation already issued; observe without reissue",
        )?;
        self.issued = true;
        Ok(UpdaterBridgeAbortCommand::PrepareCleanup {})
    }
    pub(super) fn observe(&self) -> Result<UpdaterBridgeAbortCommand> {
        need(self.issued, "No original cleanup preparation to observe")?;
        Ok(UpdaterBridgeAbortCommand::ObserveCleanup {})
    }
    pub(super) fn challenge(&self) -> Option<&UpdaterBridgeAbortCleanupChallenge> {
        self.challenge.as_ref()
    }
    pub(super) fn confirm(
        &mut self,
        e: &UpdaterBridgeBootstrap,
        w: UpdaterBridgeAbortWorkerConfirmation,
    ) -> Result<UpdaterBridgeAbortCommand> {
        validate_bridge_abort_worker_confirmation(
            e,
            self.challenge
                .as_ref()
                .ok_or("Original cleanup challenge missing")?,
            &w,
        )?;
        need(
            self.confirmation.is_none(),
            "Original worker confirmation already issued; observe without reissue",
        )?;
        self.confirmation = Some(w.clone());
        Ok(UpdaterBridgeAbortCommand::ConfirmWorker {
            confirmation: Box::new(w),
        })
    }
    pub(super) fn accept(
        &mut self,
        e: &UpdaterBridgeBootstrap,
        creation: &KeeperCreationEvidence,
        abort: &UpdaterBridgeAbortBinding,
        r: UpdaterBridgeAbortResponse,
    ) -> Result<()> {
        need(
            self.issued
                && r.bridge_abort_version == UPDATER_BRIDGE_ABORT_CONTRACT
                && r.request_id.as_ref() == Some(&abort.request_id),
            "Unissued/foreign cleanup response",
        )?;
        match r.result {
            UpdaterBridgeAbortResult::Pending { binding } => need(
                binding == *abort && self.challenge.is_none(),
                "Original cleanup regressed or changed",
            ),
            UpdaterBridgeAbortResult::CleanupPrepared { challenge } => {
                validate_bridge_abort_cleanup_challenge(e, creation, abort, &challenge)?;
                need(
                    !self.confirmed
                        && self
                            .challenge
                            .as_ref()
                            .is_none_or(|c| c == challenge.as_ref()),
                    "Original cleanup challenge changed/regressed",
                )?;
                self.challenge = Some(*challenge);
                Ok(())
            }
            UpdaterBridgeAbortResult::WorkerConfirmed { confirmation } => {
                need(
                    self.confirmation.as_ref() == Some(confirmation.as_ref()),
                    "Unissued/foreign worker confirmation",
                )?;
                validate_bridge_abort_worker_confirmation(
                    e,
                    self.challenge
                        .as_ref()
                        .ok_or("Original challenge missing")?,
                    &confirmation,
                )?;
                self.confirmed = true;
                Ok(())
            }
            UpdaterBridgeAbortResult::Rejected { message } => {
                Err(message.chars().take(1000).collect())
            }
        }
    }
    pub(super) fn observation(&self) -> Option<UpdaterBridgeAbortResult> {
        if self.confirmed {
            return self.confirmation.clone().map(|confirmation| {
                UpdaterBridgeAbortResult::WorkerConfirmed {
                    confirmation: Box::new(confirmation),
                }
            });
        }
        self.challenge
            .clone()
            .map(|challenge| UpdaterBridgeAbortResult::CleanupPrepared {
                challenge: Box::new(challenge),
            })
    }
}

impl CleanupClient {
    pub(super) fn confirmation_issued(&self) -> bool {
        self.confirmation.is_some()
    }
}

impl CleanupClient {
    #[cfg(windows)]
    pub(super) fn sent_worker_confirmation(&self) -> Option<&UpdaterBridgeAbortWorkerConfirmation> {
        self.confirmation.as_ref()
    }
}
