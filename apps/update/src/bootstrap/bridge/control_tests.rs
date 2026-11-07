//! Data/correlation checks with synthetic metadata; no live peer or grant.
use super::*;
use winbridge_protocol::{LoadedWorkerIdentity, RuntimeImageEvidence};

fn data() -> (
    Fixture,
    UpdaterBridgeHandoffReceipt,
    UpdaterBridgeActionBinding,
    LoadedWorkerIdentity,
) {
    let f = Fixture::new();
    let (e, creation, _) = authorization_data(&f);
    let ready = ready_data(&e, &creation);
    let handoff = UpdaterBridgeHandoffReceipt {
        binding: UpdaterBridgeHandoffBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: e.session_id.clone(),
            launch_id: e.launch_id.clone(),
            ready_sha256: updater_bridge_ready_sha256(&ready).unwrap(),
            token_sha256: e.token_sha256.clone(),
            keeper: KeeperLaunchStatus {
                launch_id: e.launch_id.clone(),
                ticket_sha256: creation.ticket_sha256.clone(),
                phase: KeeperLaunchPhase::ReadyConfirmed,
                process: Some(creation.process.clone()),
                expires_at_ms: e.startup_deadline_at_ms,
                reason: None,
            },
        },
        ready,
        committed_at_ms: 1002,
    };
    let action = UpdaterBridgeActionBinding {
        action_id: uuid::Uuid::new_v4().to_string(),
        handoff_request_id: handoff.binding.request_id.clone(),
        session_id: e.session_id,
        launch_id: e.launch_id,
        update_id: handoff.ready.update_id.clone(),
        owner_id: handoff.ready.owner_id.clone(),
        owner_epoch: handoff.ready.owner_epoch,
        root_revision: 0,
        family: UpdaterBridgeActionFamily::RuntimeBaseline,
        input_sha256: updater_bridge_baseline_input_sha256(&handoff.ready.request).unwrap(),
    };
    let loaded = LoadedWorkerIdentity {
        schema_version: 1,
        kind: "loaded_worker_identity".into(),
        process: handoff.ready.worker.process.clone(),
        runtime_identity: "runtime-file-identity".into(),
        set_id: uuid::Uuid::new_v4().to_string(),
        manifest_sha256: "e".repeat(64),
        descriptor: ArtifactDescriptor {
            schema_version: 1,
            kind: "winbridge_artifact".into(),
            query_contract: 1,
            role: ArtifactRole::Worker,
            build: handoff.ready.worker.build.clone(),
            target_os: "windows".into(),
            target_arch: "x86_64".into(),
        },
        image: RuntimeImageEvidence {
            path: "C:\\owned\\runtime\\winbridge-worker.exe".into(),
            bytes: 1024,
            sha256: "f".repeat(64),
            file_identity: "worker-file-identity".into(),
            query_supported: true,
        },
    };
    (f, handoff, action, loaded)
}
fn response(
    h: &UpdaterBridgeHandoffReceipt,
    result: UpdaterBridgeControlResult,
) -> UpdaterBridgeControlResponse {
    UpdaterBridgeControlResponse {
        bridge_control_version: 1,
        handoff_request_id: h.binding.request_id.clone(),
        result,
    }
}
#[test]
fn bridge_control_proposal_binds_original_handoff_owner_root_revision_family_and_input_without_sql()
{
    let (f, h, a, loaded) = data();
    validate_bridge_action(&h, &a).unwrap();
    validate_bridge_loaded_worker(&h, &loaded).unwrap();
    for fault in 0..9 {
        let mut bad = a.clone();
        match fault {
            0 => bad.action_id = "invalid".into(),
            1 => bad.handoff_request_id = uuid::Uuid::new_v4().to_string(),
            2 => bad.session_id = uuid::Uuid::new_v4().to_string(),
            3 => bad.launch_id = uuid::Uuid::new_v4().to_string(),
            4 => bad.update_id = uuid::Uuid::new_v4().to_string(),
            5 => bad.owner_id = uuid::Uuid::new_v4().to_string(),
            6 => bad.owner_epoch += 1,
            7 => bad.root_revision = 1,
            _ => bad.input_sha256 = "0".repeat(64),
        }
        assert!(validate_bridge_action(&h, &bad).is_err(), "{fault}");
    }
    for fault in 0..13 {
        let mut bad = loaded.clone();
        match fault {
            0 => bad.process.birth = "other".into(),
            1 => bad.descriptor.build.build_id = "other".into(),
            2 => bad.descriptor.role = ArtifactRole::Updater,
            3 => bad.descriptor.target_os = "linux".into(),
            4 => bad.image.file_identity.clear(),
            5 => bad.image.bytes = 0,
            6 => bad.image.query_supported = false,
            7 => bad.manifest_sha256 = "invalid".into(),
            8 => bad.image.sha256 = "invalid".into(),
            9 => bad.image.path = "bad\npath".into(),
            10 => bad.kind = "foreign".into(),
            11 => bad.descriptor.query_contract = 2,
            _ => bad.image.bytes = u64::MAX,
        }
        assert!(validate_bridge_loaded_worker(&h, &bad).is_err(), "{fault}");
    }
    f.unchanged();
}
#[test]
fn bridge_control_unknown_approval_only_observes_same_original_action_and_cannot_adopt_a_cached_grant(
) {
    let (f, h, a, loaded) = data();
    let proposed = response(
        &h,
        UpdaterBridgeControlResult::Proposed {
            action: Box::new(a.clone()),
        },
    );
    let approved = UpdaterBridgeActionApproval {
        action: a.clone(),
        loaded_worker: loaded.clone(),
        approved_at_ms: 1003,
    };
    let reply = response(
        &h,
        UpdaterBridgeControlResult::Approved {
            approval: Box::new(approved.clone()),
        },
    );
    let mut client = control::ControlClient::default();
    assert!(client.observe().is_err());
    assert!(client.observation().is_none());
    client.accept(&h, proposed.clone(), 1003).unwrap();
    assert!(
        client.accept(&h, reply.clone(), 1004).is_err(),
        "A reply alone is not an original decision"
    );
    let q = client.prepare_approval(&h, loaded.clone()).unwrap();
    assert!(matches!(q, UpdaterBridgeControlCommand::Approve { .. }));
    assert_eq!(client.diagnostics()["approvalIssued"], true);
    assert_eq!(client.diagnostics()["approvalKnown"], false);
    assert!(
        client.prepare_approval(&h, loaded.clone()).is_err(),
        "Lost reply must not reopen the slot"
    );
    assert_eq!(
        client.observe().unwrap(),
        UpdaterBridgeControlCommand::Observe {
            action: Box::new(a.clone())
        }
    );
    // Late observation confirms the same decision; it creates no new startup.
    client.accept(&h, reply.clone(), 50_000).unwrap();
    client.accept(&h, reply.clone(), 50_001).unwrap();
    assert!(client.accept(&h, proposed, 50_002).is_err());
    let mut bad = reply.clone();
    bad.handoff_request_id = uuid::Uuid::new_v4().to_string();
    assert!(client.accept(&h, bad, 50_002).is_err());
    let mut changed = approved.clone();
    changed.loaded_worker.image.sha256 = "0".repeat(64);
    assert!(client
        .accept(
            &h,
            response(
                &h,
                UpdaterBridgeControlResult::Approved {
                    approval: Box::new(changed)
                }
            ),
            50_002
        )
        .is_err());
    let baseline = RuntimeBaselineView::Verified {
        intent_revision: 1,
        receipt_revision: 2,
        observed_at_ms: 1004,
        set_id: loaded.set_id,
        worker_process: loaded.process,
        worker_image_sha256: loaded.image.sha256,
    };
    let completed = response(
        &h,
        UpdaterBridgeControlResult::BaselineCaptured {
            approval: Box::new(approved),
            baseline,
        },
    );
    client.accept(&h, completed.clone(), 50_002).unwrap();
    client.accept(&h, completed, 50_003).unwrap();
    assert!(
        client.accept(&h, reply, 50_004).is_err(),
        "Completion must not regress to approval"
    );
    assert_eq!(client.diagnostics()["baselineKnown"], true);
    assert!(matches!(
        client.observation(),
        Some(UpdaterBridgeControlResult::BaselineCaptured { .. })
    ));
    f.unchanged();
}
#[test]
fn bridge_control_preserves_original_unconfirmed_capture_across_observation_and_only_accepts_its_late_completion(
) {
    let (f, h, a, loaded) = data();
    let approval = UpdaterBridgeActionApproval {
        action: a.clone(),
        loaded_worker: loaded.clone(),
        approved_at_ms: 1003,
    };
    let message = "Original physical read failed; observe without reissue";
    let unconfirmed = response(
        &h,
        UpdaterBridgeControlResult::BaselineUnconfirmed {
            approval: Box::new(approval.clone()),
            message: message.into(),
        },
    );
    let mut client = control::ControlClient::default();
    assert!(client.accept(&h, unconfirmed.clone(), 1004).is_err());
    client
        .accept(
            &h,
            response(
                &h,
                UpdaterBridgeControlResult::Proposed {
                    action: Box::new(a),
                },
            ),
            1003,
        )
        .unwrap();
    client.prepare_approval(&h, loaded.clone()).unwrap();
    for invalid in [
        "".into(),
        " ".into(),
        "x".repeat(1001),
        "hidden\0suffix".into(),
    ] {
        assert!(client
            .accept(
                &h,
                response(
                    &h,
                    UpdaterBridgeControlResult::BaselineUnconfirmed {
                        approval: Box::new(approval.clone()),
                        message: invalid,
                    }
                ),
                1004
            )
            .is_err());
    }
    assert_eq!(client.diagnostics()["approvalKnown"], false);
    client.accept(&h, unconfirmed.clone(), 1004).unwrap();
    client.accept(&h, unconfirmed.clone(), 50_000).unwrap();
    assert_eq!(client.observation(), Some(unconfirmed.result.clone()));
    assert!(client.prepare_approval(&h, loaded.clone()).is_err());
    assert!(client
        .accept(
            &h,
            response(
                &h,
                UpdaterBridgeControlResult::Approved {
                    approval: Box::new(approval.clone()),
                }
            ),
            50_001
        )
        .is_err());
    assert!(client
        .accept(
            &h,
            response(
                &h,
                UpdaterBridgeControlResult::BaselineUnconfirmed {
                    approval: Box::new(approval.clone()),
                    message: "Different capture error".into(),
                }
            ),
            50_001
        )
        .is_err());
    let mut foreign = approval.clone();
    foreign.action.action_id = uuid::Uuid::new_v4().to_string();
    assert!(client
        .accept(
            &h,
            response(
                &h,
                UpdaterBridgeControlResult::BaselineUnconfirmed {
                    approval: Box::new(foreign),
                    message: message.into(),
                }
            ),
            50_001
        )
        .is_err());
    assert!(client
        .accept(
            &h,
            response(
                &h,
                UpdaterBridgeControlResult::Rejected {
                    message: "Observation transport failed".into(),
                }
            ),
            50_001
        )
        .is_err());
    assert_eq!(client.observation(), Some(unconfirmed.result.clone()));
    client
        .accept(
            &h,
            response(
                &h,
                UpdaterBridgeControlResult::BaselineCaptured {
                    approval: Box::new(approval),
                    baseline: RuntimeBaselineView::Verified {
                        intent_revision: 1,
                        receipt_revision: 2,
                        observed_at_ms: 1005,
                        set_id: loaded.set_id,
                        worker_process: loaded.process,
                        worker_image_sha256: loaded.image.sha256,
                    },
                },
            ),
            50_002,
        )
        .unwrap();
    assert!(client.accept(&h, unconfirmed, 50_003).is_err());
    assert_eq!(client.diagnostics()["captureFailure"], message);
    assert!(matches!(
        client.observation(),
        Some(UpdaterBridgeControlResult::BaselineCaptured { .. })
    ));
    f.unchanged();
}

#[test]
fn bridge_control_frames_reject_duplicate_future_root_paths_argv_and_unknown_families_and_redact_token(
) {
    let (f, h, a, loaded) = data();
    let q = UpdaterBridgeControlRequest {
        bridge_control_version: 1,
        handoff: h.binding,
        token: "a".repeat(64),
        command: UpdaterBridgeControlCommand::Approve {
            action: Box::new(a),
            loaded_worker: Box::new(loaded),
        },
    };
    assert!(!format!("{q:?}").contains(&q.token));
    let encoded = serde_json::to_value(&q).unwrap();
    assert!(encoded["command"].get("loadedWorker").is_some());
    assert!(encoded["command"].get("loaded_worker").is_none());
    let mut wrong_case = encoded;
    let loaded = wrong_case["command"]
        .as_object_mut()
        .unwrap()
        .remove("loadedWorker")
        .unwrap();
    wrong_case["command"]["loaded_worker"] = loaded;
    assert!(serde_json::from_value::<UpdaterBridgeControlRequest>(wrong_case).is_err());
    let raw = serde_json::to_string(&q).unwrap();
    let duplicate = raw.replace(
        "\"bridgeControlVersion\":1",
        "\"bridgeControlVersion\":1,\"bridgeControlVersion\":1",
    );
    assert!(serde_json::from_str::<UpdaterBridgeControlRequest>(&duplicate).is_err());
    for field in ["root", "path", "argv", "ownerEpoch"] {
        let mut bad = serde_json::to_value(&q).unwrap();
        bad["command"][field] = serde_json::json!({"future":"layout"});
        assert!(serde_json::from_value::<UpdaterBridgeControlRequest>(bad).is_err());
    }
    let mut bad = serde_json::to_value(&q).unwrap();
    bad["command"]["action"]["family"] = serde_json::json!("future_execute");
    assert!(serde_json::from_value::<UpdaterBridgeControlRequest>(bad).is_err());
    f.unchanged();
}
