//! Same original closing/keeper custody is required at every native operation.
use super::*;
use std::time::{Duration, Instant};
use winbridge_platform::infrastructure::PinnedProcess;
use winbridge_transport::supervisor as ipc;

#[must_use = "Retain V2 files after failed binding; never reconstruct a launch from saved input"]
pub struct ReentryLaunchFailure {
    pub reason: String,
    _files: Box<PreparedReentryFiles>,
}
#[must_use = "Retain SAME V2 attempt and original predecessor after unknown Start; only Observe may follow"]
pub struct ReentryLaunchAttempt {
    files: Box<PreparedReentryFiles>,
    exchange: exchange::Exchange,
    endpoint: String,
    process: Option<PinnedProcess>,
    abort: crate::bootstrap::bridge::abort::AbortClient,
    deadline: Instant,
    reason: Option<String>,
    ready: super::ready::ReadyClient,
    opening_cleanup: Option<super::opening_cleanup::Client>,
    opening_closing: Option<KeeperBridgeClosingV2Observation>,
}
pub struct ReentryAuthorizationView<'a> {
    input: &'a UpdaterBridgeReentryBootstrap,
    creation: KeeperBridgeReentryCreationEvidence,
    held: &'a PinnedProcess,
    deadline: Instant,
}
impl ReentryAuthorizationView<'_> {
    pub fn input(&self) -> &UpdaterBridgeReentryBootstrap {
        self.input
    }
    pub fn creation(&self) -> &KeeperBridgeReentryCreationEvidence {
        &self.creation
    }
    pub fn require_actual_peer(&self, pid: u32) -> Result<()> {
        need(
            pid == self.held.identity().process_id,
            "V2 authorization requires the held created IPC peer",
        )?;
        self.held.require_live().map_err(|e| e.to_string())?;
        self.held
            .require_outside_job(&self.input.original.keeper.job_name)
            .map_err(|e| e.to_string())?;
        self.held
            .require_outside_job(&self.input.original.excluded_job)
            .map_err(|e| e.to_string())
    }
    pub fn remaining_startup(&self) -> Result<Duration> {
        let b = &self.input.original;
        let now = super::super::launch::clock()?;
        need(
            now >= b.prepared_at_ms && now < b.startup_deadline_at_ms,
            "V2 original startup expired",
        )?;
        let remaining = self
            .deadline
            .checked_duration_since(Instant::now())
            .ok_or("V2 monotonic startup expired")?;
        Ok(remaining.min(Duration::from_millis(b.startup_deadline_at_ms - now)))
    }
}
impl PreparedReentryFiles {
    pub fn begin_reentry_launch(
        self: Box<Self>,
        previous: &OriginalBridgeClosingWitness<'_>,
    ) -> std::result::Result<Box<ReentryLaunchAttempt>, Box<ReentryLaunchFailure>> {
        let checked = (|| -> Result<_> {
            previous.require_current()?;
            self.require_current()?;
            let input = self.input.as_ref().ok_or("V2 input missing")?;
            let b = &input.original;
            need(
                input.previous == previous.observation().report.binding()
                    && input.previous_report_sha256 == previous.observation().report_sha256
                    && b.worker == previous.input().worker
                    && b.keeper == previous.input().keeper,
                "V2 launch is not bound to the SAME original closing/worker/keeper",
            )?;
            let r = &previous.observation().report;
            // This witness is for the original V1 child, before any V2 history.
            let owner = match &r.subject {
                KeeperBridgeClosingSubject::NoSqlAttempt { .. } => KeeperBridgeCurrentOwner {
                    owner_id: r.original_owner_id.clone(),
                    owner_epoch: r.original_owner_epoch,
                    journal_schema: r.original_journal_schema,
                    sql_closing: None,
                },
                KeeperBridgeClosingSubject::BeforeSourceAborted {
                    owner_id,
                    owner_epoch,
                    updater_journal_schema,
                    ..
                } => KeeperBridgeCurrentOwner {
                    owner_id: owner_id.clone(),
                    owner_epoch: *owner_epoch,
                    journal_schema: *updater_journal_schema,
                    sql_closing: Some(Box::new(r.clone())),
                },
            };
            let exchange = exchange::Exchange::new(
                input.clone(),
                self.ticket.as_ref().ok_or("V2 ticket missing")?.clone(),
                owner,
            )?;
            let at = super::super::launch::clock()?;
            need(
                at >= b.prepared_at_ms && at < b.startup_deadline_at_ms,
                "V2 original startup expired before binding",
            )?;
            let deadline = Instant::now() + Duration::from_millis(b.startup_deadline_at_ms - at);
            let endpoint =
                ipc::endpoint(&self.base.runtime.join("update-state"), &b.keeper.launch_id)
                    .map_err(|e| e.to_string())?;
            Ok((exchange, deadline, endpoint))
        })();
        match checked {
            Ok((exchange, deadline, endpoint)) => Ok(Box::new(ReentryLaunchAttempt {
                files: self,
                exchange,
                endpoint,
                process: None,
                abort: crate::bootstrap::bridge::abort::AbortClient::default(),
                ready: super::ready::ReadyClient::default(),
                deadline,
                reason: None,
                opening_cleanup: None,
                opening_closing: None,
            })),
            Err(reason) => Err(Box::new(ReentryLaunchFailure {
                reason,
                _files: self,
            })),
        }
    }
}
impl ReentryLaunchAttempt {
    pub fn require_original(&self, previous: &OriginalBridgeClosingWitness<'_>) -> Result<()> {
        previous.require_current()?;
        self.files.require_current()?;
        let e = &self.exchange.input;
        need(
            e.previous == previous.observation().report.binding()
                && e.previous_report_sha256 == previous.observation().report_sha256
                && e.original.worker == previous.input().worker
                && e.original.keeper == previous.input().keeper
                && winbridge_platform::infrastructure::stamp(std::process::id())
                    .map_err(|e| e.to_string())?
                    == e.original.worker.process,
            "V2 attempt lost its actual original worker/keeper/closing custody",
        )
    }
    pub fn authorization_view(
        &self,
        previous: &OriginalBridgeClosingWitness<'_>,
    ) -> Result<ReentryAuthorizationView<'_>> {
        need(
            !self.abort.issued(),
            "V2 abort issued; no new authorization",
        )?;
        self.created_view(previous, true)
    }
    fn created_view(
        &self,
        previous: &OriginalBridgeClosingWitness<'_>,
        startup: bool,
    ) -> Result<ReentryAuthorizationView<'_>> {
        self.require_original(previous)?;
        let status = self
            .exchange
            .status
            .as_ref()
            .ok_or("V2 Created outcome unknown; observe SAME Start")?;
        let held = self
            .process
            .as_ref()
            .ok_or("V2 created process pin missing")?;
        need(
            self.exchange.attempted
                && status.launch.phase == KeeperLaunchPhase::Created
                && status.launch.process.as_ref() == Some(held.identity()),
            "V2 authorization requires SAME known Created process",
        )?;
        let b = &self.exchange.input.original;
        let t = &self.exchange.ticket.launch;
        let creation = KeeperBridgeReentryCreationEvidence {
            original_owner_id: b.keeper_owner_id.clone(),
            original_owner_epoch: b.keeper_owner_epoch,
            original_journal_schema: b.original_journal_schema,
            reentry: status.clone(),
            creation: KeeperCreationEvidence {
                session_id: b.session_id.clone(),
                launch_id: b.launch_id.clone(),
                ticket_sha256: status.launch.ticket_sha256.clone(),
                envelope_sha256: t.envelope.sha256.clone(),
                process: held.identity().clone(),
                expires_at_ms: b.startup_deadline_at_ms,
                image: b.image.clone(),
                config: b.updater_config.clone(),
                excluded_job: b.excluded_job.clone(),
                predecessor: b.predecessor.clone(),
            },
        };
        authorization::creation_data(
            &self.exchange.input,
            &creation,
            &uuid::Uuid::new_v4().to_string(),
        )?;
        let view = ReentryAuthorizationView {
            input: &self.exchange.input,
            creation,
            held,
            deadline: self.deadline,
        };
        view.require_actual_peer(held.identity().process_id)?;
        if startup {
            view.remaining_startup()?;
        }
        Ok(view)
    }
    pub async fn send_start(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<KeeperBridgeReentryStatus> {
        self.require_original(previous)?;
        need(!self.abort.issued(), "V2 abort issued; no new Start")?;
        original()?;
        need(
            Instant::now() < self.deadline,
            "V2 monotonic startup expired before Start",
        )?;
        let q = self.exchange.start(super::super::launch::clock()?)?;
        self.reason = Some("V2 Start unconfirmed; Observe SAME attempt, never resend".into());
        self.call(q, previous, original).await
    }
    pub async fn observe(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        original: impl FnMut() -> Result<()>,
    ) -> Result<KeeperBridgeReentryStatus> {
        self.require_original(previous)?;
        let q = self.exchange.observe()?;
        self.call(q, previous, original).await
    }
    async fn call(
        &mut self,
        q: KeeperBridgeReentryRequest,
        previous: &OriginalBridgeClosingWitness<'_>,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<KeeperBridgeReentryStatus> {
        let result = async {
            original()?;
            let budget = match &q.command {
                KeeperBridgeReentryCommand::Start { ticket } => {
                    super::super::exchange::start_reply_budget(
                        &ticket.launch,
                        super::super::launch::clock()?,
                        Some(self.deadline.saturating_duration_since(Instant::now())),
                    )?
                }
                KeeperBridgeReentryCommand::Observe { .. } => ipc::CONTROL_TIMEOUT,
            };
            let r: KeeperBridgeReentryResponse = ipc::call_with_timeout(
                &self.endpoint,
                q.binding.coordinator.process_id,
                &q,
                budget,
            )
            .await
            .map_err(|e| e.to_string())?;
            self.require_original(previous)?;
            original()?;
            let keeper_job = self.exchange.input.original.keeper.job_name.clone();
            let excluded_job = self.exchange.input.original.excluded_job.clone();
            let pin = &mut self.process;
            self.exchange.accept(&q, r, |p| {
                if let Some(held) = pin.as_ref() {
                    need(held.identity() == p, "V2 Observe replaced its held child")?;
                } else {
                    *pin = Some(PinnedProcess::live(p).map_err(|e| e.to_string())?);
                }
                let held = pin.as_ref().unwrap();
                held.require_live().map_err(|e| e.to_string())?;
                held.require_outside_job(&keeper_job)
                    .map_err(|e| e.to_string())?;
                held.require_outside_job(&excluded_job)
                    .map_err(|e| e.to_string())
            })
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s| s.chars().take(1000).collect());
        result
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"sessionId":self.exchange.input.original.session_id,"launchId":self.exchange.input.original.launch_id,
            "startAttempted":self.exchange.attempted,"observed":self.exchange.status,"heldChild":self.process.as_ref().map(|p|p.identity()),
            "reason":self.reason,"readyObserved":self.ready.observed(),"abortIssued":self.abort.issued(),"abortObservation":self.abort.observation(),"runtimeApplied":false,"updaterJournalRead":false})
    }
}

impl ReentryLaunchAttempt {
    pub fn abort_observation(&self) -> Option<UpdaterBridgeAbortResult> {
        self.abort.observation()
    }
    pub async fn request_abort(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_abort(previous, false, original).await
    }
    pub async fn observe_abort(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_abort(previous, true, original).await
    }
    async fn exchange_abort(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        observe: bool,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            let c = self.created_view(previous, false)?.creation().clone();
            let b = &self.exchange.input.original;
            let request = self.abort.request(
                b,
                &c.creation.envelope_sha256,
                &self.exchange.ticket.launch.token,
                observe,
            )?;
            let digest = keeper_bridge_reentry_creation_sha256(&c)?;
            let q = UpdaterBridgeReentryAbortRequest {
                bridge_reentry_abort_version: UPDATER_BRIDGE_REENTRY_ABORT_CONTRACT,
                creation_sha256: digest.clone(),
                original: request,
            };
            authorization::validate_bridge_reentry_abort(&self.exchange.input, &c, &q)?;
            let endpoint = ipc::endpoint(
                &self.files.base.runtime.join("update-state"),
                &updater_bridge_reentry_abort_endpoint_id(&b.launch_id),
            )
            .map_err(|e| e.to_string())?;
            let response: UpdaterBridgeReentryAbortResponse =
                ipc::call(&endpoint, c.creation.process.process_id, &q)
                    .await
                    .map_err(|e| e.to_string())?;
            original()?;
            self.created_view(previous, false)?
                .require_actual_peer(c.creation.process.process_id)?;
            self.abort
                .accept(authorization::accept_abort_response(&digest, response)?)
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s: &String| s.chars().take(1000).collect());
        result
    }
}

mod ready;

mod opening_cleanup;
pub use self::opening_cleanup::OriginalReentryOpeningCleanupView;

mod opening_closing;
