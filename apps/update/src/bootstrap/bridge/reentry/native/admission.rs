//! One V2 creator/nonce/abort receiver owns one SQL attempt and its Ready.
//! No V1 authority constructor, serialized-row attach or post-error reopen.
use super::*;
use crate::journal::{
    BridgeAdmission, BridgeAdmissionAttempt, BridgeAdmissionCommit, BridgeAdmissionOutcome,
    BridgeAdmissionSpec, MigratingOwnerFailure, MigrationOwnership, UpdateAuthority, UpdateJournal,
};

#[must_use = "Retain SAME V2 creator, listeners, writer and owner after any unknown outcome"]
pub struct OriginalReentryAdmission {
    // SQL and its borrowed owner leases retire before the physical creator pins.
    journal: Option<UpdateJournal>,
    attempt: Option<BridgeAdmissionAttempt>,
    owner: Option<UpdateAuthority>,
    migration: Option<MigrationOwnership>,
    opening: Option<Box<MigratingOwnerFailure>>,
    commit: Option<Box<BridgeAdmissionCommit>>,
    existing: Option<Box<BridgeAdmission>>,
    sql_attempted: bool,
    spec: Option<BridgeAdmissionSpec>,
    opening_observation: Option<KeeperBridgeOpeningReceiptV2>,
    opening_cleanup_listener: Option<ipc::Listener>,
    opening_cleanup: super::super::opening_cleanup::Producer,
    opening_closing: Option<crate::bootstrap::bridge::closing_v2_client::ClosingV2Client>,
    opening_retirement: Option<Box<crate::journal::OriginalOpeningRetirement>>,
    opening_retired: bool,
    pre_sql_cleanup: super::super::pre_sql_cleanup::Producer,
    pre_sql_closing: Option<crate::bootstrap::bridge::closing_v2_client::ClosingV2Client>,
    pre_sql_retired: bool,
    bind_attempted: bool,
    prepared: bool,
    ready_listener: Option<ipc::Listener>,
    // Reserve the V2 phase slot BEFORE SQL. No Handoff frame/effect grant yet.
    phase_listener: Option<ipc::Listener>,
    ready: Option<UpdaterBridgeReentryReady>,
    ready_sent: bool,
    reason: Option<String>,
    original: Box<OriginalWorkerReentryAuthorizationAttempt>,
}
impl OriginalWorkerReentryAuthorizationAttempt {
    /// Synchronous transfer preserves the SAME early abort listener and nonce.
    /// No SQL, endpoint rebind or authorization refresh occurs here.
    pub fn begin_reentry_admission(self: Box<Self>) -> OriginalReentryAdmission {
        OriginalReentryAdmission {
            journal: None,
            attempt: None,
            owner: None,
            migration: None,
            opening: None,
            commit: None,
            existing: None,
            sql_attempted: false,
            spec: None,
            opening_observation: None,
            opening_cleanup_listener: None,
            opening_cleanup: Default::default(),
            opening_closing: None,
            opening_retirement: None,
            opening_retired: false,
            pre_sql_cleanup: Default::default(),
            pre_sql_closing: None,
            pre_sql_retired: false,
            bind_attempted: false,
            prepared: false,
            ready_listener: None,
            phase_listener: None,
            ready: None,
            ready_sent: false,
            reason: None,
            original: self,
        }
    }
}
impl OriginalReentryAdmission {
    /// A failed bind/post-check remains a terminal preparation failure. Keep
    /// every already-bound listener; there is no replacement bind or nonce.
    pub fn bind_startup_endpoints(&mut self) -> Result<()> {
        need(
            !self.bind_attempted && !self.sql_attempted,
            "V2 preparation already attempted; retain SAME resources",
        )?;
        self.original.require_prepared()?;
        self.bind_attempted = true;
        self.reason = Some("V2 endpoint preparation unconfirmed; no SQL".into());
        let b = &self.original.bootstrap().original;
        let directory = self.original.runtime_directory().join("update-state");
        let cleanup = ipc::endpoint(
            &directory,
            &updater_bridge_opening_cleanup_v2_endpoint_id(&b.launch_id),
        )
        .map_err(|e| e.to_string())?;
        self.opening_cleanup_listener =
            Some(ipc::Listener::bind(&cleanup).map_err(|e| e.to_string())?);
        let endpoint = ipc::endpoint(
            &directory,
            &updater_bridge_reentry_ready_endpoint_id(&b.launch_id),
        )
        .map_err(|e| e.to_string())?;
        self.ready_listener = Some(ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?);
        // Private V2 slot: not a V1 fallback and not an advertised Handoff API.
        let endpoint = ipc::endpoint(
            &directory,
            &updater_bridge_handoff_endpoint_id(&format!("handoff.v2:{}", b.launch_id)),
        )
        .map_err(|e| e.to_string())?;
        self.phase_listener = Some(ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?);
        self.original.require_prepared()?;
        self.prepared = true;
        self.reason = None;
        Ok(())
    }
    pub async fn admit(&mut self) -> Result<()> {
        need(
            !self.sql_attempted,
            "V2 SQL already attempted; observe SAME operation, never reissue",
        )?;
        need(
            self.prepared && self.ready_listener.is_some() && self.phase_listener.is_some(),
            "Original V2 endpoints must be prepared before SQL",
        )?;
        self.reason = Some("Original V2 authorization refresh unconfirmed; no SQL".into());
        self.original.refresh().await?;
        self.original.require_authorized_current()?;
        let e = &self.original.bootstrap().original;
        let grant = self.original.evidence().ok_or("V2 authorization missing")?;
        let spec = BridgeAdmissionSpec {
            session_id: e.session_id.clone(),
            launch_id: e.launch_id.clone(),
            envelope_sha256: grant.creation.creation.envelope_sha256.clone(),
            request: e.request.clone(),
            worker: e.worker.clone(),
            keeper: e.keeper.clone(),
            prepared_at_ms: e.prepared_at_ms,
            startup_deadline_at_ms: e.startup_deadline_at_ms,
        };
        // No await until the real COMMIT/failure is retained on this actor.
        self.spec = Some(spec.clone());
        self.sql_attempted = true;
        self.reason = Some("Original V2 SQL outcome unconfirmed; writer/lease retained".into());
        let result = self.admit_once(&spec);
        self.reason = result
            .as_ref()
            .err()
            .map(|e| e.chars().take(1000).collect());
        result
    }
    fn admit_once(&mut self, spec: &BridgeAdmissionSpec) -> Result<()> {
        match UpdateJournal::open_existing_for_reentry_admission(spec, &self.original) {
            Ok((j, o, m)) => {
                self.journal = Some(j);
                self.owner = Some(o);
                self.migration = Some(m);
            }
            Err(f) => {
                let reason = f.to_string();
                self.opening = Some(f);
                return Err(reason);
            }
        }
        self.original.require_authorized_current()?;
        let j = self.journal.as_mut().unwrap();
        let owner = self.owner.as_ref().unwrap();
        self.attempt = Some(
            j.begin_bridge_admission_attempt(owner, spec, &spec.request.expected)
                .map_err(|e| e.to_string())?,
        );
        match j
            .issue_bridge_admission(owner, self.attempt.as_mut().unwrap())
            .map_err(|e| e.to_string())?
        {
            BridgeAdmissionOutcome::Committed(c) => self.commit = Some(c),
            BridgeAdmissionOutcome::Existing(r) => {
                self.existing = Some(r);
                return Err("Existing V2 admission is data only; no Ready/Handoff".into());
            }
        }
        // Capture known COMMIT BEFORE a late scope/deadline failure.
        self.original.require_authorized_current()
    }
    /// Late read-only observation through the same actual creator/lease. Abort
    /// and expiry forbid new work but do not discard the original SQL outcome.
    pub fn observe_original_sql(&mut self) -> Result<bool> {
        self.original.require_observation_scope()?;
        if self.opening.is_some() {
            self.observe_original_no_admission()?;
            return Ok(false);
        }
        let Some(attempt) = self.attempt.as_mut() else {
            need(
                self.commit.is_none(),
                "Original V2 attempt missing; no cached grant",
            )?;
            if self.journal.is_some() {
                self.observe_original_no_admission()?;
            }
            return Ok(false);
        };
        let observed = self
            .journal
            .as_mut()
            .ok_or("Original V2 journal missing")?
            .observe_original_bridge_admission(
                self.owner.as_ref().ok_or("Original V2 owner missing")?,
                attempt,
            )
            .map_err(|e| e.to_string())?;
        match observed {
            Some(commit) => self.commit = Some(commit),
            None => {
                need(
                    self.commit.is_none(),
                    "Original V2 COMMIT regressed; retain barrier",
                )?;
                self.observe_original_no_admission()?;
                return Ok(false);
            }
        }
        self.original.require_observation_scope()?;
        Ok(true)
    }
    fn observe_original_no_admission(&mut self) -> Result<()> {
        need(
            self.commit.is_none() && self.existing.is_none(),
            "Original V2 admission exists; no no-row proof",
        )?;
        self.original.require_observation_scope()?;
        let spec = self
            .spec
            .as_ref()
            .ok_or("Original V2 pre-SQL spec missing")?;
        let e = &self.original.bootstrap().original;
        let parent = crate::journal::BridgeParentExpectation {
            owner_id: e.keeper_owner_id.clone(),
            owner_epoch: e.keeper_owner_epoch,
        };
        let value = if let Some(failure) = self.opening.as_mut() {
            failure.observe_original_opening_receipt(spec, &parent)
        } else {
            self.journal
                .as_mut()
                .ok_or("Original V2 journal missing")?
                .observe_original_opening_receipt(
                    self.owner.as_ref().ok_or("Original V2 owner missing")?,
                    spec,
                    &parent,
                )
        }
        .map_err(|e| e.to_string())?;
        need(
            self.opening_observation
                .as_ref()
                .is_none_or(|first| first == &value),
            "Original V2 no-admission observation changed",
        )?;
        // Retain the actual read before a late physical check, never a permission.
        self.opening_observation = Some(value);
        self.original.require_observation_scope()
    }
    fn current_ready(&mut self) -> Result<UpdaterBridgeReentryReady> {
        self.original.require_authorized_current()?;
        let commit = self
            .commit
            .as_ref()
            .ok_or("V2 Ready requires SAME known new COMMIT")?;
        self.journal
            .as_mut()
            .ok_or("Original V2 journal missing")?
            .require_original_bridge_admission(
                self.owner.as_ref().ok_or("Original V2 owner missing")?,
                commit,
            )
            .map_err(|e| e.to_string())?;
        let ready = super::super::ready::from_admission(
            self.original.bootstrap(),
            &self
                .original
                .evidence()
                .ok_or("Original V2 grant missing")?
                .creation,
            self.migration
                .as_ref()
                .ok_or("Original V2 migration missing")?,
            commit.record(),
            crate::bootstrap::bridge::launch::clock()?,
        )?;
        need(
            self.ready.as_ref().is_none_or(|first| first == &ready),
            "Original V2 Ready changed its first COMMIT",
        )?;
        self.original.require_authorized_current()?;
        Ok(ready)
    }
    /// Select only raw accepts. Once a frame is accepted it is processed before
    /// another accept, so Ready cannot cancel an already-consumed abort frame.
    pub async fn serve_ready_once(&mut self) -> Result<()> {
        self.current_ready()?;
        let remaining = self.original.remaining_startup()?;
        enum Incoming {
            Abort(ipc::Stream, u32),
            Ready(ipc::Stream, u32),
        }
        let ready = self
            .ready_listener
            .as_mut()
            .ok_or("Original V2 Ready listener missing")?;
        let abort = self.original.abort_listener()?;
        let incoming = tokio::time::timeout(remaining, async {
            tokio::select! {
                biased;
                a=abort.accept()=>a.map(|(s,p)|Incoming::Abort(s,p)),
                r=ready.accept()=>r.map(|(s,p)|Incoming::Ready(s,p)),
            }
        })
        .await
        .map_err(|_| "Original V2 startup deadline expired; resources retained")?
        .map_err(|e| e.to_string())?;
        match incoming {
            Incoming::Abort(stream, pid) => {
                self.original.handle_abort_stream(stream, pid).await?;
                Err("Original V2 abort latched; no Ready or new SQL".into())
            }
            Incoming::Ready(mut stream, pid) => {
                self.original.require_worker_peer(pid)?;
                let q: UpdaterBridgeReentryReadyRequest = tokio::time::timeout(
                    self.original.remaining_startup()?,
                    ipc::read(&mut stream),
                )
                .await
                .map_err(|_| "V2 Ready read deadline expired")?
                .map_err(|e| e.to_string())?;
                let e = self.original.bootstrap();
                let c = &self
                    .original
                    .evidence()
                    .ok_or("Original V2 grant missing")?
                    .creation;
                need(
                    q.bridge_reentry_ready_version == UPDATER_BRIDGE_REENTRY_READY_CONTRACT
                        && uuid(&q.request_id)
                        && q.session_id == e.original.session_id
                        && q.launch_id == e.original.launch_id
                        && q.token_sha256 == e.original.token_sha256
                        && q.creation_sha256 == keeper_bridge_reentry_creation_sha256(c)?,
                    "V2 Ready request changed version/creator/session/token; no V1 fallback",
                )?;
                let ready = self.current_ready()?;
                self.original.require_worker_peer(pid)?;
                self.ready = Some(ready.clone());
                self.reason = Some("V2 Ready delivery unconfirmed; SAME COMMIT retained".into());
                let r = UpdaterBridgeReentryReadyResponse {
                    bridge_reentry_ready_version: UPDATER_BRIDGE_REENTRY_READY_CONTRACT,
                    request_id: Some(q.request_id),
                    result: UpdaterBridgeReentryReadyResult::Ready {
                        evidence: Box::new(ready),
                    },
                };
                tokio::time::timeout(
                    self.original.remaining_startup()?,
                    ipc::write(&mut stream, &r),
                )
                .await
                .map_err(|_| "V2 Ready reply unknown; retain SAME COMMIT/lease")?
                .map_err(|e| e.to_string())?;
                self.ready_sent = true;
                self.original.require_authorized_current()?;
                self.reason = None;
                Ok(())
            }
        }
    }
    pub fn abort_pending(&self) -> bool {
        self.original.abort_pending()
    }
    pub fn original_admission_known(&self) -> bool {
        self.commit.is_some()
    }
    pub fn original_admission_observation_pending(&self) -> bool {
        self.attempt
            .as_ref()
            .is_some_and(|a| a.commit_observation_pending())
    }
    pub fn ready_serve_available(&self) -> bool {
        self.prepared
            && self.ready_listener.is_some()
            && self.commit.is_some()
            && self.original.require_authorized_current().is_ok()
    }
    pub fn opening_cleanup_receiver_bound(&self) -> bool {
        self.opening_cleanup_listener.is_some()
    }
    /// Same early receiver remains usable after SQL/Ready failure and expiry.
    pub async fn accept_abort(&mut self) -> Result<()> {
        self.original.accept_abort().await
    }
    pub fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"originalAuthorization":self.original.diagnostics(),"sqlAttempted":self.sql_attempted,
            "opening":self.opening.as_ref().map(|f|f.diagnostics()),"noAdmissionObservation":self.opening_observation,"ownerRetained":self.owner.is_some(),
            "migration":self.migration,"attempt":self.attempt.as_ref().map(|a|a.diagnostics()),
            "newCommitObserved":self.commit.is_some(),"existingObserved":self.existing.is_some(),
            "endpointBindAttempted":self.bind_attempted,"prepared":self.prepared,"readyEndpointBound":self.ready_listener.is_some(),
            "phaseSlotReserved":self.phase_listener.is_some(),"readyRetained":self.ready.is_some(),"readySent":self.ready_sent,
            "reason":self.reason,"openingCleanup":self.opening_cleanup_diagnostics(),"preSqlCleanup":self.pre_sql_cleanup_diagnostics(),"effectsAuthorized":false,"retirementAuthorized":false})
    }
}

mod opening_cleanup;
mod pre_sql_cleanup;
