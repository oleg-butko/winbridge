//! Opaque grant requires SAME original Active/registration + actual created child.
use super::*;
use winbridge_update::bootstrap::OriginalReentryPreSqlCleanupView;
impl OriginalUpdaterSession {
    fn pre_sql_worker_grant(
        &self,
        view: &OriginalReentryPreSqlCleanupView<'_>,
    ) -> Result<OriginalPreSqlWorkerGrant> {
        self.require_current()?;
        view.require_current()?;
        let b = &view.input().original;
        if b.worker != self.registration.guard.0.binding || b.request != self.request {
            return Err("Pre-SQL challenge belongs to another original worker/request".into());
        }
        let origin = self.no_admission_worker_origin()?;
        self.require_current()?;
        view.require_current()?;
        Ok(OriginalPreSqlWorkerGrant {
            scope: OriginalPreSqlWorkerScope {
                challenge: view.challenge().clone(),
                origin,
            },
        })
    }
}
impl WorkerReentrySession {
    pub async fn prepare_pre_sql_cleanup(&mut self) -> Result<()> {
        self.require_current()?;
        let previous = self.previous.attempt.original_closing_witness()?;
        self.attempt
            .as_mut()
            .ok_or("Original V2 attempt missing")?
            .prepare_pre_sql_cleanup(&previous, || self.context.require_current())
            .await
    }
    pub async fn drive_pre_sql_worker_confirmation(&mut self) -> Result<()> {
        self.require_current()?;
        let previous = self.previous.attempt.original_closing_witness()?;
        let attempt = self.attempt.as_ref().ok_or("Original V2 attempt missing")?;
        let view = attempt.original_pre_sql_cleanup_view(&previous)?;
        if view.input().original.session_id != self.session_id
            || view.input().original.launch_id != self.launch_id
        {
            return Err("Original pre-SQL session changed".into());
        }
        if self.pre_sql_worker.is_none() {
            self.pre_sql_worker = Some(crate::update::PreSqlWorkerAttempt::new(
                self.context.pre_sql_worker_grant(&view)?,
            ));
        }
        let a = self.pre_sql_worker.as_mut().unwrap();
        if a.challenge() != view.challenge() {
            return Err("Pre-SQL challenge changed; retain SAME own-worker attempt".into());
        }
        let w = self.context.worker.observe_original_pre_sql_worker(a)?;
        if a.confirmation() != Some(&w) {
            return Err("Own-worker result not retained before delivery".into());
        }
        view.require_current()?;
        self.context.require_current()?;
        self.attempt
            .as_mut()
            .unwrap()
            .confirm_pre_sql_cleanup(&previous, w, || self.context.require_current())
            .await
    }
    pub fn pre_sql_worker_diagnostics(&self) -> Option<serde_json::Value> {
        self.pre_sql_worker.as_ref().map(|a| a.diagnostics())
    }
    /// Survives child exit/lost Confirm ACK; never issues a new confirmation.
    pub async fn observe_pre_sql_closing(&mut self) -> Result<()> {
        self.require_current()?;
        let a = self
            .pre_sql_worker
            .as_mut()
            .ok_or("Original own-worker pre-SQL observation missing")?;
        let known = a
            .confirmation()
            .cloned()
            .ok_or("Original own-worker pre-SQL confirmation unknown")?;
        if self.context.worker.observe_original_pre_sql_worker(a)? != known {
            return Err("Own-worker pre-SQL observation changed before closing".into());
        }
        let previous = self.previous.attempt.original_closing_witness()?;
        self.attempt
            .as_mut()
            .ok_or("Original V2 attempt missing")?
            .observe_pre_sql_closing(&previous, &known, || self.context.require_current())
            .await
    }
    pub fn pre_sql_closing_observation(&self) -> Option<&KeeperBridgeClosingV2Observation> {
        self.attempt
            .as_ref()
            .and_then(|a| a.pre_sql_closing_observation())
    }
}
