//! Retained data FSM only. Native caller separately proves original peer and no SQL.
use super::*;
enum Phase {
    Unprepared,
    Prepared(Box<UpdaterBridgePreSqlCleanupV2Challenge>),
    Confirmed {
        challenge: Box<UpdaterBridgePreSqlCleanupV2Challenge>,
        confirmation: Box<UpdaterBridgePreSqlCleanupV2Confirmation>,
    },
}
pub(crate) struct Producer {
    challenge_id: String,
    closing_id: String,
    phase: Phase,
}
impl Default for Producer {
    fn default() -> Self {
        Self {
            challenge_id: uuid::Uuid::new_v4().to_string(),
            closing_id: uuid::Uuid::new_v4().to_string(),
            phase: Phase::Unprepared,
        }
    }
}
impl Producer {
    pub(crate) fn challenge(&self) -> Option<&UpdaterBridgePreSqlCleanupV2Challenge> {
        match &self.phase {
            Phase::Unprepared => None,
            Phase::Prepared(q) | Phase::Confirmed { challenge: q, .. } => Some(q),
        }
    }
    pub(crate) fn confirmation(&self) -> Option<&UpdaterBridgePreSqlCleanupV2Confirmation> {
        match &self.phase {
            Phase::Confirmed { confirmation, .. } => Some(confirmation),
            _ => None,
        }
    }
    pub(crate) fn prepare(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        abort: &UpdaterBridgeAbortBinding,
    ) -> Result<()> {
        let old = &c.reentry.current_owner;
        let q = UpdaterBridgePreSqlCleanupV2Challenge {
            challenge_id: self.challenge_id.clone(),
            closing_id: self.closing_id.clone(),
            abort: abort.clone(),
            creation_sha256: keeper_bridge_reentry_creation_sha256(c)?,
            updater: c.creation.process.clone(),
            updater_journal_schema: e.original.updater_journal_schema,
            current_owner: KeeperBridgeOwnerStampV2 {
                owner_id: old.owner_id.clone(),
                owner_epoch: old.owner_epoch,
                journal_schema: old.journal_schema,
            },
        };
        validate_pre_sql_cleanup_challenge(e, c, abort, &q)?;
        if let Some(first) = self.challenge() {
            need(first == &q, "Pre-SQL preparation changed its first scope")?;
        } else {
            self.phase = Phase::Prepared(Box::new(q)); // BEFORE any caller ACK.
        }
        Ok(())
    }
    pub(crate) fn receive(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        abort: &UpdaterBridgeAbortBinding,
        q: &UpdaterBridgePreSqlCleanupV2Request,
    ) -> Result<UpdaterBridgePreSqlCleanupV2Response> {
        need(
            q.bridge_pre_sql_cleanup_v2_version == UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT
                && uuid(&q.request_id)
                && q.abort == *abort
                && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(c)?
                && q.token_sha256 == e.original.token_sha256,
            "Pre-SQL request changed original correlation/version/token",
        )?;
        let challenge = self
            .challenge()
            .ok_or("Original pre-SQL challenge not prepared")?;
        validate_pre_sql_cleanup_challenge(e, c, abort, challenge)?;
        match &q.command {
            UpdaterBridgePreSqlCleanupV2Command::Prepare {} => {}
            UpdaterBridgePreSqlCleanupV2Command::Observe { challenge_sha256 } => {
                need(
                    challenge_sha256.as_ref().is_none_or(|sha| {
                        updater_bridge_pre_sql_cleanup_v2_sha256(challenge).as_ref() == Ok(sha)
                    }),
                    "Pre-SQL observation changed challenge digest",
                )?;
            }
            UpdaterBridgePreSqlCleanupV2Command::Confirm { confirmation } => {
                validate_pre_sql_cleanup_confirmation(e, challenge, confirmation)?;
                need(
                    self.confirmation()
                        .is_none_or(|first| first == confirmation.as_ref()),
                    "Pre-SQL confirmation changed; preserve first",
                )?;
                let challenge = Box::new(challenge.clone());
                self.phase = Phase::Confirmed {
                    challenge,
                    confirmation: confirmation.clone(),
                }; // BEFORE ACK.
            }
        }
        Ok(UpdaterBridgePreSqlCleanupV2Response {
            bridge_pre_sql_cleanup_v2_version: UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT,
            request_id: Some(q.request_id.clone()),
            result: UpdaterBridgePreSqlCleanupV2Result::Status {
                challenge: self.challenge().cloned().map(Box::new),
                confirmation: self.confirmation().cloned().map(Box::new),
            },
        })
    }
    pub(crate) fn report(
        &self,
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
    ) -> Result<KeeperBridgeClosingV2Report> {
        let q = self
            .challenge()
            .ok_or("Original pre-SQL challenge missing")?;
        let w = self
            .confirmation()
            .ok_or("Original pre-SQL confirmation missing")?;
        super::report(e, c, q, w)
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        let phase = match &self.phase {
            Phase::Unprepared => "unprepared",
            Phase::Prepared(_) => "prepared",
            Phase::Confirmed { .. } => "confirmed",
        };
        serde_json::json!({"phase":phase,"challenge":self.challenge(),"workerConfirmed":self.confirmation().is_some(),"sqlAttempted":false})
    }
}
