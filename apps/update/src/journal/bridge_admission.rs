//! Schema26: fresh-updater-owned atomic root/session admission, never Start.
use super::*;
use winbridge_protocol::update::{
    keeper_binding_from_receipt, KeeperBinding, SupervisorProcess, SupervisorWorkerBinding,
};
mod attempt;
pub use attempt::BridgeAdmissionAttempt;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BridgeAdmissionSpec {
    pub session_id: String,
    pub launch_id: String,
    pub envelope_sha256: String,
    pub request: UpdateRequest,
    pub worker: SupervisorWorkerBinding,
    pub keeper: KeeperBinding,
    pub prepared_at_ms: u64,
    pub startup_deadline_at_ms: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BridgeAdmission {
    pub schema_version: u16,
    pub spec: BridgeAdmissionSpec,
    pub update: UpdateRecord,
    pub updater: SupervisorProcess,
    pub owner_id: String,
    pub owner_epoch: u64,
    pub admitted_at_ms: u64,
}
/// A new acknowledged COMMIT, or observation of that SAME issued live attempt.
/// Existing/cold rows never reconstruct process/owner/Handoff permits.
pub struct BridgeAdmissionCommit {
    record: BridgeAdmission,
}
impl BridgeAdmissionCommit {
    pub fn record(&self) -> &BridgeAdmission {
        &self.record
    }
}
pub enum BridgeAdmissionOutcome {
    Committed(Box<BridgeAdmissionCommit>),
    Existing(Box<BridgeAdmission>),
}
fn uuid(v: &str) -> bool {
    Uuid::parse_str(v).is_ok_and(|u| u.to_string() == v)
}
fn process(p: &SupervisorProcess) -> bool {
    p.process_id > 0
        && valid_hash(&p.host_id, &[64])
        && p.birth
            .parse::<u64>()
            .is_ok_and(|n| n > 0 && n.to_string() == p.birth)
}
fn invalid(message: &str) -> JournalError {
    fail(JournalErrorCode::InvalidRequest, message)
}
impl BridgeAdmissionSpec {
    pub(super) fn validate(&self) -> Result<()> {
        validate_update_request(&self.request).map_err(invalid_string)?;
        let b = &self.keeper;
        let w = &self.worker;
        let ids = [
            &self.session_id,
            &self.launch_id,
            &b.update_id,
            &b.launch_id,
            &b.generation,
        ];
        if !ids.iter().all(|v| uuid(v))
            || !(0..ids.len()).all(|i| ((i + 1)..ids.len()).all(|j| ids[i] != ids[j]))
            || !valid_hash(&self.envelope_sha256, &[64])
            || !process(&w.process)
            || !process(&b.coordinator)
            || w.process == b.coordinator
            || w.process != b.worker
            || w.context != b.context
            || w.generation != b.generation
            || !uuid(&w.context.journal_incarnation)
            || !uuid(&b.finalization_command_id)
            || !valid_hash(&b.finalization_command_sha256, &[64])
            || b.selection_sha256
                .as_ref()
                .is_none_or(|s| !valid_hash(s, &[64]))
            || w.build.source_dirty
            || w.build.build_id != self.request.expected.worker_build_id
            || w.config_sha256 != self.request.expected.worker_config_sha256
            || w.build.source_manifest_sha256.as_ref()
                != Some(&self.request.expected.baseline_manifest_sha256)
            || w.endpoint.is_empty()
            || w.endpoint.len() > 1024
            || b.job_name.is_empty()
            || b.job_name.len() > 1024
            || winbridge_core::update::keeper_launch_deadline(
                self.prepared_at_ms,
                Some(self.startup_deadline_at_ms),
            )
            .is_err()
            || encode(self)?.len() > MAX_RECORD_BYTES / 2
        {
            return Err(invalid(
                "Bridge admission worker/keeper/source/session/budget rejected",
            ));
        }
        Ok(())
    }
    pub(super) fn require_parent(&self, c: &Connection) -> Result<KeeperSelection> {
        let parent = keeper::read(c, &self.keeper.launch_id)?
            .ok_or_else(|| invalid("Original keeper selection missing"))?;
        keeper::require_selected_role(c, &parent.selected)?;
        let crate::activation::finalization::ActivationFinalizationState::Confirmed { receipt } =
            &parent.finalization.state
        else {
            return Err(invalid("Original keeper has no confirmed Active"));
        };
        let b = &parent.finalization.command.binding;
        let old = &b.lifetime_command.binding;
        let expected = keeper_binding_from_receipt(
            old.update_id.clone(),
            old.launch_id.clone(),
            old.keeper.clone(),
            old.job_name.clone(),
            receipt,
            Some(parent.sha256()?),
        );
        if self.keeper != expected
            || self.worker.build != receipt.compatibility.identity.descriptor.build
            || self.worker.config_sha256 != receipt.compatibility.worker_config_sha256
            || self.request.expected.installation_id != b.installation_id
            || self.request.expected.scope_sha256 != b.scope_sha256
            || self.request.expected.baseline_manifest_sha256 != b.source_manifest_sha256
            || self.prepared_at_ms < parent.selected.updated_at_ms
        {
            return Err(invalid(
                "Bridge admission differs from the original retained Active/keeper/installation",
            ));
        }
        Ok(parent)
    }
}
fn invalid_string(s: String) -> JournalError {
    invalid(&s)
}
pub(super) fn migrate(c: &Connection) -> Result<()> {
    c.execute_batch(r#"
CREATE TABLE bridge_admissions(
 session_id TEXT PRIMARY KEY, launch_id TEXT NOT NULL UNIQUE,
 update_id TEXT NOT NULL UNIQUE REFERENCES updates(id), spec TEXT NOT NULL CHECK(json_valid(spec)),
 record TEXT NOT NULL CHECK(json_valid(record)),record_sha256 TEXT NOT NULL,
 CHECK(json_extract(record,'$.spec.sessionId') IS session_id),
 CHECK(json_extract(record,'$.spec.launchId') IS launch_id),
 CHECK(json_extract(record,'$.update.updateId') IS update_id),
 CHECK(json_extract(record,'$.spec') IS json(spec))
);
CREATE TRIGGER bridge_admission_immutable BEFORE UPDATE ON bridge_admissions BEGIN SELECT RAISE(ABORT,'Bridge admission immutable');END;
CREATE TRIGGER bridge_admission_retained BEFORE DELETE ON bridge_admissions BEGIN SELECT RAISE(ABORT,'Bridge admission retained');END;
PRAGMA user_version=26;
"#).map_err(storage)
}
pub(super) fn read(c: &Connection, id: &str) -> Result<Option<BridgeAdmission>> {
    if schema(c)? < 26 {
        return Ok(None);
    }
    let row:Option<(String,String,String,String,String,String)>=c.query_row(
        "SELECT session_id,launch_id,update_id,spec,record,record_sha256 FROM bridge_admissions WHERE session_id=?1 OR launch_id=?1 OR update_id=?1",[id],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).optional().map_err(storage)?;
    row.map(|(session, launch, update, spec, raw, sha)| {
        let record: BridgeAdmission = decode(&raw)?;
        record.spec.validate()?;
        let parent = record.spec.require_parent(c)?;
        let root = super::record(c, &update)?;
        if record.schema_version != 1
            || record.spec.session_id != session
            || record.spec.launch_id != launch
            || record.update.update_id != update
            || encode(&record.spec)? != spec
            || crate::sha256(raw.as_bytes()) != sha
            || record.update.request != record.spec.request
            || root.request != record.update.request
            || root.accepted_at_ms != record.update.accepted_at_ms
            || record.update.phase != UpdatePhase::Requested
            || record.update.revision != 0
            || record.update.reason.is_some()
            || record.update.accepted_at_ms != record.update.updated_at_ms
            || record.admitted_at_ms < record.update.accepted_at_ms
            || record.admitted_at_ms < record.spec.prepared_at_ms
            || record.admitted_at_ms >= record.spec.startup_deadline_at_ms
            || !uuid(&record.owner_id)
            || record.owner_epoch <= parent.selected.owner_epoch.unwrap_or(MAX_UPDATE_COUNTER)
            || parent.selected.owner_id.as_ref() == Some(&record.owner_id)
            || record.owner_epoch == 0
            || record.owner_epoch > installation_info(c)?.owner_epoch
            || !process(&record.updater)
            || record.updater == record.spec.worker.process
            || record.updater == record.spec.keeper.coordinator
            || record.updater.host_id != record.spec.worker.process.host_id
            || record.updater.session_id != record.spec.worker.process.session_id
        {
            return Err(fail(
                JournalErrorCode::Corrupt,
                "Bridge admission detached from immutable root/session/owner history",
            ));
        }
        Ok(record)
    })
    .transpose()
}
pub(super) fn pending(c: &Connection, id: &str) -> Result<bool> {
    Ok(read(c, id)?.is_some())
}

struct AdmissionSqlHooks<C, I, R, A> {
    clock: C,
    installed: I,
    remember: R,
    acknowledge: A,
}
impl UpdateJournal {
    /// Revalidate the original known COMMIT under this same actual owner. A
    /// saved row cannot construct the typed argument or replace its owner.
    pub fn require_original_bridge_admission(
        &mut self,
        owner: &UpdateAuthority,
        committed: &BridgeAdmissionCommit,
    ) -> Result<()> {
        self.check_directory(owner)?;
        let tx = self.connection.transaction().map_err(storage)?;
        check_authority(&tx, owner)?;
        let expected = committed.record();
        if expected.owner_id != owner.owner_id
            || expected.owner_epoch != owner.epoch
            || read(&tx, &expected.spec.session_id)?.as_ref() != Some(expected)
            || record(&tx, &expected.update.update_id)? != expected.update
            || expected.update.phase != UpdatePhase::Requested
        {
            return Err(fail(
                JournalErrorCode::StaleOwner,
                "Original bridge admission/owner/root changed",
            ));
        }
        expected.spec.require_parent(&tx)?;
        tx.commit().map_err(storage)
    }
    /// Trusted fresh-updater side only. Physical session/peer/image/config
    /// authentication precedes this method; this SQL fact alone never grants it.
    pub fn accept_bridge(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        observed: &UpdateInstallationPin,
    ) -> Result<BridgeAdmissionOutcome> {
        let process =
            winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?;
        self.accept_bridge_using(
            owner,
            spec,
            observed,
            &process,
            AdmissionSqlHooks {
                clock: now_ms,
                installed: info,
                remember: |_: &BridgeAdmission| {},
                acknowledge: || Ok(()),
            },
        )
    }
    #[cfg(test)]
    pub(in crate::journal) fn accept_bridge_fixture(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        observed: &UpdateInstallationPin,
        process: &SupervisorProcess,
        clock: impl FnOnce() -> Result<u64>,
    ) -> Result<BridgeAdmissionOutcome> {
        self.accept_bridge_using(
            owner,
            spec,
            observed,
            process,
            AdmissionSqlHooks {
                clock,
                installed: installation_info,
                remember: |_: &BridgeAdmission| {},
                acknowledge: || Ok(()),
            },
        )
    }
    fn accept_bridge_using(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        observed: &UpdateInstallationPin,
        process: &SupervisorProcess,
        hooks: AdmissionSqlHooks<
            impl FnOnce() -> Result<u64>,
            impl FnOnce(&Connection) -> Result<UpdateJournalInfo>,
            impl FnOnce(&BridgeAdmission),
            impl FnOnce() -> Result<()>,
        >,
    ) -> Result<BridgeAdmissionOutcome> {
        self.check_directory(owner)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        check_authority(&tx, owner)?;
        if let Some(previous) = read(&tx, &spec.session_id)?.or(read(&tx, &spec.launch_id)?) {
            if previous.spec != *spec {
                return Err(fail(
                    JournalErrorCode::KeyConflict,
                    "Original bridge session/ticket changed",
                ));
            }
            return Ok(BridgeAdmissionOutcome::Existing(Box::new(previous)));
        }
        spec.validate()?;
        let parent = spec.require_parent(&tx)?;
        if owner.epoch <= parent.selected.owner_epoch.unwrap_or(MAX_UPDATE_COUNTER)
            || parent.selected.owner_id.as_ref() == Some(&owner.owner_id)
        {
            return Err(fail(
                JournalErrorCode::StaleOwner,
                "Fresh bridge admission requires a new actual owner",
            ));
        }
        if !self::process(process)
            || process == &spec.worker.process
            || process == &spec.keeper.coordinator
            || process.host_id != spec.worker.process.host_id
            || process.session_id != spec.worker.process.session_id
        {
            return Err(invalid(
                "Fresh admission process differs from original local session",
            ));
        }
        let prior: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM updates WHERE key=?1)",
                [&spec.request.idempotency_key],
                |r| r.get(0),
            )
            .map_err(storage)?;
        if prior {
            return Err(fail(
                JournalErrorCode::KeyConflict,
                "Existing root cannot become a new original bridge admission",
            ));
        }
        let update = accept_record_using(&tx, owner, &spec.request, observed, hooks.installed)?;
        let at = (hooks.clock)()?;
        if at < spec.prepared_at_ms
            || at >= spec.startup_deadline_at_ms
            || at < update.accepted_at_ms
        {
            return Err(invalid("Original fresh admission budget expired"));
        }
        let record = BridgeAdmission {
            schema_version: 1,
            spec: spec.clone(),
            update,
            updater: process.clone(),
            owner_id: owner.owner_id.clone(),
            owner_epoch: owner.epoch,
            admitted_at_ms: at,
        };
        let raw = encode(&record)?;
        one(tx
            .execute(
                "INSERT INTO bridge_admissions VALUES(?1,?2,?3,?4,?5,?6)",
                params![
                    spec.session_id,
                    spec.launch_id,
                    record.update.update_id,
                    encode(spec)?,
                    raw,
                    crate::sha256(raw.as_bytes())
                ],
            )
            .map_err(storage)?)?;
        if read(&tx, &spec.session_id)?.as_ref() != Some(&record) {
            return Err(fail(
                JournalErrorCode::Corrupt,
                "Bridge admission readback mismatch",
            ));
        }
        (hooks.remember)(&record);
        tx.commit().map_err(storage)?;
        (hooks.acknowledge)()?;
        Ok(BridgeAdmissionOutcome::Committed(Box::new(
            BridgeAdmissionCommit { record },
        )))
    }
    pub fn inspect_bridge_admission(directory: &Path, id: &str) -> Result<Option<BridgeAdmission>> {
        check_files(directory)?;
        let mut c = connection(&directory.join("updates.sqlite"), true)?;
        let tx = c.transaction().map_err(storage)?;
        let value = read(&tx, id)?;
        tx.commit().map_err(storage)?;
        Ok(value)
    }
}
