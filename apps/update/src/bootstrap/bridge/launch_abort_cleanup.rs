//! Original live view; a copied challenge cannot construct this worker grant.
use super::*;
pub struct OriginalBridgeAbortCleanupView<'a> {
    original: BridgeAuthorizationView<'a>,
    challenge: &'a UpdaterBridgeAbortCleanupChallenge,
}
impl OriginalBridgeAbortCleanupView<'_> {
    pub fn challenge(&self) -> &UpdaterBridgeAbortCleanupChallenge {
        self.challenge
    }
    pub fn input(&self) -> &UpdaterBridgeBootstrap {
        self.original.input()
    }
    pub fn require_current(&self) -> Result<()> {
        self.original
            .require_actual_peer(self.challenge.updater.process_id)
    }
}
impl BridgeLaunchAttempt {
    pub fn original_abort_cleanup_view(&self) -> Result<OriginalBridgeAbortCleanupView<'_>> {
        need(self.abort.issued(), "Original abort missing")?;
        let original = self.original_view_mode(false, false)?;
        let challenge = self
            .cleanup
            .challenge()
            .ok_or("Original cleanup challenge missing")?;
        super::super::abort_cleanup::validate_bridge_abort_cleanup_challenge(
            original.input(),
            original.creation(),
            self.abort
                .binding()
                .ok_or("Original abort binding missing")?,
            challenge,
        )?;
        let view = OriginalBridgeAbortCleanupView {
            original,
            challenge,
        };
        view.require_current()?;
        Ok(view)
    }
    pub fn abort_worker_confirmation_issued(&self) -> bool {
        self.cleanup.confirmation_issued()
    }
    pub fn cleanup_observation(&self) -> Option<UpdaterBridgeAbortResult> {
        self.cleanup.observation()
    }
    pub async fn prepare_abort_cleanup(
        &mut self,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_abort_cleanup(CleanupOperation::Prepare, original)
            .await
    }
    pub async fn observe_abort_cleanup(
        &mut self,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_abort_cleanup(CleanupOperation::Observe, original)
            .await
    }
    pub async fn confirm_abort_worker(
        &mut self,
        w: UpdaterBridgeAbortWorkerConfirmation,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_abort_cleanup(CleanupOperation::Confirm(Box::new(w)), original)
            .await
    }
    async fn exchange_abort_cleanup(
        &mut self,
        op: CleanupOperation,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            let view = self.original_view_mode(false, false)?;
            let e = view.input().clone();
            let creation = view.creation().clone();
            need(
                self.abort.observation().is_some(),
                "Observe the same original abort before cleanup",
            )?;
            let token = &self
                .exchange
                .as_ref()
                .ok_or("Original launch missing")?
                .ticket
                .token;
            let mut q = self
                .abort
                .request(&e, &creation.envelope_sha256, token, true)?;
            q.command = match op {
                CleanupOperation::Prepare => self.cleanup.prepare()?,
                CleanupOperation::Observe => self.cleanup.observe()?,
                CleanupOperation::Confirm(w) => self.cleanup.confirm(&e, *w)?,
            };
            // Both preparation/confirmation memory precede this first await.
            let endpoint = ipc::endpoint(
                &self.files.runtime.join("update-state"),
                &updater_bridge_abort_endpoint_id(&e.launch_id),
            )
            .map_err(|e| e.to_string())?;
            let response = ipc::call(&endpoint, creation.process.process_id, &q)
                .await
                .map_err(|e| e.to_string())?;
            original()?;
            self.original_view_mode(false, false)?
                .require_actual_peer(creation.process.process_id)?;
            self.cleanup.accept(&e, &creation, &q.binding, response)
        }
        .await;
        self.retain(result)
    }
}
enum CleanupOperation {
    Prepare,
    Observe,
    Confirm(Box<UpdaterBridgeAbortWorkerConfirmation>),
}
