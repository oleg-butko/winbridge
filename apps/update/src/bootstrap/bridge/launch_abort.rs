//! Same original child/session, including before Ready and after startup expiry.
use super::*;

impl BridgeLaunchAttempt {
    pub fn abort_observation(&self) -> Option<UpdaterBridgeAbortResult> {
        self.abort.observation()
    }
    pub async fn request_abort(&mut self, original: impl FnMut() -> Result<()>) -> Result<()> {
        self.exchange_abort(false, original).await
    }
    pub async fn observe_abort(&mut self, original: impl FnMut() -> Result<()>) -> Result<()> {
        self.exchange_abort(true, original).await
    }
    async fn exchange_abort(
        &mut self,
        observe: bool,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            let view = self.original_view_mode(false, false)?;
            let e = view.input().clone();
            let creation = view.creation().clone();
            let token = &self
                .exchange
                .as_ref()
                .ok_or("Original launch missing")?
                .ticket
                .token;
            // Store the original request BEFORE the first await; cancellation
            // and lost ACK allow only Observe, never new work or another nonce.
            let q = self
                .abort
                .request(&e, &creation.envelope_sha256, token, observe)?;
            let endpoint = ipc::endpoint(
                &self.files.runtime.join("update-state"),
                &updater_bridge_abort_endpoint_id(&e.launch_id),
            )
            .map_err(|e| e.to_string())?;
            let r = ipc::call(&endpoint, creation.process.process_id, &q)
                .await
                .map_err(|e| e.to_string())?;
            original()?;
            self.original_view_mode(false, false)?
                .require_actual_peer(creation.process.process_id)?;
            self.abort.accept(r)
        }
        .await;
        self.retain(result)
    }
}
