//! Retains files/capture before borrowed async calls, including cancellation.
use super::*;
use crate::supervisor::KeeperProbeCapture;
use winbridge_platform::infrastructure::PinnedProcess;
use winbridge_transport::supervisor as ipc;

pub(super) fn clock() -> Result<u64> {
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    need(at <= MAX as u128, "Forward bootstrap clock exceeds bound")?;
    Ok(at as u64)
}
#[must_use = "Keep the same files/capture after unknown probe/bind; never recreate a launch from saved input"]
pub struct BridgeLaunchFailure {
    pub reason: String,
    _files: Box<PreparedBridgeFiles>,
    _capture: KeeperProbeCapture,
}
#[must_use = "Keep this original attempt after any Start uncertainty; only Observe may follow"]
pub struct BridgeLaunchAttempt {
    files: Box<PreparedBridgeFiles>,
    capture: KeeperProbeCapture,
    endpoint: String,
    probe_attempted: bool,
    exchange: Option<exchange::Exchange>,
    process: Option<PinnedProcess>,
    ready: Option<UpdaterBridgeReady>,
    ready_observed_current: bool,
    handoff_request: Option<UpdaterBridgeHandoffRequest>,
    handoff_receipt: Option<UpdaterBridgeHandoffReceipt>,
    control: super::control::ControlClient,
    abort: super::abort::AbortClient,
    cleanup: super::abort_cleanup::CleanupClient,
    closing: super::closing::ClosingObserver,
    reason: Option<String>,
}
/// Borrowed original process/input custody, not a worker-mode authorization.
/// No constructor from a status, input, PID, serialization or previous reply.
pub struct BridgeAuthorizationView<'a> {
    input: &'a UpdaterBridgeBootstrap,
    creation: KeeperCreationEvidence,
    held: &'a PinnedProcess,
}
impl BridgeAuthorizationView<'_> {
    pub fn input(&self) -> &UpdaterBridgeBootstrap {
        self.input
    }
    pub fn creation(&self) -> &KeeperCreationEvidence {
        &self.creation
    }
    pub fn require_actual_peer(&self, pid: u32) -> Result<()> {
        need(
            pid == self.held.identity().process_id,
            "Authorization requires the original created IPC peer",
        )?;
        self.held.require_live().map_err(|e| e.to_string())?;
        self.held
            .require_outside_job(&self.input.keeper.job_name)
            .map_err(|e| e.to_string())?;
        self.held
            .require_outside_job(&self.input.excluded_job)
            .map_err(|e| e.to_string())
    }
    pub fn remaining_startup(&self) -> Result<std::time::Duration> {
        let at = clock()?;
        need(
            at >= self.input.prepared_at_ms && at < self.input.startup_deadline_at_ms,
            "Original authorization startup deadline expired",
        )?;
        Ok(std::time::Duration::from_millis(
            self.input.startup_deadline_at_ms - at,
        ))
    }
}
impl PreparedBridgeFiles {
    /// Only original capture handles can construct this live attempt. No SQL.
    pub fn begin_bridge_launch(
        self: Box<Self>,
        capture: KeeperProbeCapture,
    ) -> std::result::Result<Box<BridgeLaunchAttempt>, Box<BridgeLaunchFailure>> {
        let result = (|| -> Result<_> {
            capture.require_current()?;
            need(
                capture.binding().worker == self.worker.process
                    && capture.binding().context == self.worker.context
                    && capture.binding().generation == self.worker.generation,
                "Forward capture differs from original worker files",
            )?;
            let endpoint = ipc::endpoint(
                &self.runtime.join("update-state"),
                &capture.binding().launch_id,
            )
            .map_err(|e| e.to_string())?;
            Ok(endpoint)
        })();
        match result {
            Ok(endpoint) => Ok(Box::new(BridgeLaunchAttempt {
                files: self,
                capture,
                endpoint,
                probe_attempted: false,
                exchange: None,
                process: None,
                ready: None,
                ready_observed_current: false,
                handoff_request: None,
                handoff_receipt: None,
                control: super::control::ControlClient::default(),
                abort: super::abort::AbortClient::default(),
                cleanup: super::abort_cleanup::CleanupClient::default(),
                closing: super::closing::ClosingObserver::default(),
                reason: None,
            })),
            Err(reason) => Err(Box::new(BridgeLaunchFailure {
                reason,
                _files: self,
                _capture: capture,
            })),
        }
    }
}
impl BridgeLaunchAttempt {
    fn require_no_abort(&self) -> Result<()> {
        need(
            !self.abort.issued(),
            "Original abort issued; no new launch/Handoff/action work",
        )
    }
    /// Retained data only; no callback, process or future journal permission.
    pub fn control_observation(&self) -> Option<UpdaterBridgeControlResult> {
        self.control.observation()
    }
    pub async fn propose_control(&mut self, original: impl FnMut() -> Result<()>) -> Result<()> {
        self.require_no_abort()?;
        self.exchange_control(UpdaterBridgeControlCommand::Propose {}, original)
            .await
    }
    pub async fn approve_control(
        &mut self,
        loaded: winbridge_protocol::LoadedWorkerIdentity,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.require_no_abort()?;
        original()?;
        self.original_view(false)?;
        let handoff = self
            .handoff_receipt
            .as_ref()
            .ok_or("Known original Handoff required for control")?;
        let command = self.control.prepare_approval(handoff, loaded)?;
        self.reason =
            Some("Original approval outcome unknown; Observe same action, never resend".into());
        self.exchange_control(command, original).await
    }
    pub async fn observe_control(&mut self, original: impl FnMut() -> Result<()>) -> Result<()> {
        let command = self.control.observe()?;
        self.exchange_control(command, original).await
    }
    async fn exchange_control(
        &mut self,
        command: UpdaterBridgeControlCommand,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            let handoff = self
                .handoff_receipt
                .as_ref()
                .ok_or("Known original Handoff required for control")?
                .clone();
            let view = self.original_view(false)?;
            let pid = view.creation().process.process_id;
            let request = UpdaterBridgeControlRequest {
                bridge_control_version: UPDATER_BRIDGE_CONTROL_CONTRACT,
                handoff: handoff.binding.clone(),
                token: self.files.token.clone(),
                command,
            };
            let endpoint = ipc::endpoint(
                &self.files.runtime.join("update-state"),
                &updater_bridge_control_endpoint_id(&handoff.binding)?,
            )
            .map_err(|e| e.to_string())?;
            let response = ipc::call_with_timeout(&endpoint, pid, &request, ipc::CONTROL_TIMEOUT)
                .await
                .map_err(|e| e.to_string())?;
            original()?;
            self.original_view(false)?.require_actual_peer(pid)?;
            self.control.accept(&handoff, response, clock()?)
        }
        .await;
        self.retain(result)
    }
    pub fn original_authorization_view(&self) -> Result<BridgeAuthorizationView<'_>> {
        self.require_no_abort()?;
        self.original_view(true)
    }
    fn original_view(&self, startup: bool) -> Result<BridgeAuthorizationView<'_>> {
        self.original_view_mode(startup, true)
    }
    fn original_view_mode(
        &self,
        startup: bool,
        require_handoff: bool,
    ) -> Result<BridgeAuthorizationView<'_>> {
        need(
            !require_handoff || startup || self.handoff_request.is_some(),
            "Late observation cannot reconstruct an original Handoff",
        )?;
        self.capture.require_original_processes()?;
        self.files.require_current()?;
        let e = self
            .files
            .input
            .as_ref()
            .ok_or("Original forward input missing")?;
        need(
            winbridge_platform::infrastructure::stamp(std::process::id())
                .map_err(|e| e.to_string())?
                == e.worker.process,
            "Authorization listener must be the original actual worker",
        )?;
        let exchange = self.exchange.as_ref().ok_or("Original exchange missing")?;
        let s = exchange
            .status
            .as_ref()
            .ok_or("Original creation reply unknown; observe same Start first")?;
        let held = self
            .process
            .as_ref()
            .ok_or("Original created process pin missing")?;
        let t = &exchange.ticket;
        need(
            exchange.start_attempted
                && (s.phase == KeeperLaunchPhase::Created
                    || (s.phase == KeeperLaunchPhase::ReadyConfirmed
                        && exchange.confirm_attempted
                        && self.ready.is_some()))
                && s.process.as_ref() == Some(held.identity())
                && s.launch_id == t.launch_id
                && self.files.ticket.as_ref() == Some(t)
                && s.ticket_sha256 == crate::supervisor::keeper_launch::bridge_ticket_sha(t)?,
            "Authorization requires the same original known Created outcome",
        )?;
        let creation = KeeperCreationEvidence {
            session_id: t.session_id.clone(),
            launch_id: t.launch_id.clone(),
            ticket_sha256: s.ticket_sha256.clone(),
            envelope_sha256: t.envelope.sha256.clone(),
            process: held.identity().clone(),
            expires_at_ms: t.startup_deadline_at_ms,
            image: t.image.clone(),
            config: t.config.clone(),
            excluded_job: t.excluded_job.clone(),
            predecessor: t.predecessor.clone(),
        };
        let value = BridgeAuthorizationView {
            input: e,
            creation,
            held,
        };
        if startup {
            value.remaining_startup()?;
        }
        value.require_actual_peer(held.identity().process_id)?;
        Ok(value)
    }
    pub fn start_attempted(&self) -> bool {
        self.exchange.as_ref().is_some_and(|e| e.start_attempted)
    }
    /// Data observation only, never an original process or Handoff permit.
    pub fn ready_evidence(&self) -> Option<&UpdaterBridgeReady> {
        self.ready.as_ref()
    }
    /// Immutable observation, not a current owner/action or process permit.
    pub fn handoff_receipt(&self) -> Option<&UpdaterBridgeHandoffReceipt> {
        self.handoff_receipt.as_ref()
    }
    pub async fn send_handoff(
        &mut self,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<Option<UpdaterBridgeHandoffReceipt>> {
        self.require_no_abort()?;
        let result = async {
            original()?;
            need(
                self.handoff_request.is_none() && self.ready_observed_current,
                "Handoff requires current original Ready and can be issued once",
            )?;
            need(
                self.status()
                    .is_some_and(|s| s.phase == KeeperLaunchPhase::ReadyConfirmed),
                "Original keeper Ready confirmation required before Handoff",
            )?;
            let view = self.original_authorization_view()?;
            let ready = self.ready.as_ref().ok_or("Original Ready missing")?;
            let binding = UpdaterBridgeHandoffBinding {
                request_id: uuid::Uuid::new_v4().to_string(),
                session_id: view.input().session_id.clone(),
                launch_id: view.input().launch_id.clone(),
                ready_sha256: updater_bridge_ready_sha256(ready)?,
                token_sha256: view.input().token_sha256.clone(),
                keeper: self.status().unwrap().clone(),
            };
            validate_bridge_handoff_binding(
                view.input(),
                view.creation(),
                ready,
                &binding,
                clock()?,
            )?;
            let q = UpdaterBridgeHandoffRequest {
                bridge_handoff_version: UPDATER_BRIDGE_HANDOFF_CONTRACT,
                binding,
                command: UpdaterBridgeHandoffCommand::Commit,
            };
            self.handoff_request = Some(q.clone());
            self.reason = Some(
                "Handoff outcome unknown; Observe this same nonce/process, never resend".into(),
            );
            self.exchange_handoff(q, &mut original).await
        }
        .await;
        self.retain(result)
    }
    pub async fn observe_handoff(
        &mut self,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<Option<UpdaterBridgeHandoffReceipt>> {
        let result = async {
            let mut q = self
                .handoff_request
                .clone()
                .ok_or("No original Handoff attempt to observe")?;
            q.command = UpdaterBridgeHandoffCommand::Observe;
            self.exchange_handoff(q, &mut original).await
        }
        .await;
        self.retain(result)
    }
    async fn exchange_handoff(
        &mut self,
        q: UpdaterBridgeHandoffRequest,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<Option<UpdaterBridgeHandoffReceipt>> {
        original()?;
        let view = self.original_view(false)?;
        let e = view.input().clone();
        let creation = view.creation().clone();
        let budget = if q.command == UpdaterBridgeHandoffCommand::Commit {
            view.remaining_startup()?
        } else {
            ipc::CONTROL_TIMEOUT
        };
        let endpoint = ipc::endpoint(
            &self.files.runtime.join("update-state"),
            &updater_bridge_handoff_endpoint_id(&e.launch_id),
        )
        .map_err(|e| e.to_string())?;
        let response = ipc::call_with_timeout(&endpoint, creation.process.process_id, &q, budget)
            .await
            .map_err(|e| e.to_string())?;
        original()?;
        self.original_view(false)?
            .require_actual_peer(creation.process.process_id)?;
        let ready = self
            .ready
            .as_ref()
            .ok_or("Original Ready missing after Handoff")?;
        let receipt = super::handoff::accept_handoff(&q, response, &e, &creation, ready, clock()?)?;
        if let Some(first) = &self.handoff_receipt {
            need(
                receipt.as_ref() == Some(first),
                "Original Handoff observation regressed or changed",
            )?;
        }
        if let Some(r) = &receipt {
            self.handoff_receipt = Some(r.clone());
        }
        Ok(receipt)
    }
    pub async fn observe_ready(
        &mut self,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<UpdaterBridgeReady> {
        self.ready_observed_current = false;
        let result = async {
            original()?;
            let view = self.original_authorization_view()?;
            let e = view.input().clone();
            let creation = view.creation().clone();
            let remaining = view.remaining_startup()?;
            let endpoint = ipc::endpoint(&self.files.runtime.join("update-state"), &e.launch_id)
                .map_err(|e| e.to_string())?;
            let q = UpdaterBridgeReadyRequest {
                bridge_ready_version: UPDATER_BRIDGE_READY_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                session_id: e.session_id.clone(),
                launch_id: e.launch_id.clone(),
                token_sha256: e.token_sha256.clone(),
            };
            self.reason = Some("Fresh Ready reply unconfirmed; retain original launch/pins".into());
            let r = ipc::call_with_timeout(&endpoint, creation.process.process_id, &q, remaining)
                .await
                .map_err(|e| e.to_string())?;
            original()?;
            self.original_authorization_view()?
                .require_actual_peer(creation.process.process_id)?;
            let ready = super::ready::accept_ready(&e, &creation, &q, r, clock()?)?;
            if let Some(first) = &self.ready {
                need(first == &ready, "Original fresh Ready observation changed")?;
            }
            self.ready = Some(ready.clone());
            self.ready_observed_current = true;
            Ok(ready)
        }
        .await;
        self.retain(result)
    }
    /// Only the internally retained actual Ready reply can reach this method.
    /// A lost confirmation ACK is resolved by observe(), never another mutation.
    pub async fn confirm_ready(
        &mut self,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<KeeperLaunchStatus> {
        self.require_no_abort()?;
        let result = async {
            original()?;
            need(
                self.ready_observed_current,
                "Current original Ready reply required before keeper confirmation",
            )?;
            let view = self.original_authorization_view()?;
            let ready = self.ready.as_ref().ok_or("Original Ready reply missing")?;
            validate_bridge_ready(view.input(), view.creation(), ready, clock()?)?;
            let process = ready.creation.process.clone();
            original()?;
            let q = self
                .exchange
                .as_mut()
                .ok_or("Original exchange missing")?
                .confirm(&process, clock()?)?;
            self.reason =
                Some("Original keeper Ready confirmation unknown; Observe same attempt".into());
            self.exchange(q).await
        }
        .await;
        self.retain(result)
    }
    pub fn status(&self) -> Option<&KeeperLaunchStatus> {
        self.exchange.as_ref().and_then(|e| e.status.as_ref())
    }
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        let mut value = serde_json::json!({"files":self.files.diagnostics(),"probeAttempted":self.probe_attempted,
            "startAttempted":self.start_attempted(),"status":self.status(),"reason":self.reason,"updaterJournalRead":false,
            "readyObservedCurrent":self.ready_observed_current,"ready":self.ready,
            "readyConfirmAttempted":self.exchange.as_ref().is_some_and(|e|e.confirm_attempted),
            "handoffRequestId":self.handoff_request.as_ref().map(|q|&q.binding.request_id),
            "handoffKnown":self.handoff_receipt.is_some(),"control":self.control.diagnostics()});
        if let Some(closing) = self.closing.observation() {
            value["closing"] = serde_json::to_value(closing)
                .expect("Closing DTO serializes without maps or floats");
        }
        value
    }
    fn retain<T>(&mut self, result: Result<T>) -> Result<T> {
        self.reason = result
            .as_ref()
            .err()
            .map(|s| s.chars().take(1000).collect());
        result
    }
    pub async fn probe_and_bind(&mut self, mut original: impl FnMut() -> Result<()>) -> Result<()> {
        let result = async {
            need(
                !self.probe_attempted && self.exchange.is_none(),
                "Forward probe/binding already attempted",
            )?;
            self.capture.require_current()?;
            self.files.require_current()?;
            // Readonly capability observation grants nothing. The full original
            // checkpoint runs in write_bootstrap before/after its file effect.
            let q = KeeperBridgeLaunchRequest {
                keeper_bridge_launch_version: KEEPER_BRIDGE_LAUNCH_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                binding: self.capture.binding().clone(),
                command: KeeperBridgeLaunchCommand::Probe {},
            };
            self.probe_attempted = true;
            self.reason = Some(
                "Original forward probe unconfirmed; retain files/capture, no fresh preparation"
                    .into(),
            );
            let r: KeeperBridgeLaunchResponse =
                ipc::call(&self.endpoint, q.binding.coordinator.process_id, &q)
                    .await
                    .map_err(|e| e.to_string())?;
            need(
                r.keeper_bridge_launch_version == KEEPER_BRIDGE_LAUNCH_CONTRACT
                    && r.request_id.as_ref() == Some(&q.request_id),
                "Forward probe correlation/version changed",
            )?;
            let KeeperBridgeLaunchResult::Available { predecessor } = r.result else {
                return Err("Original keeper does not support forward launch; no fallback".into());
            };
            // A keeper that only supports Start cannot authenticate a fresh
            // receiver before SQL. Negotiate the separate readonly origin
            // contract before writing input or consuming the launch slot.
            let origin = KeeperCreationRequest {
                keeper_creation_version: KEEPER_CREATION_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                binding: self.capture.binding().clone(),
                command: KeeperCreationCommand::Probe {},
            };
            let supported: KeeperCreationResponse = ipc::call(
                &self.endpoint,
                origin.binding.coordinator.process_id,
                &origin,
            )
            .await
            .map_err(|e| e.to_string())?;
            need(
                supported.keeper_creation_version == KEEPER_CREATION_CONTRACT
                    && supported.request_id.as_ref() == Some(&origin.request_id)
                    && matches!(supported.result, KeeperCreationResult::Available {}),
                "Original keeper lacks creation attestation; no Start/fallback",
            )?;
            self.capture.require_current()?;
            let ticket = self.files.write_bootstrap(
                self.capture.binding(),
                predecessor,
                clock()?,
                &mut original,
            )?;
            self.capture.require_current()?;
            self.exchange = Some(exchange::Exchange::new(
                self.capture.binding().clone(),
                ticket,
            )?);
            Ok(())
        }
        .await;
        self.retain(result)
    }
    pub async fn send_start(
        &mut self,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<KeeperLaunchStatus> {
        self.require_no_abort()?;
        let result = async {
            self.capture.require_current()?;
            self.files.require_current()?;
            original()?;
            self.capture.require_current()?;
            // Deadline is checked again after all potentially expensive work.
            let q = self
                .exchange
                .as_mut()
                .ok_or("Original forward files/probe are not bound")?
                .start(clock()?)?;
            self.reason =
                Some("Forward Start unconfirmed; Observe same attempt, never resend Start".into());
            self.exchange(q).await
        }
        .await;
        self.retain(result)
    }
    pub async fn observe(&mut self) -> Result<KeeperLaunchStatus> {
        let result = async {
            self.capture.require_original_processes()?;
            let q = self
                .exchange
                .as_ref()
                .ok_or("No bound original forward attempt")?
                .observe()?;
            self.exchange(q).await
        }
        .await;
        self.retain(result)
    }
    async fn exchange(&mut self, q: KeeperBridgeLaunchRequest) -> Result<KeeperLaunchStatus> {
        let budget = match &q.command {
            KeeperBridgeLaunchCommand::Start { ticket } => {
                exchange::start_reply_budget(ticket, clock()?, None)?
            }
            _ => ipc::CONTROL_TIMEOUT,
        };
        let r: KeeperBridgeLaunchResponse = ipc::call_with_timeout(
            &self.endpoint,
            self.capture.binding().coordinator.process_id,
            &q,
            budget,
        )
        .await
        .map_err(|e| format!("Forward exchange unconfirmed; retain original process/files: {e}"))?;
        self.capture.require_original_processes()?;
        self.files.require_current()?;
        let binding = self.capture.binding();
        let excluded = &self.files.domain.job_name;
        let pin = &mut self.process;
        let result = self
            .exchange
            .as_mut()
            .ok_or("Original forward exchange missing")?
            .accept(&q, r, |p| {
                if let Some(held) = pin.as_ref() {
                    need(
                        held.identity() == p,
                        "Forward keeper changed original created process",
                    )?;
                } else {
                    *pin = Some(PinnedProcess::live(p).map_err(|e| e.to_string())?);
                }
                let held = pin.as_ref().unwrap();
                held.require_outside_job(&binding.job_name)
                    .map_err(|e| e.to_string())?;
                held.require_outside_job(excluded)
                    .map_err(|e| e.to_string())
            });
        eprintln!(
            "WinBridge bridge launch {}",
            serde_json::json!({"sessionId":self.files.session_id,"launchId":self.files.launch_id,
            "phase":result.as_ref().ok().map(|s|s.phase),"error":result.as_ref().err()})
        );
        result
    }
}

#[path = "launch_abort.rs"]
mod launch_abort;

#[path = "launch_abort_cleanup.rs"]
mod launch_abort_cleanup;
pub use launch_abort_cleanup::OriginalBridgeAbortCleanupView;

#[path = "launch_closing.rs"]
mod launch_closing;
pub use launch_closing::OriginalBridgeClosingWitness;
