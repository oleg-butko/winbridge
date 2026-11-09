//! Actor lives in the original returned bridge, not a Worker/Registration cycle.
use super::*;

use super::super::super::authorization_correlation::AuthorizationCorrelation;
pub(super) struct AuthorizationListener {
    endpoint: String,
    listener: ipc::Listener,
    grant: AuthorizationCorrelation,
    #[cfg(feature = "update-validation")]
    fixture_capture_attempted: bool,
    #[cfg(feature = "update-validation")]
    fixture_parked: Option<fixture::Parked>,
}
impl AuthorizationListener {
    pub(super) fn grant_reserved(&self) -> bool {
        self.grant.is_reserved()
    }
    pub(super) fn bind(directory: &Path, session: &str) -> Result<Self> {
        let endpoint = ipc::endpoint(directory, session).map_err(|e| e.to_string())?;
        let listener = ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?;
        Ok(Self {
            endpoint,
            listener,
            grant: AuthorizationCorrelation::default(),
            #[cfg(feature = "update-validation")]
            fixture_capture_attempted: false,
            #[cfg(feature = "update-validation")]
            fixture_parked: None,
        })
    }
    pub(super) fn diagnostics(&self) -> serde_json::Value {
        #[cfg(feature = "update-validation")]
        let fixture = serde_json::json!({"captureAttempted":self.fixture_capture_attempted,
            "parked":self.fixture_parked.as_ref().map(|p|p.diagnostics()),"fixtureGrantSent":false});
        #[cfg(not(feature = "update-validation"))]
        let fixture = serde_json::Value::Null;
        serde_json::json!({"endpoint":self.endpoint,"originalGrantHeld":self.grant.is_reserved(),"fixture":fixture,"updaterJournalRead":false})
    }
}
impl WorkerUpdateBridge {
    /// One message at a time, owned by the same resident driver. Bind precedes
    /// Start. After a lost Start reply, observe its known Created result first.
    /// Cancellation/write loss retains listener/context and the original grant.
    pub async fn accept_original_worker_authorization(&mut self) -> Result<()> {
        let result = async {
            #[cfg(feature = "update-validation")]
            if self.authorization.as_ref().is_some_and(|s|s.fixture_capture_attempted) {
                return Err("Fixture captured the original authorization; retain SAME frame without granting".into());
            }
            self.context.require_current()?;
            let Stage::Attempt(a) = &self.stage else {
                return Err("Original bridge attempt missing".into());
            };
            let remaining = a.original_authorization_view()?.remaining_startup()?;
            let server = self
                .authorization
                .as_mut()
                .ok_or("Original authorization listener missing")?;
            let (mut stream, pid) = tokio::time::timeout(remaining, server.listener.accept())
                .await
                .map_err(|_| "Original authorization accept deadline expired")?
                .map_err(|e| e.to_string())?;
            // As in V2, reject a foreign peer before waiting for its frame and
            // spend only the SAME remaining startup budget, not a new IPC one.
            let view = a.original_authorization_view()?;
            view.require_actual_peer(pid)?;
            let bytes = tokio::time::timeout(view.remaining_startup()?, ipc::read_bytes(&mut stream))
                .await
                .map_err(|_| "Original authorization frame startup expired")?
                .map_err(|e| e.to_string())?;
            let parsed = serde_json::from_slice::<WorkerBridgeAuthorizationRequest>(&bytes);
            let response = (|| -> Result<WorkerBridgeAuthorizationResponse> {
                let q = parsed.as_ref().map_err(|e| e.to_string())?;
                self.context.require_current()?;
                let view = a.original_authorization_view()?;
                view.require_actual_peer(pid)?;
                let evidence = validate_worker_bridge_authorization(
                    view.input(),
                    view.creation(),
                    q,
                    pid,
                    crate::store::now_ms(),
                )?;
                self.context.require_current()?;
                view.require_actual_peer(pid)?;
                view.remaining_startup()?;
                // Before first write/await. Lost ACK cannot free this slot or
                // rebuild it from the serialized response on a subsequent call.
                server.grant.reserve(q, &evidence)?;
                Ok(WorkerBridgeAuthorizationResponse {
                    worker_bridge_authorization_version: WORKER_BRIDGE_AUTHORIZATION_CONTRACT,
                    request_id: Some(q.request_id.clone()),
                    result: WorkerBridgeAuthorizationResult::Authorized {
                        evidence: Box::new(evidence),
                    },
                })
            })();
            let accepted = response.is_ok();
            let response = response.unwrap_or_else(|message| WorkerBridgeAuthorizationResponse {
                worker_bridge_authorization_version: WORKER_BRIDGE_AUTHORIZATION_CONTRACT,
                request_id: parsed.as_ref().ok().map(|q| q.request_id.clone()),
                result: WorkerBridgeAuthorizationResult::Rejected { message },
            });
            let remaining = if accepted {
                a.original_authorization_view()?.remaining_startup()?
            } else {
                ipc::TIMEOUT
            };
            tokio::time::timeout(remaining, ipc::write(&mut stream, &response))
                .await
                .map_err(|_| "Original authorization ACK deadline expired; retain grant")?
                .map_err(|e| {
                    format!("Original authorization ACK unknown; retain same listener/grant: {e}")
                })?;
            if !accepted {
                return Err(
                    "Original worker authorization refused; original attempt retained".into(),
                );
            }
            self.context.require_current()
        }
        .await;
        self.retain(result)
    }
}

#[cfg(feature = "update-validation")]
mod fixture;
