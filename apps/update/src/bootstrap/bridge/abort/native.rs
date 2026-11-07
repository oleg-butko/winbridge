//! Only actual original peer/pins can produce this non-serializable request.
use super::*;
use winbridge_transport::supervisor as ipc;

pub(in crate::bootstrap::bridge) struct OriginalAbortRequest {
    stream: ipc::Stream,
    request: UpdaterBridgeAbortRequest,
}
impl OriginalAbortRequest {
    pub(in crate::bootstrap::bridge) fn request(&self) -> &UpdaterBridgeAbortRequest {
        &self.request
    }
    pub(in crate::bootstrap::bridge) async fn reply(
        mut self,
        result: UpdaterBridgeAbortResult,
    ) -> Result<()> {
        let response = UpdaterBridgeAbortResponse {
            bridge_abort_version: UPDATER_BRIDGE_ABORT_CONTRACT,
            request_id: Some(self.request.binding.request_id),
            result,
        };
        tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut self.stream, &response))
            .await
            .map_err(|_| "Original abort ACK unconfirmed; same latch/resources retained")?
            .map_err(|e| e.to_string())
    }
}

/// Call only AFTER selecting this accepted connection, so another ready channel
/// cannot cancel a partially read frame. Invalid frames do not interrupt the
/// SAME pinned pending authorization future or mint a latch.
pub(in crate::bootstrap::bridge) async fn receive_original(
    original: &OriginalKeeperCreation,
    mut stream: ipc::Stream,
    pid: u32,
    request_only: bool,
) -> Option<OriginalAbortRequest> {
    let accepted = async {
        original.require_abort_peer(pid)?;
        let q: UpdaterBridgeAbortRequest =
            tokio::time::timeout(ipc::TIMEOUT, ipc::read(&mut stream))
                .await
                .map_err(|_| "Abort frame timeout")?
                .map_err(|e| e.to_string())?;
        let e = original.bootstrap();
        validate_binding(e, &original.evidence().envelope_sha256, &q.binding)?;
        need(
            q.bridge_abort_version == UPDATER_BRIDGE_ABORT_CONTRACT
                && hash(&q.token, 64)
                && crate::sha256(q.token.as_bytes()) == e.token_sha256,
            "Abort version/original token rejected",
        )?;
        need(
            !request_only || q.command == UpdaterBridgeAbortCommand::Request {},
            "No original abort request to observe during authorization",
        )?;
        original.require_abort_peer(pid)?;
        Ok::<_, String>(q)
    }
    .await;
    match accepted {
        Ok(request) => Some(OriginalAbortRequest { stream, request }),
        Err(message) => {
            let response = UpdaterBridgeAbortResponse {
                bridge_abort_version: UPDATER_BRIDGE_ABORT_CONTRACT,
                request_id: None,
                result: UpdaterBridgeAbortResult::Rejected {
                    message: message.chars().take(1000).collect(),
                },
            };
            let _ = tokio::time::timeout(ipc::TIMEOUT, ipc::write(&mut stream, &response)).await;
            None
        }
    }
}
