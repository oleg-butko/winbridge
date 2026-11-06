//! Metadata consistency only; no original native authority or Handoff grant.
use super::*;
fn handoff_data(
    e: &UpdaterBridgeBootstrap,
    ready: &UpdaterBridgeReady,
) -> UpdaterBridgeHandoffBinding {
    UpdaterBridgeHandoffBinding {
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id: e.session_id.clone(),
        launch_id: e.launch_id.clone(),
        ready_sha256: updater_bridge_ready_sha256(ready).unwrap(),
        token_sha256: e.token_sha256.clone(),
        keeper: KeeperLaunchStatus {
            launch_id: e.launch_id.clone(),
            ticket_sha256: ready.creation.ticket_sha256.clone(),
            phase: KeeperLaunchPhase::ReadyConfirmed,
            process: Some(ready.creation.process.clone()),
            expires_at_ms: e.startup_deadline_at_ms,
            reason: None,
        },
    }
}
#[test]
fn bridge_handoff_binding_requires_original_ready_and_confirmed_keeper_without_future_rows() {
    let f = Fixture::new();
    let (e, c, _) = authorization_data(&f);
    let ready = ready_data(&e, &c);
    let binding = handoff_data(&e, &ready);
    validate_bridge_handoff_binding(&e, &c, &ready, &binding, 1002).unwrap();
    for fault in 0..10 {
        let mut changed = binding.clone();
        match fault {
            0 => changed.request_id = "invalid".into(),
            1 => changed.session_id = uuid::Uuid::new_v4().to_string(),
            2 => changed.launch_id = uuid::Uuid::new_v4().to_string(),
            3 => changed.ready_sha256 = "0".repeat(64),
            4 => changed.token_sha256 = "0".repeat(64),
            5 => changed.keeper.phase = KeeperLaunchPhase::Created,
            6 => changed.keeper.process.as_mut().unwrap().birth = "999".into(),
            7 => changed.keeper.ticket_sha256 = "0".repeat(64),
            8 => changed.keeper.expires_at_ms += 1,
            _ => changed.keeper.launch_id = uuid::Uuid::new_v4().to_string(),
        }
        assert!(
            validate_bridge_handoff_binding(&e, &c, &ready, &changed, 1002).is_err(),
            "{fault}"
        );
    }
    assert!(
        validate_bridge_handoff_binding(&e, &c, &ready, &binding, e.startup_deadline_at_ms)
            .is_err()
    );
    let mut other = binding.clone();
    other.request_id = uuid::Uuid::new_v4().to_string();
    let endpoint = updater_bridge_control_endpoint_id(&binding).unwrap();
    assert_ne!(
        endpoint,
        updater_bridge_control_endpoint_id(&other).unwrap()
    );
    assert_ne!(endpoint, e.launch_id);
    assert_ne!(endpoint, updater_bridge_handoff_endpoint_id(&e.launch_id));
    let q = UpdaterBridgeHandoffRequest {
        bridge_handoff_version: 1,
        binding,
        command: UpdaterBridgeHandoffCommand::Commit,
    };
    let mut raw = serde_json::to_value(&q).unwrap();
    raw["root"] = serde_json::json!({"phase":"active"});
    assert!(serde_json::from_value::<UpdaterBridgeHandoffRequest>(raw).is_err());
    f.unchanged();
}
#[test]
fn bridge_handoff_late_observation_keeps_original_nonce_and_timely_commit_without_renewal() {
    let f = Fixture::new();
    let (e, c, _) = authorization_data(&f);
    let ready = ready_data(&e, &c);
    let binding = handoff_data(&e, &ready);
    let q = UpdaterBridgeHandoffRequest {
        bridge_handoff_version: 1,
        binding: binding.clone(),
        command: UpdaterBridgeHandoffCommand::Observe,
    };
    let receipt = UpdaterBridgeHandoffReceipt {
        binding,
        ready: ready.clone(),
        committed_at_ms: 1002,
    };
    let response = UpdaterBridgeHandoffResponse {
        bridge_handoff_version: 1,
        request_id: Some(q.binding.request_id.clone()),
        result: UpdaterBridgeHandoffResult::Committed {
            receipt: Box::new(receipt.clone()),
        },
    };
    assert_eq!(
        handoff::accept_handoff(
            &q,
            response.clone(),
            &e,
            &c,
            &ready,
            e.startup_deadline_at_ms + 1000
        )
        .unwrap(),
        Some(receipt)
    );
    for fault in 0..5 {
        let mut changed = response.clone();
        if fault == 0 {
            changed.request_id = Some(uuid::Uuid::new_v4().to_string());
        } else if fault == 1 {
            changed.bridge_handoff_version = 2;
        } else {
            let UpdaterBridgeHandoffResult::Committed { receipt } = &mut changed.result else {
                unreachable!()
            };
            match fault {
                2 => receipt.binding.request_id = uuid::Uuid::new_v4().to_string(),
                3 => receipt.committed_at_ms = e.startup_deadline_at_ms,
                _ => receipt.ready.owner_epoch += 1,
            }
        }
        assert!(
            handoff::accept_handoff(&q, changed, &e, &c, &ready, e.startup_deadline_at_ms + 1000)
                .is_err(),
            "{fault}"
        );
    }
    let response = UpdaterBridgeHandoffResponse {
        bridge_handoff_version: 1,
        request_id: Some(q.binding.request_id.clone()),
        result: UpdaterBridgeHandoffResult::Pending {},
    };
    assert!(handoff::accept_handoff(
        &q,
        response,
        &e,
        &c,
        &ready,
        e.startup_deadline_at_ms + 1000
    )
    .unwrap()
    .is_none());
    f.unchanged();
}
