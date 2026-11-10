//! Fixture request consistency only. This DTO never creates process/SQL authority.
use serde::{Deserialize, Serialize};
use std::path::{Component, PathBuf};
use winbridge_protocol::update::{
    KeeperBridgeClosingSubject, KeeperBridgeOpeningPhaseV2, KeeperBridgeOpeningReceiptV2,
    SupervisorProcess, UpdateRequest,
};

/// Fixture-only scenario selection. Metadata never grants a native action.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FirstMode {
    #[default]
    NoSqlAttempt,
    AdmittedBeforeSource,
}
impl FirstMode {
    pub fn matches_first_subject(
        self,
        subject: &KeeperBridgeClosingSubject,
        original: &str,
    ) -> bool {
        match (self, subject) {
            (Self::NoSqlAttempt, KeeperBridgeClosingSubject::NoSqlAttempt { .. }) => true,
            (
                Self::AdmittedBeforeSource,
                KeeperBridgeClosingSubject::BeforeSourceAborted {
                    owner_id,
                    owner_epoch: 7,
                    updater_journal_schema: 26,
                    ..
                },
            ) => !owner_id.is_empty() && owner_id != original,
            _ => false,
        }
    }
    pub fn matches_opening(self, opening: &KeeperBridgeOpeningReceiptV2) -> bool {
        let (before_epoch, before_schema, current_epoch) = match self {
            Self::NoSqlAttempt => (5, 25, 7),
            Self::AdmittedBeforeSource => (7, 26, 8),
        };
        opening.phase == KeeperBridgeOpeningPhaseV2::Claimed
            && opening.before.owner_epoch == before_epoch
            && opening.before.journal_schema == before_schema
            && opening.current.owner_epoch == current_epoch
            && opening.current.journal_schema == 26
            && opening.current.owner_id != opening.before.owner_id
    }
}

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
