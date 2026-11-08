//! Native abort latch and separately approved cleanup; no cold attach or owner transfer.
use super::super::abort::{
    native::{receive_original, OriginalAbortRequest},
    AbortLatch,
};
use super::*;
use crate::journal::BridgeAbortIntentExecution;
mod cleanup;
pub(crate) use cleanup::OriginalBridgeAbortCleanupApproval;

/// Only this actual original peer handler can mint it. No DTO constructor.
pub(crate) struct OriginalBridgeAbortApproval {
    binding: UpdaterBridgeAbortBinding,
    runtime: PathBuf,
}
impl OriginalBridgeAbortApproval {
    pub(crate) fn into_parts(self) -> (UpdaterBridgeAbortBinding, PathBuf) {
        (self.binding, self.runtime)
    }
}

#[derive(Default)]
pub(super) struct FreshAbort {
    pub(super) listener: Option<ipc::Listener>,
    attempted: bool,
    latch: AbortLatch,
    approval: Option<OriginalBridgeAbortApproval>,
    intent: Option<BridgeAbortIntentExecution>,
    intent_bind_attempted: bool,
    first_intent_error: Option<String>,
    cleanup: Option<cleanup::OriginalCleanup>,
}
impl FreshBridgeAdmission {
    pub fn abort_pending(&self) -> bool {
        self.abort.latch.pending()
    }
    pub(super) fn require_no_abort(&self) -> Result<()> {
        need(
            !self.abort_pending(),
            "Original abort pending; no new work or authority unlock",
        )
    }
    pub(super) fn abort_intent_diagnostics(&self) -> Option<serde_json::Value> {
        (self.abort.intent_bind_attempted || self.abort.intent.is_some()).then(|| {
            serde_json::json!({"bindAttempted":self.abort.intent_bind_attempted,
                "execution":self.abort.intent.as_ref().map(|e|e.diagnostics()),
                "firstError":self.abort.first_intent_error})
        })
    }
    pub(in crate::bootstrap) fn drive_original_abort_intent(&mut self) -> Result<()> {
        if self
            .abort
            .cleanup
            .as_ref()
            .is_some_and(|s| s.worker_confirmation_held())
        {
            return self.drive_original_abort_cleanup();
        }
        let result = self.drive_original_abort_intent_inner();
        if let Err(error) = &result {
            if self.abort.first_intent_error.is_none() {
                self.abort.first_intent_error = Some(error.chars().take(1000).collect());
            }
        }
        result
    }
    fn drive_original_abort_intent_inner(&mut self) -> Result<()> {
        if !self.abort_pending() || self.commit.is_none() {
            return Ok(());
        }
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)?;
        if self.abort.intent.is_none() {
            need(
                !self.abort.intent_bind_attempted,
                "Original abort intent binding unconfirmed; no replacement",
            )?;
            self.abort.intent_bind_attempted = true;
            let approval = self
                .abort
                .approval
                .take()
                .ok_or("Original peer abort approval missing")?;
            self.abort.intent = Some(
                self.journal
                    .as_mut()
                    .ok_or("Original abort journal missing")?
                    .authorize_original_bridge_abort_intent(
                        self.owner.as_ref().ok_or("Original abort owner missing")?,
                        self.commit.as_deref().ok_or("Original admission missing")?,
                        approval,
                    )
                    .map_err(|e| e.to_string())?,
            );
        }
        let execution = self.abort.intent.as_mut().unwrap();
        let journal = self
            .journal
            .as_mut()
            .ok_or("Original abort journal missing")?;
        if !execution.issued() {
            journal
                .issue_original_bridge_abort_intent(execution)
                .map_err(|e| e.to_string())?;
        } else if !execution.known() {
            journal
                .observe_original_bridge_abort_intent(execution)
                .map_err(|e| e.to_string())?;
        }
        self.original
            .original_creation()
            .require_abort_peer(self.original.bootstrap().worker.process.process_id)
    }
    pub fn bind_abort_endpoint(&mut self) -> Result<()> {
        need(
            !self.abort.attempted && !self.sql_attempted,
            "Original abort bind already attempted or SQL issued; retain scope",
        )?;
        self.original.require_original_creation()?;
        let endpoint = ipc::endpoint(
            &self.original.runtime_directory().join("update-state"),
            &updater_bridge_abort_endpoint_id(&self.original.bootstrap().launch_id),
        )
        .map_err(|e| e.to_string())?;
        self.abort.attempted = true;
        self.abort.listener = Some(ipc::Listener::bind(&endpoint).map_err(|e| e.to_string())?);
        self.original.require_original_creation()
    }
    pub(super) fn bind_abort_if_unattempted(&mut self) -> Result<()> {
        if !self.abort.attempted {
            self.bind_abort_endpoint()?;
        }
        need(
            self.abort.listener.is_some(),
            "Original abort listener unavailable; no startup",
        )
    }
    pub(in crate::bootstrap) async fn serve_abort_once(&mut self) -> Result<()> {
        let (stream, pid) = tokio::time::timeout(
            ipc::TIMEOUT,
            self.abort
                .listener
                .as_mut()
                .ok_or("Original abort listener missing")?
                .accept(),
        )
        .await
        .map_err(|_| "Original abort accept timeout; resources retained")?
        .map_err(|e| e.to_string())?;
        self.handle_abort_stream(stream, pid).await
    }
    pub(super) async fn handle_abort_stream(
        &mut self,
        stream: ipc::Stream,
        pid: u32,
    ) -> Result<()> {
        if let Some(request) =
            receive_original(self.original.original_creation(), stream, pid, false).await
        {
            self.latch_original_abort(request).await?;
        }
        Ok(())
    }
    pub(super) async fn latch_original_abort(
        &mut self,
        request: OriginalAbortRequest,
    ) -> Result<()> {
        if !matches!(
            request.request().command,
            UpdaterBridgeAbortCommand::Request {} | UpdaterBridgeAbortCommand::Observe {}
        ) {
            let result = self
                .handle_original_cleanup(request.request())
                .unwrap_or_else(|message| UpdaterBridgeAbortResult::Rejected { message });
            return request.reply(result).await;
        }
        // The opaque argument came only from actual original peer/input checks.
        // The latch is stored on self BEFORE any reply; lost ACK never releases.
        let result = self
            .abort
            .latch
            .receive(request.request())
            .unwrap_or_else(|message| UpdaterBridgeAbortResult::Rejected { message });
        if self.abort.approval.is_none()
            && !self.abort.intent_bind_attempted
            && matches!(result, UpdaterBridgeAbortResult::Pending { .. })
        {
            self.abort.approval = Some(OriginalBridgeAbortApproval {
                binding: request.request().binding.clone(),
                runtime: self.original.runtime_directory().to_path_buf(),
            });
        }
        // Unknown outcome remains on self BEFORE replying. No cleanup permit
        // follows from this durable intent or from the pending wire result.
        let _ = self.drive_original_abort_intent();
        request.reply(result).await
    }
}

impl FreshBridgeAdmission {
    pub(in crate::bootstrap::bridge::sql_admission) fn abort_binding_for_closing(
        &self,
    ) -> Result<UpdaterBridgeAbortBinding> {
        self.abort
            .latch
            .binding()
            .cloned()
            .ok_or("Original closing abort latch missing".into())
    }
}
