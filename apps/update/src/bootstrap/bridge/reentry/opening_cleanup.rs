//! Data correlation only. Actual original peers and SQL proof remain native.
use super::*;
pub fn validate_opening_cleanup_challenge(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    abort: &UpdaterBridgeAbortBinding,
    q: &UpdaterBridgeOpeningCleanupV2Challenge,
) -> Result<()> {
    validate_bridge_reentry_bootstrap(e)?;
    super::require_creation_data(e, c, &c.creation.envelope_sha256, &c.creation.process)?;
    need(
        c.reentry.launch.phase == KeeperLaunchPhase::Created,
        "Opening cleanup cannot hide a confirmed Ready",
    )?;
    let b = &e.original;
    let o = &q.opening;
    let before = &c.reentry.current_owner;
    super::super::abort::validate_binding(b, &c.creation.envelope_sha256, abort)?;
    let ids = [
        &q.challenge_id,
        &q.closing_id,
        &abort.request_id,
        &b.session_id,
        &b.launch_id,
    ];
    need(
        ids.iter().all(|id| uuid(id))
            && (0..ids.len()).all(|i| ((i + 1)..ids.len()).all(|j| ids[i] != ids[j]))
            && q.abort == *abort
            && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(c)?
            && q.updater == c.creation.process
            && q.updater_journal_schema == b.updater_journal_schema
            && o.installation_id == b.request.expected.installation_id
            && o.scope_sha256 == b.request.expected.scope_sha256
            && o.before
                == KeeperBridgeOwnerStampV2 {
                    owner_id: before.owner_id.clone(),
                    owner_epoch: before.owner_epoch,
                    journal_schema: before.journal_schema,
                }
            && hash(&o.before_history_sha256, 64)
            && hash(&o.current_history_sha256, 64)
            && uuid(&o.current.owner_id)
            && (1..=MAX).contains(&o.current.owner_epoch)
            && (o.before.journal_schema..=i32::MAX as u32).contains(&b.updater_journal_schema),
        "Opening cleanup changed original creator/abort/current owner/installation/schema",
    )?;
    let delta = if o.before.journal_schema == b.updater_journal_schema {
        1
    } else {
        2
    };
    let changed = |n| {
        o.before.owner_epoch.checked_add(n) == Some(o.current.owner_epoch)
            && o.current.owner_id != o.before.owner_id
            && o.current.journal_schema == b.updater_journal_schema
    };
    let phase = match o.phase {
        KeeperBridgeOpeningPhaseV2::Unchanged => {
            o.current == o.before && o.before_history_sha256 == o.current_history_sha256
        }
        KeeperBridgeOpeningPhaseV2::Migrated => {
            o.before.journal_schema < b.updater_journal_schema && changed(1)
        }
        KeeperBridgeOpeningPhaseV2::Claimed => {
            changed(delta) && (delta == 2 || o.before_history_sha256 == o.current_history_sha256)
        }
    };
    need(
        phase && serde_json::to_vec(q).map_err(|e| e.to_string())?.len() <= 65536,
        "Opening cleanup phase is not its own no-admission migration/claim",
    )
}
pub fn validate_opening_cleanup_confirmation(
    e: &UpdaterBridgeReentryBootstrap,
    q: &UpdaterBridgeOpeningCleanupV2Challenge,
    w: &UpdaterBridgeOpeningCleanupV2Confirmation,
) -> Result<()> {
    need(
        w.challenge_sha256 == updater_bridge_opening_cleanup_v2_sha256(q)?
            && w.worker == e.original.worker
            && uuid(&w.observation_id)
            && w.observed_at_ms > 0
            && w.observed_at_ms <= MAX
            && ![
                &q.challenge_id,
                &q.closing_id,
                &q.abort.request_id,
                &q.abort.session_id,
                &q.abort.launch_id,
            ]
            .contains(&&w.observation_id),
        "Opening cleanup confirmation changed original worker/challenge/observation",
    )
}
#[cfg(any(windows, test))]
pub(super) fn report(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    q: &UpdaterBridgeOpeningCleanupV2Challenge,
    w: &UpdaterBridgeOpeningCleanupV2Confirmation,
) -> Result<KeeperBridgeClosingV2Report> {
    validate_opening_cleanup_challenge(e, c, &q.abort, q)?;
    validate_opening_cleanup_confirmation(e, q, w)?;
    let b = &e.original;
    Ok(KeeperBridgeClosingV2Report {
        closing_id: q.closing_id.clone(),
        creation: c.creation.clone(),
        origin: KeeperBridgeClosingOriginV2::Reentry {
            creation_sha256: q.creation_sha256.clone(),
            previous: e.previous.clone(),
            previous_report_sha256: e.previous_report_sha256.clone(),
        },
        original_owner: KeeperBridgeOwnerStampV2 {
            owner_id: b.keeper_owner_id.clone(),
            owner_epoch: b.keeper_owner_epoch,
            journal_schema: b.original_journal_schema,
        },
        updater_journal_schema: b.updater_journal_schema,
        abort: q.abort.clone(),
        token_sha256: b.token_sha256.clone(),
        subject: KeeperBridgeClosingV2Subject::OpenedWithoutAdmission {
            opening: q.opening.clone(),
            worker_confirmation_sha256: updater_bridge_opening_cleanup_v2_sha256(w)?,
        },
    })
}
#[cfg(any(windows, test))]
mod memory;
#[cfg(any(windows, test))]
pub(super) use memory::Client;
#[cfg(test)]
pub(super) use memory::Producer;
#[cfg(test)]
mod tests;
