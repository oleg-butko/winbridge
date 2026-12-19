//! Pure correlation/monotonicity. No original session or process permit here.
use super::*;
/// Both forward launch protocols carry the same validated bridge ticket.
/// Reentry also has a monotonic bound, which can only shorten the wait.
pub(super) fn start_reply_budget(
    ticket: &KeeperBridgeLaunchTicket,
    now: u64,
    monotonic_remaining: Option<std::time::Duration>,
) -> Result<std::time::Duration> {
    need(
        now >= ticket.prepared_at_ms && now < ticket.startup_deadline_at_ms,
        "Original bridge startup expired before dispatch",
    )?;
    let wall = std::time::Duration::from_millis(ticket.startup_deadline_at_ms - now);
    let budget = wall.min(monotonic_remaining.unwrap_or(wall));
    need(
        !budget.is_zero(),
        "Monotonic bridge startup expired before dispatch",
    )?;
    Ok(budget)
}

pub(super) struct Exchange {
    pub(super) binding: KeeperBinding,
    pub(super) ticket: KeeperBridgeLaunchTicket,
    sha: String,
    pub(super) start_attempted: bool,
    pub(super) confirm_attempted: bool,
    pub(super) status: Option<KeeperLaunchStatus>,
}
impl Exchange {
    pub(super) fn new(binding: KeeperBinding, ticket: KeeperBridgeLaunchTicket) -> Result<Self> {
        crate::supervisor::keeper_launch::validate_bridge_ticket(&ticket, &binding)?;
        let sha = crate::supervisor::keeper_launch::bridge_ticket_sha(&ticket)?;
        Ok(Self {
            binding,
            ticket,
            sha,
            start_attempted: false,
            confirm_attempted: false,
            status: None,
        })
    }
    fn request(&self, command: KeeperBridgeLaunchCommand) -> KeeperBridgeLaunchRequest {
        KeeperBridgeLaunchRequest {
            keeper_bridge_launch_version: KEEPER_BRIDGE_LAUNCH_CONTRACT,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: self.binding.clone(),
            command,
        }
    }
    pub(super) fn start(&mut self, at: u64) -> Result<KeeperBridgeLaunchRequest> {
        need(
            !self.start_attempted
                && at >= self.ticket.prepared_at_ms
                && at < self.ticket.startup_deadline_at_ms,
            "Forward Start already attempted or original startup deadline expired",
        )?;
        self.start_attempted = true;
        Ok(self.request(KeeperBridgeLaunchCommand::Start {
            ticket: Box::new(self.ticket.clone()),
        }))
    }
    pub(super) fn observe(&self) -> Result<KeeperBridgeLaunchRequest> {
        need(
            self.start_attempted,
            "Forward observation cannot create or reconstruct a Start",
        )?;
        Ok(self.request(KeeperBridgeLaunchCommand::Observe {
            launch_id: self.ticket.launch_id.clone(),
            ticket_sha256: self.sha.clone(),
        }))
    }
    pub(super) fn confirm(
        &mut self,
        p: &SupervisorProcess,
        at: u64,
    ) -> Result<KeeperBridgeLaunchRequest> {
        need(
            self.start_attempted
                && !self.confirm_attempted
                && at >= self.ticket.prepared_at_ms
                && at < self.ticket.startup_deadline_at_ms
                && self.status.as_ref().is_some_and(|s| {
                    s.phase == KeeperLaunchPhase::Created && s.process.as_ref() == Some(p)
                }),
            "Ready confirmation requires the same known Created process; never resend",
        )?;
        self.confirm_attempted = true;
        Ok(self.request(KeeperBridgeLaunchCommand::ConfirmReady {
            launch_id: self.ticket.launch_id.clone(),
            ticket_sha256: self.sha.clone(),
            process: p.clone(),
        }))
    }
    pub(super) fn accept(
        &mut self,
        q: &KeeperBridgeLaunchRequest,
        r: KeeperBridgeLaunchResponse,
        check: impl FnOnce(&SupervisorProcess) -> Result<()>,
    ) -> Result<KeeperLaunchStatus> {
        need(
            self.start_attempted
                && q.keeper_bridge_launch_version == KEEPER_BRIDGE_LAUNCH_CONTRACT
                && q.binding == self.binding
                && uuid(&q.request_id)
                && r.keeper_bridge_launch_version == KEEPER_BRIDGE_LAUNCH_CONTRACT
                && r.request_id.as_ref() == Some(&q.request_id),
            "Forward launch response changed version/original binding/correlation",
        )?;
        let correct = match &q.command {
            KeeperBridgeLaunchCommand::Start { ticket } => ticket.as_ref() == &self.ticket,
            KeeperBridgeLaunchCommand::Observe {
                launch_id,
                ticket_sha256,
            } => launch_id == &self.ticket.launch_id && ticket_sha256 == &self.sha,
            KeeperBridgeLaunchCommand::ConfirmReady {
                launch_id,
                ticket_sha256,
                process,
            } => {
                self.confirm_attempted
                    && launch_id == &self.ticket.launch_id
                    && ticket_sha256 == &self.sha
                    && self
                        .status
                        .as_ref()
                        .is_some_and(|s| s.process.as_ref() == Some(process))
            }
            _ => false,
        };
        need(
            correct,
            "Forward response is not to the original Start/Observe/confirmation",
        )?;
        let s = match r.result {
            KeeperBridgeLaunchResult::Status { status } => *status,
            KeeperBridgeLaunchResult::Rejected { message } => {
                return Err(format!("Original keeper refused bridge launch: {message}"))
            }
            _ => return Err("Forward launch status expected; no probe/admission fallback".into()),
        };
        let has_process = matches!(
            s.phase,
            KeeperLaunchPhase::Created
                | KeeperLaunchPhase::ReadyConfirmed
                | KeeperLaunchPhase::Exited
        );
        need(
            s.launch_id == self.ticket.launch_id
                && s.ticket_sha256 == self.sha
                && s.expires_at_ms == self.ticket.startup_deadline_at_ms
                && (s.phase != KeeperLaunchPhase::ReadyConfirmed || self.confirm_attempted)
                && s.process.is_some() == has_process
                && s.reason.as_ref().is_none_or(|s| text(s, 4096)),
            "Forward status changed original ticket/budget/phase/process",
        )?;
        if let Some(p) = &s.process {
            need(
                process(p)
                    && p != &self.binding.worker
                    && p != &self.binding.coordinator
                    && p.host_id == self.binding.worker.host_id
                    && p.session_id == self.binding.worker.session_id,
                "Forward status reports a foreign process",
            )?;
        }
        if let Some(old) = &self.status {
            let monotonic = match old.phase {
                KeeperLaunchPhase::Preparing => true,
                KeeperLaunchPhase::Created => {
                    matches!(
                        s.phase,
                        KeeperLaunchPhase::Created
                            | KeeperLaunchPhase::ReadyConfirmed
                            | KeeperLaunchPhase::Exited
                    ) && s.process == old.process
                }
                KeeperLaunchPhase::ReadyConfirmed => {
                    matches!(
                        s.phase,
                        KeeperLaunchPhase::ReadyConfirmed | KeeperLaunchPhase::Exited
                    ) && s.process == old.process
                }
                _ => s == *old,
            };
            need(
                monotonic,
                "Forward status rewrote the original outcome/process",
            )?;
        }
        if matches!(
            s.phase,
            KeeperLaunchPhase::Created | KeeperLaunchPhase::ReadyConfirmed
        ) {
            check(s.process.as_ref().unwrap())?;
        }
        self.status = Some(s.clone());
        Ok(s)
    }
}
