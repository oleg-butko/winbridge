//! Native test client metadata, never a constructor for process/Job authority.
//! Bind an already obtained private nonce to the confirmed Active generation.
use winbridge_protocol::update::{
    SupervisorAction, SupervisorPhase, SupervisorRecord, SupervisorRequest,
};

pub struct Client {
    launch_id: String,
    revision: u64,
    token: String,
}
impl Client {
    pub fn bind(record: &SupervisorRecord, private: SupervisorRequest) -> Result<Self, String> {
        let original_shape = matches!(
            (private.contract_version, private.action),
            (1, SupervisorAction::Observe) | (15, SupervisorAction::ObserveStateBackup)
        );
        if record.schema_version != 1
            || record.phase != SupervisorPhase::Active
            || record.revision != 3
            || record.process.is_none()
            || !original_shape
            || private.worker_command.is_some()
            || private.launch_id != record.spec.launch_id
            || private.expected_revision > record.revision
            || private.token.len() != 64
            || winbridge_update::sha256(private.token.as_bytes()) != record.spec.token_sha256
        {
            // Never include the request/token in an error or shared report.
            return Err(
                "Private fixture client differs from its confirmed Active generation".into(),
            );
        }
        Ok(Self {
            launch_id: record.spec.launch_id.clone(),
            revision: record.revision,
            token: private.token,
        })
    }
    /// Build a fresh scoped command; do not replay the pre-Start revision0.
    /// The server still authorizes every action and its physical/SQL guards.
    pub fn request(&self, contract_version: u16, action: SupervisorAction) -> SupervisorRequest {
        SupervisorRequest {
            contract_version,
            launch_id: self.launch_id.clone(),
            expected_revision: self.revision,
            action,
            token: self.token.clone(),
            worker_command: None,
        }
    }
}
