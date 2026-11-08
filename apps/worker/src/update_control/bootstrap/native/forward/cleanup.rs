//! Own worker journal only; no legacy updater-SQL release authorization.
use super::*;
impl OriginalUpdaterSession {
    fn abort_worker_grant(
        &self,
        view: &OriginalBridgeAbortCleanupView<'_>,
    ) -> Result<OriginalBridgeAbortWorkerGrant> {
        self.require_current()?;
        view.require_current()?;
        let e = view.input();
        let reg = &self.registration.guard.0;
        if e.worker != reg.binding || e.request != self.request {
            return Err(
                "Cleanup challenge belongs to another original worker/session/request".into(),
            );
        }
        let expected = match &view.challenge().subject {
            UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {} => None,
            UpdaterBridgeAbortCleanupSubject::BeforeSource {
                update_id,
                owner_id,
                owner_epoch,
                ..
            } => Some(self.worker.update_source_spec(
                update_id,
                owner_id,
                *owner_epoch,
                &reg.source,
                (
                    &self.request.expected.baseline_manifest_sha256,
                    &self.request.source.manifest_sha256,
                ),
            )?),
        };
        let state = self.worker.store()?;
        let previous = self
            .worker
            .finalized_startup_guard_spec(&state)?
            .ok_or("Original Active startup barrier missing")?;
        let authority = state.journal_authority().clone();
        drop(state);
        self.require_current()?;
        view.require_current()?;
        Ok(OriginalBridgeAbortWorkerGrant {
            scope: OriginalBridgeAbortWorkerScope {
                worker: self.worker.clone(),
                challenge: view.challenge().clone(),
                expected,
                previous: Some(previous),
                authority,
                #[cfg(test)]
                fixture_origin: false,
            },
        })
    }
}
impl WorkerUpdateBridge {
    pub fn cleanup_observation(&self) -> Option<UpdaterBridgeAbortResult> {
        match &self.stage {
            Stage::Attempt(a) => a.cleanup_observation(),
            _ => None,
        }
    }
    pub async fn prepare_abort_cleanup(&mut self) -> Result<()> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.prepare_abort_cleanup(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub async fn observe_abort_cleanup(&mut self) -> Result<()> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.observe_abort_cleanup(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    /// One accepted worker attempt: after any uncertainty only observe its own
    /// journal receipt and original wire confirmation. No mutex crosses IPC.
    pub async fn drive_abort_worker_confirmation(&mut self) -> Result<()> {
        let result = async {
            self.context.require_current()?;
            let Stage::Attempt(a) = &self.stage else {
                return Err("Original forward attempt missing".into());
            };
            let view = a.original_abort_cleanup_view()?;
            if view.input().session_id != self.session_id
                || view.input().launch_id != self.launch_id
            {
                return Err("Original cleanup session changed".into());
            }
            if self.abort_worker.is_none() {
                let grant = self.context.abort_worker_grant(&view)?;
                self.abort_worker = Some(crate::update::BridgeAbortWorkerAttempt::new(grant)?);
            }
            let attempt = self.abort_worker.as_mut().unwrap();
            if attempt.challenge() != view.challenge() {
                return Err("Original worker release challenge changed".into());
            }
            let worker = &self.context.worker;
            if attempt.issued() {
                worker.observe_original_bridge_abort_worker(attempt)?;
            } else {
                worker.issue_original_bridge_abort_worker(attempt)?;
            }
            let confirmation = attempt
                .confirmation()
                .ok_or("Original worker release unconfirmed; retain same attempt")?
                .clone();
            self.context.require_current()?;
            let Stage::Attempt(a) = &mut self.stage else {
                unreachable!()
            };
            let context = &self.context;
            if a.abort_worker_confirmation_issued() {
                a.observe_abort_cleanup(|| context.require_current()).await
            } else {
                a.confirm_abort_worker(confirmation, || context.require_current())
                    .await
            }
        }
        .await;
        if let Err(error) = &result {
            if let Some(attempt) = self.abort_worker.as_mut() {
                attempt.retain_error(error);
            }
        }
        self.retain(result)
    }
}

impl WorkerUpdateBridge {
    /// Read only, through the SAME retained keeper and created-child handles.
    pub async fn observe_abort_closing(&mut self) -> Result<()> {
        self.context.require_current()?;
        let context = &self.context;
        let result = match &mut self.stage {
            Stage::Attempt(a) => a.observe_abort_closing(|| context.require_current()).await,
            _ => Err("Original forward attempt missing".into()),
        };
        self.retain(result)
    }
    pub fn original_closing_witness(
        &self,
    ) -> Result<winbridge_update::bootstrap::OriginalBridgeClosingWitness<'_>> {
        self.context.require_current()?;
        match &self.stage {
            Stage::Attempt(a) => a.original_closing_witness(),
            _ => Err("Original forward attempt missing".into()),
        }
    }
}
