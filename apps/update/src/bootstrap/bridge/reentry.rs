//! Explicit V2 input/data validation. Native custody has a separate constructor.
use super::*;

pub fn validate_bridge_reentry_bootstrap(e: &UpdaterBridgeReentryBootstrap) -> Result<()> {
    validate_bridge_bootstrap(&e.original)?;
    let b = &e.previous;
    let n = &e.original;
    need(
        e.reentry_version == KEEPER_BRIDGE_REENTRY_CONTRACT
            && e.original.original_journal_schema >= 25
            && [&b.session_id, &b.launch_id, &b.abort_request_id]
                .into_iter()
                .all(|s| uuid(s))
            && b.session_id != b.launch_id
            && b.abort_request_id != b.session_id
            && b.abort_request_id != b.launch_id
            && [&b.session_id, &b.launch_id, &b.abort_request_id]
                .into_iter()
                .all(|s| s != &n.session_id && s != &n.launch_id)
            && hash(&b.ticket_sha256, 64)
            && hash(&b.envelope_sha256, 64)
            && hash(&e.previous_report_sha256, 64),
        "Reentry bootstrap changed version/previous correlation or reuses a closed attempt",
    )?;
    need(
        serde_json::to_vec(e).map_err(|e| e.to_string())?.len() <= 65536,
        "Reentry wrapper exceeds original input limit",
    )
}
fn current_owner(
    e: &UpdaterBridgeBootstrap,
    o: &KeeperBridgeCurrentOwner,
    actual: &SupervisorProcess,
) -> Result<()> {
    need(
        uuid(&o.owner_id)
            && (1..=MAX).contains(&o.owner_epoch)
            && (e.original_journal_schema..=e.updater_journal_schema).contains(&o.journal_schema),
        "Reentry current owner/schema is invalid or requires a downgrade",
    )?;
    let Some(r) = &o.sql_closing else {
        return need(
            o.owner_id == e.keeper_owner_id
                && o.owner_epoch == e.keeper_owner_epoch
                && o.journal_schema == e.original_journal_schema,
            "No SQL closing receipt can establish a different current database owner",
        );
    };
    let c = &r.creation;
    need(
        r.original_owner_id == e.keeper_owner_id
            && r.original_owner_epoch == e.keeper_owner_epoch
            && r.original_journal_schema == e.original_journal_schema
            && uuid(&r.closing_id)
            && r.closing_id != c.session_id
            && r.closing_id != c.launch_id
            && r.closing_id != r.abort.request_id
            && c.expires_at_ms > 0
            && c.expires_at_ms <= MAX
            && [&c.session_id, &c.launch_id, &r.abort.request_id]
                .into_iter()
                .all(|s| uuid(s))
            && r.abort.session_id == c.session_id
            && r.abort.launch_id == c.launch_id
            && r.abort.envelope_sha256 == c.envelope_sha256
            && hash(&c.envelope_sha256, 64)
            && hash(&c.ticket_sha256, 64)
            && hash(&r.token_sha256, 64)
            && file_valid(&c.image, 256 * 1024 * 1024)
            && file_valid(&c.config, 65536)
            && text(&c.excluded_job, 1024)
            && c.excluded_job != e.keeper.job_name
            && c.process != *actual
            && c.session_id != e.session_id
            && c.launch_id != e.launch_id
            && process(&c.process)
            && c.process != e.worker.process
            && c.process != e.keeper.coordinator
            && c.process.host_id == e.worker.process.host_id
            && c.process.session_id == e.worker.process.session_id,
        "Reentry SQL closing changed historical parent/creation/abort correlation",
    )?;
    match &r.subject {
        KeeperBridgeClosingSubject::BeforeSourceAborted {
            update_id,
            owner_id,
            owner_epoch,
            updater_journal_schema,
            abort_record_sha256,
            root_record_sha256,
            worker_confirmation_sha256,
        } => need(
            uuid(update_id)
                && owner_id == &o.owner_id
                && *owner_epoch == o.owner_epoch
                && *updater_journal_schema == o.journal_schema
                && o.owner_id != e.keeper_owner_id
                && o.owner_epoch > e.keeper_owner_epoch
                && hash(abort_record_sha256, 64)
                && hash(root_record_sha256, 64)
                && hash(worker_confirmation_sha256, 64),
            "Reentry current owner differs from the last actual SQL closing receipts",
        ),
        KeeperBridgeClosingSubject::NoSqlAttempt { .. } => {
            Err("No-SQL closing cannot replace the last actual SQL-owner receipt".into())
        }
    }
}
/// Data consistency only. Neither this returned DTO nor saved status grants
/// creator/worker/SQL authority; native callers retain actual process/file pins.
pub fn validate_bridge_reentry_creation(
    q: &KeeperBridgeReentryCreationRequest,
    r: KeeperBridgeReentryCreationResponse,
    e: &UpdaterBridgeReentryBootstrap,
    actual: &SupervisorProcess,
) -> Result<KeeperBridgeReentryCreationEvidence> {
    validate_bridge_reentry_bootstrap(e)?;
    let b = &e.original;
    need(
        q.keeper_bridge_reentry_creation_version == KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT
            && q.binding == b.keeper
            && uuid(&q.request_id)
            && r.keeper_bridge_reentry_creation_version == KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT
            && r.request_id.as_ref() == Some(&q.request_id),
        "Reentry creation changed version/original keeper/response correlation",
    )?;
    let KeeperBridgeReentryCreationCommand::Attest {
        session_id,
        launch_id,
        envelope_sha256,
        token_sha256,
    } = &q.command
    else {
        return Err("Reentry child attestation required".into());
    };
    need(
        session_id == &b.session_id
            && launch_id == &b.launch_id
            && hash(envelope_sha256, 64)
            && token_sha256 == &b.token_sha256,
        "Reentry attestation request changed original input/token/session",
    )?;
    let KeeperBridgeReentryCreationResult::Attested { evidence } = r.result else {
        return Err("Original keeper refused V2 creation; no V1 fallback".into());
    };
    require_creation_data(e, &evidence, envelope_sha256, actual)?;
    Ok(*evidence)
}

mod files;
pub use self::files::{ForwardReentryUpdater, PreparedReentryFiles};
/// Shared data validation; no IPC, startup renewal or native authority constructor.
fn require_creation_data(
    e: &UpdaterBridgeReentryBootstrap,
    evidence: &KeeperBridgeReentryCreationEvidence,
    envelope_sha256: &str,
    actual: &SupervisorProcess,
) -> Result<()> {
    let b = &e.original;
    let c = &evidence.creation;
    let s = &evidence.reentry;
    need(
        hash(envelope_sha256, 64)
            && evidence.original_owner_id == b.keeper_owner_id
            && evidence.original_owner_epoch == b.keeper_owner_epoch
            && evidence.original_journal_schema == b.original_journal_schema
            && s.previous == e.previous
            && s.previous_report_sha256 == e.previous_report_sha256
            && s.launch.launch_id == b.launch_id
            && s.launch.process.as_ref() == Some(actual)
            && matches!(
                s.launch.phase,
                KeeperLaunchPhase::Created | KeeperLaunchPhase::ReadyConfirmed
            )
            && s.launch.reason.is_none()
            && s.launch.expires_at_ms == b.startup_deadline_at_ms
            && s.launch.ticket_sha256 == c.ticket_sha256
            && hash(&c.ticket_sha256, 64)
            && c.ticket_sha256 != e.previous.ticket_sha256
            && c.session_id == b.session_id
            && c.launch_id == b.launch_id
            && c.envelope_sha256.as_str() == envelope_sha256
            && c.process == *actual
            && process(actual)
            && actual != &b.worker.process
            && actual != &b.keeper.coordinator
            && actual.host_id == b.worker.process.host_id
            && actual.session_id == b.worker.process.session_id
            && c.expires_at_ms == b.startup_deadline_at_ms
            && c.image == b.image
            && c.config == b.updater_config
            && c.excluded_job == b.excluded_job
            && c.predecessor == b.predecessor,
        "Reentry creator evidence changed historical parent/new ticket/input/process/budget",
    )?;
    current_owner(b, &s.current_owner, actual)
}

#[cfg(windows)]
mod native;
#[cfg(windows)]
pub use native::{
    begin_reentry_attestation, OriginalKeeperReentryCreation, OriginalReentryAdmission,
    OriginalReentryAttestation, OriginalWorkerReentryAuthorizationAttempt,
    ReentryAttestationFailure, ReentryAuthorizationFailure,
};
#[cfg(test)]
mod tests;

mod authorization;
pub use self::authorization::{
    validate_bridge_reentry_abort, validate_worker_bridge_reentry_authorization,
};

#[cfg(any(windows, test))]
mod exchange;

#[cfg(windows)]
mod launch;
#[cfg(windows)]
pub use self::launch::{ReentryAuthorizationView, ReentryLaunchAttempt, ReentryLaunchFailure};

mod ready;
pub use self::ready::validate_bridge_reentry_ready;

mod opening_cleanup;
pub use self::opening_cleanup::{
    validate_opening_cleanup_challenge, validate_opening_cleanup_confirmation,
};

mod pre_sql_cleanup;
pub use self::pre_sql_cleanup::{
    validate_pre_sql_cleanup_challenge, validate_pre_sql_cleanup_confirmation,
};

#[cfg(windows)]
pub use self::launch::OriginalReentryOpeningCleanupView;
#[cfg(windows)]
pub use self::launch::OriginalReentryPreSqlCleanupView;
