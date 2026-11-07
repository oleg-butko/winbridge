//! Synthetic slot/process metadata. No native child/custody is constructed.
use super::*;
#[cfg(windows)]
mod native;
fn fixture() -> (
    KeeperCreationRequest,
    KeeperBridgeLaunchTicket,
    KeeperLaunchStatus,
    SupervisorProcess,
) {
    let (b, _, t) = super::super::bridge::tests::fixture();
    let child = SupervisorProcess {
        process_id: b.worker.process_id + 99,
        birth: "123456".into(),
        host_id: b.worker.host_id.clone(),
        session_id: b.worker.session_id,
    };
    let q = KeeperCreationRequest {
        keeper_creation_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b,
        command: KeeperCreationCommand::Attest {
            session_id: t.session_id.clone(),
            launch_id: t.launch_id.clone(),
            envelope_sha256: t.envelope.sha256.clone(),
            token_sha256: sha256(t.token.as_bytes()),
        },
    };
    let s = KeeperLaunchStatus {
        launch_id: t.launch_id.clone(),
        ticket_sha256: bridge::ticket_sha(&t).unwrap(),
        phase: KeeperLaunchPhase::Created,
        process: Some(child.clone()),
        expires_at_ms: t.startup_deadline_at_ms,
        reason: None,
    };
    (q, t, s, child)
}
#[test]
fn creation_attestation_binds_exact_original_slot_child_and_digest_without_a_grant() {
    let (q, t, s, p) = fixture();
    let e = attestation(&q, &q.binding, p.process_id, &t, &s, &p).unwrap();
    assert_eq!(e.process, p);
    assert_eq!(e.ticket_sha256, s.ticket_sha256);
    assert_eq!(e.envelope_sha256, t.envelope.sha256);
    assert_eq!(e.expires_at_ms, t.startup_deadline_at_ms);
    assert_eq!(e.predecessor, t.predecessor);
    let ready = KeeperLaunchStatus {
        phase: KeeperLaunchPhase::ReadyConfirmed,
        ..s
    };
    assert_eq!(
        attestation(&q, &q.binding, p.process_id, &t, &ready, &p).unwrap(),
        e
    );
}
#[test]
fn saved_or_parent_pid_foreign_peer_ticket_and_terminal_slot_cannot_attest() {
    for fault in 0..15 {
        let (mut q, t, mut s, mut p) = fixture();
        let original = q.binding.clone();
        let mut peer = p.process_id;
        match fault {
            0 => peer = original.worker.process_id,
            1 => peer = original.coordinator.process_id,
            2 => peer += 1,
            3 => q.keeper_creation_version = 2,
            4 => q.request_id = "bad".into(),
            5 => q.binding.selection_sha256 = Some("f".repeat(64)),
            6 => s.phase = KeeperLaunchPhase::Exited,
            7 => s.phase = KeeperLaunchPhase::Indeterminate,
            8 => s.process = None,
            9 => s.ticket_sha256 = "f".repeat(64),
            10 => s.expires_at_ms += 1,
            11 => p.birth = "999".into(),
            _ => {
                let KeeperCreationCommand::Attest {
                    session_id,
                    envelope_sha256,
                    token_sha256,
                    ..
                } = &mut q.command
                else {
                    unreachable!()
                };
                match fault {
                    12 => *session_id = uuid::Uuid::new_v4().to_string(),
                    13 => *envelope_sha256 = "f".repeat(64),
                    _ => *token_sha256 = "f".repeat(64),
                }
            }
        }
        assert!(
            attestation(&q, &original, peer, &t, &s, &p).is_err(),
            "{fault}"
        );
    }
}
#[test]
fn creation_frames_reject_unknown_duplicate_fields_and_wrong_probe_role() {
    let (q, t, s, p) = fixture();
    let mut raw = serde_json::to_value(&q).unwrap();
    raw["command"]["root"] = "future".into();
    assert!(serde_json::from_value::<KeeperCreationRequest>(raw).is_err());
    let mut probe = q.clone();
    probe.command = KeeperCreationCommand::Probe {};
    assert!(attestation(&probe, &q.binding, p.process_id, &t, &s, &p).is_err());
    let mut raw = serde_json::to_value(&probe).unwrap();
    raw["command"]["root"] = "future".into();
    assert!(serde_json::from_value::<KeeperCreationRequest>(raw).is_err());
    let encoded = serde_json::to_string(&q).unwrap();
    let dupe = encoded.replace(
        "\"keeperCreationVersion\":1",
        "\"keeperCreationVersion\":1,\"keeperCreationVersion\":1",
    );
    assert!(serde_json::from_str::<KeeperCreationRequest>(&dupe).is_err());
    let mut raw = serde_json::to_value(KeeperCreationResponse {
        keeper_creation_version: 1,
        request_id: Some(q.request_id),
        result: KeeperCreationResult::Available {},
    })
    .unwrap();
    raw["result"]["permission"] = true.into();
    assert!(serde_json::from_value::<KeeperCreationResponse>(raw).is_err());
}
