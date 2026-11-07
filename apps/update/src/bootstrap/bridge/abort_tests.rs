//! Synthetic original metadata; data/latch checks do not authenticate a peer.
use super::super::abort::{validate_binding, AbortClient, AbortLatch};
use super::*;

pub(super) fn data() -> (Fixture, UpdaterBridgeBootstrap, String, String) {
    let f = Fixture::new();
    let mut files = f.prepare();
    let ticket = files
        .write_bootstrap(&f.keeper, None, 1000, || Ok(()))
        .unwrap();
    let e = files.input.as_ref().unwrap().clone();
    (f, e, ticket.envelope.sha256, ticket.token)
}
fn reply(
    q: &UpdaterBridgeAbortRequest,
    result: UpdaterBridgeAbortResult,
) -> UpdaterBridgeAbortResponse {
    UpdaterBridgeAbortResponse {
        bridge_abort_version: UPDATER_BRIDGE_ABORT_CONTRACT,
        request_id: Some(q.binding.request_id.clone()),
        result,
    }
}

#[test]
fn bridge_abort_lost_ack_keeps_the_same_request_and_latch_without_reissue_or_cleanup_grant() {
    let (f, e, envelope, token) = data();
    let mut client = AbortClient::default();
    assert!(client.request(&e, &envelope, &token, true).is_err());
    let q = client.request(&e, &envelope, &token, false).unwrap();
    assert!(client.issued());
    assert!(client.observation().is_none());
    assert!(client.request(&e, &envelope, &token, false).is_err());
    let mut server = AbortLatch::default();
    let pending = server.receive(&q).unwrap(); // ACK lost, SAME server kept.
    assert_eq!(client.binding(), Some(&q.binding));
    assert_eq!(server.binding(), Some(&q.binding));
    assert!(server.pending());
    let observe = client.request(&e, &envelope, &token, true).unwrap();
    assert_eq!(observe.binding, q.binding);
    assert_eq!(observe.command, UpdaterBridgeAbortCommand::Observe {});
    assert_eq!(server.receive(&observe).unwrap(), pending);
    client.accept(reply(&q, pending.clone())).unwrap();
    assert_eq!(client.observation(), Some(pending.clone()));
    assert_eq!(server.receive(&q).unwrap(), pending); // Duplicate Request idempotent.
    let mut cold = AbortLatch::default();
    assert!(cold.receive(&observe).is_err());
    assert!(!cold.pending());
    f.unchanged();
}

#[test]
fn bridge_abort_binding_reply_and_duplicate_frames_cannot_adopt_another_session_or_unlock() {
    let (_f, e, envelope, token) = data();
    let mut c = AbortClient::default();
    let q = c.request(&e, &envelope, &token, false).unwrap();
    let mut s = AbortLatch::default();
    let pending = s.receive(&q).unwrap();
    for case in 0..4 {
        let mut other = q.clone();
        match case {
            0 => other.binding.request_id = uuid::Uuid::new_v4().to_string(),
            1 => other.binding.session_id = uuid::Uuid::new_v4().to_string(),
            2 => other.binding.launch_id = uuid::Uuid::new_v4().to_string(),
            _ => other.binding.envelope_sha256 = "0".repeat(64),
        }
        assert!(s.receive(&other).is_err());
        assert!(c
            .accept(reply(
                &q,
                UpdaterBridgeAbortResult::Pending {
                    binding: other.binding
                }
            ))
            .is_err());
    }
    for case in 0..3 {
        let mut r = reply(&q, pending.clone());
        match case {
            0 => r.bridge_abort_version += 1,
            1 => r.request_id = None,
            _ => r.request_id = Some(uuid::Uuid::new_v4().to_string()),
        }
        assert!(c.accept(r).is_err());
    }
    c.accept(reply(&q, pending.clone())).unwrap();
    assert!(c
        .accept(reply(
            &q,
            UpdaterBridgeAbortResult::Rejected {
                message: "still pending".into()
            }
        ))
        .is_err());
    assert_eq!(c.observation(), Some(pending));
    assert!(s.pending());
    let mut foreign = e.clone();
    foreign.session_id = uuid::Uuid::new_v4().to_string();
    assert!(validate_binding(&foreign, &envelope, &q.binding).is_err());
    assert!(c.request(&e, &envelope, &"0".repeat(64), true).is_err());
    let endpoint = updater_bridge_abort_endpoint_id(&e.launch_id);
    assert!(uuid(&endpoint));
    assert_ne!(endpoint, updater_bridge_handoff_endpoint_id(&e.launch_id));
    assert_ne!(endpoint, e.launch_id);
    assert_ne!(endpoint, updater_bridge_abort_endpoint_id(&e.session_id));
    assert!(!format!("{q:?}").contains(&token));
    let value = serde_json::to_value(&q).unwrap();
    for key in ["root", "ownerEpoch", "cleanupVerified", "path", "argv"] {
        let mut bad = value.clone();
        bad[key] = serde_json::json!(true);
        assert!(serde_json::from_value::<UpdaterBridgeAbortRequest>(bad).is_err());
    }
    let raw = serde_json::to_string(&q).unwrap();
    let duplicate = raw.replacen(
        "\"bridgeAbortVersion\":1",
        "\"bridgeAbortVersion\":1,\"bridgeAbortVersion\":1",
        1,
    );
    assert_ne!(raw, duplicate);
    assert!(serde_json::from_str::<UpdaterBridgeAbortRequest>(&duplicate).is_err());
}
