//! One original fresh process owns authorization, migration and admission.
//! Neither saved evidence nor an existing row reconstructs this live scope.
use super::*;
use crate::journal::{
    BridgeAdmission, BridgeAdmissionAttempt, BridgeAdmissionCommit, BridgeAdmissionOutcome,
    BridgeAdmissionSpec, BridgeParentExpectation, JournalError, JournalErrorCode,
    MigratingOwnerFailure, MigrationOwnership, UpdateAuthority, UpdateJournal,
    UPDATE_SCHEMA_VERSION,
};
use winbridge_transport::supervisor as ipc;
mod abort;
mod closing;
mod control;
mod dispatcher;
mod handoff;
mod ready;
pub(crate) use self::abort::{OriginalBridgeAbortApproval, OriginalBridgeAbortCleanupApproval};
pub(crate) use self::control::OriginalBridgeControlApproval;

#[must_use = "Retain the same original authorization, journal and lease after uncertain SQL; never reopen or replay admission"]
pub struct FreshBridgeAdmission {
    journal: Option<UpdateJournal>,
    owner: Option<UpdateAuthority>,
    migration: Option<MigrationOwnership>,
    open_failure: Option<Box<MigratingOwnerFailure>>,
    commit: Option<Box<BridgeAdmissionCommit>>,
    admission_attempt: Option<BridgeAdmissionAttempt>,
    existing: Option<Box<BridgeAdmission>>,
    sql_attempted: bool,
    reason: Option<String>,
    ready_bind_attempted: bool,
    ready_listener: Option<ipc::Listener>,
    ready: Option<UpdaterBridgeReady>,
    ready_reply_sent: bool,
    handoff_listener: Option<ipc::Listener>,
    handoff: Option<handoff::OriginalFreshHandoff>,
    handoff_reply_sent: bool,
    action: Option<self::control::FreshAction>,
    abort: abort::FreshAbort,
    closing: Option<super::closing::ClosingClient>,
    retirement: Option<Box<crate::journal::BridgeAbortRetirement>>,
    writer_retired: bool,
    // Drop the original process/file scope last, after all SQL ownership.
    original: OriginalWorkerAuthorizationAttempt,
}
impl OriginalWorkerAuthorizationAttempt {
    /// Transfer synchronously before any await. No SQL, refresh or new nonce.
    pub fn begin_bridge_admission(self) -> FreshBridgeAdmission {
        FreshBridgeAdmission {
            journal: None,
            owner: None,
            migration: None,
            open_failure: None,
            commit: None,
            admission_attempt: None,
            existing: None,
            sql_attempted: false,
            reason: None,
            ready_bind_attempted: false,
            ready_listener: None,
            ready: None,
            ready_reply_sent: false,
            handoff_listener: None,
            handoff: None,
            handoff_reply_sent: false,
            action: None,
            abort: abort::FreshAbort::default(),
            closing: None,
            retirement: None,
            writer_retired: false,
            original: self,
        }
    }
}
fn current(original: &OriginalWorkerAuthorizationAttempt) -> std::result::Result<(), JournalError> {
    original
        .require_authorized_current()
        .map_err(|message| JournalError {
            code: JournalErrorCode::PreconditionsChanged,
            message,
        })
}
impl FreshBridgeAdmission {
    /// Refreshes the SAME worker nonce before any SQLite inspection. Once SQL
    /// starts, every error is retained on this object and forbids another call.
    /// Synchronous SQL must run on the fresh coordinator's dedicated owner
    /// thread, never a UI thread. No foreign IPC runs under its SQLite lease.
    pub async fn admit(&mut self) -> Result<()> {
        self.require_no_abort()?;
        need(
            self.ready_listener.is_some() && self.handoff_listener.is_some(),
            "Original Ready/Handoff endpoints must be bound before SQL",
        )?;
        need(
            !self.sql_attempted,
            "Original SQL admission already attempted; retain and observe it",
        )?;
        self.reason = Some("Original authorization refresh unconfirmed; no SQL".into());
        let interrupted = self
            .original
            .refresh_with_abort(
                self.abort
                    .listener
                    .as_mut()
                    .ok_or("Original abort endpoint must be bound before authorization/SQL")?,
            )
            .await?;
        if let Some(request) = interrupted {
            self.latch_original_abort(request).await?;
            return Err("Original abort latched before SQL; resources retained".into());
        }
        self.require_no_abort()?;
        self.original.require_authorized_current()?;
        let e = self.original.bootstrap();
        need(
            e.updater_journal_schema == UPDATE_SCHEMA_VERSION,
            "Fresh executable does not implement the original requested schema; no SQL",
        )?;
        let evidence = self
            .original
            .evidence()
            .ok_or("Original authorization missing; no SQL")?;
        let spec = BridgeAdmissionSpec {
            session_id: e.session_id.clone(),
            launch_id: e.launch_id.clone(),
            envelope_sha256: evidence.creation.envelope_sha256.clone(),
            request: e.request.clone(),
            worker: e.worker.clone(),
            keeper: e.keeper.clone(),
            prepared_at_ms: e.prepared_at_ms,
            startup_deadline_at_ms: e.startup_deadline_at_ms,
        };
        let original_owner = BridgeParentExpectation {
            owner_id: evidence.keeper_owner_id.clone(),
            owner_epoch: evidence.keeper_owner_epoch,
        };
        let from_schema = evidence.original_journal_schema;
        let directory = self.original.runtime_directory().join("update-state");
        // No await from this fence through ownership and COMMIT capture. Even
        // a known preflight refusal cannot reset it or create a new owner.
        self.sql_attempted = true;
        self.reason = Some("Original migration/admission outcome unconfirmed; retain lease".into());
        let result = self.admit_once(&directory, &spec, &original_owner, from_schema);
        match &result {
            Ok(()) => self.reason = None,
            Err(e) => self.reason = Some(e.chars().take(1000).collect()),
        }
        result
    }
    fn admit_once(
        &mut self,
        directory: &Path,
        spec: &BridgeAdmissionSpec,
        original_owner: &BridgeParentExpectation,
        from_schema: u32,
    ) -> Result<()> {
        match UpdateJournal::open_existing_for_bridge_admission(
            directory,
            spec,
            original_owner,
            from_schema,
            || current(&self.original),
        ) {
            Ok((journal, owner, migration)) => {
                self.journal = Some(journal);
                self.owner = Some(owner);
                self.migration = Some(migration);
            }
            Err(failure) => {
                let reason = failure.to_string();
                self.open_failure = Some(failure);
                return Err(reason);
            }
        }
        self.original.require_authorized_current()?;
        self.admission_attempt = Some(
            self.journal
                .as_mut()
                .unwrap()
                .begin_bridge_admission_attempt(
                    self.owner.as_ref().unwrap(),
                    spec,
                    &spec.request.expected,
                )
                .map_err(|e| e.to_string())?,
        );
        match self
            .journal
            .as_mut()
            .unwrap()
            .issue_bridge_admission(
                self.owner.as_ref().unwrap(),
                self.admission_attempt.as_mut().unwrap(),
            )
            .map_err(|e| e.to_string())?
        {
            BridgeAdmissionOutcome::Committed(commit) => self.commit = Some(commit),
            BridgeAdmissionOutcome::Existing(record) => {
                self.existing = Some(record);
                return Err(
                    "Existing bridge row is observation only; no new COMMIT or Handoff".into(),
                );
            }
        }
        // Store the actual COMMIT before a subsequent scope check can fail.
        self.original.require_authorized_current()
    }
    /// A known new COMMIT in this original process only. This does not send
    /// Ready/Handoff or authorize any lifecycle effects by itself.
    pub fn new_commit_current(&self) -> Result<&BridgeAdmissionCommit> {
        self.original.require_authorized_current()?;
        self.commit
            .as_deref()
            .ok_or("No positively acknowledged new admission COMMIT".into())
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        let mut value = serde_json::json!({
            "sessionId": self.original.bootstrap().session_id,
            "originalAuthorization": self.original.diagnostics(),
            "sqlAttempted": self.sql_attempted,
            "migration": self.migration,
            "openLeaseRetained": self.open_failure.as_ref().is_some_and(|f| f.lease_retained()),
            "ownerRetained": self.owner.is_some(),
            "newCommitObserved": self.commit.is_some(),
            "existingObserved": self.existing.is_some(),
            "reason": self.reason,
            "readySent": self.ready_reply_sent, "handoffSent": self.handoff_reply_sent,
            "handoff":self.handoff.as_ref().map(|h|h.diagnostics())
            ,"action":self.action.as_ref().map(|a|a.diagnostics())
            ,"readyBindAttempted":self.ready_bind_attempted,"readyEndpointBound":self.ready_listener.is_some()
        });
        if let Some(failure) = &self.open_failure {
            value["originalOpening"] = failure.diagnostics();
        }
        if let Some(attempt) = &self.admission_attempt {
            value["admissionAttempt"] = attempt.diagnostics();
        }
        if self.abort_pending() {
            value["abort"] = serde_json::json!({"pending":true,"resourcesRetained":true,"cleanupConfirmed":false});
        }
        if let Some(intent) = self.abort_intent_diagnostics() {
            value["abortIntent"] = intent;
        }
        if let Some(cleanup) = self.abort_cleanup_diagnostics() {
            value["abortCleanup"] = cleanup;
        }
        if let Some(closing) = &self.closing {
            value["closing"] = closing.diagnostics();
        }
        if let Some(retirement) = &self.retirement {
            value["retirement"] = retirement.diagnostics();
        }
        if self.closing.is_some() {
            value["sqlAndAuthorityRetired"] = self.writer_retired.into();
        }
        value
    }
    pub(in crate::bootstrap) fn admission_observation_pending(&self) -> bool {
        self.admission_attempt
            .as_ref()
            .is_some_and(|a| a.commit_observation_pending())
    }
    /// Same live process/lease/expected receipt only, never a cold-row attach.
    /// Late observation does not renew startup or permit another admission.
    pub fn observe_original_admission(&mut self) -> Result<bool> {
        let pid = self.original.bootstrap().worker.process.process_id;
        self.original.require_handoff_observation_scope(pid)?;
        let Some(attempt) = self.admission_attempt.as_mut() else {
            need(
                self.commit.is_none(),
                "Original admission attempt missing; no cached grant",
            )?;
            return Ok(false);
        };
        let observed = self
            .journal
            .as_mut()
            .ok_or("Original admission journal missing")?
            .observe_original_bridge_admission(
                self.owner
                    .as_ref()
                    .ok_or("Original admission owner missing")?,
                attempt,
            )
            .map_err(|e| e.to_string())?;
        match observed {
            Some(commit) => self.commit = Some(commit),
            None if self.commit.is_some() => {
                return Err("Original admission COMMIT regressed; retain barrier".into())
            }
            None => return Ok(false),
        }
        self.original.require_handoff_observation_scope(pid)?;
        Ok(true)
    }
}
