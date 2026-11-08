//! Separate typed cleanup custody. Never elevates the shared intent authority.
use super::*;
#[cfg(any(windows, test))]
use crate::abort::AbortPhase;
use crate::abort::AbortRecord;
use winbridge_protocol::update::*;

#[derive(Clone, PartialEq, Eq)]
struct Snapshot {
    abort: AbortRecord,
    root: UpdateRecord,
    supervisor: Option<SupervisorRecord>,
}
#[cfg(any(windows, test))]
fn supervisor_snapshot(c: &Connection, id: &str) -> Result<Option<SupervisorRecord>> {
    match supervisor::read(c, id) {
        Ok(r) => Ok(Some(r)),
        Err(e) if e.code == JournalErrorCode::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
#[cfg(any(windows, test))]
impl Snapshot {
    fn read(c: &Connection, id: &str) -> Result<Self> {
        Ok(Self {
            abort: abort::read(c, id)?,
            root: record(c, id)?,
            supervisor: supervisor_snapshot(c, id)?,
        })
    }
}

/// Only an actual native cleanup approval can construct the production scope.
/// In particular it is NOT installed on the shared original intent gate.
pub(in crate::journal) struct CleanupAuthority {
    authority: UpdateAuthority,
    original: Arc<BridgeAbortState>,
    challenge: UpdaterBridgeAbortCleanupChallenge,
    confirmation: UpdaterBridgeAbortWorkerConfirmation,
    initial: Snapshot,
}
impl CleanupAuthority {
    fn require_current(&self, c: &Connection) -> Result<()> {
        let id = &self.initial.root.update_id;
        require_original_scope(c, &self.authority, id, &self.original)?;
        let UpdaterBridgeAbortCleanupSubject::BeforeSource {
            update_id,
            owner_id,
            owner_epoch,
            updater_journal_schema,
            intent_sha256,
        } = &self.challenge.subject
        else {
            return Err(storage("No-SQL cleanup cannot construct a SQL authority"));
        };
        let root = record(c, id)?;
        if self.challenge.abort != self.original.binding
            || self.challenge.updater != self.original.process
            || update_id != id
            || owner_id != &self.authority.owner_id
            || *owner_epoch != self.authority.epoch
            || *updater_journal_schema != UPDATE_SCHEMA_VERSION
            || *intent_sha256
                != updater_bridge_abort_cleanup_sha256(&self.initial.abort).map_err(storage)?
            || self.confirmation.challenge_sha256
                != updater_bridge_abort_cleanup_sha256(&self.challenge).map_err(storage)?
            || root.request != self.initial.root.request
            || root.accepted_at_ms != self.initial.root.accepted_at_ms
            || !(root == self.initial.root
                || root.phase == UpdatePhase::FailedBeforeCutover
                    && root.revision == self.initial.root.revision + 1)
        {
            return Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Original cleanup process/input/owner/root/confirmation changed",
            ));
        }
        // Reconstruct this same compact worker receipt; no worker SQL is opened.
        self.released_lease()?;
        Ok(())
    }
    pub(in crate::journal) fn require_root_driver(
        &self,
        c: &Connection,
        a: &UpdateAuthority,
        id: &str,
        driver: Driver,
        event: UpdateEvent,
    ) -> Result<()> {
        if !std::ptr::eq(a, &self.authority)
            || id != self.initial.root.update_id
            || driver != Driver::Abort
            || event != UpdateEvent::AbortCompleted
        {
            return Err(storage(
                "Cleanup scope permits only its own terminal abort driver",
            ));
        }
        self.require_current(c)
    }
    fn released_lease(&self) -> Result<Option<WorkerUpdateLease>> {
        let Some(r) = &self.confirmation.lease else {
            return Ok(None);
        };
        let b = &r.before;
        let s = &b.spec;
        let a = &self.original.admission.spec;
        let q = &r.command;
        let after = WorkerUpdateLease {
            phase: WorkerUpdatePhase::Released,
            revision: r.released_revision,
            updated_at_ms: r.released_at_ms,
            reason: r.released_reason.clone(),
            ..b.clone()
        };
        if b.phase != WorkerUpdatePhase::SourcePending
            || b.revision != 0
            || s.update_id != self.initial.root.update_id
            || s.updater_owner_id != self.authority.owner_id
            || s.updater_epoch != self.authority.epoch
            || s.instance_id != a.worker.context.instance_id
            || s.journal_incarnation != a.worker.context.journal_incarnation
            || s.worker_generation != a.worker.generation
            || s.baseline_manifest_sha256 != a.request.expected.baseline_manifest_sha256
            || s.target_manifest_sha256 != a.request.source.manifest_sha256
            || q.command_id != format!("abort-release-{}", s.update_id)
            || q.expected_revision != 0
            || q.action != WorkerUpdateAction::Release
            || q.source_manifest_sha256.is_some()
            || q.reason != BRIDGE_ABORT_RELEASE_REASON
            || r.released_revision != 1
            || r.released_reason != q.reason
            || b.accepted_at_ms > b.updated_at_ms
            || b.updated_at_ms > r.released_at_ms
            || r.released_at_ms > self.confirmation.observed_at_ms
            || r.receipt_sha256 != updater_bridge_abort_cleanup_sha256(&after).map_err(storage)?
        {
            return Err(storage(
                "Original cleanup worker receipt differs from its own before-source CAS",
            ));
        }
        Ok(Some(after))
    }
}

#[cfg(any(windows, test))]
#[must_use = "Retain SAME scoped cleanup/expected snapshots/physical lease after uncertainty"]
pub(crate) struct BridgeAbortCleanupExecution {
    scope: CleanupAuthority,
    current: Snapshot,
    pending: Option<Option<Snapshot>>,
}
#[cfg(any(windows, test))]
impl BridgeAbortCleanupExecution {
    pub(crate) fn step_issued(&self) -> bool {
        self.pending.is_some()
    }
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"phase":self.current.abort.phase,"revision":self.current.abort.revision,
            "stepIssued":self.pending.is_some(),"expectedSnapshotHeld":self.pending.as_ref().is_some_and(Option::is_some),
            "sqlCompleted":self.current.abort.phase==AbortPhase::Completed,
            "physicalResourcesRetained":true})
    }
    pub(crate) fn completed(&self) -> bool {
        self.pending.is_none() && self.current.abort.phase == AbortPhase::Completed
    }
}

#[cfg(any(windows, test))]
impl UpdateJournal {
    #[cfg(test)]
    pub(in crate::journal) fn reserve_bridge_abort_cleanup_fixture(
        &mut self,
        intent: &mut BridgeAbortIntentExecution,
        challenge: UpdaterBridgeAbortCleanupChallenge,
        confirmation: UpdaterBridgeAbortWorkerConfirmation,
    ) -> Result<BridgeAbortCleanupExecution> {
        self.reserve_bridge_abort_cleanup(intent, challenge, confirmation)
    }
    #[cfg(test)]
    pub(in crate::journal) fn issue_bridge_abort_cleanup_fixture(
        &mut self,
        execution: &mut BridgeAbortCleanupExecution,
        lose_return: bool,
    ) -> Result<()> {
        self.issue_bridge_abort_cleanup_using(execution, || {
            if lose_return {
                Err(storage(
                    "Injected original cleanup return loss after real COMMIT",
                ))
            } else {
                Ok(())
            }
        })
    }
    #[cfg(windows)]
    pub(crate) fn authorize_original_bridge_abort_cleanup(
        &mut self,
        intent: &mut BridgeAbortIntentExecution,
        verified: crate::bootstrap::OriginalBridgeAbortCleanupApproval,
    ) -> Result<BridgeAbortCleanupExecution> {
        let (input, creation, challenge, confirmation) = verified.into_parts();
        crate::bootstrap::validate_bridge_abort_cleanup_challenge(
            &input,
            &creation,
            &challenge.abort,
            &challenge,
        )
        .map_err(storage)?;
        crate::bootstrap::validate_bridge_abort_worker_confirmation(
            &input,
            &challenge,
            &confirmation,
        )
        .map_err(storage)?;
        self.reserve_bridge_abort_cleanup(intent, challenge, confirmation)
    }
    fn reserve_bridge_abort_cleanup(
        &mut self,
        intent: &mut BridgeAbortIntentExecution,
        challenge: UpdaterBridgeAbortCleanupChallenge,
        confirmation: UpdaterBridgeAbortWorkerConfirmation,
    ) -> Result<BridgeAbortCleanupExecution> {
        require_execution(self, intent)?;
        if !intent.known || intent.cleanup_bound {
            return Err(storage(
                "Cleanup requires its same known intent and one original binding",
            ));
        }
        intent.cleanup_bound = true; // BEFORE snapshot; failed/unknown binding never retries.
        let (expected, root) = intent
            .expected
            .as_ref()
            .ok_or_else(|| storage("Original intent receipt missing"))?;
        let a = &intent.authority;
        let original = a
            .bridge_abort_permit
            .as_ref()
            .ok_or_else(|| storage("Original abort gate missing"))?
            .clone();
        let tx = self.connection.transaction().map_err(storage)?;
        check_intent_authority(&tx, a, &expected.spec.update_id)?;
        let initial = Snapshot::read(&tx, &expected.spec.update_id)?;
        if initial.abort != *expected || initial.root != *root {
            return Err(storage(
                "Original cleanup cannot adopt outside intent/root data",
            ));
        }
        if let Some(s) = &initial.supervisor {
            if s.phase != SupervisorPhase::Active
                || s.owner_id.as_deref() != Some(a.owner_id.as_str())
                || s.owner_epoch != Some(a.epoch)
            {
                return Err(storage(
                    "Original cleanup supervisor is not its own Active record",
                ));
            }
        }
        let scope = CleanupAuthority {
            authority: UpdateAuthority {
                lock: a.lock.clone(),
                bridge_action: a.bridge_action.clone(),
                bridge_action_permit: None,
                bridge_abort: a.bridge_abort.clone(),
                bridge_abort_permit: Some(original.clone()),
                directory: a.directory.clone(),
                installation_id: a.installation_id.clone(),
                scope_sha256: a.scope_sha256.clone(),
                epoch: a.epoch,
                owner_id: a.owner_id.clone(),
            },
            original,
            challenge,
            confirmation,
            initial: initial.clone(),
        };
        scope.require_current(&tx)?;
        tx.commit().map_err(storage)?;
        Ok(BridgeAbortCleanupExecution {
            scope,
            current: initial,
            pending: None,
        })
    }

    fn require_cleanup_execution(&self, e: &BridgeAbortCleanupExecution) -> Result<()> {
        self.check_directory(&e.scope.authority)?;
        if !self.connection.is_autocommit() {
            return Err(storage(
                "Original cleanup transaction open; retain without commit/rollback",
            ));
        }
        e.scope.require_current(&self.connection)
    }

    pub(crate) fn issue_original_bridge_abort_cleanup_step(
        &mut self,
        e: &mut BridgeAbortCleanupExecution,
    ) -> Result<()> {
        self.issue_bridge_abort_cleanup_using(e, || Ok(()))
    }
    fn issue_bridge_abort_cleanup_using(
        &mut self,
        e: &mut BridgeAbortCleanupExecution,
        acknowledge: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        self.require_cleanup_execution(e)?;
        if e.pending.is_some() || e.completed() {
            return Err(storage(
                "Original cleanup step already issued/completed; observe without reissue",
            ));
        }
        e.pending = Some(None); // BEFORE any SQL, including the first write transaction.
        let expected = e.pending.as_mut().unwrap();
        let old = &e.current;
        let scope = &e.scope;
        let id = &old.root.update_id;
        if old.abort.phase == AbortPhase::Released {
            let command = UpdateCommand {
                idempotency_key: "abort-completed-v1".into(),
                expected_revision: old.root.revision,
                event: UpdateEvent::AbortCompleted,
                reason: "Original before-source abort SQL completion; physical resources retained"
                    .into(),
            };
            self.advance_with_scoped_abort_driver(
                &scope.authority,
                id,
                &command,
                Driver::Abort,
                Some(scope),
                |c, root| {
                    if abort::read(c, id)? != old.abort
                        || supervisor_snapshot(c, id)? != old.supervisor
                    {
                        return Err(storage(
                            "Original abort completion record/supervisor changed",
                        ));
                    }
                    let mut next = old.abort.clone();
                    next.phase = AbortPhase::Completed;
                    next.revision += 1;
                    next.updated_at_ms = now_ms()?.max(next.updated_at_ms);
                    next.reason = command.reason.clone();
                    abort::persist(c, &old.abort, &next)?;
                    // Scope captured actual absence before Handoff, or exact own Active.
                    // This never relaxes legacy stop_after_abort's Active requirement.
                    if old.supervisor.is_some() {
                        supervisor::stop_after_abort(c, &scope.authority, id)?;
                    }
                    *expected = Some(Snapshot {
                        abort: next,
                        root: root.clone(),
                        supervisor: supervisor_snapshot(c, id)?,
                    });
                    Ok(())
                },
            )?;
        } else {
            let tx = self
                .connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(storage)?;
            scope.require_current(&tx)?;
            if Snapshot::read(&tx, id)? != *old {
                return Err(storage("Original cleanup snapshot changed"));
            }
            let mut next = old.abort.clone();
            next.revision += 1;
            next.updated_at_ms = now_ms()?.max(next.updated_at_ms);
            match old.abort.phase {
                AbortPhase::Intent => {
                    next.phase = AbortPhase::Verified;
                    next.cleanup_verified = true;
                    next.worker_before =
                        scope.confirmation.lease.as_ref().map(|r| r.before.clone());
                    next.release_command =
                        scope.confirmation.lease.as_ref().map(|r| r.command.clone());
                    next.reason="Original synchronous read-only prefix and own worker confirmation verified".into();
                }
                AbortPhase::Verified => {
                    next.phase = AbortPhase::Released;
                    next.worker_released = scope.released_lease()?;
                    next.reason="Original worker absent lease or exact release/Active guard restoration confirmed".into();
                }
                _ => return Err(storage("Not an original cleanup progression")),
            }
            abort::persist(&tx, &old.abort, &next)?;
            *expected = Some(Snapshot::read(&tx, id)?); // BEFORE COMMIT.
            tx.commit().map_err(storage)?;
        }
        acknowledge()?;
        let known = expected
            .as_ref()
            .ok_or_else(|| storage("Outside receipt cannot confirm this cleanup issue"))?
            .clone();
        e.current = known;
        e.pending = None;
        Ok(())
    }
    pub(crate) fn observe_original_bridge_abort_cleanup(
        &mut self,
        e: &mut BridgeAbortCleanupExecution,
    ) -> Result<Option<AbortRecord>> {
        self.require_cleanup_execution(e)?;
        let Some(pending) = &e.pending else {
            let tx = self.connection.transaction().map_err(storage)?;
            e.scope.require_current(&tx)?;
            if Snapshot::read(&tx, &e.current.root.update_id)? != e.current {
                return Err(storage("Known original cleanup regressed"));
            }
            tx.commit().map_err(storage)?;
            return Ok(Some(e.current.abort.clone()));
        };
        let Some(expected) = pending else {
            return Ok(None);
        };
        let tx = self.connection.transaction().map_err(storage)?;
        e.scope.require_current(&tx)?;
        let current = Snapshot::read(&tx, &e.current.root.update_id)?;
        let observed = if current == *expected {
            Some(current)
        } else if current == e.current {
            None
        } else {
            return Err(storage("Original cleanup receipt/root/supervisor changed"));
        };
        tx.commit().map_err(storage)?;
        if let Some(snapshot) = observed {
            e.current = snapshot;
            e.pending = None;
            Ok(Some(e.current.abort.clone()))
        } else {
            Ok(None)
        }
    }
}

#[cfg(any(windows, test))]
mod retirement;
#[cfg(any(windows, test))]
pub(crate) use retirement::BridgeAbortRetirement;
