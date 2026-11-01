//! Explicit native fixture generation. This holds client metadata, never a
//! process, Job, writable journal, or permission reconstructed from saved rows.
#[path = "supervisor_client.rs"]
pub(super) mod supervisor_client;
use serde::{Serialize, Serializer};
use std::{
    ops::Deref,
    path::{Path, PathBuf},
};
use winbridge_protocol::update::{SupervisorAction, SupervisorRecord, SupervisorRequest};

pub struct Generation {
    record: SupervisorRecord,
    client: Option<supervisor_client::Client>,
    namespace: Option<String>,
}
impl Generation {
    /// Older fixture cases never export a private client and cannot issue
    /// commands through this context. The caller chooses this explicitly.
    pub fn first(
        record: SupervisorRecord,
        private: Option<SupervisorRequest>,
    ) -> Result<Self, String> {
        let client = private
            .map(|p| supervisor_client::Client::bind(&record, p))
            .transpose()?;
        Ok(Self {
            record,
            client,
            namespace: None,
        })
    }
    pub fn next(record: SupervisorRecord, private: SupervisorRequest) -> Result<Self, String> {
        let id = uuid::Uuid::parse_str(&record.spec.update_id)
            .map_err(|_| "Fixture generation needs a canonical update ID")?;
        if id.to_string() != record.spec.update_id {
            return Err("Fixture generation update ID is not canonical".into());
        }
        let client = supervisor_client::Client::bind(&record, private)?;
        Ok(Self {
            record,
            client: Some(client),
            namespace: Some(id.to_string()),
        })
    }
    pub fn request(
        &self,
        version: u16,
        action: SupervisorAction,
    ) -> Result<SupervisorRequest, String> {
        self.client
            .as_ref()
            .ok_or_else(|| "No private client was supplied for this fixture generation".to_string())
            .map(|c| c.request(version, action))
    }
    pub fn effect_key(&self, legacy: &str) -> String {
        self.namespace
            .as_ref()
            .map_or_else(|| legacy.into(), |id| format!("{legacy}-{id}"))
    }
    pub fn effect_file(&self, legacy: &str) -> String {
        assert!(
            !legacy.is_empty()
                && legacy != "."
                && legacy != ".."
                && legacy
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        );
        match &self.namespace {
            None => legacy.into(),
            Some(id) => match legacy.rsplit_once('.') {
                Some((stem, extension)) => format!("{stem}-{id}.{extension}"),
                None => format!("{legacy}-{id}"),
            },
        }
    }
    pub fn report_path(&self, root: &Path, file: &str) -> PathBuf {
        // Validate one constant filename even for the legacy default.
        let _ = self.effect_file(file);
        match &self.namespace {
            None => root.join(file),
            Some(id) => root.join(format!("generation-{id}")).join(file),
        }
    }
}
impl Deref for Generation {
    type Target = SupervisorRecord;
    fn deref(&self) -> &Self::Target {
        &self.record
    }
}
impl Serialize for Generation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Existing report shape is retained; the private nonce is never output.
        self.record.serialize(serializer)
    }
}
