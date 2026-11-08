//! Synthetic actor records only; no actual peer/custody or SQL grant.
use super::*;
fn fixture() -> (
    KeeperBinding,
    KeeperBridgeReentryTicket,
    KeeperBridgeReentryStatus,
    KeeperBridgeClosingReport,
    SupervisorProcess,
    KeeperBridgeReentryCreationRequest,
) {
    let (mut m, b, t, original) = super::super::tests::fixture(true);
    let child = SupervisorProcess {
        process_id: b.worker.process_id + 500,
        birth: "555".into(),
        host_id: b.worker.host_id.clone(),
        session_id: b.worker.session_id,
    };
    let s = m
        .start_reentry(&b, &t, (&original, 5, 25), t.launch.prepared_at_ms, || {
            Ok(child.clone())
        })
        .unwrap();
    let q = KeeperBridgeReentryCreationRequest {
        keeper_bridge_reentry_creation_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b.clone(),
        command: KeeperBridgeReentryCreationCommand::Attest {
            session_id: t.launch.session_id.clone(),
            launch_id: t.launch.launch_id.clone(),
            envelope_sha256: t.launch.envelope.sha256.clone(),
            token_sha256: sha256(t.launch.token.as_bytes()),
        },
    };
    (b, t, s, m.reentry.retired[0].report.clone(), child, q)
}
#[test]
fn reentry_creation_binds_current_owner_separately_from_historical_parent_and_only_actual_child_metadata(
) {
    let (b, t, s, previous, child, q) = fixture();
    let e = attest(&q, &b, &t, &s, &previous, &child, child.process_id).unwrap();
    assert_eq!(e.original_owner_epoch, 5);
    assert_eq!(e.original_journal_schema, 25);
    assert_eq!(e.reentry.current_owner.owner_epoch, 7);
    assert_eq!(e.reentry.current_owner.journal_schema, 26);
    assert_eq!(e.creation.process, child);
    assert_eq!(
        e.creation.ticket_sha256,
        keeper_bridge_reentry_ticket_sha256(&t).unwrap()
    );
    for pid in [
        b.worker.process_id,
        b.coordinator.process_id,
        child.process_id + 1,
    ] {
        assert!(attest(&q, &b, &t, &s, &previous, &child, pid).is_err());
    }
}
#[test]
fn reentry_creation_rejects_changed_child_ticket_closure_nonce_and_protocol_before_attestation() {
    for fault in 0..12 {
        let (b, mut t, mut s, mut previous, child, mut q) = fixture();
        match fault {
            0 => q.keeper_bridge_reentry_creation_version = 1,
            1 => q.request_id = "bad".into(),
            2 => q.binding.generation = uuid::Uuid::new_v4().to_string(),
            3 => t.launch.token = "0".repeat(64),
            4 => s.launch.ticket_sha256 = bridge::ticket_sha(&t.launch).unwrap(),
            5 => s.launch.process = Some(b.worker.clone()),
            6 => s.launch.expires_at_ms += 1,
            7 => s.launch.phase = KeeperLaunchPhase::Indeterminate,
            8 => s.previous_report_sha256 = "0".repeat(64),
            9 => previous.original_owner_epoch += 1,
            10 => {
                if let KeeperBridgeReentryCreationCommand::Attest {
                    envelope_sha256, ..
                } = &mut q.command
                {
                    *envelope_sha256 = "0".repeat(64);
                }
            }
            _ => {
                if let KeeperBridgeReentryCreationCommand::Attest { session_id, .. } =
                    &mut q.command
                {
                    *session_id = uuid::Uuid::new_v4().to_string();
                }
            }
        }
        assert!(
            attest(&q, &b, &t, &s, &previous, &child, child.process_id).is_err(),
            "fault {fault}"
        );
    }
}
#[test]
fn reentry_creation_wire_has_no_v1_fallback_and_rejects_duplicate_unknown_and_changed_nonce_fields()
{
    let (_, _, _, _, _, q) = fixture();
    let raw = serde_json::to_string(&q).unwrap();
    assert!(serde_json::from_str::<KeeperCreationRequest>(&raw).is_err());
    for extra in [
        "\"keeperBridgeReentryCreationVersion\":2,",
        "\"ownerEpochOverride\":8,",
    ] {
        assert!(
            serde_json::from_str::<KeeperBridgeReentryCreationRequest>(&raw.replacen(
                '{',
                &format!("{{{extra}"),
                1
            ))
            .is_err()
        );
    }
    assert_eq!(
        super::super::reject_creation(Some(&q), "Unavailable")
            .request_id
            .as_ref(),
        Some(&q.request_id)
    );
    let mut bad = q;
    bad.request_id = "not-a-nonce".into();
    assert_eq!(
        super::super::reject_creation(Some(&bad), "Unavailable").request_id,
        None
    );
}
