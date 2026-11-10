//! Data checks only. Native producer must separately prove sql_attempted=false
//! on the SAME retained actor, latched abort and the actual original worker peer.
use super::*;

fn require_created_context(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    abort: &UpdaterBridgeAbortBinding,
) -> Result<()> {
    validate_bridge_reentry_bootstrap(e)?;
    super::require_creation_data(e, c, &c.creation.envelope_sha256, &c.creation.process)?;
    super::super::abort::validate_binding(&e.original, &c.creation.envelope_sha256, abort)?;
    need(
        c.reentry.launch.phase == KeeperLaunchPhase::Created,
        "Pre-SQL cleanup cannot hide Ready",
    )
}

pub fn validate_pre_sql_cleanup_challenge(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    abort: &UpdaterBridgeAbortBinding,
    q: &UpdaterBridgePreSqlCleanupV2Challenge,
) -> Result<()> {
    require_created_context(e, c, abort)?;
    let ids = [
        &q.challenge_id,
        &q.closing_id,
        &abort.request_id,
        &e.original.session_id,
        &e.original.launch_id,
    ];
    let old = &c.reentry.current_owner;
    need(
        ids.iter().all(|id| uuid(id))
            && (0..ids.len()).all(|i| ((i + 1)..ids.len()).all(|j| ids[i] != ids[j]))
            && q.abort == *abort
            && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(c)?
            && q.updater == c.creation.process
            && q.updater_journal_schema == e.original.updater_journal_schema
            && q.current_owner
                == (KeeperBridgeOwnerStampV2 {
                    owner_id: old.owner_id.clone(),
                    owner_epoch: old.owner_epoch,
                    journal_schema: old.journal_schema,
                })
            && serde_json::to_vec(q).map_err(|e| e.to_string())?.len() <= 65536,
        "Pre-SQL cleanup changed original creation/abort/current owner/schema or hid Ready",
    )
}

pub fn validate_pre_sql_cleanup_confirmation(
    e: &UpdaterBridgeReentryBootstrap,
    q: &UpdaterBridgePreSqlCleanupV2Challenge,
    w: &UpdaterBridgePreSqlCleanupV2Confirmation,
) -> Result<()> {
    // Deliberately no startup-deadline check: expired startup may clean up, but
    // these data checks never grant SQL/admission/Ready or another launch.
    need(
        w.challenge_sha256 == updater_bridge_pre_sql_cleanup_v2_sha256(q)?
            && w.worker == e.original.worker
            && uuid(&w.observation_id)
            && (e.original.prepared_at_ms..=MAX).contains(&w.observed_at_ms)
            && w.observed_at_ms > 0
            && ![
                &q.challenge_id,
                &q.closing_id,
                &q.abort.request_id,
                &q.abort.session_id,
                &q.abort.launch_id,
            ]
            .contains(&&w.observation_id),
        "Pre-SQL confirmation changed original worker/challenge/observation",
    )
}

#[cfg(any(windows, test))]
mod memory;
#[cfg(test)]
mod tests;
#[cfg(any(windows, test))]
pub(super) use memory::Producer;
#[cfg(any(windows, test))]
mod client;
#[cfg(any(windows, test))]
pub(super) use client::Client;

#[cfg(any(windows, test))]
pub(super) fn report(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    q: &UpdaterBridgePreSqlCleanupV2Challenge,
    w: &UpdaterBridgePreSqlCleanupV2Confirmation,
) -> Result<KeeperBridgeClosingV2Report> {
    validate_pre_sql_cleanup_challenge(e, c, &q.abort, q)?;
    validate_pre_sql_cleanup_confirmation(e, q, w)?;
    Ok(KeeperBridgeClosingV2Report {
        closing_id: q.closing_id.clone(),
        creation: c.creation.clone(),
        origin: KeeperBridgeClosingOriginV2::Reentry {
            creation_sha256: q.creation_sha256.clone(),
            previous: e.previous.clone(),
            previous_report_sha256: e.previous_report_sha256.clone(),
        },
        original_owner: KeeperBridgeOwnerStampV2 {
            owner_id: e.original.keeper_owner_id.clone(),
            owner_epoch: e.original.keeper_owner_epoch,
            journal_schema: e.original.original_journal_schema,
        },
        updater_journal_schema: q.updater_journal_schema,
        abort: q.abort.clone(),
        token_sha256: e.original.token_sha256.clone(),
        subject: KeeperBridgeClosingV2Subject::NoOwnerWrite {
            sql_attempted: false,
            worker_confirmation_sha256: updater_bridge_pre_sql_cleanup_v2_sha256(w)?,
        },
    })
}
