//! First challenge/confirmation retained before reply. No native grant here.
use super::*;
#[cfg(test)]
pub(crate) struct Producer {
    challenge_id: String,
    closing_id: String,
    challenge: Option<UpdaterBridgeOpeningCleanupV2Challenge>,
    confirmation: Option<UpdaterBridgeOpeningCleanupV2Confirmation>,
}
#[cfg(test)]
impl Default for Producer {
    fn default() -> Self {
        Self {
            challenge_id: uuid::Uuid::new_v4().to_string(),
            closing_id: uuid::Uuid::new_v4().to_string(),
            challenge: None,
            confirmation: None,
        }
    }
}
#[cfg(test)]
impl Producer {
    pub(crate) fn challenge(&self) -> Option<&UpdaterBridgeOpeningCleanupV2Challenge> {
        self.challenge.as_ref()
    }
    pub(crate) fn confirmation(&self) -> Option<&UpdaterBridgeOpeningCleanupV2Confirmation> {
        self.confirmation.as_ref()
    }
    pub(crate) fn prepare(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        abort: &UpdaterBridgeAbortBinding,
        opening: KeeperBridgeOpeningReceiptV2,
    ) -> Result<()> {
        let q = UpdaterBridgeOpeningCleanupV2Challenge {
            challenge_id: self.challenge_id.clone(),
            closing_id: self.closing_id.clone(),
            abort: abort.clone(),
            creation_sha256: keeper_bridge_reentry_creation_sha256(c)?,
            updater: c.creation.process.clone(),
            updater_journal_schema: e.original.updater_journal_schema,
            opening,
        };
        validate_opening_cleanup_challenge(e, c, abort, &q)?;
        need(
            self.challenge.as_ref().is_none_or(|first| first == &q),
            "Original opening challenge changed; retain first report",
        )?;
        self.challenge = Some(q);
        Ok(())
    }
    pub(crate) fn receive(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        abort: &UpdaterBridgeAbortBinding,
        q: &UpdaterBridgeOpeningCleanupV2Request,
    ) -> Result<UpdaterBridgeOpeningCleanupV2Response> {
        need(
            q.bridge_opening_cleanup_v2_version == UPDATER_BRIDGE_OPENING_CLEANUP_V2_CONTRACT
                && uuid(&q.request_id)
                && q.abort == *abort
                && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(c)?
                && q.token_sha256 == e.original.token_sha256,
            "Opening cleanup request changed version/creator/abort/token",
        )?;
        if let Some(challenge) = &self.challenge {
            validate_opening_cleanup_challenge(e, c, abort, challenge)?;
        }
        match &q.command {
            UpdaterBridgeOpeningCleanupV2Command::Prepare {} => {
                need(
                    self.challenge.is_some(),
                    "Original opening proof unavailable",
                )?;
            }
            UpdaterBridgeOpeningCleanupV2Command::Observe { challenge_sha256 } => {
                if let Some(expected) = challenge_sha256 {
                    need(
                        self.challenge.as_ref().is_some_and(|c| {
                            updater_bridge_opening_cleanup_v2_sha256(c).as_ref() == Ok(expected)
                        }),
                        "Opening observation changed challenge digest",
                    )?;
                }
            }
            UpdaterBridgeOpeningCleanupV2Command::Confirm { confirmation } => {
                let challenge = self
                    .challenge
                    .as_ref()
                    .ok_or("Original opening challenge missing")?;
                validate_opening_cleanup_confirmation(e, challenge, confirmation)?;
                need(
                    self.confirmation
                        .as_ref()
                        .is_none_or(|first| first == confirmation.as_ref()),
                    "Original worker confirmation changed; preserve first",
                )?;
                self.confirmation = Some(*confirmation.clone()); // BEFORE reply/await.
            }
        }
        Ok(UpdaterBridgeOpeningCleanupV2Response {
            bridge_opening_cleanup_v2_version: UPDATER_BRIDGE_OPENING_CLEANUP_V2_CONTRACT,
            request_id: Some(q.request_id.clone()),
            result: UpdaterBridgeOpeningCleanupV2Result::Status {
                challenge: self.challenge.clone().map(Box::new),
                confirmation: self.confirmation.clone().map(Box::new),
            },
        })
    }
}
pub(crate) struct Client {
    creation: KeeperBridgeReentryCreationEvidence,
    binding: UpdaterBridgeOpeningCleanupV2Request,
    challenge: Option<UpdaterBridgeOpeningCleanupV2Challenge>,
    confirmation: Option<UpdaterBridgeOpeningCleanupV2Confirmation>,
    acknowledged: bool,
}
impl Client {
    pub(crate) fn creation(&self) -> &KeeperBridgeReentryCreationEvidence {
        &self.creation
    }
    pub(crate) fn new(
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        abort: &UpdaterBridgeAbortBinding,
    ) -> Result<Self> {
        super::super::super::abort::validate_binding(
            &e.original,
            &c.creation.envelope_sha256,
            abort,
        )?;
        Ok(Self {
            creation: c.clone(),
            binding: UpdaterBridgeOpeningCleanupV2Request {
                bridge_opening_cleanup_v2_version: UPDATER_BRIDGE_OPENING_CLEANUP_V2_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                abort: abort.clone(),
                creation_sha256: keeper_bridge_reentry_creation_sha256(c)?,
                token_sha256: e.original.token_sha256.clone(),
                command: UpdaterBridgeOpeningCleanupV2Command::Prepare {},
            },
            challenge: None,
            confirmation: None,
            acknowledged: false,
        })
    }
    pub(crate) fn challenge(&self) -> Option<&UpdaterBridgeOpeningCleanupV2Challenge> {
        self.challenge.as_ref()
    }
    pub(crate) fn confirmation(&self) -> Option<&UpdaterBridgeOpeningCleanupV2Confirmation> {
        self.confirmation.as_ref()
    }
    pub(crate) fn confirmation_issued(&self) -> bool {
        self.confirmation.is_some()
    }
    pub(crate) fn observe(&self) -> Result<UpdaterBridgeOpeningCleanupV2Request> {
        let mut q = self.binding.clone();
        q.request_id = uuid::Uuid::new_v4().to_string();
        q.command = UpdaterBridgeOpeningCleanupV2Command::Observe {
            challenge_sha256: self
                .challenge
                .as_ref()
                .map(updater_bridge_opening_cleanup_v2_sha256)
                .transpose()?,
        };
        Ok(q)
    }
    pub(crate) fn prepare(&self) -> UpdaterBridgeOpeningCleanupV2Request {
        self.binding.clone()
    }
    pub(crate) fn confirm(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        w: UpdaterBridgeOpeningCleanupV2Confirmation,
    ) -> Result<UpdaterBridgeOpeningCleanupV2Request> {
        need(
            self.confirmation.is_none(),
            "Worker confirmation already issued; observe SAME attempt",
        )?;
        validate_opening_cleanup_confirmation(
            e,
            self.challenge.as_ref().ok_or("Opening challenge missing")?,
            &w,
        )?;
        self.confirmation = Some(w.clone()); // BEFORE first IPC await.
        let mut q = self.binding.clone();
        q.request_id = uuid::Uuid::new_v4().to_string();
        q.command = UpdaterBridgeOpeningCleanupV2Command::Confirm {
            confirmation: Box::new(w),
        };
        Ok(q)
    }
    pub(crate) fn accept(
        &mut self,
        e: &UpdaterBridgeReentryBootstrap,
        c: &KeeperBridgeReentryCreationEvidence,
        q: &UpdaterBridgeOpeningCleanupV2Request,
        r: UpdaterBridgeOpeningCleanupV2Response,
    ) -> Result<()> {
        need(
            q.bridge_opening_cleanup_v2_version == self.binding.bridge_opening_cleanup_v2_version
                && q.abort == self.binding.abort
                && q.creation_sha256 == self.binding.creation_sha256
                && q.token_sha256 == self.binding.token_sha256
                && uuid(&q.request_id)
                && r.bridge_opening_cleanup_v2_version
                    == UPDATER_BRIDGE_OPENING_CLEANUP_V2_CONTRACT
                && r.request_id.as_ref() == Some(&q.request_id),
            "Opening reply changed correlation/version/original scope",
        )?;
        let command = match &q.command {
            UpdaterBridgeOpeningCleanupV2Command::Prepare {} => q == &self.binding,
            UpdaterBridgeOpeningCleanupV2Command::Observe { challenge_sha256 } => {
                *challenge_sha256
                    == self
                        .challenge
                        .as_ref()
                        .map(updater_bridge_opening_cleanup_v2_sha256)
                        .transpose()?
            }
            UpdaterBridgeOpeningCleanupV2Command::Confirm { confirmation } => {
                self.confirmation.as_ref() == Some(confirmation.as_ref())
            }
        };
        need(command, "Opening reply is not for this SAME issued request")?;
        let UpdaterBridgeOpeningCleanupV2Result::Status {
            challenge: Some(challenge),
            confirmation,
        } = r.result
        else {
            return Err("Original opening cleanup unconfirmed; retain SAME resources".into());
        };
        validate_opening_cleanup_challenge(e, c, &q.abort, &challenge)?;
        need(
            self.challenge
                .as_ref()
                .is_none_or(|first| first == challenge.as_ref()),
            "Opening reply changed first challenge",
        )?;
        if let Some(w) = confirmation.as_ref() {
            validate_opening_cleanup_confirmation(e, &challenge, w)?;
            need(
                self.confirmation.as_ref() == Some(w.as_ref()),
                "Outside-issued worker confirmation cannot be adopted",
            )?;
        } else {
            need(
                self.confirmation.is_none(),
                "Original confirmation delivery unknown; observe SAME attempt",
            )?;
        }
        self.challenge = Some(*challenge);
        self.acknowledged = confirmation.is_some();
        Ok(())
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"challenge":self.challenge,"confirmationIssued":self.confirmation.is_some(),"confirmationAcknowledged":self.acknowledged})
    }
}
