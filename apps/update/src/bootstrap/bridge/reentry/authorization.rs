//! V2 data consistency only; native worker/child custody is checked separately.
use super::*;

pub fn validate_worker_bridge_reentry_authorization(
    e: &UpdaterBridgeReentryBootstrap,
    expected: &KeeperBridgeReentryCreationEvidence,
    q: &WorkerBridgeReentryAuthorizationRequest,
    peer: u32,
    at: u64,
) -> Result<WorkerBridgeReentryAuthorizationEvidence> {
    validate_bridge_reentry_bootstrap(e)?;
    let b = &e.original;
    need(
        q.worker_bridge_reentry_authorization_version
            == WORKER_BRIDGE_REENTRY_AUTHORIZATION_CONTRACT
            && uuid(&q.request_id)
            && q.binding == b.worker
            && q.creation == *expected
            && q.token_sha256 == b.token_sha256
            && peer == expected.creation.process.process_id
            && at >= b.prepared_at_ms
            && at < b.startup_deadline_at_ms,
        "V2 worker authorization changed version/nonce/worker/child/lineage/budget",
    )?;
    // Nested V1 metadata stays data. Invoke the V2 consistency validator, never
    // the V1 creator/authorization constructor or parent-epoch formula.
    creation_data(e, expected, &q.request_id)?;
    Ok(WorkerBridgeReentryAuthorizationEvidence {
        worker: b.worker.clone(),
        creation: expected.clone(),
    })
}

pub(super) fn creation_data(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    nonce: &str,
) -> Result<()> {
    let b = &e.original;
    let q = KeeperBridgeReentryCreationRequest {
        keeper_bridge_reentry_creation_version: KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT,
        request_id: nonce.into(),
        binding: b.keeper.clone(),
        command: KeeperBridgeReentryCreationCommand::Attest {
            session_id: b.session_id.clone(),
            launch_id: b.launch_id.clone(),
            envelope_sha256: c.creation.envelope_sha256.clone(),
            token_sha256: b.token_sha256.clone(),
        },
    };
    validate_bridge_reentry_creation(
        &q,
        KeeperBridgeReentryCreationResponse {
            keeper_bridge_reentry_creation_version: KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT,
            request_id: Some(q.request_id.clone()),
            result: KeeperBridgeReentryCreationResult::Attested {
                evidence: Box::new(c.clone()),
            },
        },
        e,
        &c.creation.process,
    )?;
    Ok(())
}

#[cfg(test)]
pub(super) fn accept_response(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    q: &WorkerBridgeReentryAuthorizationRequest,
    r: WorkerBridgeReentryAuthorizationResponse,
    at: u64,
) -> Result<WorkerBridgeReentryAuthorizationEvidence> {
    need(
        r.worker_bridge_reentry_authorization_version
            == WORKER_BRIDGE_REENTRY_AUTHORIZATION_CONTRACT
            && r.request_id.as_ref() == Some(&q.request_id),
        "V2 worker reply changed version/nonce",
    )?;
    let WorkerBridgeReentryAuthorizationResult::Authorized { evidence } = r.result else {
        return Err("Original worker refused V2 authorization; no fallback or SQL".into());
    };
    let expected =
        validate_worker_bridge_reentry_authorization(e, c, q, c.creation.process.process_id, at)?;
    need(
        *evidence == expected,
        "V2 worker reply changed actual creator/lineage/worker",
    )?;
    Ok(expected)
}

pub fn validate_bridge_reentry_abort(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    q: &UpdaterBridgeReentryAbortRequest,
) -> Result<()> {
    need(
        q.bridge_reentry_abort_version == UPDATER_BRIDGE_REENTRY_ABORT_CONTRACT
            && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(c)?
            && q.original.bridge_abort_version == UPDATER_BRIDGE_ABORT_CONTRACT
            && hash(&q.original.token, 64)
            && crate::sha256(q.original.token.as_bytes()) == e.original.token_sha256,
        "V2 abort changed outer version/creator lineage/original token",
    )?;
    creation_data(e, c, &q.original.binding.request_id)?;
    super::super::abort::validate_binding(
        &e.original,
        &c.creation.envelope_sha256,
        &q.original.binding,
    )
}

pub(super) fn accept_abort_response(
    digest: &str,
    r: UpdaterBridgeReentryAbortResponse,
) -> Result<UpdaterBridgeAbortResponse> {
    need(
        r.bridge_reentry_abort_version == UPDATER_BRIDGE_REENTRY_ABORT_CONTRACT
            && r.creation_sha256 == digest,
        "V2 abort reply changed outer contract/original creation lineage",
    )?;
    Ok(r.original)
}
