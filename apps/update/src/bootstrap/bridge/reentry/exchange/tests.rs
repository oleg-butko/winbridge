//! Synthetic DTOs only; no live worker, native child or SQL grant is constructed.
use super::*;
fn fixture() -> (Exchange, KeeperBridgeReentryStatus) {
    let (mut e, _, r, _) = super::super::tests::fixture();
    let KeeperBridgeReentryCreationResult::Attested { evidence } = r.result else {
        panic!()
    };
    let token = "9".repeat(64);
    e.original.token_sha256 = crate::sha256(token.as_bytes());
    let b = &e.original;
    let bytes = serde_json::to_vec(&e).unwrap();
    let ticket = KeeperBridgeReentryTicket {
        previous: e.previous.clone(),
        previous_report_sha256: e.previous_report_sha256.clone(),
        launch: KeeperBridgeLaunchTicket {
            session_id: b.session_id.clone(),
            launch_id: b.launch_id.clone(),
            image: b.image.clone(),
            config: b.updater_config.clone(),
            envelope: KeeperLaunchFile {
                sha256: crate::sha256(&bytes),
                bytes: bytes.len() as u64,
                file_identity: "v2-bootstrap-fixture".into(),
            },
            stdout_identity: "v2-stdout-fixture".into(),
            stderr_identity: "v2-stderr-fixture".into(),
            token,
            excluded_job: b.excluded_job.clone(),
            predecessor: b.predecessor.clone(),
            prepared_at_ms: b.prepared_at_ms,
            startup_deadline_at_ms: b.startup_deadline_at_ms,
        },
    };
    let mut status = evidence.reentry;
    status.launch.ticket_sha256 = keeper_bridge_reentry_ticket_sha256(&ticket).unwrap();
    (
        Exchange::new(e, ticket, status.current_owner.clone()).unwrap(),
        status,
    )
}
fn response(
    q: &KeeperBridgeReentryRequest,
    s: KeeperBridgeReentryStatus,
) -> KeeperBridgeReentryResponse {
    KeeperBridgeReentryResponse {
        keeper_bridge_reentry_version: 2,
        request_id: Some(q.request_id.clone()),
        result: KeeperBridgeReentryResult::Status {
            status: Box::new(s),
        },
    }
}
#[test]
fn reentry_exchange_lost_start_and_pin_error_keep_same_process_and_only_allow_observe() {
    let (mut x, s) = fixture();
    let at = x.ticket.launch.prepared_at_ms;
    assert!(x.observe().is_err());
    let _lost = x.start(at).unwrap();
    assert!(x.start(at + 1).is_err());
    let q = x.observe().unwrap();
    assert!(x
        .accept(&q, response(&q, s.clone()), |_| Err(
            "Native pin temporarily unavailable".into()
        ))
        .is_err());
    assert_eq!(x.status.as_ref(), Some(&s));
    let mut changed = s.clone();
    changed.launch.process.as_mut().unwrap().birth = "666".into();
    assert!(x
        .accept(&q, response(&q, changed), |_| panic!(
            "Changed PID cannot reach physical verification"
        ))
        .is_err());
    assert_eq!(x.status.as_ref(), Some(&s));
    x.accept(&q, response(&q, s.clone()), |p| {
        assert_eq!(Some(p), s.launch.process.as_ref());
        Ok(())
    })
    .unwrap();
    let mut exited = s.clone();
    exited.launch.phase = KeeperLaunchPhase::Exited;
    x.accept(&q, response(&q, exited.clone()), |_| {
        panic!("Exited cannot authorize a live process")
    })
    .unwrap();
    assert!(x.accept(&q, response(&q, s), |_| Ok(())).is_err());
    assert_eq!(x.status.as_ref(), Some(&exited));
    assert!(x.start(x.ticket.launch.startup_deadline_at_ms + 1).is_err());
    assert!(x.observe().is_ok());
}
#[test]
fn reentry_exchange_rejects_changed_outer_contract_closure_owner_budget_and_ready() {
    for fault in 0..11 {
        let (mut x, s) = fixture();
        let q = x.start(x.ticket.launch.prepared_at_ms).unwrap();
        let mut r = response(&q, s);
        if fault == 0 {
            r.keeper_bridge_reentry_version = 1;
        } else if fault == 1 {
            r.request_id = Some(uuid::Uuid::new_v4().to_string());
        } else if let KeeperBridgeReentryResult::Status { status: s } = &mut r.result {
            match fault {
                2 => s.previous_report_sha256 = "0".repeat(64),
                3 => s.current_owner.owner_epoch = 8,
                4 => s.launch.ticket_sha256 = "0".repeat(64),
                5 => s.launch.expires_at_ms += 1,
                6 => s.launch.phase = KeeperLaunchPhase::ReadyConfirmed,
                7 => s.launch.process = None,
                8 => s.launch.process.as_mut().unwrap().host_id = "0".repeat(64),
                9 => s.launch.process = Some(q.binding.worker.clone()),
                _ => s.launch.reason = Some("Unexpected Created reason".into()),
            }
        }
        assert!(
            x.accept(&q, r, |_| panic!("Invalid data cannot reach native check"))
                .is_err(),
            "fault {fault}"
        );
        assert!(x.status.is_none());
        assert!(x.start(x.ticket.launch.prepared_at_ms).is_err());
    }
}
#[test]
fn reentry_exchange_refuses_changed_wrapper_bytes_ticket_and_renewed_start_deadline() {
    let (x, _) = fixture();
    for fault in 0..5 {
        let (mut e, mut t) = (x.input.clone(), x.ticket.clone());
        match fault {
            0 => t.launch.envelope.sha256 = "0".repeat(64),
            1 => t.launch.envelope.bytes += 1,
            2 => t.previous_report_sha256 = "0".repeat(64),
            3 => e.original.token_sha256 = "0".repeat(64),
            _ => t.launch.prepared_at_ms += 1,
        }
        assert!(
            Exchange::new(e, t, x.owner.clone()).is_err(),
            "fault {fault}"
        );
    }
    let (mut x, _) = fixture();
    assert!(x.start(x.ticket.launch.startup_deadline_at_ms).is_err());
    assert!(!x.attempted);
}
