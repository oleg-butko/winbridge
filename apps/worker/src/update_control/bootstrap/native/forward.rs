//! Forward client keeps the same original session. No updater SQL calls here.
use super::*;
mod authorization;
mod cleanup;
mod reentry;
pub use self::reentry::WorkerReentrySession;
use authorization::AuthorizationListener;

enum Stage {
    Unavailable,
    Files {
        files: Box<PreparedBridgeFiles>,
        probe_attempted: bool,
    },
    Attempt(Box<BridgeLaunchAttempt>),
    BindFailed(Box<BridgeLaunchFailure>),
}
#[must_use = "Keep the original worker/Active/config/slot and attempt after unknown outcomes"]
pub struct WorkerUpdateBridge {
    session_id: String,
    launch_id: String,
    stage: Stage,
    reason: Option<String>,
    authorization: Option<AuthorizationListener>,
    abort_worker: Option<crate::update::BridgeAbortWorkerAttempt>,
    // Last: release original launch slot after files/capture/process handles.
    context: OriginalUpdaterSession,
}
#[must_use = "Retains the original session and partial preparation; never replay from saved input"]
pub struct WorkerUpdateBridgeFailure {
    reason: String,
    original: Option<Box<WorkerUpdateBridge>>,
}
impl std::fmt::Debug for WorkerUpdateBridgeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorkerUpdateBridgeFailure")
            .field("reason", &self.reason)
            .field("retains_original", &self.original.is_some())
            .finish_non_exhaustive()
    }
}
impl std::fmt::Display for WorkerUpdateBridgeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.reason.fmt(f)
    }
}
impl std::error::Error for WorkerUpdateBridgeFailure {}
impl WorkerUpdateBridgeFailure {
    pub fn reason(&self) -> &str {
        &self.reason
    }
    pub fn into_original(self) -> Option<Box<WorkerUpdateBridge>> {
        self.original
    }
}
impl Worker {
    /// Trusted managed build only. Public command/CLI/MCP routes do not expose
    /// this factory; it cannot adopt a saved updater row or supplied PID.
    pub fn prepare_next_update_bridge(
        self: &Arc<Self>,
        request: &UpdateRequest,
        fresh: ForwardUpdater,
    ) -> std::result::Result<Box<WorkerUpdateBridge>, Box<WorkerUpdateBridgeFailure>> {
        let context = self.original_updater_session(request).map_err(|reason| {
            Box::new(WorkerUpdateBridgeFailure {
                reason,
                original: None,
            })
        })?;
        self.prepare_bridge_from_original_session(context, fresh)
    }
    pub fn prepare_bridge_from_original_session(
        self: &Arc<Self>,
        context: OriginalUpdaterSession,
        fresh: ForwardUpdater,
    ) -> std::result::Result<Box<WorkerUpdateBridge>, Box<WorkerUpdateBridgeFailure>> {
        let mut value = Box::new(WorkerUpdateBridge {
            session_id: uuid::Uuid::new_v4().to_string(),
            launch_id: uuid::Uuid::new_v4().to_string(),
            stage: Stage::Unavailable,
            reason: None,
            authorization: None,
            abort_worker: None,
            context,
        });
        let result = (|| -> Result<_> {
            if !Arc::ptr_eq(self, &value.context.worker) {
                return Err("Forward session belongs to another worker".into());
            }
            value.context.require_current()?;
            let reg = &value.context.registration.guard.0;
            let (domain, owner_id, epoch) = value.context.active.bridge_origin();
            // No Worker mutex is retained across copying/config verification.
            let files = PreparedBridgeFiles::prepare(
                BridgeFileContext {
                    session_id: &value.session_id,
                    launch_id: &value.launch_id,
                    request: &value.context.request,
                    worker: &reg.binding,
                    configurations: &value.context.configurations,
                    domain,
                    keeper_owner_id: owner_id,
                    keeper_owner_epoch: epoch,
                },
                fresh,
                || value.context.require_current(),
                || value.context.require_copy_guard(),
            )?;
            value.context.require_current()?;
            Ok(files)
        })();
        match result {
            Ok(files) => {
                value.stage = Stage::Files {
                    files: Box::new(files),
                    probe_attempted: false,
                };
                Ok(value)
            }
            Err(reason) => {
                value.reason = Some(reason.clone());
                Err(Box::new(WorkerUpdateBridgeFailure {
                    reason,
                    original: Some(value),
                }))
            }
        }
    }
}
impl WorkerUpdateBridge {
    pub fn abort_observation(
        &self,
    ) -> Option<winbridge_protocol::update::UpdaterBridgeAbortResult> {
        match &self.stage {
            Stage::Attempt(a) => a.abort_observation(),
            _ => None,
        }
    }
    pub async fn request_abort(&mut self) -> Result<()> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.request_abort(|| context.require_current()).await,
            _ => Err("Original forward attempt missing; no abort replay".into()),
        };
        self.retain(result)
    }
    pub async fn observe_abort(&mut self) -> Result<()> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.observe_abort(|| context.require_current()).await,
            _ => Err("Original forward attempt missing; no abort replay".into()),
        };
        self.retain(result)
    }
    pub fn control_observation(
        &self,
    ) -> Option<winbridge_protocol::update::UpdaterBridgeControlResult> {
        match &self.stage {
            Stage::Attempt(a) => a.control_observation(),
            _ => None,
        }
    }
    pub async fn propose_control(&mut self) -> Result<()> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.propose_control(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub async fn approve_control(&mut self) -> Result<()> {
        self.context.require_current()?;
        let loaded = self.context.active.original_loaded_identity()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => {
                a.approve_control(loaded, || context.require_current())
                    .await
            }
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub async fn observe_control(&mut self) -> Result<()> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.observe_control(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub async fn send_handoff(
        &mut self,
    ) -> Result<Option<winbridge_protocol::update::UpdaterBridgeHandoffReceipt>> {
        self.context.require_current()?;
        if !self
            .authorization
            .as_ref()
            .is_some_and(|s| s.grant_reserved())
        {
            return Err("Original worker authorization required before Handoff".into());
        }
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.send_handoff(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub async fn observe_handoff(
        &mut self,
    ) -> Result<Option<winbridge_protocol::update::UpdaterBridgeHandoffReceipt>> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.observe_handoff(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        let (phase, details) = match &self.stage {
            Stage::Unavailable => ("preparation_unconfirmed", None),
            Stage::Files {
                files,
                probe_attempted,
            } => (
                if *probe_attempted {
                    "discovery_unconfirmed"
                } else {
                    "files_prepared"
                },
                Some(files.diagnostics()),
            ),
            Stage::Attempt(a) => ("original_launch_attempt", Some(a.diagnostics())),
            Stage::BindFailed(f) => (
                "binding_failed",
                Some(serde_json::json!({"reason":f.reason})),
            ),
        };
        serde_json::json!({"sessionId":self.session_id,"launchId":self.launch_id,"phase":phase,"details":details,
            "reason":self.reason,"authorization":self.authorization.as_ref().map(|s|s.diagnostics()),"abortWorker":self.abort_worker.as_ref().map(|a|a.diagnostics()),"updaterJournalRead":false,"fixtureCleanupObservation":self.cleanup_observation(),"startAttempted":self.start_attempted()})
    }
    pub fn start_attempted(&self) -> bool {
        matches!(&self.stage,Stage::Attempt(a) if a.start_attempted())
    }
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
    pub fn launch_status(&self) -> Option<&KeeperLaunchStatus> {
        match &self.stage {
            Stage::Attempt(a) => a.status(),
            _ => None,
        }
    }
    fn retain<T>(&mut self, result: Result<T>) -> Result<T> {
        self.reason = result
            .as_ref()
            .err()
            .map(|s| s.chars().take(1000).collect());
        result
    }
    pub async fn bind_original_keeper(&mut self) -> Result<()> {
        self.context.require_current()?;
        match &mut self.stage {
            Stage::Files {
                probe_attempted, ..
            } if !*probe_attempted => *probe_attempted = true,
            _ => {
                return Err("Forward discovery/binding already attempted; no fresh capture".into())
            }
        }
        self.reason = Some(
            "Original keeper discovery unconfirmed; retain session/files, no fresh capture".into(),
        );
        // Fixed per-session local IPC only, before input/Start. The original
        // object owns this listener across every borrowed/cancelled future.
        self.authorization = Some(AuthorizationListener::bind(
            &self.context.registration.guard.0.directory,
            &self.session_id,
        )?);
        let capture = match self.context.active.observe_keeper().await {
            Ok(c) => c,
            Err(e) => return self.retain(Err(e)),
        };
        let Stage::Files { files, .. } = std::mem::replace(&mut self.stage, Stage::Unavailable)
        else {
            unreachable!()
        };
        match files.begin_bridge_launch(capture) {
            Ok(a) => self.stage = Stage::Attempt(a),
            Err(f) => {
                let reason = f.reason.clone();
                self.stage = Stage::BindFailed(f);
                return self.retain(Err(reason));
            }
        }
        let context = &self.context;
        let Stage::Attempt(a) = &mut self.stage else {
            unreachable!()
        };
        let result = a.probe_and_bind(|| context.require_current()).await;
        self.retain(result)
    }
    pub async fn send_start(&mut self) -> Result<KeeperLaunchStatus> {
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.send_start(|| context.require_current()).await,
            _ => Err("Original forward files/capture not bound".into()),
        };
        self.retain(result)
    }
    pub async fn observe_launch(&mut self) -> Result<KeeperLaunchStatus> {
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.observe().await,
            _ => Err("No original forward launch attempt".into()),
        };
        self.retain(result)
    }
    pub async fn observe_ready(
        &mut self,
    ) -> Result<winbridge_protocol::update::UpdaterBridgeReady> {
        self.context.require_current()?;
        if !self
            .authorization
            .as_ref()
            .is_some_and(|s| s.grant_reserved())
        {
            return Err(
                "Original worker must authorize the same fresh process before Ready".into(),
            );
        }
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.observe_ready(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub async fn confirm_ready(&mut self) -> Result<KeeperLaunchStatus> {
        self.context.require_current()?;
        if !self
            .authorization
            .as_ref()
            .is_some_and(|s| s.grant_reserved())
        {
            return Err("Original worker authorization missing before Ready confirmation".into());
        }
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.confirm_ready(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
}
