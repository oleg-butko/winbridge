//! Frozen startup authorization data. A DTO never creates original live custody.
use super::*;

/// Consistency only. `creation` must come from the original launch's held child,
/// and `peer` from the accepted IPC stream. Worker additionally checks its same
/// original Active/session before storing the one grant and before replying.
pub fn validate_worker_bridge_authorization(
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    q: &WorkerBridgeAuthorizationRequest,
    peer: u32,
    at: u64,
) -> Result<WorkerBridgeAuthorizationEvidence> {
    validate_bridge_bootstrap(e)?;
    need(
        q.worker_bridge_authorization_version == WORKER_BRIDGE_AUTHORIZATION_CONTRACT
            && uuid(&q.request_id)
            && q.binding == e.worker
            && q.creation == *creation
            && q.token_sha256 == e.token_sha256
            && at >= e.prepared_at_ms
            && at < e.startup_deadline_at_ms
            && peer == creation.process.process_id,
        "Original worker authorization changed contract/nonce/peer/input/budget",
    )?;
    // Reuse the frozen creation consistency validator, without manufacturing
    // its opaque native object or treating these fields as a process permit.
    let request = KeeperCreationRequest {
        keeper_creation_version: KEEPER_CREATION_CONTRACT,
        request_id: q.request_id.clone(),
        binding: e.keeper.clone(),
        command: KeeperCreationCommand::Attest {
            session_id: e.session_id.clone(),
            launch_id: e.launch_id.clone(),
            envelope_sha256: creation.envelope_sha256.clone(),
            token_sha256: e.token_sha256.clone(),
        },
    };
    creation::accept(
        &request,
        KeeperCreationResponse {
            keeper_creation_version: KEEPER_CREATION_CONTRACT,
            request_id: Some(request.request_id.clone()),
            result: KeeperCreationResult::Attested {
                evidence: Box::new(creation.clone()),
            },
        },
        e,
        &creation.process,
    )?;
    Ok(WorkerBridgeAuthorizationEvidence {
        worker: e.worker.clone(),
        creation: creation.clone(),
        keeper_owner_id: e.keeper_owner_id.clone(),
        keeper_owner_epoch: e.keeper_owner_epoch,
        original_journal_schema: e.original_journal_schema,
    })
}

pub(super) fn accept_response(
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    q: &WorkerBridgeAuthorizationRequest,
    r: WorkerBridgeAuthorizationResponse,
    at: u64,
) -> Result<WorkerBridgeAuthorizationEvidence> {
    need(
        r.worker_bridge_authorization_version == WORKER_BRIDGE_AUTHORIZATION_CONTRACT
            && r.request_id.as_ref() == Some(&q.request_id),
        "Original worker changed contract/correlation",
    )?;
    let WorkerBridgeAuthorizationResult::Authorized { evidence } = r.result else {
        return Err("Original worker refused current authorization; no SQL/fallback".into());
    };
    let expected =
        validate_worker_bridge_authorization(e, creation, q, creation.process.process_id, at)?;
    need(
        *evidence == expected,
        "Original worker changed source/scope/owner/creation",
    )?;
    Ok(expected)
}

#[cfg(windows)]
mod native {
    use super::*;
    use winbridge_transport::supervisor as ipc;

    #[must_use = "Keep the same original scope/nonce after lost reply or cancellation; never reconstruct from saved authorization"]
    pub struct OriginalWorkerAuthorizationAttempt {
        origin: OriginalKeeperCreation,
        request: WorkerBridgeAuthorizationRequest,
        response: Option<WorkerBridgeAuthorizationEvidence>,
        confirmed_current: bool,
        attempted: bool,
        reason: Option<String>,
    }
    impl OriginalKeeperCreation {
        /// Synchronous transfer before I/O; cancellation of refresh retains the
        /// original origin, process/config/input pins and the exact same nonce.
        pub fn begin_worker_authorization(self) -> Result<OriginalWorkerAuthorizationAttempt> {
            self.require_current()?;
            let request = WorkerBridgeAuthorizationRequest {
                worker_bridge_authorization_version: WORKER_BRIDGE_AUTHORIZATION_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                binding: self.bootstrap().worker.clone(),
                creation: self.evidence().clone(),
                token_sha256: self.bootstrap().token_sha256.clone(),
            };
            Ok(OriginalWorkerAuthorizationAttempt {
                origin: self,
                request,
                response: None,
                confirmed_current: false,
                attempted: false,
                reason: None,
            })
        }
    }
    impl OriginalWorkerAuthorizationAttempt {
        pub(in crate::bootstrap::bridge) fn require_handoff_observation_scope(
            &self,
            pid: u32,
        ) -> Result<()> {
            self.origin.require_original_pins()?;
            need(
                self.confirmed_current
                    && self.response.is_some()
                    && pid == self.origin.bootstrap().worker.process.process_id,
                "Handoff observation requires the same original authorized worker peer",
            )
        }
        pub(in crate::bootstrap::bridge) fn require_original_creation(&self) -> Result<()> {
            self.origin.require_current()
        }
        pub(in crate::bootstrap::bridge) fn remaining_startup(
            &self,
        ) -> Result<std::time::Duration> {
            self.origin.remaining_startup()
        }
        pub(in crate::bootstrap::bridge) fn require_actual_worker_peer(
            &self,
            pid: u32,
        ) -> Result<()> {
            self.require_authorized_current()?;
            self.origin.require_actual_worker_peer(pid)
        }
        pub(in crate::bootstrap::bridge) fn runtime_directory(&self) -> &std::path::Path {
            self.origin.runtime_directory()
        }
        pub fn bootstrap(&self) -> &UpdaterBridgeBootstrap {
            self.origin.bootstrap()
        }
        pub fn require_authorized_current(&self) -> Result<()> {
            self.origin.require_current()?;
            need(
                self.confirmed_current && self.response.is_some(),
                "Original worker authorization is unconfirmed; no SQL",
            )
        }
        pub fn evidence(&self) -> Option<&WorkerBridgeAuthorizationEvidence> {
            self.response.as_ref()
        }
        pub fn diagnostics(&self) -> serde_json::Value {
            serde_json::json!({"requestId":self.request.request_id,"attempted":self.attempted,"confirmedCurrent":self.confirmed_current,
                "sessionId":self.request.creation.session_id,"reason":self.reason,"updaterJournalRead":false})
        }
        /// Always refreshes the same nonce. A cancelled refresh invalidates the
        /// local usable observation before its first await. No new grant/Start.
        pub async fn refresh(&mut self) -> Result<()> {
            self.refresh_using(None).await.map(|_| ())
        }
        pub(in crate::bootstrap::bridge) fn original_creation(&self) -> &OriginalKeeperCreation {
            &self.origin
        }
        pub(in crate::bootstrap::bridge) async fn refresh_with_abort(
            &mut self,
            listener: &mut ipc::Listener,
        ) -> Result<Option<super::super::abort::native::OriginalAbortRequest>> {
            self.refresh_using(Some(listener)).await
        }
        async fn refresh_using(
            &mut self,
            listener: Option<&mut ipc::Listener>,
        ) -> Result<Option<super::super::abort::native::OriginalAbortRequest>> {
            self.confirmed_current = false;
            self.attempted = true;
            self.reason =
                Some("Original worker reply unconfirmed; retain same nonce/origin".into());
            let result: Result<Option<super::super::abort::native::OriginalAbortRequest>> = async {
                self.origin.require_current()?;
                let endpoint = self.origin.worker_authorization_endpoint()?;
                let remaining = self.origin.remaining_startup()?;
                let response = ipc::call_with_timeout(
                    &endpoint,
                    self.request.binding.process.process_id,
                    &self.request,
                    remaining,
                );
                let r: WorkerBridgeAuthorizationResponse = match listener {
                    None => response.await.map_err(|e| e.to_string())?,
                    Some(listener) => {
                        tokio::pin!(response);
                        loop {
                            tokio::select! {
                                response = &mut response => break response.map_err(|e| e.to_string())?,
                                accepted = listener.accept() => {
                                    let (stream, pid) = accepted.map_err(|e| e.to_string())?;
                                    if let Some(request) = super::super::abort::native::receive_original(
                                        &self.origin, stream, pid, true,
                                    ).await {
                                        return Ok(Some(request));
                                    }
                                    // Same future/nonce, never another request.
                                }
                            }
                        }
                    },
                };
                self.origin.require_current()?;
                let expected = accept_response(
                    self.origin.bootstrap(),
                    self.origin.evidence(),
                    &self.request,
                    r,
                    super::super::launch::clock()?,
                )?;
                if let Some(first) = &self.response {
                    need(
                        first == &expected,
                        "Original authorization observation changed",
                    )?;
                }
                self.origin.require_current()?;
                self.response = Some(expected);
                self.confirmed_current = true;
                Ok(None)
            }
            .await;
            self.reason = match &result {
                Err(e) => Some(e.chars().take(1000).collect()),
                Ok(Some(_)) => {
                    Some("Original abort interrupted authorization; SQL not issued".into())
                }
                Ok(None) => None,
            };
            result
        }
    }
}
#[cfg(windows)]
pub use native::OriginalWorkerAuthorizationAttempt;
