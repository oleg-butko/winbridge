//! Readonly Ready service from a known new COMMIT, never from a saved row.
use super::*;

impl FreshBridgeAdmission {
    pub fn bind_ready_endpoint(&mut self) -> Result<()> {
        self.require_no_abort()?;
        self.bind_abort_if_unattempted()?;
        need(
            !self.ready_bind_attempted && !self.sql_attempted,
            "Ready bind already attempted or SQL started; retain original scope",
        )?;
        self.original.require_original_creation()?;
        let endpoint = ipc::endpoint(
            &self.original.runtime_directory().join("update-state"),
            &self.original.bootstrap().launch_id,
        )
        .map_err(|e| e.to_string())?;
        self.ready_bind_attempted = true;
        self.ready_listener = Some(ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?);
        let endpoint = ipc::endpoint(
            &self.original.runtime_directory().join("update-state"),
            &updater_bridge_handoff_endpoint_id(&self.original.bootstrap().launch_id),
        )
        .map_err(|e| e.to_string())?;
        self.handoff_listener = Some(ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?);
        self.original.require_original_creation()
    }
    pub(super) fn current_ready(&mut self) -> Result<UpdaterBridgeReady> {
        self.require_no_abort()?;
        self.original.require_authorized_current()?;
        let committed = self
            .commit
            .as_ref()
            .ok_or("Ready requires this process's known new admission COMMIT")?;
        let owner = self
            .owner
            .as_ref()
            .ok_or("Ready lost original SQL authority")?;
        let migration = self
            .migration
            .as_ref()
            .ok_or("Ready lost actual migration result")?;
        self.journal
            .as_mut()
            .ok_or("Ready lost original journal")?
            .require_original_bridge_admission(owner, committed)
            .map_err(|e| e.to_string())?;
        let record = committed.record();
        let e = self.original.bootstrap();
        let evidence = self
            .original
            .evidence()
            .ok_or("Ready lost original worker authorization")?;
        need(
            migration.previous_owner_epoch == e.keeper_owner_epoch
                && migration.owner_epoch == record.owner_epoch,
            "Ready actual migration/owner differs from original authorization",
        )?;
        let ready = UpdaterBridgeReady {
            bridge_ready_version: UPDATER_BRIDGE_READY_CONTRACT,
            creation: evidence.creation.clone(),
            worker: e.worker.clone(),
            request: e.request.clone(),
            original_owner_id: e.keeper_owner_id.clone(),
            original_owner_epoch: e.keeper_owner_epoch,
            from_schema: migration.from_schema,
            to_schema: migration.to_schema,
            owner_id: record.owner_id.clone(),
            owner_epoch: record.owner_epoch,
            update_id: record.update.update_id.clone(),
            admitted_at_ms: record.admitted_at_ms,
        };
        super::super::validate_bridge_ready(
            e,
            &evidence.creation,
            &ready,
            super::super::launch::clock()?,
        )?;
        if let Some(first) = &self.ready {
            need(first == &ready, "Original Ready observation changed")?;
        }
        self.original.require_authorized_current()?;
        Ok(ready)
    }
    /// One readonly request, bounded by the same original startup deadline.
    /// Cancellation retains the listener, same known COMMIT and OS authority.
    pub async fn serve_ready_once(&mut self) -> Result<()> {
        let result = async {
            // An unadmitted process must not accept a request as if it were Ready.
            self.current_ready()?;
            self.reason = Some("Ready reply unconfirmed; original COMMIT/lease retained".into());
            let remaining = self.original.remaining_startup()?;
            let (stream, pid) = tokio::time::timeout(
                remaining,
                self.ready_listener
                    .as_mut()
                    .ok_or("Original Ready listener missing")?
                    .accept(),
            )
            .await
            .map_err(|_| "Original Ready accept deadline expired")?
            .map_err(|e| e.to_string())?;
            self.handle_ready_stream(stream, pid).await
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|e| e.chars().take(1000).collect());
        result
    }
    pub(super) async fn handle_ready_stream(
        &mut self,
        mut stream: ipc::Stream,
        pid: u32,
    ) -> Result<()> {
        self.current_ready()?;
        self.original.require_actual_worker_peer(pid)?;
        let q: UpdaterBridgeReadyRequest =
            tokio::time::timeout(self.original.remaining_startup()?, ipc::read(&mut stream))
                .await
                .map_err(|_| "Original Ready read deadline expired")?
                .map_err(|e| e.to_string())?;
        let e = self.original.bootstrap();
        need(
            q.bridge_ready_version == UPDATER_BRIDGE_READY_CONTRACT
                && uuid(&q.request_id)
                && q.session_id == e.session_id
                && q.launch_id == e.launch_id
                && q.token_sha256 == e.token_sha256,
            "Ready request differs from original session/token/version",
        )?;
        let ready = self.current_ready()?;
        self.original.require_actual_worker_peer(pid)?;
        // Cache before write/await. Failed delivery cannot create a new Ready.
        self.ready = Some(ready.clone());
        let response = UpdaterBridgeReadyResponse {
            bridge_ready_version: UPDATER_BRIDGE_READY_CONTRACT,
            request_id: Some(q.request_id),
            result: UpdaterBridgeReadyResult::Ready {
                evidence: Box::new(ready),
            },
        };
        tokio::time::timeout(
            self.original.remaining_startup()?,
            ipc::write(&mut stream, &response),
        )
        .await
        .map_err(|_| "Original Ready reply unknown; retain same COMMIT/lease")?
        .map_err(|e| e.to_string())?;
        self.ready_reply_sent = true;
        self.original.require_authorized_current()
    }
}
