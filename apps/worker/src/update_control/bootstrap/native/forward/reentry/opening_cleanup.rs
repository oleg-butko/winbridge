//! Same original Active/registration and actual created child. Worker DB only.
use super::*;
impl OriginalUpdaterSession {
    fn opening_worker_grant(
        &self,
        view: &OriginalReentryOpeningCleanupView<'_>,
    ) -> Result<OriginalOpeningWorkerGrant> {
        self.require_current()?;
        view.require_current()?;
        let b = &view.input().original;
        let reg = &self.registration.guard.0;
        if b.worker != reg.binding || b.request != self.request {
            return Err("Opening challenge belongs to another original worker/request".into());
        }
        let s = self.worker.store()?;
        let previous = self
            .worker
            .finalized_startup_guard_spec(&s)?
            .ok_or("Original Active startup guard missing")?;
        let authority = s.journal_authority().clone();
        drop(s);
        self.require_current()?;
        view.require_current()?;
        Ok(OriginalOpeningWorkerGrant {
            scope: OriginalOpeningWorkerScope {
                worker: self.worker.clone(),
                challenge: view.challenge().clone(),
                binding: reg.binding.clone(),
                previous,
                authority,
                #[cfg(test)]
                fixture_origin: false,
            },
        })
    }
}
impl WorkerReentrySession {
    pub async fn prepare_opening_cleanup(&mut self) -> Result<()> {
        self.require_current()?;
        let previous = self.previous.attempt.original_closing_witness()?;
        self.attempt
            .as_mut()
            .ok_or("Original V2 attempt missing")?
            .prepare_opening_cleanup(&previous, || self.context.require_current())
            .await
    }
    pub async fn drive_opening_worker_confirmation(&mut self) -> Result<()> {
        self.require_current()?;
        let previous = self.previous.attempt.original_closing_witness()?;
        let attempt = self.attempt.as_ref().ok_or("Original V2 attempt missing")?;
        let view = attempt.original_opening_cleanup_view(&previous)?;
        if view.input().original.session_id != self.session_id
            || view.input().original.launch_id != self.launch_id
        {
            return Err("Original opening cleanup session changed".into());
        }
        if self.opening_worker.is_none() {
            let grant = self.context.opening_worker_grant(&view)?;
            self.opening_worker = Some(crate::update::OpeningWorkerAttempt::new(grant));
        }
        let worker = self.opening_worker.as_mut().unwrap();
        if worker.challenge() != view.challenge() {
            return Err("Original opening challenge changed; retain SAME worker attempt".into());
        }
        let confirmation = self
            .context
            .worker
            .observe_original_opening_worker(worker)?;
        if worker.confirmation() != Some(&confirmation) {
            return Err("Original worker outcome was not retained before delivery".into());
        }
        view.require_current()?;
        self.context.require_current()?;
        // No Store/registry mutex crosses the actual child IPC.
        self.attempt
            .as_mut()
            .unwrap()
            .confirm_opening_cleanup(&previous, confirmation, || self.context.require_current())
            .await
    }
    pub fn opening_worker_diagnostics(&self) -> Option<serde_json::Value> {
        self.opening_worker.as_ref().map(|a| a.diagnostics())
    }
}

impl WorkerReentrySession {
    /// Works after unknown cleanup ACK and child exit; never replays Confirm.
    pub async fn observe_opening_closing(&mut self) -> Result<()> {
        self.require_current()?;
        let a = self
            .opening_worker
            .as_mut()
            .ok_or("Original worker opening observation missing")?;
        let known = a
            .confirmation()
            .cloned()
            .ok_or("Original worker confirmation not known")?;
        if self.context.worker.observe_original_opening_worker(a)? != known {
            return Err("Original worker observation changed before closing".into());
        }
        let previous = self.previous.attempt.original_closing_witness()?;
        self.attempt
            .as_mut()
            .ok_or("Original V2 attempt missing")?
            .observe_opening_closing(&previous, &known, || self.context.require_current())
            .await
    }
    pub fn opening_closing_observation(&self) -> Option<&KeeperBridgeClosingV2Observation> {
        self.attempt
            .as_ref()
            .and_then(|a| a.opening_closing_observation())
    }
}
