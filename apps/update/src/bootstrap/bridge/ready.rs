//! Frozen data validation; live producers/clients additionally retain native
//! original scope, actual peer handles and a known new admission COMMIT.
use super::*;

pub fn validate_bridge_ready(
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    ready: &UpdaterBridgeReady,
    at: u64,
) -> Result<()> {
    validate_bridge_bootstrap(e)?;
    let epoch = e.keeper_owner_epoch.checked_add(
        if e.original_journal_schema == e.updater_journal_schema {
            1
        } else {
            2
        },
    );
    need(
        ready.bridge_ready_version == UPDATER_BRIDGE_READY_CONTRACT
            && &ready.creation == creation
            && ready.worker == e.worker
            && ready.request == e.request
            && ready.original_owner_id == e.keeper_owner_id
            && ready.original_owner_epoch == e.keeper_owner_epoch
            && ready.from_schema == e.original_journal_schema
            && ready.to_schema == e.updater_journal_schema
            && uuid(&ready.owner_id)
            && ready.owner_id != e.keeper_owner_id
            && epoch == Some(ready.owner_epoch)
            && ready.owner_epoch <= MAX
            && uuid(&ready.update_id)
            && ![
                &e.session_id,
                &e.launch_id,
                &e.keeper.update_id,
                &e.keeper.launch_id,
                &e.keeper.generation,
            ]
            .contains(&&ready.update_id)
            && ready.admitted_at_ms >= e.prepared_at_ms
            && ready.admitted_at_ms <= at
            && at < e.startup_deadline_at_ms
            && serde_json::to_vec(ready).map_err(|e| e.to_string())?.len() <= 32 * 1024,
        "Ready differs from original creation/request/worker/migration/owner/budget",
    )?;
    // Check the creation's own frozen bindings as well; no peer permit here.
    let q = WorkerBridgeAuthorizationRequest {
        worker_bridge_authorization_version: WORKER_BRIDGE_AUTHORIZATION_CONTRACT,
        request_id: e.session_id.clone(),
        binding: e.worker.clone(),
        creation: creation.clone(),
        token_sha256: e.token_sha256.clone(),
    };
    validate_worker_bridge_authorization(e, creation, &q, creation.process.process_id, at)?;
    Ok(())
}
pub(super) fn accept_ready(
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    q: &UpdaterBridgeReadyRequest,
    r: UpdaterBridgeReadyResponse,
    at: u64,
) -> Result<UpdaterBridgeReady> {
    need(
        q.bridge_ready_version == UPDATER_BRIDGE_READY_CONTRACT
            && uuid(&q.request_id)
            && q.session_id == e.session_id
            && q.launch_id == e.launch_id
            && q.token_sha256 == e.token_sha256
            && r.bridge_ready_version == UPDATER_BRIDGE_READY_CONTRACT
            && r.request_id.as_ref() == Some(&q.request_id),
        "Ready request/reply changed original correlation/session/token/version",
    )?;
    let UpdaterBridgeReadyResult::Ready { evidence } = r.result else {
        return Err("Original fresh updater refused Ready; no confirmation/Handoff".into());
    };
    validate_bridge_ready(e, creation, &evidence, at)?;
    Ok(*evidence)
}
