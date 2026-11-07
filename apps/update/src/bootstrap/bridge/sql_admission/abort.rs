//! Native intent latch only. No cleanup, release, cold attach or owner transfer.
use super::super::abort::{
    native::{receive_original, OriginalAbortRequest},
    AbortLatch,
};
use super::*;

#[derive(Default)]
pub(super) struct FreshAbort {
    pub(super) listener: Option<ipc::Listener>,
    attempted: bool,
    latch: AbortLatch,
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
        // The opaque argument came only from actual original peer/input checks.
        // The latch is stored on self BEFORE any reply; lost ACK never releases.
        let result = self
            .abort
            .latch
            .receive(request.request())
            .unwrap_or_else(|message| UpdaterBridgeAbortResult::Rejected { message });
        request.reply(result).await
    }
}
