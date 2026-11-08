//! Correlation memory only. Actual keeper and child handles remain in the driver.
use super::*;

pub(super) struct Exchange {
    pub(super) input: UpdaterBridgeReentryBootstrap,
    pub(super) ticket: KeeperBridgeReentryTicket,
    owner: KeeperBridgeCurrentOwner,
    sha: String,
    pub(super) attempted: bool,
    pub(super) status: Option<KeeperBridgeReentryStatus>,
}
impl Exchange {
    pub(super) fn new(
        input: UpdaterBridgeReentryBootstrap,
        ticket: KeeperBridgeReentryTicket,
        owner: KeeperBridgeCurrentOwner,
    ) -> Result<Self> {
        validate_bridge_reentry_bootstrap(&input)?;
        let b = &input.original;
        let t = &ticket.launch;
        crate::supervisor::keeper_launch::validate_bridge_ticket(t, &b.keeper)?;
        need(
            ticket.previous == input.previous
                && ticket.previous_report_sha256 == input.previous_report_sha256
                && t.session_id == b.session_id
                && t.launch_id == b.launch_id
                && t.image == b.image
                && t.config == b.updater_config
                && t.excluded_job == b.excluded_job
                && t.predecessor == b.predecessor
                && t.prepared_at_ms == b.prepared_at_ms
                && t.startup_deadline_at_ms == b.startup_deadline_at_ms
                && crate::sha256(t.token.as_bytes()) == b.token_sha256,
            "V2 exchange changed its original input/ticket/closing/budget",
        )?;
        let bytes = serde_json::to_vec(&input).map_err(|e| e.to_string())?;
        need(
            t.envelope.sha256 == crate::sha256(&bytes) && t.envelope.bytes == bytes.len() as u64,
            "V2 ticket envelope differs from the bound wrapper bytes",
        )?;
        current_owner(b, &owner, &b.worker.process)?;
        let sha = keeper_bridge_reentry_ticket_sha256(&ticket)?;
        Ok(Self {
            input,
            ticket,
            owner,
            sha,
            attempted: false,
            status: None,
        })
    }
    fn request(&self, command: KeeperBridgeReentryCommand) -> KeeperBridgeReentryRequest {
        KeeperBridgeReentryRequest {
            keeper_bridge_reentry_version: KEEPER_BRIDGE_REENTRY_CONTRACT,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: self.input.original.keeper.clone(),
            command,
        }
    }
    pub(super) fn start(&mut self, at: u64) -> Result<KeeperBridgeReentryRequest> {
        let t = &self.ticket.launch;
        need(
            !self.attempted && at >= t.prepared_at_ms && at < t.startup_deadline_at_ms,
            "V2 Start already attempted or original startup expired; observe SAME attempt",
        )?;
        self.attempted = true;
        Ok(self.request(KeeperBridgeReentryCommand::Start {
            ticket: Box::new(self.ticket.clone()),
        }))
    }
    pub(super) fn observe(&self) -> Result<KeeperBridgeReentryRequest> {
        need(
            self.attempted,
            "V2 Observe cannot create an unissued attempt",
        )?;
        Ok(self.request(KeeperBridgeReentryCommand::Observe {
            launch_id: self.ticket.launch.launch_id.clone(),
            ticket_sha256: self.sha.clone(),
        }))
    }
    pub(super) fn accept(
        &mut self,
        q: &KeeperBridgeReentryRequest,
        r: KeeperBridgeReentryResponse,
        check: impl FnOnce(&SupervisorProcess) -> Result<()>,
    ) -> Result<KeeperBridgeReentryStatus> {
        let b = &self.input.original;
        need(
            self.attempted
                && q.keeper_bridge_reentry_version == KEEPER_BRIDGE_REENTRY_CONTRACT
                && q.binding == b.keeper
                && uuid(&q.request_id)
                && r.keeper_bridge_reentry_version == KEEPER_BRIDGE_REENTRY_CONTRACT
                && r.request_id.as_ref() == Some(&q.request_id),
            "V2 response changed version/keeper/correlation",
        )?;
        let correct = match &q.command {
            KeeperBridgeReentryCommand::Start { ticket } => ticket.as_ref() == &self.ticket,
            KeeperBridgeReentryCommand::Observe {
                launch_id,
                ticket_sha256,
            } => launch_id == &b.launch_id && ticket_sha256 == &self.sha,
        };
        need(
            correct,
            "V2 response does not belong to the retained original request",
        )?;
        let KeeperBridgeReentryResult::Status { status } = r.result else {
            return Err(
                "Original keeper refused V2 launch; retain SAME attempt, no V1 fallback".into(),
            );
        };
        let s = &status.launch;
        let has_process = matches!(
            s.phase,
            KeeperLaunchPhase::Created | KeeperLaunchPhase::Exited
        );
        need(
            status.previous == self.ticket.previous
                && status.previous_report_sha256 == self.ticket.previous_report_sha256
                && status.current_owner == self.owner
                && s.launch_id == b.launch_id
                && s.ticket_sha256 == self.sha
                && s.expires_at_ms == b.startup_deadline_at_ms
                && s.phase != KeeperLaunchPhase::ReadyConfirmed
                && s.process.is_some() == has_process
                && s.reason.as_ref().is_none_or(|s| text(s, 4096))
                && (s.phase != KeeperLaunchPhase::Created || s.reason.is_none()),
            "V2 status changed ticket/lineage/budget/phase; Ready is a separate operation",
        )?;
        if let Some(p) = &s.process {
            need(
                process(p)
                    && p != &b.worker.process
                    && p != &b.keeper.coordinator
                    && p.host_id == b.worker.process.host_id
                    && p.session_id == b.worker.process.session_id,
                "V2 status reports a foreign child",
            )?;
            current_owner(b, &status.current_owner, p)?;
        }
        if let Some(old) = &self.status {
            let monotonic = match old.launch.phase {
                KeeperLaunchPhase::Preparing => true,
                KeeperLaunchPhase::Created => {
                    matches!(
                        s.phase,
                        KeeperLaunchPhase::Created | KeeperLaunchPhase::Exited
                    ) && s.process == old.launch.process
                }
                _ => status.as_ref() == old,
            };
            need(
                monotonic,
                "V2 status regressed or replaced the retained child",
            )?;
        }
        // Remember the first valid data BEFORE fallible native handle checks.
        // A failed pin cannot allow a later Observe to substitute another PID.
        self.status = Some(*status.clone());
        if s.phase == KeeperLaunchPhase::Created {
            check(s.process.as_ref().unwrap())?;
        }
        Ok(*status)
    }
}

#[cfg(test)]
mod tests;
