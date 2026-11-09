//! Validation-only parking, never an authorization grant or a wire command.
//! A real frame proves the child's early abort receiver is already bound. Keep
//! the SAME accepted stream/request before checks; abort can then precede SQL.
use super::*;

pub(super) struct Parked {
    stream: ipc::Stream,
    peer: u32,
    request: Option<WorkerBridgeAuthorizationRequest>,
    validated: bool,
}
impl Parked {
    pub(super) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"peerPid":self.peer,"requestId":self.request.as_ref().map(|q|&q.request_id),"validated":self.validated,"replySent":false})
    }
}
impl WorkerUpdateBridge {
    /// Trusted native fixture only. No endpoint rebind, grant, response or SQL.
    /// A failure retains the same partially accepted frame; never call again.
    /// Normal authorization is disabled once this capture has been attempted.
    pub async fn park_original_authorization_for_fixture(&mut self) -> Result<()> {
        let result = async {
            self.context.require_current()?;
            let Stage::Attempt(attempt) = &self.stage else {
                return Err("Original fixture bridge attempt missing".into());
            };
            let remaining = attempt.original_authorization_view()?.remaining_startup()?;
            let server = self
                .authorization
                .as_mut()
                .ok_or("Original fixture listener missing")?;
            if server.fixture_capture_attempted || server.grant.is_reserved() {
                return Err(
                    "Original fixture capture/grant already attempted; retain SAME resources"
                        .into(),
                );
            }
            server.fixture_capture_attempted = true; // BEFORE accept/await.
            let (stream, peer) = tokio::time::timeout(remaining, server.listener.accept())
                .await
                .map_err(|_| "Original fixture authorization accept expired")?
                .map_err(|e| e.to_string())?;
            server.fixture_parked = Some(Parked {
                stream,
                peer,
                request: None,
                validated: false,
            });
            let parked = server.fixture_parked.as_mut().unwrap();
            let view = attempt.original_authorization_view()?;
            view.require_actual_peer(parked.peer)?;
            let bytes = tokio::time::timeout(
                view.remaining_startup()?,
                ipc::read_bytes(&mut parked.stream),
            )
            .await
            .map_err(|_| "Original fixture authorization read expired; SAME stream retained")?
            .map_err(|e| e.to_string())?;
            parked.request = Some(
                serde_json::from_slice(&bytes)
                    .map_err(|_| "Original fixture authorization fields invalid")?,
            );
            self.context.require_current()?;
            let view = attempt.original_authorization_view()?;
            view.require_actual_peer(parked.peer)?;
            // Pure consistency validation only. Do not reserve the grant or send
            // this data as Authorized; the real original context stays on self.
            validate_worker_bridge_authorization(
                view.input(),
                view.creation(),
                parked.request.as_ref().unwrap(),
                parked.peer,
                crate::store::now_ms(),
            )?;
            self.context.require_current()?;
            view.require_actual_peer(parked.peer)?;
            view.remaining_startup()?;
            parked.validated = true;
            Ok(())
        }
        .await;
        self.retain(result)
    }
}
