//! Move the SAME registration into a new request; no release/reacquire gap.
use super::*;
mod authorization;
mod no_admission;
mod opening_cleanup;
mod pre_sql_cleanup;
use self::authorization::ReentryAuthorizationListener;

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
    preparation_attempted: bool,
    files: Option<Box<PreparedReentryFiles>>,
    attempt: Option<Box<ReentryLaunchAttempt>>,
    bind_failure: Option<Box<ReentryLaunchFailure>>,
    authorization_bind_attempted: bool,
    authorization: Option<ReentryAuthorizationListener>,
    previous: ClosedOriginal,
    opening_worker: Option<crate::update::OpeningWorkerAttempt>,
    pre_sql_worker: Option<crate::update::PreSqlWorkerAttempt>,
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
            attempt: None,
            bind_failure: None,
            authorization_bind_attempted: false,
            authorization: None,
            opening_worker: None,
            pre_sql_worker: None,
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
        if self.files.is_none() {
            return Err("Original V2 files missing".into());
        }
        if self.authorization.is_none() {
            if self.authorization_bind_attempted {
                return Err(
                    "V2 listener binding already attempted; retain SAME preparation".into(),
                );
            }
            self.authorization_bind_attempted = true;
            self.authorization = Some(ReentryAuthorizationListener::bind(
                &self.context.registration.guard.0.directory,
                &self.session_id,
            )?);
        }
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
        if let Some(attempt) = &self.attempt {
            attempt.require_original(&witness)?;
        }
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
            "previousWorkerConfirmation":self.previous.abort_worker.diagnostics(),
            "fixturePreviousWorkerConfirmation":self.previous.abort_worker.confirmation(),
            "fixtureOpeningWorkerConfirmation":self.opening_worker.as_ref().and_then(|a|a.confirmation()),"registrationHeld":true,"updaterJournalRead":false,
            "fixturePreSqlWorkerConfirmation":self.pre_sql_worker.as_ref().and_then(|a|a.confirmation()),
            "openingWorker":self.opening_worker_diagnostics(),"openingCleanup":self.attempt.as_ref().and_then(|a|a.opening_cleanup_diagnostics()),"openingClosing":self.opening_closing_observation(),
            "preSqlWorker":self.pre_sql_worker_diagnostics(),"preSqlCleanup":self.attempt.as_ref().and_then(|a|a.pre_sql_cleanup_diagnostics()),"preSqlClosing":self.pre_sql_closing_observation(),
            "attempt":self.attempt.as_ref().map(|a|a.diagnostics()),"bindFailure":self.bind_failure.as_ref().map(|a|&a.reason),
            "authorization":self.authorization.as_ref().map(|a|a.diagnostics()),"runtimeApplied":false})
    }
}

impl WorkerReentrySession {
    pub async fn send_start(&mut self) -> Result<KeeperBridgeReentryStatus> {
        self.require_current()?;
        if self.bind_failure.is_some() {
            return Err("V2 binding failed; retain SAME original preparation".into());
        }
        if self.authorization.is_none() {
            return Err("Original V2 authorization listener must be bound before Start".into());
        }
        let witness = self.previous.attempt.original_closing_witness()?;
        if self.attempt.is_none() {
            let files = self.files.take().ok_or("Original V2 files missing")?;
            match files.begin_reentry_launch(&witness) {
                Ok(attempt) => self.attempt = Some(attempt),
                Err(failure) => {
                    let reason = failure.reason.clone();
                    self.bind_failure = Some(failure);
                    return Err(reason);
                }
            }
        }
        self.attempt
            .as_mut()
            .unwrap()
            .send_start(&witness, || self.context.require_current())
            .await
    }
    pub async fn observe_start(&mut self) -> Result<KeeperBridgeReentryStatus> {
        self.require_current()?;
        let witness = self.previous.attempt.original_closing_witness()?;
        self.attempt
            .as_mut()
            .ok_or("Original V2 attempt missing; Observe cannot construct it")?
            .observe(&witness, || self.context.require_current())
            .await
    }
}

impl WorkerReentrySession {
    pub async fn request_abort(&mut self) -> Result<()> {
        self.require_current()?;
        let witness = self.previous.attempt.original_closing_witness()?;
        self.attempt
            .as_mut()
            .ok_or("Original V2 attempt missing")?
            .request_abort(&witness, || self.context.require_current())
            .await
    }
    pub async fn observe_abort(&mut self) -> Result<()> {
        self.require_current()?;
        let witness = self.previous.attempt.original_closing_witness()?;
        self.attempt
            .as_mut()
            .ok_or("Original V2 attempt missing")?
            .observe_abort(&witness, || self.context.require_current())
            .await
    }
}
