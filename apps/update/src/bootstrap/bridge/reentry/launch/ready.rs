//! Read-only V2 observation from the same held child, never Keeper confirmation.
use super::*;

impl ReentryLaunchAttempt {
    pub async fn observe_ready(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<UpdaterBridgeReentryReady> {
        self.reason = Some("V2 Ready unconfirmed; retain SAME child and startup window".into());
        let result = async {
            original()?;
            let view = self.authorization_view(previous)?;
            let creation = view.creation().clone();
            let b = &self.exchange.input.original;
            let q = UpdaterBridgeReentryReadyRequest {
                bridge_reentry_ready_version: UPDATER_BRIDGE_REENTRY_READY_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                session_id: b.session_id.clone(),
                launch_id: b.launch_id.clone(),
                creation_sha256: keeper_bridge_reentry_creation_sha256(&creation)?,
                token_sha256: b.token_sha256.clone(),
            };
            let endpoint = ipc::endpoint(
                &self.files.base.runtime.join("update-state"),
                &updater_bridge_reentry_ready_endpoint_id(&b.launch_id),
            )
            .map_err(|e| e.to_string())?;
            let response = ipc::call_with_timeout(
                &endpoint,
                creation.creation.process.process_id,
                &q,
                view.remaining_startup()?,
            )
            .await
            .map_err(|e| e.to_string())?;
            let ready = self.ready.accept(
                &self.exchange.input,
                &creation,
                &q,
                response,
                crate::bootstrap::bridge::launch::clock()?,
            )?;
            // ReadyClient has already retained the first valid receipt before
            // any of these fallible physical/scope checks.
            let view = self.authorization_view(previous)?;
            need(
                view.creation() == &creation,
                "V2 Created evidence changed across Ready",
            )?;
            view.require_actual_peer(creation.creation.process.process_id)?;
            view.remaining_startup()?;
            original()?;
            Ok(ready)
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s: &String| s.chars().take(1000).collect());
        result
    }
}
