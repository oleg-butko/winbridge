//! The original process and SAME owner handle survive uncertain SQL return.
//! A saved spec/row cannot construct this non-Clone/non-Serde live attempt.
use super::*;

#[must_use = "Retain this same attempt/lease after unknown COMMIT; never issue a replacement"]
pub struct BridgeAdmissionAttempt {
    lease: Arc<File>,
    directory: PathBuf,
    owner_id: String,
    owner_epoch: u64,
    process: SupervisorProcess,
    spec: BridgeAdmissionSpec,
    observed: UpdateInstallationPin,
    issued: bool,
    expected: Option<BridgeAdmission>,
    known: bool,
}
impl BridgeAdmissionAttempt {
    pub fn issued(&self) -> bool {
        self.issued
    }
    pub fn commit_observation_pending(&self) -> bool {
        self.issued && self.expected.is_some() && !self.known
    }
    #[cfg(any(windows, test))]
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"issued":self.issued,"expectedRecordHeld":self.expected.is_some(),"knownCommit":self.known})
    }
}
struct AttemptSqlHooks<C, I, A> {
    clock: C,
    installed: I,
    acknowledge: A,
}
fn require_attempt(
    j: &UpdateJournal,
    owner: &UpdateAuthority,
    attempt: &BridgeAdmissionAttempt,
    process: &SupervisorProcess,
) -> Result<()> {
    j.check_directory(owner)?;
    check_authority(&j.connection, owner)?;
    if !Arc::ptr_eq(&owner.lock, &attempt.lease)
        || j.directory != attempt.directory
        || owner.owner_id != attempt.owner_id
        || owner.epoch != attempt.owner_epoch
        || process != &attempt.process
    {
        return Err(fail(
            JournalErrorCode::StaleOwner,
            "Original admission process/physical owner lease changed",
        ));
    }
    if !j.connection.is_autocommit() {
        return Err(fail(
            JournalErrorCode::Storage,
            "Original admission transaction is still open; no observation grant",
        ));
    }
    Ok(())
}
impl UpdateJournal {
    pub fn begin_bridge_admission_attempt(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        observed: &UpdateInstallationPin,
    ) -> Result<BridgeAdmissionAttempt> {
        let process =
            winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?;
        self.begin_bridge_admission_using(owner, spec, observed, &process)
    }
    fn begin_bridge_admission_using(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        observed: &UpdateInstallationPin,
        process: &SupervisorProcess,
    ) -> Result<BridgeAdmissionAttempt> {
        self.check_directory(owner)?;
        check_authority(&self.connection, owner)?;
        spec.validate()?;
        spec.require_parent(&self.connection)?;
        if read(&self.connection, &spec.session_id)?.is_some()
            || read(&self.connection, &spec.launch_id)?.is_some()
        {
            return Err(fail(
                JournalErrorCode::KeyConflict,
                "Existing admission cannot construct an original live attempt",
            ));
        }
        Ok(BridgeAdmissionAttempt {
            lease: owner.lock.clone(),
            directory: self.directory.clone(),
            owner_id: owner.owner_id.clone(),
            owner_epoch: owner.epoch,
            process: process.clone(),
            spec: spec.clone(),
            observed: observed.clone(),
            issued: false,
            expected: None,
            known: false,
        })
    }
    pub fn issue_bridge_admission(
        &mut self,
        owner: &UpdateAuthority,
        attempt: &mut BridgeAdmissionAttempt,
    ) -> Result<BridgeAdmissionOutcome> {
        let process =
            winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?;
        self.issue_bridge_admission_using(
            owner,
            attempt,
            &process,
            AttemptSqlHooks {
                clock: now_ms,
                installed: info,
                acknowledge: || Ok(()),
            },
        )
    }
    fn issue_bridge_admission_using(
        &mut self,
        owner: &UpdateAuthority,
        attempt: &mut BridgeAdmissionAttempt,
        process: &SupervisorProcess,
        hooks: AttemptSqlHooks<
            impl FnOnce() -> Result<u64>,
            impl FnOnce(&Connection) -> Result<UpdateJournalInfo>,
            impl FnOnce() -> Result<()>,
        >,
    ) -> Result<BridgeAdmissionOutcome> {
        require_attempt(self, owner, attempt, process)?;
        if attempt.issued {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Original admission already issued; observe without reissue",
            ));
        }
        attempt.issued = true;
        let spec = attempt.spec.clone();
        let observed = attempt.observed.clone();
        let result = self.accept_bridge_using(
            owner,
            &spec,
            &observed,
            process,
            AdmissionSqlHooks {
                clock: hooks.clock,
                installed: hooks.installed,
                remember: |record: &BridgeAdmission| attempt.expected = Some(record.clone()),
                acknowledge: hooks.acknowledge,
            },
        );
        if matches!(&result, Ok(BridgeAdmissionOutcome::Committed(_))) {
            attempt.known = true;
        }
        result
    }
    pub fn observe_original_bridge_admission(
        &mut self,
        owner: &UpdateAuthority,
        attempt: &mut BridgeAdmissionAttempt,
    ) -> Result<Option<Box<BridgeAdmissionCommit>>> {
        let process =
            winbridge_platform::infrastructure::stamp(std::process::id()).map_err(storage)?;
        self.observe_bridge_admission_using(owner, attempt, &process)
    }
    fn observe_bridge_admission_using(
        &mut self,
        owner: &UpdateAuthority,
        attempt: &mut BridgeAdmissionAttempt,
        process: &SupervisorProcess,
    ) -> Result<Option<Box<BridgeAdmissionCommit>>> {
        require_attempt(self, owner, attempt, process)?;
        if !attempt.issued {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Unissued admission cannot be observed as a COMMIT",
            ));
        }
        let Some(expected) = &attempt.expected else {
            return Ok(None);
        };
        let tx = self.connection.transaction().map_err(storage)?;
        check_authority(&tx, owner)?;
        let actual = read(&tx, &attempt.spec.session_id)?;
        let result = match actual {
            None if !attempt.known => None,
            Some(actual)
                if actual == *expected
                    && actual.spec == attempt.spec
                    && actual.updater == attempt.process
                    && actual.owner_id == owner.owner_id
                    && actual.owner_epoch == owner.epoch
                    && record(&tx, &actual.update.update_id)? == actual.update
                    && actual.update.phase == UpdatePhase::Requested =>
            {
                attempt.spec.require_parent(&tx)?;
                Some(Box::new(BridgeAdmissionCommit { record: actual }))
            }
            _ => {
                return Err(fail(
                    JournalErrorCode::PreconditionsChanged,
                    "Original admission receipt/root/owner regressed or changed",
                ))
            }
        };
        tx.commit().map_err(storage)?;
        if result.is_some() {
            attempt.known = true;
        }
        Ok(result)
    }
}

#[cfg(test)]
impl UpdateJournal {
    pub(in crate::journal) fn begin_bridge_admission_attempt_fixture(
        &mut self,
        owner: &UpdateAuthority,
        spec: &BridgeAdmissionSpec,
        process: &SupervisorProcess,
    ) -> Result<BridgeAdmissionAttempt> {
        self.begin_bridge_admission_using(owner, spec, &spec.request.expected, process)
    }
    pub(in crate::journal) fn issue_bridge_admission_attempt_fixture(
        &mut self,
        owner: &UpdateAuthority,
        attempt: &mut BridgeAdmissionAttempt,
        process: &SupervisorProcess,
        clock: impl FnOnce() -> Result<u64>,
        lose_return: bool,
    ) -> Result<BridgeAdmissionOutcome> {
        self.issue_bridge_admission_using(
            owner,
            attempt,
            process,
            AttemptSqlHooks {
                clock,
                installed: installation_info,
                acknowledge: || {
                    if lose_return {
                        Err(storage(
                            "Injected original admission return loss after real COMMIT",
                        ))
                    } else {
                        Ok(())
                    }
                },
            },
        )
    }
    pub(in crate::journal) fn observe_bridge_admission_attempt_fixture(
        &mut self,
        owner: &UpdateAuthority,
        attempt: &mut BridgeAdmissionAttempt,
        process: &SupervisorProcess,
    ) -> Result<Option<Box<BridgeAdmissionCommit>>> {
        self.observe_bridge_admission_using(owner, attempt, process)
    }
}
