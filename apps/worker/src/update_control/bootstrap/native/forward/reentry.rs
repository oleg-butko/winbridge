//! Move the SAME registration into a new request; no release/reacquire gap.
use super::*;

struct ClosedOriginal {
    attempt: Box<BridgeLaunchAttempt>,
    request: UpdateRequest,
    correlation: String,
    authorization: Option<AuthorizationListener>,
    abort_worker: crate::update::BridgeAbortWorkerAttempt,
}
#[must_use = "Retain original Active/config/registration and closed predecessor through V2 preparation"]
pub struct WorkerReentrySession {
    session_id: String,
    launch_id: String,
    previous: ClosedOriginal,
    preparation_attempted: bool,
    files: Option<Box<PreparedReentryFiles>>,
    // Last: original launch guard must outlive every previous/new file/process.
    context: OriginalUpdaterSession,
}
impl WorkerUpdateBridge {
    /// Trusted Rust driver only. No wire/CLI/serde path can manufacture this
    /// session. Every failure returns the SAME original driver and registration.
    pub fn into_reentry_session(
        mut self: Box<Self>,
        request: UpdateRequest,
    ) -> std::result::Result<Box<WorkerReentrySession>, Box<WorkerUpdateBridgeFailure>> {
        let checked = (|| -> Result<()> {
            self.context.require_current()?;
            self.context.active.require_request(&request)?;
            if request.idempotency_key == self.context.request.idempotency_key {
                return Err(
                    "Reentry requires a new original request key; observe the previous request"
                        .into(),
                );
            }
            let known = self
                .abort_worker
                .as_ref()
                .and_then(|a| a.confirmation())
                .cloned()
                .ok_or("Original own-worker cleanup is not confirmed")?;
            self.context
                .worker
                .revalidate_completed_bridge_abort_worker(self.abort_worker.as_mut().unwrap())?;
            let witness = self.original_closing_witness()?;
            witness.require_current()?;
            let input = witness.input();
            if input.request != self.context.request
                || input.session_id != self.session_id
                || input.launch_id != self.launch_id
            {
                return Err("Original closing belongs to another request/session".into());
            }
            let digest = updater_bridge_abort_cleanup_sha256(&known)?;
            let reported = match &witness.observation().report.subject {
                KeeperBridgeClosingSubject::NoSqlAttempt {
                    worker_confirmation_sha256,
                }
                | KeeperBridgeClosingSubject::BeforeSourceAborted {
                    worker_confirmation_sha256,
                    ..
                } => worker_confirmation_sha256,
            };
            if reported != &digest {
                return Err(
                    "Original closing does not carry this SAME own-worker confirmation".into(),
                );
            }
            self.context.require_current()?;
            Ok(())
        })();
        if let Err(reason) = checked {
            self.reason = Some(reason.clone());
            return Err(Box::new(WorkerUpdateBridgeFailure {
                reason,
                original: Some(self),
            }));
        }
        // Allocate new identities before moving any source field. No fallible
        // operation follows the ownership move, and LaunchGuard is never dropped.
        let session_id = uuid::Uuid::new_v4().to_string();
        let launch_id = uuid::Uuid::new_v4().to_string();
        let correlation = uuid::Uuid::new_v4().to_string();
        let WorkerUpdateBridge {
            stage,
            mut context,
            authorization,
            abort_worker,
            ..
        } = *self;
        let Stage::Attempt(attempt) = stage else {
            unreachable!("Checked original closing attempt")
        };
        let previous = ClosedOriginal {
            attempt,
            request: std::mem::replace(&mut context.request, request),
            correlation: std::mem::replace(&mut context.private_correlation, correlation),
            authorization,
            abort_worker: abort_worker.expect("Checked known own-worker completion"),
        };
        Ok(Box::new(WorkerReentrySession {
            session_id,
            launch_id,
            previous,
            preparation_attempted: false,
            files: None,
            context,
        }))
    }
}
impl WorkerReentrySession {
    /// Original closing/config/registration are retained before physical copy.
    /// A partial staging cannot be retried or rebound to another artifact.
    pub fn prepare_files(&mut self, fresh: ForwardReentryUpdater) -> Result<()> {
        self.require_current()?;
        if self.preparation_attempted {
            return Err(
                "Original V2 file preparation already attempted; retain partial staging".into(),
            );
        }
        self.preparation_attempted = true;
        let witness = self.previous.attempt.original_closing_witness()?;
        let reg = &self.context.registration.guard.0;
        let (domain, owner_id, epoch) = self.context.active.bridge_origin();
        let files = PreparedReentryFiles::prepare(
            BridgeFileContext {
                session_id: &self.session_id,
                launch_id: &self.launch_id,
                request: &self.context.request,
                worker: &reg.binding,
                configurations: &self.context.configurations,
                domain,
                keeper_owner_id: owner_id,
                keeper_owner_epoch: epoch,
            },
            fresh,
            &witness,
            || self.context.require_current(),
            || self.context.require_copy_guard(),
        )?;
        self.files = Some(Box::new(files));
        self.require_current()
    }
    pub fn bind_input(&mut self) -> Result<()> {
        self.require_current()?;
        let witness = self.previous.attempt.original_closing_witness()?;
        let predecessor = witness.input().predecessor.clone();
        let at = crate::store::now_ms();
        self.files
            .as_mut()
            .ok_or("Original V2 files missing")?
            .write_bootstrap(&witness, predecessor, at, || self.context.require_current())?;
        self.require_current()
    }
    pub fn request(&self) -> &UpdateRequest {
        &self.context.request
    }
    pub fn require_current(&self) -> Result<()> {
        self.context.require_current()?;
        if let Some(files) = &self.files {
            files.require_current()?;
        }
        let witness = self.previous.attempt.original_closing_witness()?;
        witness.require_current()?;
        if witness.input().request != self.previous.request
            || self.previous.correlation == self.context.private_correlation
            || !self
                .context
                .registration
                .guard
                .0
                .launching
                .load(Ordering::Acquire)
        {
            return Err("Reentry lost its original request/registration lineage".into());
        }
        Ok(())
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"sessionId":self.session_id,"launchId":self.launch_id,"phase":"original_reentry_session",
            "preparationAttempted":self.preparation_attempted,"files":self.files.as_ref().map(|f|f.diagnostics()),
            "previousRequestKey":self.previous.request.idempotency_key,"requestKey":self.context.request.idempotency_key,
            "previousAttempt":self.previous.attempt.diagnostics(),"previousAuthorization":self.previous.authorization.as_ref().map(|a|a.diagnostics()),
            "previousWorkerConfirmation":self.previous.abort_worker.diagnostics(),"registrationHeld":true,"updaterJournalRead":false,
            "newStartAttempted":false,"runtimeApplied":false})
    }
}
