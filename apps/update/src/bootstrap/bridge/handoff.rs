//! Frozen consistency, never a replacement for original live peer/owner custody.
use super::*;
pub fn validate_bridge_handoff_binding(
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    ready: &UpdaterBridgeReady,
    binding: &UpdaterBridgeHandoffBinding,
    at: u64,
) -> Result<()> {
    validate_bridge_ready(e, creation, ready, at)?;
    let k = &binding.keeper;
    need(
        uuid(&binding.request_id)
            && binding.session_id == e.session_id
            && binding.launch_id == e.launch_id
            && binding.ready_sha256 == updater_bridge_ready_sha256(ready)?
            && binding.token_sha256 == e.token_sha256
            && k.phase == KeeperLaunchPhase::ReadyConfirmed
            && k.launch_id == e.launch_id
            && k.ticket_sha256 == creation.ticket_sha256
            && k.process.as_ref() == Some(&creation.process)
            && k.expires_at_ms == e.startup_deadline_at_ms
            && k.reason.as_ref().is_none_or(|v| text(v, 4096)),
        "Handoff differs from original Ready/keeper confirmation/session/token/budget",
    )
}
pub(super) fn accept_handoff(
    q: &UpdaterBridgeHandoffRequest,
    response: UpdaterBridgeHandoffResponse,
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    ready: &UpdaterBridgeReady,
    at: u64,
) -> Result<Option<UpdaterBridgeHandoffReceipt>> {
    need(
        q.bridge_handoff_version == UPDATER_BRIDGE_HANDOFF_CONTRACT
            && response.bridge_handoff_version == UPDATER_BRIDGE_HANDOFF_CONTRACT
            && response.request_id.as_ref() == Some(&q.binding.request_id),
        "Handoff reply changed original version/nonce",
    )?;
    match response.result {
        UpdaterBridgeHandoffResult::Committed { receipt } => {
            validate_bridge_handoff_binding(
                e,
                creation,
                ready,
                &q.binding,
                receipt.committed_at_ms,
            )?;
            need(
                receipt.binding == q.binding
                    && receipt.ready == *ready
                    && receipt.committed_at_ms >= ready.admitted_at_ms
                    && receipt.committed_at_ms <= at
                    && receipt.committed_at_ms < e.startup_deadline_at_ms,
                "Handoff receipt changed original binding/Ready/budget",
            )?;
            Ok(Some(*receipt))
        }
        UpdaterBridgeHandoffResult::Pending {} => {
            validate_bridge_handoff_binding(e, creation, ready, &q.binding, ready.admitted_at_ms)?;
            Ok(None)
        }
        UpdaterBridgeHandoffResult::Rejected { .. } => {
            Err("Original fresh updater refused Handoff; retain same attempt".into())
        }
    }
}
