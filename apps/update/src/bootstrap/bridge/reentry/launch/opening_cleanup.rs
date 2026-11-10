//! Actual retained V2 child only; no grant from a copied opening challenge.
use super::*;
pub struct OriginalReentryOpeningCleanupView<'a> {
    original: ReentryAuthorizationView<'a>,
    challenge: &'a UpdaterBridgeOpeningCleanupV2Challenge,
}
impl OriginalReentryOpeningCleanupView<'_> {
    pub fn input(&self) -> &UpdaterBridgeReentryBootstrap {
        self.original.input()
    }
    pub fn challenge(&self) -> &UpdaterBridgeOpeningCleanupV2Challenge {
        self.challenge
    }
    pub fn require_current(&self) -> Result<()> {
        self.original
            .require_actual_peer(self.challenge.updater.process_id)
    }
}
impl ReentryLaunchAttempt {
    pub fn original_opening_cleanup_view(
        &self,
        previous: &OriginalBridgeClosingWitness<'_>,
    ) -> Result<OriginalReentryOpeningCleanupView<'_>> {
        need(
            self.abort.observation().is_some()
                && !self.ready.observed()
                && self.pre_sql_cleanup.is_none(),
            "Opening cleanup requires observed original abort and no Ready grant",
        )?;
        let original = self.created_view(previous, false)?;
        let challenge = self
            .opening_cleanup
            .as_ref()
            .and_then(|c| c.challenge())
            .ok_or("Original opening challenge missing")?;
        super::super::opening_cleanup::validate_opening_cleanup_challenge(
            original.input(),
            original.creation(),
            self.abort.binding().ok_or("Original abort missing")?,
            challenge,
        )?;
        let view = OriginalReentryOpeningCleanupView {
            original,
            challenge,
        };
        view.require_current()?;
        Ok(view)
    }
    pub async fn prepare_opening_cleanup(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_opening_cleanup(previous, None, original)
            .await
    }
    pub async fn confirm_opening_cleanup(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        w: UpdaterBridgeOpeningCleanupV2Confirmation,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_opening_cleanup(previous, Some(w), original)
            .await
    }
    async fn exchange_opening_cleanup(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        w: Option<UpdaterBridgeOpeningCleanupV2Confirmation>,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            need(
                self.abort.observation().is_some()
                    && !self.ready.observed()
                    && self.pre_sql_cleanup.is_none(),
                "Opening cleanup requires original abort/no Ready",
            )?;
            let c = self.created_view(previous, false)?.creation().clone();
            let e = &self.exchange.input;
            let request = if let Some(w) = w {
                let client = self
                    .opening_cleanup
                    .as_mut()
                    .ok_or("Original opening preparation missing")?;
                if client.confirmation_issued() {
                    need(
                        client.confirmation() == Some(&w),
                        "Opening retry changed first worker confirmation",
                    )?;
                    client.observe()?
                } else {
                    client.confirm(e, w)?
                }
            } else if let Some(client) = &self.opening_cleanup {
                client.observe()?
            } else {
                let client = super::super::opening_cleanup::Client::new(
                    e,
                    &c,
                    self.abort.binding().ok_or("Original abort missing")?,
                )?;
                let q = client.prepare();
                self.opening_cleanup = Some(client);
                q
            };
            let endpoint = ipc::endpoint(
                &self.files.base.runtime.join("update-state"),
                &updater_bridge_opening_cleanup_v2_endpoint_id(&e.original.launch_id),
            )
            .map_err(|e| e.to_string())?;
            let response = ipc::call(&endpoint, c.creation.process.process_id, &request)
                .await
                .map_err(|e| e.to_string())?;
            // Correlation memory survives a late physical failure; it is not a grant.
            self.opening_cleanup
                .as_mut()
                .unwrap()
                .accept(e, &c, &request, response)?;
            self.created_view(previous, false)?
                .require_actual_peer(c.creation.process.process_id)?;
            original()
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s: &String| s.chars().take(1000).collect());
        result
    }
    pub fn opening_cleanup_diagnostics(&self) -> Option<serde_json::Value> {
        self.opening_cleanup.as_ref().map(|c| c.diagnostics())
    }
}
