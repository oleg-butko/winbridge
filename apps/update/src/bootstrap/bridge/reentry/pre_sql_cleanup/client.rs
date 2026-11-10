//! One retained client. This data FSM never creates physical/native authority.
use super::*;
enum Phase {
    Preparing,
    Prepared(Box<UpdaterBridgePreSqlCleanupV2Challenge>),
    ConfirmationIssued {
        challenge: Box<UpdaterBridgePreSqlCleanupV2Challenge>,
        confirmation: Box<UpdaterBridgePreSqlCleanupV2Confirmation>,
        acknowledged: bool,
    },
}
pub(crate) struct Client {
    input: UpdaterBridgeReentryBootstrap,
    creation: KeeperBridgeReentryCreationEvidence,
    binding: UpdaterBridgePreSqlCleanupV2Request,
    pending: Option<UpdaterBridgePreSqlCleanupV2Request>,
    phase: Phase,
}
impl Client {
    pub(crate) fn new(
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        abort: &UpdaterBridgeAbortBinding,
    ) -> Result<Self> {
        require_created_context(e, c, abort)?;
        Ok(Self {
            input: e.clone(),
            creation: c.clone(),
            pending: None,
            phase: Phase::Preparing,
            binding: UpdaterBridgePreSqlCleanupV2Request {
                bridge_pre_sql_cleanup_v2_version: UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                abort: abort.clone(),
                creation_sha256: keeper_bridge_reentry_creation_sha256(c)?,
                token_sha256: e.original.token_sha256.clone(),
                command: UpdaterBridgePreSqlCleanupV2Command::Prepare {},
            },
        })
    }
    pub(crate) fn creation(&self) -> &KeeperBridgeReentryCreationEvidence {
        &self.creation
    }
    pub(crate) fn challenge(&self) -> Option<&UpdaterBridgePreSqlCleanupV2Challenge> {
        match &self.phase {
            Phase::Preparing => None,
            Phase::Prepared(q) | Phase::ConfirmationIssued { challenge: q, .. } => Some(q),
        }
    }
    pub(crate) fn confirmation(&self) -> Option<&UpdaterBridgePreSqlCleanupV2Confirmation> {
        match &self.phase {
            Phase::ConfirmationIssued { confirmation, .. } => Some(confirmation),
            _ => None,
        }
    }
    pub(crate) fn confirmation_issued(&self) -> bool {
        matches!(self.phase, Phase::ConfirmationIssued { .. })
    }
    pub(crate) fn prepare(&mut self) -> Result<UpdaterBridgePreSqlCleanupV2Request> {
        need(
            matches!(self.phase, Phase::Preparing) && self.pending.is_none(),
            "Pre-SQL Prepare already issued; Observe SAME attempt",
        )?;
        let q = self.binding.clone();
        self.pending = Some(q.clone());
        Ok(q)
    }
    pub(crate) fn observe(&mut self) -> Result<UpdaterBridgePreSqlCleanupV2Request> {
        let mut q = self.binding.clone();
        q.request_id = uuid::Uuid::new_v4().to_string();
        q.command = UpdaterBridgePreSqlCleanupV2Command::Observe {
            challenge_sha256: self
                .challenge()
                .map(updater_bridge_pre_sql_cleanup_v2_sha256)
                .transpose()?,
        };
        self.pending = Some(q.clone());
        Ok(q)
    }
    pub(crate) fn confirm(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        w: UpdaterBridgePreSqlCleanupV2Confirmation,
    ) -> Result<UpdaterBridgePreSqlCleanupV2Request> {
        need(
            e == &self.input && self.pending.is_none(),
            "Pre-SQL context changed or previous reply unresolved; Observe SAME attempt",
        )?;
        let Phase::Prepared(challenge) = &self.phase else {
            return Err(
                "Pre-SQL confirmation already issued or challenge unknown; Observe SAME attempt"
                    .into(),
            );
        };
        validate_pre_sql_cleanup_confirmation(e, challenge, &w)?;
        let challenge = challenge.clone();
        let mut q = self.binding.clone();
        q.request_id = uuid::Uuid::new_v4().to_string();
        q.command = UpdaterBridgePreSqlCleanupV2Command::Confirm {
            confirmation: Box::new(w.clone()),
        };
        self.phase = Phase::ConfirmationIssued {
            challenge,
            confirmation: Box::new(w),
            acknowledged: false,
        };
        self.pending = Some(q.clone());
        Ok(q) // BEFORE actual IPC await.
    }
    pub(crate) fn accept(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        q: &UpdaterBridgePreSqlCleanupV2Request,
        r: UpdaterBridgePreSqlCleanupV2Response,
    ) -> Result<()> {
        need(
            e == &self.input
                && c == &self.creation
                && self.pending.as_ref() == Some(q)
                && q.bridge_pre_sql_cleanup_v2_version
                    == UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT
                && r.bridge_pre_sql_cleanup_v2_version
                    == UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT
                && r.request_id.as_ref() == Some(&q.request_id),
            "Pre-SQL ACK is not for SAME pending request/context/version",
        )?;
        let UpdaterBridgePreSqlCleanupV2Result::Status {
            challenge: Some(challenge),
            confirmation,
        } = r.result
        else {
            return Err("Pre-SQL reply unconfirmed; Observe SAME attempt".into());
        };
        validate_pre_sql_cleanup_challenge(e, c, &self.binding.abort, &challenge)?;
        need(
            self.challenge()
                .is_none_or(|first| first == challenge.as_ref()),
            "Pre-SQL ACK changed first challenge",
        )?;
        let next = if let Phase::ConfirmationIssued {
            confirmation: known,
            ..
        } = &self.phase
        {
            need(
                confirmation.as_deref() == Some(known.as_ref()),
                "Pre-SQL confirmation delivery unresolved or changed; Observe SAME attempt",
            )?;
            validate_pre_sql_cleanup_confirmation(e, &challenge, known)?;
            Phase::ConfirmationIssued {
                challenge,
                confirmation: known.clone(),
                acknowledged: true,
            }
        } else {
            need(
                confirmation.is_none(),
                "Outside-issued pre-SQL confirmation cannot be adopted",
            )?;
            Phase::Prepared(challenge)
        };
        self.phase = next;
        self.pending = None;
        Ok(())
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        let (phase, ack) = match &self.phase {
            Phase::Preparing => ("preparing", false),
            Phase::Prepared(_) => ("prepared", false),
            Phase::ConfirmationIssued { acknowledged, .. } => {
                ("confirmation_issued", *acknowledged)
            }
        };
        serde_json::json!({"phase":phase,"challenge":self.challenge(),"confirmationIssued":self.confirmation_issued(),"confirmationAcknowledged":ack,
            "pendingRequestId":self.pending.as_ref().map(|q|&q.request_id)})
    }
}
