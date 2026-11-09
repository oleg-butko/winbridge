//! Synthetic correlation only; actual peers/SQL/worker authorization not claimed.
use super::*;
fn fixture() -> (
    UpdaterBridgeReentryBootstrap,
    KeeperBridgeReentryCreationEvidence,
    UpdaterBridgeAbortBinding,
    KeeperBridgeOpeningReceiptV2,
) {
    let (e, _, r, _) = super::super::tests::fixture();
    let KeeperBridgeReentryCreationResult::Attested { evidence: c } = r.result else {
        panic!()
    };
    let abort = UpdaterBridgeAbortBinding {
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id: e.original.session_id.clone(),
        launch_id: e.original.launch_id.clone(),
        envelope_sha256: c.creation.envelope_sha256.clone(),
    };
    let old = &c.reentry.current_owner;
    let opening = KeeperBridgeOpeningReceiptV2 {
        installation_id: e.original.request.expected.installation_id.clone(),
        scope_sha256: e.original.request.expected.scope_sha256.clone(),
        before: KeeperBridgeOwnerStampV2 {
            owner_id: old.owner_id.clone(),
            owner_epoch: old.owner_epoch,
            journal_schema: old.journal_schema,
        },
        current: KeeperBridgeOwnerStampV2 {
            owner_id: uuid::Uuid::new_v4().to_string(),
            owner_epoch: 8,
            journal_schema: 26,
        },
        phase: KeeperBridgeOpeningPhaseV2::Claimed,
        before_history_sha256: "a".repeat(64),
        current_history_sha256: "a".repeat(64),
    };
    (e, *c, abort, opening)
}
#[test]
fn opening_cleanup_lost_prepare_and_confirmation_ack_observe_same_nonce_report_and_direct_closing()
{
    let (e, c, abort, opening) = fixture();
    let mut producer = Producer::default();
    producer.prepare(&e, &c, &abort, opening).unwrap();
    let mut client = Client::new(&e, &c, &abort).unwrap();
    let q = client.prepare();
    let _lost = producer.receive(&e, &c, &abort, &q).unwrap();
    let q = client.observe().unwrap();
    let r = producer.receive(&e, &c, &abort, &q).unwrap();
    client.accept(&e, &c, &q, r).unwrap();
    let challenge = client.challenge().unwrap().clone();
    let w = UpdaterBridgeOpeningCleanupV2Confirmation {
        challenge_sha256: updater_bridge_opening_cleanup_v2_sha256(&challenge).unwrap(),
        observation_id: uuid::Uuid::new_v4().to_string(),
        observed_at_ms: e.original.prepared_at_ms + 1,
        worker: e.original.worker.clone(),
    };
    let q = client.confirm(&e, w.clone()).unwrap();
    let _lost = producer.receive(&e, &c, &abort, &q).unwrap();
    assert!(client.confirmation_issued());
    assert_eq!(client.confirmation(), Some(&w));
    assert!(client.confirm(&e, w.clone()).is_err());
    let q = client.observe().unwrap();
    let r = producer.receive(&e, &c, &abort, &q).unwrap();
    client.accept(&e, &c, &q, r).unwrap();
    assert_eq!(producer.confirmation(), Some(&w));
    assert_eq!(client.diagnostics()["confirmationAcknowledged"], true);
    let report = report(&e, &c, &challenge, &w).unwrap();
    assert_eq!(report.original_owner.owner_epoch, 5);
    let KeeperBridgeClosingV2Subject::OpenedWithoutAdmission { opening, .. } = &report.subject
    else {
        panic!()
    };
    assert_eq!(
        (opening.before.owner_epoch, opening.current.owner_epoch),
        (7, 8)
    );
    let mut closing = crate::bootstrap::bridge::closing_v2_client::ClosingV2Client::new(
        report.clone(),
        e.original.keeper.clone(),
    )
    .unwrap();
    assert_eq!(closing.report(), &report);
    let _lost = closing.request();
    assert!(closing.issued());
    assert!(!closing.acknowledged());
    let q = closing.request();
    assert!(matches!(
        q.command,
        KeeperBridgeClosingV2Command::Observe { .. }
    ));
    let r = KeeperBridgeClosingV2Response {
        keeper_bridge_closing_v2_version: 2,
        request_id: Some(q.request_id.clone()),
        result: KeeperBridgeClosingV2Result::Status {
            observation: Some(Box::new(KeeperBridgeClosingV2Observation {
                report: report.clone(),
                report_sha256: keeper_bridge_closing_v2_report_sha256(&report).unwrap(),
                normal_exit_observed: false,
                reason: None,
            })),
        },
    };
    closing.accept(&q, r).unwrap();
    assert_eq!(closing.diagnostics()["keeperAcknowledged"], true);
    assert!(closing.acknowledged());
    assert!(closing.diagnostics()["keeperAcknowledged"]
        .as_bool()
        .unwrap());
}
#[test]
fn opening_cleanup_rejects_foreign_confirmation_changed_before_history_and_mixed_version() {
    let (e, c, abort, opening) = fixture();
    let mut producer = Producer::default();
    producer.prepare(&e, &c, &abort, opening.clone()).unwrap();
    let mut client = Client::new(&e, &c, &abort).unwrap();
    let q = client.prepare();
    let r = producer.receive(&e, &c, &abort, &q).unwrap();
    client.accept(&e, &c, &q, r).unwrap();
    let known = producer.challenge().unwrap().clone();
    for fault in 0..5 {
        let mut bad = c.clone();
        match fault {
            0 => bad.creation.session_id = uuid::Uuid::new_v4().to_string(),
            1 => bad.original_owner_epoch += 1,
            2 => bad.creation.image.bytes += 1,
            3 => bad.creation.envelope_sha256 = "invalid".into(),
            _ => bad.reentry.launch.phase = KeeperLaunchPhase::ReadyConfirmed,
        }
        let mut never = Producer::default();
        assert!(never.prepare(&e, &bad, &abort, opening.clone()).is_err());
        assert!(never.challenge().is_none());
    }
    let mut changed = opening.clone();
    changed.before.owner_epoch = 5;
    assert!(producer.prepare(&e, &c, &abort, changed).is_err());
    let mut changed = opening;
    changed.current_history_sha256 = "b".repeat(64);
    assert!(producer.prepare(&e, &c, &abort, changed).is_err());
    assert_eq!(producer.challenge(), Some(&known));
    let w = UpdaterBridgeOpeningCleanupV2Confirmation {
        challenge_sha256: updater_bridge_opening_cleanup_v2_sha256(&known).unwrap(),
        observation_id: uuid::Uuid::new_v4().to_string(),
        observed_at_ms: e.original.prepared_at_ms + 1,
        worker: e.original.worker.clone(),
    };
    let r = UpdaterBridgeOpeningCleanupV2Response {
        bridge_opening_cleanup_v2_version: 2,
        request_id: Some(q.request_id.clone()),
        result: UpdaterBridgeOpeningCleanupV2Result::Status {
            challenge: Some(Box::new(known)),
            confirmation: Some(Box::new(w.clone())),
        },
    };
    assert!(
        client.accept(&e, &c, &q, r).is_err(),
        "Cannot adopt an outside-issued confirmation"
    );
    let mut bad = q.clone();
    bad.bridge_opening_cleanup_v2_version = 1;
    assert!(producer.receive(&e, &c, &abort, &bad).is_err());
    let duplicate = serde_json::to_string(&q).unwrap().replace(
        "\"bridgeOpeningCleanupV2Version\":2",
        "\"bridgeOpeningCleanupV2Version\":2,\"bridgeOpeningCleanupV2Version\":2",
    );
    assert!(serde_json::from_str::<UpdaterBridgeOpeningCleanupV2Request>(&duplicate).is_err());
    assert_eq!(client.creation(), &c);
    let mut wire = serde_json::to_value(q).unwrap();
    wire["bridgeAbortVersion"] = 1.into();
    assert!(serde_json::from_value::<UpdaterBridgeOpeningCleanupV2Request>(wire).is_err());
    let q = client.confirm(&e, w).unwrap();
    let _known = producer.receive(&e, &c, &abort, &q).unwrap();
    let mut bad = q;
    let UpdaterBridgeOpeningCleanupV2Command::Confirm { confirmation } = &mut bad.command else {
        panic!()
    };
    confirmation.observation_id = uuid::Uuid::new_v4().to_string();
    assert!(producer.receive(&e, &c, &abort, &bad).is_err());
}

#[tokio::test]
async fn opening_cleanup_endpoint_binds_separate_local_ipc_and_roundtrips_original_challenge() {
    use winbridge_transport::supervisor as ipc;
    let (e, c, abort, opening) = fixture();
    let id = updater_bridge_opening_cleanup_v2_endpoint_id(&e.original.launch_id);
    assert_eq!(
        id,
        updater_bridge_opening_cleanup_v2_endpoint_id(&e.original.launch_id)
    );
    assert!(uuid(&id));
    for other in [
        &e.original.launch_id,
        &updater_bridge_reentry_abort_endpoint_id(&e.original.launch_id),
        &updater_bridge_reentry_ready_endpoint_id(&e.original.launch_id),
    ] {
        assert_ne!(&id, other);
    }
    let root = tempfile::tempdir().unwrap();
    let address = ipc::endpoint(root.path(), &id).unwrap();
    let mut listener = ipc::Listener::bind(&address).unwrap();
    let mut producer = Producer::default();
    producer.prepare(&e, &c, &abort, opening).unwrap();
    let mut client = Client::new(&e, &c, &abort).unwrap();
    let q = client.prepare();
    let called =
        ipc::call::<_, UpdaterBridgeOpeningCleanupV2Response>(&address, std::process::id(), &q);
    let served = async {
        let (mut stream, pid) = listener.accept().await.unwrap();
        assert_eq!(pid, std::process::id());
        let received: UpdaterBridgeOpeningCleanupV2Request = ipc::read(&mut stream).await.unwrap();
        assert_eq!(received, q);
        let response = producer.receive(&e, &c, &abort, &received).unwrap();
        ipc::write(&mut stream, &response).await.unwrap();
    };
    let (response, ()) = tokio::time::timeout(ipc::TIMEOUT, async { tokio::join!(called, served) })
        .await
        .unwrap();
    client.accept(&e, &c, &q, response.unwrap()).unwrap();
    assert_eq!(client.challenge(), producer.challenge());
    assert!(client.confirmation().is_none());
}
