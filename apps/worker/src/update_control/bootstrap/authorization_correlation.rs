//! One immutable correlation reservation before ACK. No session/physical authority.
use super::*;

pub(super) struct ImmutableCorrelation<Q, E> {
    first: Option<(Q, E)>,
}
impl<Q, E> Default for ImmutableCorrelation<Q, E> {
    fn default() -> Self {
        Self { first: None }
    }
}
impl<Q: Clone + Eq, E: Clone + Eq> ImmutableCorrelation<Q, E> {
    pub(super) fn is_reserved(&self) -> bool {
        self.first.is_some()
    }
    /// Same version-specific values only; no conversion or native authority.
    pub(super) fn reserve(&mut self, q: &Q, e: &E) -> Result<()> {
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
pub(super) type AuthorizationCorrelation =
    ImmutableCorrelation<WorkerBridgeAuthorizationRequest, WorkerBridgeAuthorizationEvidence>;
pub(super) type ReentryAuthorizationCorrelation = ImmutableCorrelation<
    WorkerBridgeReentryAuthorizationRequest,
    WorkerBridgeReentryAuthorizationEvidence,
>;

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
        // The same immutable core is instantiated with DISTINCT V2 wire types.
        // These synthetic fields test reservation memory only, never authority.
        let lineage = KeeperBridgeReentryCreationEvidence {
            original_owner_id: e.keeper_owner_id.clone(),
            original_owner_epoch: e.keeper_owner_epoch,
            original_journal_schema: 25,
            creation: e.creation.clone(),
            reentry: KeeperBridgeReentryStatus {
                launch: KeeperLaunchStatus {
                    launch_id: e.creation.launch_id.clone(),
                    ticket_sha256: e.creation.ticket_sha256.clone(),
                    phase: KeeperLaunchPhase::Created,
                    process: Some(e.creation.process.clone()),
                    expires_at_ms: e.creation.expires_at_ms,
                    reason: None,
                },
                previous: KeeperBridgeClosingBinding {
                    session_id: uuid::Uuid::new_v4().to_string(),
                    launch_id: uuid::Uuid::new_v4().to_string(),
                    abort_request_id: uuid::Uuid::new_v4().to_string(),
                    ticket_sha256: "a".repeat(64),
                    envelope_sha256: "b".repeat(64),
                },
                previous_report_sha256: "c".repeat(64),
                current_owner: KeeperBridgeCurrentOwner {
                    owner_id: e.keeper_owner_id.clone(),
                    owner_epoch: e.keeper_owner_epoch,
                    journal_schema: 25,
                    sql_closing: None,
                },
            },
        };
        let q = WorkerBridgeReentryAuthorizationRequest {
            worker_bridge_reentry_authorization_version: 2,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: q.binding.clone(),
            creation: lineage.clone(),
            token_sha256: q.token_sha256.clone(),
        };
        let e = WorkerBridgeReentryAuthorizationEvidence {
            worker: e.worker,
            creation: lineage,
        };
        let mut slot = ReentryAuthorizationCorrelation::default();
        assert!(!slot.is_reserved());
        slot.reserve(&q, &e).unwrap();
        assert!(slot.is_reserved());
        for fault in 0..5 {
            let (mut changed, mut evidence) = (q.clone(), e.clone());
            match fault {
                0 => changed.request_id = uuid::Uuid::new_v4().to_string(),
                1 => changed.creation.creation.process.birth = "456".into(),
                2 => changed.creation.reentry.previous_report_sha256 = "0".repeat(64),
                3 => evidence.creation.reentry.current_owner.owner_epoch += 1,
                _ => evidence.creation.original_owner_epoch += 1,
            }
            assert!(slot.reserve(&changed, &evidence).is_err());
            slot.reserve(&q, &e).unwrap();
        }
    }
}
