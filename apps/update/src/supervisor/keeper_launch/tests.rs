use super::*;
use std::cell::Cell;

#[test]
fn explicit_twenty_second_window_keeps_legacy_ten_seconds_and_rejects_version_changes() {
    let (b, legacy) = fixture();
    let raw = serde_json::to_value(&legacy).unwrap();
    assert!(raw.get("startupDeadlineAtMs").is_none());
    let roundtrip: KeeperLaunchTicket = serde_json::from_value(raw).unwrap();
    assert_eq!(roundtrip, legacy);
    let at = legacy.prepared_at_ms;
    assert!(startup_remaining(at, None, at + 10_000).is_err());
    assert_eq!(
        startup_remaining(at, None, at).unwrap(),
        Duration::from_secs(10)
    );

    let mut fresh = legacy.clone();
    fresh.startup_deadline_at_ms = Some(at + 20_000);
    assert_ne!(ticket_sha(&fresh).unwrap(), ticket_sha(&legacy).unwrap());
    assert_eq!(
        startup_remaining(at, fresh.startup_deadline_at_ms, at + 15_000).unwrap(),
        Duration::from_secs(5)
    );
    assert!(startup_remaining(at, fresh.startup_deadline_at_ms, at + 20_000).is_err());
    let mut q = KeeperLaunchRequest {
        keeper_launch_version: KEEPER_LAUNCH_CONTRACT,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b.clone(),
        command: KeeperLaunchCommand::Start {
            ticket: Box::new(fresh.clone()),
        },
    };
    validate_request(&q, None).unwrap();
    q.keeper_launch_version = LEGACY_KEEPER_LAUNCH_CONTRACT;
    assert!(validate_request(&q, None).is_err());
    q.keeper_launch_version = KEEPER_LAUNCH_CONTRACT;
    assert!(validate_request(
        &q,
        Some(LaunchProtocol::Legacy(LEGACY_KEEPER_LAUNCH_CONTRACT))
    )
    .is_err());
    let mut m = Machine::default();
    let p = b.coordinator.clone();
    let s = m.start(&b, &fresh, at + 15_000, || Ok(p)).unwrap();
    assert_eq!(s.expires_at_ms, at + 20_000);
    assert_eq!(
        m.slot_contract,
        Some(LaunchProtocol::Legacy(KEEPER_LAUNCH_CONTRACT))
    );
    assert!(m
        .start(&b, &legacy, at + 15_000, || panic!("No replay"))
        .is_err());
    let mut old = Machine::default();
    assert!(old
        .start(&b, &legacy, at + 15_000, || panic!("Expired legacy"))
        .is_err());
    let mut extended = fresh.clone();
    extended.startup_deadline_at_ms = Some(at + 90_000);
    let started = Machine::default()
        .start(&b, &extended, at + 30_000, || Ok(b.coordinator.clone()))
        .unwrap();
    assert_eq!(started.expires_at_ms, at + 90_000);
    assert!(startup_remaining(at, extended.startup_deadline_at_ms, at + 90_000).is_err());
    for expiry in [
        at,
        at + 999,
        at + 20_001,
        at + 89_999,
        at + 90_001,
        u64::MAX,
    ] {
        let mut changed = fresh.clone();
        changed.startup_deadline_at_ms = Some(expiry);
        assert!(Machine::default()
            .start(&b, &changed, at, || panic!("Invalid window"))
            .is_err());
    }
}
pub(super) fn fixture() -> (KeeperBinding, KeeperLaunchTicket) {
    let i = crate::bootstrap::tests::fixture();
    let file = |f: crate::bootstrap::BootstrapFile| KeeperLaunchFile {
        sha256: f.sha256,
        bytes: f.bytes,
        file_identity: f.file_identity,
    };
    let t = KeeperLaunchTicket {
        update_id: i.update.update_id,
        launch_id: i.launch_id,
        image: file(i.image),
        config: file(i.config),
        stdout_identity: i.stdout_identity,
        stderr_identity: i.stderr_identity,
        token: "7".repeat(64),
        excluded_job: i.excluded_domain.job_name,
        predecessor: None,
        prepared_at_ms: i.prepared_at_ms,
        startup_deadline_at_ms: None,
    };
    (i.previous, t)
}
pub(super) fn process() -> SupervisorProcess {
    SupervisorProcess {
        process_id: 99,
        birth: "999".into(),
        host_id: "a".repeat(64),
        session_id: 1,
    }
}
#[test]
fn duplicate_start_after_lost_reply_only_observes_the_original_creation() {
    let (binding, t) = fixture();
    let mut m = Machine::default();
    let calls = Cell::new(0);
    let made = m
        .start(&binding, &t, t.prepared_at_ms, || {
            calls.set(calls.get() + 1);
            Ok(process())
        })
        .unwrap();
    for at in [t.prepared_at_ms, t.prepared_at_ms + 10_001, u64::MAX] {
        assert_eq!(
            m.start(&binding, &t, at, || panic!("duplicate must never create"))
                .unwrap(),
            made
        );
    }
    assert_eq!(calls.get(), 1);
    assert_eq!(
        m.observe(&t.launch_id, &ticket_sha(&t).unwrap()).unwrap(),
        made
    );
    let mut changed = t.clone();
    changed.token = "8".repeat(64);
    assert!(m
        .start(&binding, &changed, t.prepared_at_ms, || panic!())
        .is_err());
    changed = t.clone();
    changed.prepared_at_ms += 1;
    assert!(m
        .start(&binding, &changed, changed.prepared_at_ms, || panic!())
        .is_err());
}
#[test]
fn known_failure_and_unknown_creation_never_reopen_the_slot() {
    for may_have_created in [false, true] {
        let (b, t) = fixture();
        let mut m = Machine::default();
        let failed = m
            .start(&b, &t, t.prepared_at_ms, || {
                Err(CreationFailure {
                    reason: "injected OS boundary error".into(),
                    may_have_created,
                })
            })
            .unwrap();
        assert_eq!(
            failed.phase,
            if may_have_created {
                KeeperLaunchPhase::Indeterminate
            } else {
                KeeperLaunchPhase::Failed
            }
        );
        assert!(failed.process.is_none());
        assert_eq!(
            m.start(&b, &t, t.prepared_at_ms, || panic!("no creation replay"))
                .unwrap(),
            failed
        );
        assert!(m
            .ready(&t.launch_id, &ticket_sha(&t).unwrap(), &process())
            .is_err());
        let mut different = t.clone();
        different.launch_id = uuid::Uuid::new_v4().to_string();
        assert!(m
            .start(&b, &different, t.prepared_at_ms, || panic!())
            .is_err());
    }
}
#[test]
fn ready_confirmation_is_exact_idempotent_and_never_creates() {
    let (b, t) = fixture();
    let mut m = Machine::default();
    let s = m.start(&b, &t, t.prepared_at_ms, || Ok(process())).unwrap();
    assert!(!m.successor_confirmed);
    let mut wrong = process();
    wrong.birth = "1000".into();
    assert!(m.ready(&t.launch_id, &s.ticket_sha256, &wrong).is_err());
    assert!(m.ready(&t.launch_id, &"0".repeat(64), &process()).is_err());
    assert!(!m.successor_confirmed);
    let ready = m.ready(&t.launch_id, &s.ticket_sha256, &process()).unwrap();
    assert_eq!(ready.phase, KeeperLaunchPhase::ReadyConfirmed);
    assert!(m.successor_confirmed);
    assert_eq!(
        m.ready(&t.launch_id, &s.ticket_sha256, &process()).unwrap(),
        ready
    );
    assert_eq!(m.start(&b, &t, u64::MAX, || panic!()).unwrap(), ready);
    m.slot.as_mut().unwrap().phase = KeeperLaunchPhase::Exited;
    assert!(
        m.successor_confirmed,
        "Known readiness is not lost when the successor later exits"
    );
    assert!(m.ready(&t.launch_id, &s.ticket_sha256, &process()).is_err());
}
#[test]
fn invalid_scope_files_and_expired_budget_never_reach_create() {
    let (b, t) = fixture();
    for fault in 0..12 {
        let mut t = t.clone();
        match fault {
            0 => t.launch_id = b.launch_id.clone(),
            1 => t.update_id = b.update_id.clone(),
            2 => t.token = "A".repeat(64),
            3 => t.excluded_job = b.job_name.clone(),
            4 => t.image.bytes = 0,
            5 => t.config.bytes = 65537,
            6 => t.stdout_identity = t.stderr_identity.clone(),
            7 => t.config.file_identity = t.image.file_identity.clone(),
            8 => t.excluded_job = "bad\njob".into(),
            9 => t.image.sha256 = "bad".into(),
            10 => t.launch_id = "../bad".into(),
            _ => t.prepared_at_ms = u64::MAX,
        }
        let mut m = Machine::default();
        assert!(
            m.start(&b, &t, 11, || panic!(
                "invalid ticket reached CreateProcess"
            ))
            .is_err(),
            "fault {fault}"
        );
        assert!(m.slot.is_none());
    }
    for at in [
        t.prepared_at_ms - 1,
        winbridge_core::update::keeper_launch_deadline(t.prepared_at_ms, t.startup_deadline_at_ms)
            .unwrap(),
    ] {
        let mut m = Machine::default();
        assert!(m.start(&b, &t, at, || panic!()).is_err());
        assert!(m.slot.is_none());
    }
    assert_eq!(
        startup_remaining(10, None, 10).unwrap(),
        Duration::from_secs(10)
    );
    assert_eq!(
        startup_remaining(10, None, 10009).unwrap(),
        Duration::from_millis(1)
    );
    assert!(startup_remaining(u64::MAX, None, 10).is_err());
}
#[test]
fn private_ticket_debug_is_redacted_and_digest_binds_all_fields() {
    let (_, t) = fixture();
    assert!(!format!("{t:?}").contains(&t.token));
    let digest = ticket_sha(&t).unwrap();
    assert!(!digest.contains(&t.token));
    let mut changed = t.clone();
    changed.excluded_job.push('x');
    assert_ne!(ticket_sha(&changed).unwrap(), digest);
    changed = t.clone();
    changed.predecessor = Some(process());
    assert_ne!(ticket_sha(&changed).unwrap(), digest);
    assert_eq!(
        ticket_sha(
            &serde_json::from_slice::<KeeperLaunchTicket>(&serde_json::to_vec(&t).unwrap())
                .unwrap()
        )
        .unwrap(),
        digest
    );
}
