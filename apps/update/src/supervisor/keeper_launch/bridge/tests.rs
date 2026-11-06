//! Shared in-memory state machine; synthetic creation, not native Start proof.
use super::*;

pub(in crate::supervisor::keeper_launch) fn fixture(
) -> (KeeperBinding, KeeperLaunchTicket, KeeperBridgeLaunchTicket) {
    let (binding, legacy) = super::super::tests::fixture();
    let ticket = KeeperBridgeLaunchTicket {
        session_id: uuid::Uuid::new_v4().to_string(),
        launch_id: legacy.launch_id.clone(),
        image: legacy.image.clone(),
        config: legacy.config.clone(),
        envelope: KeeperLaunchFile {
            sha256: "9".repeat(64),
            bytes: 100,
            file_identity: "envelope-file".into(),
        },
        stdout_identity: legacy.stdout_identity.clone(),
        stderr_identity: legacy.stderr_identity.clone(),
        token: legacy.token.clone(),
        excluded_job: legacy.excluded_job.clone(),
        predecessor: legacy.predecessor.clone(),
        prepared_at_ms: legacy.prepared_at_ms,
        startup_deadline_at_ms: legacy.prepared_at_ms + KEEPER_BRIDGE_LAUNCH_STARTUP_MS,
    };
    (binding, legacy, ticket)
}
fn request(b: &KeeperBinding, command: KeeperBridgeLaunchCommand) -> KeeperBridgeLaunchRequest {
    KeeperBridgeLaunchRequest {
        keeper_bridge_launch_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b.clone(),
        command,
    }
}

#[test]
fn legacy_and_bridge_start_share_one_slot_in_both_orders_and_all_outcomes() {
    for legacy_v2 in [false, true] {
        for bridge_first in [false, true] {
            for outcome in [0, 1, 2] {
                let (b, mut legacy, ticket) = fixture();
                if legacy_v2 {
                    legacy.startup_deadline_at_ms = Some(ticket.startup_deadline_at_ms);
                }
                let mut machine = Machine::default();
                let create = || match outcome {
                    0 => Ok(super::super::tests::process()),
                    1 => Err(CreationFailure {
                        reason: "Known failure".into(),
                        may_have_created: false,
                    }),
                    _ => Err(CreationFailure {
                        reason: "Unknown OS create".into(),
                        may_have_created: true,
                    }),
                };
                let first = if bridge_first {
                    machine.start_bridge(&b, &ticket, ticket.prepared_at_ms, create)
                } else {
                    machine.start(&b, &legacy, legacy.prepared_at_ms, create)
                }
                .unwrap();
                if bridge_first {
                    assert!(machine
                        .start(&b, &legacy, legacy.prepared_at_ms, || panic!(
                            "No second protocol creation"
                        ))
                        .is_err());
                } else {
                    assert!(machine
                        .start_bridge(&b, &ticket, ticket.prepared_at_ms, || panic!(
                            "No second protocol creation"
                        ))
                        .is_err());
                }
                assert_eq!(machine.slot.as_ref(), Some(&first));
            }
        }
    }
}

#[test]
fn bridge_retries_observe_original_outcome_without_renewing_budget_or_creation() {
    let (b, _, t) = fixture();
    let mut machine = Machine::default();
    let first = machine
        .start_bridge(&b, &t, t.prepared_at_ms, || {
            Ok(super::super::tests::process())
        })
        .unwrap();
    assert_eq!(first.expires_at_ms, t.startup_deadline_at_ms);
    assert_eq!(
        machine
            .start_bridge(&b, &t, u64::MAX, || panic!("No replay"))
            .unwrap(),
        first
    );
    let mut changed = t.clone();
    changed.prepared_at_ms += 1;
    changed.startup_deadline_at_ms += 1;
    assert!(machine
        .start_bridge(&b, &changed, changed.prepared_at_ms, || panic!())
        .is_err());
    changed = t.clone();
    changed.session_id = uuid::Uuid::new_v4().to_string();
    assert!(machine
        .start_bridge(&b, &changed, t.prepared_at_ms, || panic!())
        .is_err());
    changed = t.clone();
    changed.envelope.sha256 = "f".repeat(64);
    assert!(machine
        .start_bridge(&b, &changed, t.prepared_at_ms, || panic!())
        .is_err());
    let process = first.process.as_ref().unwrap();
    machine
        .ready_bridge(
            &t.launch_id,
            &first.ticket_sha256,
            process,
            t.prepared_at_ms + 1,
        )
        .unwrap();
    assert!(machine.successor_confirmed);
}

#[test]
fn bridge_ready_confirmation_rejects_expiry_without_releasing_original_successor_custody() {
    let (binding, _, ticket) = fixture();
    let mut machine = Machine::default();
    let created = machine
        .start_bridge(&binding, &ticket, ticket.prepared_at_ms, || {
            Ok(super::super::tests::process())
        })
        .unwrap();
    let process = created.process.as_ref().unwrap();
    for at in [
        ticket.prepared_at_ms - 1,
        ticket.startup_deadline_at_ms,
        ticket.startup_deadline_at_ms + 1,
    ] {
        assert!(machine
            .ready_bridge(&ticket.launch_id, &created.ticket_sha256, process, at)
            .is_err());
        assert_eq!(machine.slot.as_ref(), Some(&created));
        assert!(!machine.successor_confirmed);
    }
    let confirmed = machine
        .ready_bridge(
            &ticket.launch_id,
            &created.ticket_sha256,
            process,
            ticket.startup_deadline_at_ms - 1,
        )
        .unwrap();
    assert_eq!(confirmed.phase, KeeperLaunchPhase::ReadyConfirmed);
    assert!(machine.successor_confirmed);
    assert!(machine
        .ready_bridge(
            &ticket.launch_id,
            &created.ticket_sha256,
            process,
            ticket.startup_deadline_at_ms
        )
        .is_err());
    assert_eq!(
        machine
            .observe(&ticket.launch_id, &created.ticket_sha256)
            .unwrap(),
        confirmed
    );
    assert_eq!(confirmed.expires_at_ms, ticket.startup_deadline_at_ms);
}

#[test]
fn bridge_probe_and_bad_observation_do_not_reserve_or_erase_any_attempt() {
    let (b, legacy, t) = fixture();
    for existing in [0, 1, 2] {
        let mut machine = Machine::default();
        if existing == 1 {
            machine
                .start(&b, &legacy, legacy.prepared_at_ms, || {
                    Ok(super::super::tests::process())
                })
                .unwrap();
        }
        if existing == 2 {
            machine
                .start_bridge(&b, &t, t.prepared_at_ms, || {
                    Ok(super::super::tests::process())
                })
                .unwrap();
        }
        let saved = machine.slot.clone();
        let contract = machine.slot_contract;
        validate_request(&request(&b, KeeperBridgeLaunchCommand::Probe {}), contract).unwrap();
        let q = request(
            &b,
            KeeperBridgeLaunchCommand::Observe {
                launch_id: t.launch_id.clone(),
                ticket_sha256: "0".repeat(64),
            },
        );
        if existing == 1 {
            assert!(validate_request(&q, contract).is_err());
        }
        assert!(machine.observe(&t.launch_id, &"0".repeat(64)).is_err());
        assert_eq!(machine.slot, saved);
        assert_eq!(machine.slot_contract, contract);
    }
}

#[test]
fn bridge_contract_versions_cannot_read_or_confirm_legacy_slot() {
    let (b, legacy, t) = fixture();
    let mut machine = Machine::default();
    let s = machine
        .start(&b, &legacy, legacy.prepared_at_ms, || {
            Ok(super::super::tests::process())
        })
        .unwrap();
    let q = request(
        &b,
        KeeperBridgeLaunchCommand::ConfirmReady {
            launch_id: s.launch_id.clone(),
            ticket_sha256: s.ticket_sha256.clone(),
            process: s.process.unwrap(),
        },
    );
    assert!(validate_request(&q, machine.slot_contract).is_err());
    assert!(!machine.successor_confirmed);
    for version in [0, 2, u16::MAX] {
        let mut q = request(&b, KeeperBridgeLaunchCommand::Probe {});
        q.keeper_bridge_launch_version = version;
        assert!(validate_request(&q, None).is_err());
    }
    let mut q = request(
        &b,
        KeeperBridgeLaunchCommand::Start {
            ticket: Box::new(t),
        },
    );
    q.request_id = "bad".into();
    assert!(validate_request(&q, None).is_err());
}

#[test]
fn bridge_bad_scope_aliases_and_expiry_refuse_before_os_create() {
    let (b, _, ticket) = fixture();
    for fault in 0..11 {
        let mut t = ticket.clone();
        let mut at = t.prepared_at_ms;
        match fault {
            0 => t.session_id = b.update_id.clone(),
            1 => t.launch_id = t.session_id.clone(),
            2 => t.envelope.file_identity = t.config.file_identity.clone(),
            3 => t.envelope.bytes = 65537,
            4 => t.token = "secret".into(),
            5 => t.excluded_job = b.job_name.clone(),
            6 => t.startup_deadline_at_ms += 1,
            7 => t.startup_deadline_at_ms -= 1,
            8 => at = t.startup_deadline_at_ms,
            9 => at = t.prepared_at_ms - 1,
            _ => t.image.sha256 = "0".repeat(63),
        }
        let mut machine = Machine::default();
        assert!(
            machine
                .start_bridge(&b, &t, at, || panic!("Invalid frame reached create"))
                .is_err(),
            "{fault}"
        );
        assert!(machine.slot.is_none());
    }
}

#[test]
fn bridge_wire_rejects_future_root_paths_argv_and_redacts_private_token() {
    let (b, _, t) = fixture();
    let q = request(
        &b,
        KeeperBridgeLaunchCommand::Start {
            ticket: Box::new(t.clone()),
        },
    );
    let raw = serde_json::to_value(&q).unwrap();
    assert_eq!(
        serde_json::from_value::<KeeperBridgeLaunchRequest>(raw.clone()).unwrap(),
        q
    );
    for field in ["update", "root", "imagePath", "arguments"] {
        let mut bad = raw.clone();
        bad["command"]["ticket"][field] = "foreign".into();
        assert!(serde_json::from_value::<KeeperBridgeLaunchRequest>(bad).is_err());
    }
    let mut probe = serde_json::to_value(request(&b, KeeperBridgeLaunchCommand::Probe {})).unwrap();
    probe["command"]["root"] = "foreign".into();
    assert!(serde_json::from_value::<KeeperBridgeLaunchRequest>(probe).is_err());
    let mut response = serde_json::to_value(KeeperBridgeLaunchResponse {
        keeper_bridge_launch_version: 1,
        request_id: Some(q.request_id.clone()),
        result: KeeperBridgeLaunchResult::Available { predecessor: None },
    })
    .unwrap();
    response["result"]["root"] = "foreign".into();
    assert!(serde_json::from_value::<KeeperBridgeLaunchResponse>(response).is_err());
    let compact = serde_json::to_string(&q).unwrap();
    let duplicate = compact.replace(
        "\"keeperBridgeLaunchVersion\":1",
        "\"keeperBridgeLaunchVersion\":1,\"keeperBridgeLaunchVersion\":1",
    );
    assert_ne!(duplicate, compact);
    assert!(serde_json::from_str::<KeeperBridgeLaunchRequest>(&duplicate).is_err());
    assert!(!format!("{q:?}").contains(&t.token));
    let a = ticket_sha(&t).unwrap();
    let mut changed = t.clone();
    changed.token = "b".repeat(64);
    assert_ne!(a, ticket_sha(&changed).unwrap());
}
