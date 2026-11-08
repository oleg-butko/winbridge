//! Retained by the original worker session, bound before input/Start.
use super::*;
use crate::update_control::bootstrap::authorization_correlation::ReentryAuthorizationCorrelation;

pub(super) struct ReentryAuthorizationListener {
    listener: ipc::Listener,
    endpoint: String,
    grant: ReentryAuthorizationCorrelation,
}
impl ReentryAuthorizationListener {
    pub(super) fn bind(directory: &Path, session: &str) -> Result<Self> {
        let endpoint = ipc::endpoint(directory, session).map_err(|e| e.to_string())?;
        let listener = ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?;
        Ok(Self {
            listener,
            endpoint,
            grant: ReentryAuthorizationCorrelation::default(),
        })
    }
    pub(super) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"endpoint":self.endpoint,"originalV2GrantHeld":self.grant.is_reserved(),"updaterJournalRead":false})
    }
}
impl WorkerReentrySession {
    /// The same grant is reserved before ACK. Cancellation/ACK loss retains it;
    /// refresh uses the same nonce and cannot authorize another process/input.
    pub async fn accept_original_worker_authorization(&mut self) -> Result<()> {
        self.require_current()?;
        let witness = self.previous.attempt.original_closing_witness()?;
        let attempt = self.attempt.as_ref().ok_or("Original V2 attempt missing")?;
        let remaining = attempt.authorization_view(&witness)?.remaining_startup()?;
        let server = self
            .authorization
            .as_mut()
            .ok_or("Original V2 listener missing")?;
        let (mut stream, pid) = tokio::time::timeout(remaining, server.listener.accept())
            .await
            .map_err(|_| "V2 authorization accept startup expired")?
            .map_err(|e| e.to_string())?;
        // Reject another peer before waiting for its frame.
        let view = attempt.authorization_view(&witness)?;
        view.require_actual_peer(pid)?;
        let bytes = tokio::time::timeout(view.remaining_startup()?, ipc::read_bytes(&mut stream))
            .await
            .map_err(|_| "V2 authorization frame startup expired")?
            .map_err(|e| e.to_string())?;
        let parsed = serde_json::from_slice::<WorkerBridgeReentryAuthorizationRequest>(&bytes);
        let response = (|| -> Result<WorkerBridgeReentryAuthorizationResponse> {
            let q = parsed.as_ref().map_err(|e| e.to_string())?;
            self.context.require_current()?;
            let view = attempt.authorization_view(&witness)?;
            view.require_actual_peer(pid)?;
            let evidence = validate_worker_bridge_reentry_authorization(
                view.input(),
                view.creation(),
                q,
                pid,
                crate::store::now_ms(),
            )?;
            self.context.require_current()?;
            view.require_actual_peer(pid)?;
            view.remaining_startup()?;
            server.grant.reserve(q, &evidence)?;
            Ok(WorkerBridgeReentryAuthorizationResponse {
                worker_bridge_reentry_authorization_version:
                    WORKER_BRIDGE_REENTRY_AUTHORIZATION_CONTRACT,
                request_id: Some(q.request_id.clone()),
                result: WorkerBridgeReentryAuthorizationResult::Authorized {
                    evidence: Box::new(evidence),
                },
            })
        })();
        let accepted = response.is_ok();
        let response =
            response.unwrap_or_else(|message| WorkerBridgeReentryAuthorizationResponse {
                worker_bridge_reentry_authorization_version:
                    WORKER_BRIDGE_REENTRY_AUTHORIZATION_CONTRACT,
                request_id: parsed.as_ref().ok().map(|q| q.request_id.clone()),
                result: WorkerBridgeReentryAuthorizationResult::Rejected {
                    message: message.chars().take(1000).collect(),
                },
            });
        let remaining = attempt.authorization_view(&witness)?.remaining_startup()?;
        tokio::time::timeout(remaining, ipc::write(&mut stream, &response))
            .await
            .map_err(|_| "V2 authorization ACK unconfirmed; retain SAME grant")?
            .map_err(|e| e.to_string())?;
        if !accepted {
            return Err("Original V2 authorization refused; retain SAME session".into());
        }
        self.require_current()
    }
}
