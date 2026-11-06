//! One immutable correlation reservation before ACK. No session/physical authority.
use super::*;

#[derive(Default)]
pub(super) struct AuthorizationCorrelation {
    first: Option<(
        WorkerBridgeAuthorizationRequest,
        WorkerBridgeAuthorizationEvidence,
    )>,
}
impl AuthorizationCorrelation {
    pub(super) fn is_reserved(&self) -> bool {
        self.first.is_some()
    }
    /// Called only after the real original session and held child checks. A
    /// duplicate is observation of the same reservation, never a second grant.
    pub(super) fn reserve(
        &mut self,
        q: &WorkerBridgeAuthorizationRequest,
        e: &WorkerBridgeAuthorizationEvidence,
    ) -> Result<()> {
        if let Some((first, evidence)) = &self.first {
            if first != q || evidence != e {
                return Err(
                    "Original authorization already reserved for another nonce/input; no new grant"
                        .into(),
                );
            }
        } else {
            self.first = Some((q.clone(), e.clone()));
        }
        Ok(())
    }
}

#[cfg(test)]
pub(in crate::update_control) mod tests {
    use super::*;
    pub(in crate::update_control) fn check_correlation_reservation() {
        // Correlation-only DTO fixture. It cannot create an original session,
        // native process pin or a worker/SQL/Handoff permit.
        let process = SupervisorProcess {
            process_id: 1,
            birth: "123".into(),
            host_id: "a".repeat(64),
            session_id: 1,
        };
        let worker = SupervisorWorkerBinding {
            process: process.clone(),
            context: winbridge_protocol::RequestContext {
                instance_id: "fixture".into(),
                journal_incarnation: uuid::Uuid::new_v4().to_string(),
            },
            generation: uuid::Uuid::new_v4().to_string(),
            endpoint: "synthetic".into(),
            build: crate::build_identity(),
            config_sha256: "b".repeat(64),
        };
        let file = KeeperLaunchFile {
            sha256: "c".repeat(64),
            bytes: 1,
            file_identity: "synthetic".into(),
        };
        let creation = KeeperCreationEvidence {
            session_id: uuid::Uuid::new_v4().to_string(),
            launch_id: uuid::Uuid::new_v4().to_string(),
            ticket_sha256: "d".repeat(64),
            envelope_sha256: "e".repeat(64),
            process,
            expires_at_ms: 20001,
            image: file.clone(),
            config: file,
            excluded_job: "fixture".into(),
            predecessor: None,
        };
        let q = WorkerBridgeAuthorizationRequest {
            worker_bridge_authorization_version: 1,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: worker.clone(),
            creation: creation.clone(),
            token_sha256: "f".repeat(64),
        };
        let e = WorkerBridgeAuthorizationEvidence {
            worker,
            creation,
            keeper_owner_id: uuid::Uuid::new_v4().to_string(),
            keeper_owner_epoch: 3,
            original_journal_schema: 25,
        };
        let mut slot = AuthorizationCorrelation::default();
        assert!(!slot.is_reserved());
        slot.reserve(&q, &e).unwrap();
        assert!(slot.is_reserved());
        slot.reserve(&q, &e).unwrap();
        for fault in 0..5 {
            let (mut changed, mut response) = (q.clone(), e.clone());
            match fault {
                0 => changed.request_id = uuid::Uuid::new_v4().to_string(),
                1 => changed.creation.process.birth = "456".into(),
                2 => changed.creation.envelope_sha256 = "0".repeat(64),
                3 => response.keeper_owner_epoch += 1,
                _ => response.keeper_owner_id = uuid::Uuid::new_v4().to_string(),
            }
            assert!(slot.reserve(&changed, &response).is_err());
            slot.reserve(&q, &e).unwrap();
        }
    }
}
