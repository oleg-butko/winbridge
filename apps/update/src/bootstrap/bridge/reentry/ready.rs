//! Readiness data only; actual callers additionally retain the original child.
use super::*;

pub fn validate_bridge_reentry_ready(
    e: &UpdaterBridgeReentryBootstrap,
    creation: &KeeperBridgeReentryCreationEvidence,
    ready: &UpdaterBridgeReentryReady,
    at: u64,
) -> Result<()> {
    let b = &e.original;
    let q = WorkerBridgeReentryAuthorizationRequest {
        worker_bridge_reentry_authorization_version: WORKER_BRIDGE_REENTRY_AUTHORIZATION_CONTRACT,
        request_id: b.session_id.clone(),
        binding: b.worker.clone(),
        creation: creation.clone(),
        token_sha256: b.token_sha256.clone(),
    };
    validate_worker_bridge_reentry_authorization(
        e,
        creation,
        &q,
        creation.creation.process.process_id,
        at,
    )?;
    let current = &creation.reentry.current_owner;
    let epoch =
        current
            .owner_epoch
            .checked_add(if current.journal_schema == b.updater_journal_schema {
                1
            } else {
                2
            });
    let r = &ready.original;
    let closed_root = current
        .sql_closing
        .as_ref()
        .and_then(|old| match &old.subject {
            KeeperBridgeClosingSubject::BeforeSourceAborted { update_id, .. } => Some(update_id),
            KeeperBridgeClosingSubject::NoSqlAttempt { .. } => None,
        });
    need(
        ready.bridge_reentry_ready_version == UPDATER_BRIDGE_REENTRY_READY_CONTRACT
            && &ready.creation == creation
            && r.bridge_ready_version == UPDATER_BRIDGE_READY_CONTRACT
            && r.creation == creation.creation
            && r.worker == b.worker
            && r.request == b.request
            && r.original_owner_id == b.keeper_owner_id
            && r.original_owner_epoch == b.keeper_owner_epoch
            && r.from_schema == current.journal_schema
            && r.to_schema == b.updater_journal_schema
            && uuid(&r.owner_id)
            && r.owner_id != current.owner_id
            && r.owner_id != b.keeper_owner_id
            && epoch == Some(r.owner_epoch)
            && r.owner_epoch <= MAX
            && uuid(&r.update_id)
            && ![
                &b.session_id,
                &b.launch_id,
                &b.keeper.update_id,
                &b.keeper.launch_id,
                &b.keeper.generation,
                &e.previous.session_id,
                &e.previous.launch_id,
                &e.previous.abort_request_id,
            ]
            .contains(&&r.update_id)
            && closed_root != Some(&r.update_id)
            && r.admitted_at_ms >= b.prepared_at_ms
            && r.admitted_at_ms <= at
            && at < b.startup_deadline_at_ms
            && serde_json::to_vec(ready).map_err(|e| e.to_string())?.len() <= 65536,
        "V2 Ready changed original creator/request/current owner/migration or startup window",
    )
}
pub(super) fn accept_ready(
    e: &UpdaterBridgeReentryBootstrap,
    creation: &KeeperBridgeReentryCreationEvidence,
    q: &UpdaterBridgeReentryReadyRequest,
    r: UpdaterBridgeReentryReadyResponse,
    at: u64,
) -> Result<UpdaterBridgeReentryReady> {
    let b = &e.original;
    need(
        q.bridge_reentry_ready_version == UPDATER_BRIDGE_REENTRY_READY_CONTRACT
            && uuid(&q.request_id)
            && q.session_id == b.session_id
            && q.launch_id == b.launch_id
            && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(creation)?
            && q.token_sha256 == b.token_sha256
            && r.bridge_reentry_ready_version == UPDATER_BRIDGE_REENTRY_READY_CONTRACT
            && r.request_id.as_ref() == Some(&q.request_id),
        "V2 Ready changed version/correlation/creation/token; no V1 fallback",
    )?;
    let UpdaterBridgeReentryReadyResult::Ready { evidence } = r.result else {
        return Err("Original V2 updater refused Ready; retain SAME child".into());
    };
    validate_bridge_reentry_ready(e, creation, &evidence, at)?;
    Ok(*evidence)
}

/// Same original read-only observation survives a subsequent physical check
/// failure. A second valid but different COMMIT cannot replace the first one.
#[derive(Default)]
pub(super) struct ReadyClient {
    first: Option<Box<UpdaterBridgeReentryReady>>,
}
impl ReadyClient {
    pub(super) fn observed(&self) -> bool {
        self.first.is_some()
    }
    pub(super) fn accept(
        &mut self,
        input: &UpdaterBridgeReentryBootstrap,
        creation: &KeeperBridgeReentryCreationEvidence,
        query: &UpdaterBridgeReentryReadyRequest,
        response: UpdaterBridgeReentryReadyResponse,
        at: u64,
    ) -> Result<UpdaterBridgeReentryReady> {
        let ready = accept_ready(input, creation, query, response, at)?;
        need(
            self.first.as_deref().is_none_or(|first| first == &ready),
            "V2 Ready changed its first accepted COMMIT observation",
        )?;
        self.first = Some(Box::new(ready.clone()));
        Ok(ready)
    }
}

#[cfg(test)]
mod tests;
