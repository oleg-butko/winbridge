//! Original created child/previous-closing custody; JSON alone cannot make this view.
use super::*;
pub struct OriginalReentryPreSqlCleanupView<'a> {
    original: ReentryAuthorizationView<'a>,
    challenge: &'a UpdaterBridgePreSqlCleanupV2Challenge,
}
impl OriginalReentryPreSqlCleanupView<'_> {
    pub fn input(&self) -> &UpdaterBridgeReentryBootstrap {
        self.original.input()
    }
    pub fn challenge(&self) -> &UpdaterBridgePreSqlCleanupV2Challenge {
        self.challenge
    }
    pub fn require_current(&self) -> Result<()> {
        self.original
            .require_actual_peer(self.challenge.updater.process_id)
    }
}
impl ReentryLaunchAttempt {
    pub fn original_pre_sql_cleanup_view(
        &self,
        previous: &OriginalBridgeClosingWitness<'_>,
    ) -> Result<OriginalReentryPreSqlCleanupView<'_>> {
        need(
            self.abort.observation().is_some()
                && !self.ready.observed()
                && self.opening_cleanup.is_none(),
            "Pre-SQL cleanup requires original abort/no Ready or opening attempt",
        )?;
        let original = self.created_view(previous, false)?;
        let client = self
            .pre_sql_cleanup
            .as_ref()
            .ok_or("Original pre-SQL client missing")?;
        need(
            original.creation() == client.creation(),
            "Pre-SQL original creation changed",
        )?;
        let challenge = client
            .challenge()
            .ok_or("Original pre-SQL challenge missing")?;
        super::super::pre_sql_cleanup::validate_pre_sql_cleanup_challenge(
            original.input(),
            original.creation(),
            self.abort.binding().ok_or("Original abort missing")?,
            challenge,
        )?;
        let view = OriginalReentryPreSqlCleanupView {
            original,
            challenge,
        };
        view.require_current()?;
        Ok(view)
    }
    pub async fn prepare_pre_sql_cleanup(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_pre_sql_cleanup(previous, None, original)
            .await
    }
    pub async fn confirm_pre_sql_cleanup(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        w: UpdaterBridgePreSqlCleanupV2Confirmation,
        original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.exchange_pre_sql_cleanup(previous, Some(w), original)
            .await
    }
    async fn exchange_pre_sql_cleanup(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        w: Option<UpdaterBridgePreSqlCleanupV2Confirmation>,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            need(
                self.abort.observation().is_some()
                    && !self.ready.observed()
                    && self.opening_cleanup.is_none(),
                "Pre-SQL cleanup cannot replace Ready/opening/unknown cleanup",
            )?;
            let c = self.created_view(previous, false)?.creation().clone();
            let e = &self.exchange.input;
            let q = if let Some(w) = w {
                let client = self
                    .pre_sql_cleanup
                    .as_mut()
                    .ok_or("Original pre-SQL preparation missing")?;
                if client.confirmation_issued() {
                    need(
                        client.confirmation() == Some(&w),
                        "Pre-SQL retry changed first worker confirmation",
                    )?;
                    client.observe()?
                } else {
                    client.confirm(e, w)?
                }
            } else if let Some(client) = self.pre_sql_cleanup.as_mut() {
                client.observe()?
            } else {
                self.pre_sql_cleanup = Some(super::super::pre_sql_cleanup::Client::new(
                    e,
                    &c,
                    self.abort.binding().ok_or("Original abort missing")?,
                )?);
                self.pre_sql_cleanup.as_mut().unwrap().prepare()?
            };
            let endpoint = ipc::endpoint(
                &self.files.base.runtime.join("update-state"),
                &updater_bridge_pre_sql_cleanup_v2_endpoint_id(&e.original.launch_id),
            )
            .map_err(|e| e.to_string())?;
            let r = ipc::call(&endpoint, c.creation.process.process_id, &q)
                .await
                .map_err(|e| e.to_string())?;
            self.pre_sql_cleanup
                .as_mut()
                .unwrap()
                .accept(e, &c, &q, r)?;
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
    pub fn pre_sql_cleanup_diagnostics(&self) -> Option<serde_json::Value> {
        self.pre_sql_cleanup.as_ref().map(|c| c.diagnostics())
    }
}
