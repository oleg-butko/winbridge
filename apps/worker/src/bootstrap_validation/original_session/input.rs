//! Fixture request consistency only. This DTO never creates process/SQL authority.
use serde::Deserialize;
use std::path::{Component, PathBuf};
use winbridge_protocol::update::{SupervisorProcess, UpdateRequest};

#[path = "mode.rs"]
mod mode;
pub use mode::{FirstMode, ReentryMode};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Input {
    pub schema_version: u16,
    pub kind: String,
    pub project_id: String,
    pub image: PathBuf,
    pub worker: SupervisorProcess,
    pub generation: String,
    #[serde(default)]
    pub first_mode: FirstMode,
    #[serde(default)]
    pub reentry_mode: ReentryMode,
    pub first_request: UpdateRequest,
    pub reentry_request: UpdateRequest,
}
impl Input {
    pub fn validate(&self) -> Result<(), String> {
        winbridge_core::update::validate_update_request(&self.first_request)?;
        winbridge_core::update::validate_update_request(&self.reentry_request)?;
        if self.schema_version != 1
            || self.kind != "winbridge_original_session_validation"
            || self.project_id.is_empty()
            || self.generation.is_empty()
            || self.image.as_os_str().is_empty()
            || self
                .image
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
            || self.first_request.expected != self.reentry_request.expected
            || self.first_request.source != self.reentry_request.source
            || self.first_request.idempotency_key == self.reentry_request.idempotency_key
        {
            return Err("Original-session version/image/request lineage differs".into());
        }
        Ok(())
    }
}
