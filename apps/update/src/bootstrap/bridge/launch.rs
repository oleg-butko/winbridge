//! Retains files/capture before borrowed async calls, including cancellation.
use super::*;
use crate::supervisor::KeeperProbeCapture;
use winbridge_platform::infrastructure::PinnedProcess;
use winbridge_transport::supervisor as ipc;

fn clock() -> Result<u64> {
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
    reason: Option<String>,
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
    pub fn start_attempted(&self) -> bool {
        self.exchange.as_ref().is_some_and(|e| e.start_attempted)
    }
    pub fn status(&self) -> Option<&KeeperLaunchStatus> {
        self.exchange.as_ref().and_then(|e| e.status.as_ref())
    }
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"files":self.files.diagnostics(),"probeAttempted":self.probe_attempted,
            "startAttempted":self.start_attempted(),"status":self.status(),"reason":self.reason,"updaterJournalRead":false})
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
        let r: KeeperBridgeLaunchResponse = ipc::call(
            &self.endpoint,
            self.capture.binding().coordinator.process_id,
            &q,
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
