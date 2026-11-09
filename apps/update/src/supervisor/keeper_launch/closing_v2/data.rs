//! Data validation only. Actor must separately retain the actual created peer.
use super::*;
fn need(ok: bool, message: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn stamp(s: &KeeperBridgeOwnerStampV2) -> bool {
    uuid(&s.owner_id)
        && (1..=winbridge_core::update::MAX_UPDATE_COUNTER).contains(&s.owner_epoch)
        && (25..=i32::MAX as u32).contains(&s.journal_schema)
}
fn next(
    before: &KeeperBridgeOwnerStampV2,
    after: &KeeperBridgeOwnerStampV2,
    target: u32,
    migration_only: bool,
) -> bool {
    let delta = if migration_only || target == before.journal_schema {
        1
    } else {
        2
    };
    stamp(after)
        && after.owner_id != before.owner_id
        && after.journal_schema == target
        && target >= before.journal_schema
        && (!migration_only || target > before.journal_schema)
        && before.owner_epoch.checked_add(delta) == Some(after.owner_epoch)
}
pub(super) fn validate(report: &KeeperBridgeClosingV2Report, ctx: &Context) -> Result<()> {
    let c = &ctx.creation;
    need(
        stamp(&ctx.before)
            && stamp(&ctx.original)
            && report.creation == *c
            && report.origin == ctx.origin
            && report.original_owner == ctx.original
            && report.token_sha256 == ctx.token_sha256
            && hash(&report.token_sha256)
            && (ctx.before.journal_schema..=i32::MAX as u32)
                .contains(&report.updater_journal_schema)
            && uuid(&report.closing_id)
            && uuid(&report.abort.request_id)
            && report.abort.session_id == c.session_id
            && report.abort.launch_id == c.launch_id
            && report.abort.envelope_sha256 == c.envelope_sha256
            && ![&c.session_id, &c.launch_id, &report.abort.request_id]
                .contains(&&report.closing_id)
            && report.abort.request_id != c.session_id
            && report.abort.request_id != c.launch_id
            && serde_json::to_vec(report).map_err(error)?.len() <= 65536,
        "V2 closing changed original creation/lineage/owner/abort correlation",
    )?;
    let confirmation = match &report.subject {
        KeeperBridgeClosingV2Subject::NoOwnerWrite {
            worker_confirmation_sha256,
            ..
        } => worker_confirmation_sha256,
        KeeperBridgeClosingV2Subject::OpenedWithoutAdmission {
            opening,
            worker_confirmation_sha256,
        } => {
            need(
                uuid(&opening.installation_id)
                    && hash(&opening.scope_sha256)
                    && opening.before == ctx.before
                    && stamp(&opening.current)
                    && hash(&opening.before_history_sha256)
                    && hash(&opening.current_history_sha256),
                "V2 opening changed original current owner/scope/history",
            )?;
            let ok = match opening.phase {
                KeeperBridgeOpeningPhaseV2::Unchanged => {
                    opening.current == ctx.before
                        && opening.before_history_sha256 == opening.current_history_sha256
                }
                KeeperBridgeOpeningPhaseV2::Migrated => next(
                    &ctx.before,
                    &opening.current,
                    report.updater_journal_schema,
                    true,
                ),
                KeeperBridgeOpeningPhaseV2::Claimed => {
                    next(
                        &ctx.before,
                        &opening.current,
                        report.updater_journal_schema,
                        false,
                    ) && (opening.current.journal_schema != ctx.before.journal_schema
                        || opening.before_history_sha256 == opening.current_history_sha256)
                }
            };
            need(
                ok,
                "V2 opening outcome does not match its own migration/claim formula",
            )?;
            worker_confirmation_sha256
        }
        KeeperBridgeClosingV2Subject::BeforeSourceAborted {
            update_id,
            owner,
            abort_record_sha256,
            root_record_sha256,
            worker_confirmation_sha256,
        } => {
            need(
                uuid(update_id)
                    && update_id != &ctx.keeper_update_id
                    && ctx.previous_update_id.as_ref() != Some(update_id)
                    && ![
                        &c.session_id,
                        &c.launch_id,
                        &report.abort.request_id,
                        &report.closing_id,
                    ]
                    .contains(&update_id)
                    && next(&ctx.before, owner, report.updater_journal_schema, false)
                    && hash(abort_record_sha256)
                    && hash(root_record_sha256),
                "V2 closing changed original admitted root/owner/abort receipts",
            )?;
            worker_confirmation_sha256
        }
    };
    need(
        hash(confirmation),
        "V2 closing worker confirmation digest invalid",
    )
}
