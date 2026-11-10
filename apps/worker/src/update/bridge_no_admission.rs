//! Shared physical own-worker checks; no cleanup-family effects or grants.
use super::*;
use crate::update_control::OriginalNoAdmissionWorkerOrigin;
use std::sync::Arc;
impl OriginalNoAdmissionWorkerOrigin {
    pub(crate) fn require_worker(&self, w: &Worker, s: &Store) -> Result<()> {
        if !std::ptr::eq(w, Arc::as_ptr(&self.worker))
            || w.inspection
            || w.stop.load(Ordering::Acquire)
            || s.journal_authority() != &self.authority
            || self.binding.context.instance_id != w.config.instance_id
            || self.binding.context.journal_incarnation != self.authority.incarnation
            || w.generation != self.binding.generation
            || self.binding.process
                != winbridge_platform::infrastructure::stamp(std::process::id())
                    .map_err(|e| e.to_string())?
            || self.binding.build != crate::build_identity()
        {
            return Err("Original worker/process/journal changed; no opening confirmation".into());
        }
        s.check_authority()?;
        self.require_origin(s)?;
        w._instance_lock.revalidate()?;
        if read_guard(&w.config.state_directory)?
            .as_ref()
            .map(|g| &g.spec)
            != Some(&self.previous)
        {
            return Err(
                "Original startup guard changed; never restore it from opening cleanup".into(),
            );
        }
        Ok(())
    }
}
