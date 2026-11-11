//! Actual child only: bind V2 abort before requesting original worker authority.
use super::*;
use crate::bootstrap::bridge::{abort::AbortLatch, reentry::authorization};

#[must_use = "Retain original creator pins after failed V2 endpoint preparation"]
pub struct ReentryAuthorizationFailure {
    pub reason: String,
    original: Box<OriginalWorkerReentryAuthorizationAttempt>,
}
#[must_use = "Keep SAME original V2 creator/worker nonce/abort listener after unknown authorization"]
pub struct OriginalWorkerReentryAuthorizationAttempt {
    request: WorkerBridgeReentryAuthorizationRequest,
    response: Option<WorkerBridgeReentryAuthorizationEvidence>,
    confirmed_current: bool,
    attempted: bool,
    abort_listener: Option<ipc::Listener>,
    pre_sql_cleanup_listener: Option<ipc::Listener>,
    preparation_error: Option<String>,
    abort: AbortLatch,
    reason: Option<String>,
    // Physical original creator/process/input pins outlive every listener.
    original: OriginalKeeperReentryCreation,
}
impl OriginalKeeperReentryCreation {
    pub fn begin_worker_authorization(
        self,
    ) -> std::result::Result<
        Box<OriginalWorkerReentryAuthorizationAttempt>,
        Box<ReentryAuthorizationFailure>,
    > {
        let b = &self.envelope.original;
        let request = WorkerBridgeReentryAuthorizationRequest {
            worker_bridge_reentry_authorization_version:
                WORKER_BRIDGE_REENTRY_AUTHORIZATION_CONTRACT,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: b.worker.clone(),
            creation: self.evidence.clone(),
            token_sha256: b.token_sha256.clone(),
        };
        // Retain the actual scope BEFORE bind and every fallible post-check.
        // A failed post-bind deadline check must not discard its abort receiver.
        let mut attempt = Box::new(OriginalWorkerReentryAuthorizationAttempt {
            request,
            response: None,
            confirmed_current: false,
            attempted: false,
            abort_listener: None,
            pre_sql_cleanup_listener: None,
            preparation_error: None,
            abort: AbortLatch::default(),
            reason: None,
            original: self,
        });
        let prepared = (|| -> Result<()> {
            attempt.require_observation_scope()?;
            let b = &attempt.original.envelope.original;
            let endpoint = ipc::endpoint(
                &attempt.original.pins.runtime().join("update-state"),
                &updater_bridge_reentry_abort_endpoint_id(&b.launch_id),
            )
            .map_err(|e| e.to_string())?;
            attempt.abort_listener =
                Some(ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?);
            let endpoint = ipc::endpoint(
                &attempt.original.pins.runtime().join("update-state"),
                &updater_bridge_pre_sql_cleanup_v2_endpoint_id(&b.launch_id),
            )
            .map_err(|e| e.to_string())?;
            attempt.pre_sql_cleanup_listener =
                Some(ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?);
            attempt.original.require_current()
        })();
        match prepared {
            Ok(()) => Ok(attempt),
            Err(reason) => {
                attempt.preparation_error = Some(reason.clone());
                attempt.reason = Some(reason.clone());
                Err(Box::new(ReentryAuthorizationFailure {
                    reason,
                    original: attempt,
                }))
            }
        }
    }
    fn require_abort_peer(&self, pid: u32) -> Result<()> {
        // Abort-only observation survives startup expiry; it grants no new
        // startup/admission/Ready permission and does not replace original pins.
        self.pins
            .require_original(&self.envelope.original, self.pins.actual())?;
        self.pins.require_worker(pid)
    }
}
impl ReentryAuthorizationFailure {
    /// Same partially prepared scope only; no API retries endpoint binding or
    /// creates a new nonce. A bound abort receiver remains usable after expiry.
    pub fn into_original(self) -> Box<OriginalWorkerReentryAuthorizationAttempt> {
        self.original
    }
}
struct OriginalAbort {
    stream: ipc::Stream,
    request: UpdaterBridgeReentryAbortRequest,
}
async fn receive(
    original: &OriginalKeeperReentryCreation,
    mut stream: ipc::Stream,
    pid: u32,
) -> Option<OriginalAbort> {
    let parsed = async {
        original.require_abort_peer(pid)?;
        let q: UpdaterBridgeReentryAbortRequest =
            tokio::time::timeout(ipc::TIMEOUT, ipc::read(&mut stream))
                .await
                .map_err(|_| "V2 abort frame timeout")?
                .map_err(|e| e.to_string())?;
        authorization::validate_bridge_reentry_abort(&original.envelope, &original.evidence, &q)?;
        need(
            matches!(
                q.original.command,
                UpdaterBridgeAbortCommand::Request {} | UpdaterBridgeAbortCommand::Observe {}
            ),
            "V2 startup receiver only latches/observes abort; no cleanup permission",
        )?;
        original.require_abort_peer(pid)?;
        Ok::<_, String>(q)
    }
    .await;
    match parsed {
        Ok(request) => Some(OriginalAbort { stream, request }),
        Err(message) => {
            if let Ok(digest) = keeper_bridge_reentry_creation_sha256(&original.evidence) {
                let response = UpdaterBridgeReentryAbortResponse {
                    bridge_reentry_abort_version: UPDATER_BRIDGE_REENTRY_ABORT_CONTRACT,
                    creation_sha256: digest,
                    original: UpdaterBridgeAbortResponse {
                        bridge_abort_version: UPDATER_BRIDGE_ABORT_CONTRACT,
                        request_id: None,
                        result: UpdaterBridgeAbortResult::Rejected {
                            message: message.chars().take(1000).collect(),
                        },
                    },
                };
                let _ =
                    tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut stream, &response)).await;
            }
            None
        }
    }
}
impl OriginalWorkerReentryAuthorizationAttempt {
    pub(super) fn creation(&self) -> &KeeperBridgeReentryCreationEvidence {
        &self.original.evidence
    }
    pub(super) fn pre_sql_cleanup_receiver_bound(&self) -> bool {
        self.pre_sql_cleanup_listener.is_some()
    }
    pub(super) async fn accept_pre_sql_frame(&mut self) -> Result<Option<(ipc::Stream, u32)>> {
        enum Incoming {
            Abort(ipc::Stream, u32),
            Cleanup(ipc::Stream, u32),
        }
        let abort = self
            .abort_listener
            .as_mut()
            .ok_or("Original abort receiver missing")?;
        let cleanup = self
            .pre_sql_cleanup_listener
            .as_mut()
            .ok_or("Original pre-SQL receiver missing")?;
        let incoming = tokio::time::timeout(ipc::TIMEOUT, async {
            tokio::select! {biased;
                a=abort.accept()=>a.map(|(s,p)|Incoming::Abort(s,p)),
                c=cleanup.accept()=>c.map(|(s,p)|Incoming::Cleanup(s,p)),
            }
        })
        .await
        .map_err(|_| "Pre-SQL cleanup accept timeout; SAME resources retained")?
        .map_err(|e| e.to_string())?;
        match incoming {
            Incoming::Abort(stream, pid) => {
                self.handle_abort_stream(stream, pid).await?;
                Ok(None)
            }
            Incoming::Cleanup(stream, pid) => Ok(Some((stream, pid))),
        }
    }
    pub(crate) fn runtime_directory(&self) -> &Path {
        self.original.pins.runtime()
    }
    pub(super) fn require_observation_scope(&self) -> Result<()> {
        self.original
            .require_abort_peer(self.original.envelope.original.worker.process.process_id)
    }
    pub(super) fn require_prepared(&self) -> Result<()> {
        self.original.require_current()?;
        need(
            self.preparation_error.is_none()
                && self.abort_listener.is_some()
                && !self.abort.pending(),
            "Original V2 preparation failed or aborted; no replacement listeners",
        )
    }
    pub(super) fn remaining_startup(&self) -> Result<std::time::Duration> {
        self.original
            .pins
            .remaining(&self.original.envelope.original)
    }
    pub(super) fn abort_listener(&mut self) -> Result<&mut ipc::Listener> {
        self.abort_listener
            .as_mut()
            .ok_or("Original V2 abort receiver missing".into())
    }
    pub(super) async fn handle_abort_stream(
        &mut self,
        stream: ipc::Stream,
        pid: u32,
    ) -> Result<()> {
        let q = receive(&self.original, stream, pid)
            .await
            .ok_or("Original V2 abort refused")?;
        // Retain the latch BEFORE the ACK, including delivery failure/cancellation.
        let result = self.abort.receive(&q.request.original)?;
        self.confirmed_current = false;
        self.reason = Some("Original V2 abort pending; physical resources retained".into());
        reply(q, result).await
    }
    pub(super) fn require_worker_peer(&self, pid: u32) -> Result<()> {
        self.original.require_abort_peer(pid)
    }
    pub fn bootstrap(&self) -> &UpdaterBridgeReentryBootstrap {
        &self.original.envelope
    }
    pub fn evidence(&self) -> Option<&WorkerBridgeReentryAuthorizationEvidence> {
        self.response.as_ref()
    }
    pub(super) fn abort_binding(&self) -> Option<&UpdaterBridgeAbortBinding> {
        self.abort.binding()
    }
    pub fn abort_pending(&self) -> bool {
        self.abort.pending()
    }
    pub fn require_authorized_current(&self) -> Result<()> {
        self.original.require_current()?;
        need(
            self.preparation_error.is_none() && self.abort_listener.is_some(),
            "V2 endpoint preparation failed; retain SAME partial scope",
        )?;
        need(
            !self.abort.pending() && self.confirmed_current && self.response.is_some(),
            "V2 worker authorization unconfirmed/aborted; no admission",
        )
    }
    /// Same nonce forever. A cancelled refresh invalidates the usable local
    /// observation before any await. Abort is bound in the constructor.
    pub async fn refresh(&mut self) -> Result<()> {
        self.confirmed_current = false;
        self.attempted = true;
        self.reason = Some("V2 worker reply unconfirmed; retain SAME nonce/original scope".into());
        let result = async {
            need(
                !self.abort.pending(),
                "Original V2 abort latched; no authorization/SQL",
            )?;
            need(
                self.preparation_error.is_none(),
                "V2 endpoint preparation failed; no rebind or authorization retry",
            )?;
            self.original.require_current()?;
            let listener = self
                .abort_listener
                .as_mut()
                .ok_or("Original V2 abort receiver missing")?;
            let b = &self.original.envelope.original;
            let endpoint = ipc::endpoint(
                &self.original.pins.runtime().join("update-state"),
                &b.session_id,
            )
            .map_err(|e| e.to_string())?;
            let response = ipc::call_with_timeout::<_, WorkerBridgeReentryAuthorizationResponse>(
                &endpoint,
                b.worker.process.process_id,
                &self.request,
                self.original.pins.remaining(b)?,
            );
            tokio::pin!(response);
            let r = loop {
                tokio::select! {
                    r=&mut response=>break r.map_err(|e|e.to_string())?,
                    accepted=listener.accept()=>{
                        let (stream,pid)=accepted.map_err(|e|e.to_string())?;
                        if let Some(q)=receive(&self.original,stream,pid).await {
                            // BEFORE awaiting ACK; a lost ACK retains the latch.
                            let result=self.abort.receive(&q.request.original)?;
                            self.confirmed_current=false;
                            reply(q,result).await?;
                            return Err("Original V2 abort latched before SQL".into());
                        }
                        // Invalid frame: resume the SAME pending RPC future.
                    }
                }
            };
            self.original.require_current()?;
            let expected = authorization::accept_response(
                &self.original.envelope,
                &self.original.evidence,
                &self.request,
                r,
                crate::bootstrap::bridge::launch::clock()?,
            )?;
            need(
                self.response
                    .as_ref()
                    .is_none_or(|first| first == &expected),
                "V2 worker authorization observation changed",
            )?;
            self.original.require_current()?;
            self.response = Some(expected);
            self.confirmed_current = true;
            Ok(())
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s: &String| s.chars().take(1000).collect());
        result
    }
    /// Same endpoint and original physical peer after timeout/abort. This does
    /// not renew startup or authorize SQL/cleanup, even after normal expiry.
    pub async fn accept_abort(&mut self) -> Result<()> {
        let (stream, pid) = tokio::time::timeout(
            ipc::TIMEOUT,
            self.abort_listener
                .as_mut()
                .ok_or("Original V2 abort receiver missing; partial scope retained")?
                .accept(),
        )
        .await
        .map_err(|_| "V2 abort accept timeout; retain SAME listener")?
        .map_err(|e| e.to_string())?;
        self.handle_abort_stream(stream, pid).await
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"requestId":self.request.request_id,"attempted":self.attempted,"confirmedCurrent":self.confirmed_current,
            "abortReceiverBound":self.abort_listener.is_some(),"preSqlCleanupReceiverBound":self.pre_sql_cleanup_listener.is_some(),"preparationError":self.preparation_error,"abortPending":self.abort.pending(),"reason":self.reason,"updaterJournalRead":false,"runtimeApplied":false})
    }
}
async fn reply(mut q: OriginalAbort, result: UpdaterBridgeAbortResult) -> Result<()> {
    let response = UpdaterBridgeReentryAbortResponse {
        bridge_reentry_abort_version: UPDATER_BRIDGE_REENTRY_ABORT_CONTRACT,
        creation_sha256: q.request.creation_sha256,
        original: UpdaterBridgeAbortResponse {
            bridge_abort_version: UPDATER_BRIDGE_ABORT_CONTRACT,
            request_id: Some(q.request.original.binding.request_id),
            result,
        },
    };
    tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut q.stream, &response))
        .await
        .map_err(|_| "V2 abort ACK unknown; retain SAME latch/resources")?
        .map_err(|e| e.to_string())
}
