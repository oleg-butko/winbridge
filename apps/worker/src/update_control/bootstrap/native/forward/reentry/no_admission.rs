//! Shared original Active/registration capture; no caller-selectable grant.
use super::*;
impl OriginalUpdaterSession {
    pub(super) fn no_admission_worker_origin(&self) -> Result<OriginalNoAdmissionWorkerOrigin> {
        self.require_current()?;
        let s = self.worker.store()?;
        let previous = self
            .worker
            .finalized_startup_guard_spec(&s)?
            .ok_or("Original Active startup guard missing")?;
        let authority = s.journal_authority().clone();
        drop(s);
        self.require_current()?;
        Ok(OriginalNoAdmissionWorkerOrigin {
            worker: self.worker.clone(),
            binding: self.registration.guard.0.binding.clone(),
            previous,
            authority,
            #[cfg(test)]
            fixture_origin: false,
        })
    }
}
