//! Synthetic correlation vectors only; no actual SQL/worker/keeper authority.
use super::*;
fn fixture() -> (
    UpdaterBridgeReentryBootstrap,
    KeeperBridgeReentryCreationEvidence,
    UpdaterBridgeAbortBinding,
    UpdaterBridgePreSqlCleanupV2Challenge,
) {
    let (e, _, response, _) = super::super::tests::fixture();
    let KeeperBridgeReentryCreationResult::Attested { evidence } = response.result else {
        panic!()
    };
    let c = *evidence;
    let abort = UpdaterBridgeAbortBinding {
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id: e.original.session_id.clone(),
        launch_id: e.original.launch_id.clone(),
        envelope_sha256: c.creation.envelope_sha256.clone(),
    };
    let old = &c.reentry.current_owner;
    let challenge = UpdaterBridgePreSqlCleanupV2Challenge {
        challenge_id: uuid::Uuid::new_v4().to_string(),
        closing_id: uuid::Uuid::new_v4().to_string(),
        abort: abort.clone(),
        creation_sha256: keeper_bridge_reentry_creation_sha256(&c).unwrap(),
        updater: c.creation.process.clone(),
        updater_journal_schema: e.original.updater_journal_schema,
        current_owner: KeeperBridgeOwnerStampV2 {
            owner_id: old.owner_id.clone(),
            owner_epoch: old.owner_epoch,
            journal_schema: old.journal_schema,
        },
    };
    (e, c, abort, challenge)
}
#[test]
fn pre_sql_challenge_preserves_the_creators_current_owner_without_a_sql_receipt() {
    let (e, c, abort, q) = fixture();
    validate_pre_sql_cleanup_challenge(&e, &c, &abort, &q).unwrap();
    assert_eq!(e.original.keeper_owner_epoch, 5);
    assert_eq!(q.current_owner.owner_epoch, 7);
    assert_eq!(q.current_owner.journal_schema, 26);
    assert!(serde_json::to_value(q).unwrap().get("opening").is_none());
}
#[test]
fn pre_sql_challenge_rejects_rebound_scope_owner_pid_and_ready() {
    let (e, c, abort, q) = fixture();
    for fault in 0..10 {
        let mut bad = q.clone();
        match fault {
            0 => bad.current_owner.owner_epoch = 5,
            1 => bad.current_owner.owner_id = uuid::Uuid::new_v4().to_string(),
            2 => bad.current_owner.journal_schema = 25,
            3 => bad.creation_sha256 = "a".repeat(64),
            4 => bad.updater.birth = "999".into(),
            5 => bad.abort.request_id = uuid::Uuid::new_v4().to_string(),
            6 => bad.challenge_id = bad.closing_id.clone(),
            7 => bad.closing_id = abort.request_id.clone(),
            8 => bad.updater_journal_schema += 1,
            _ => bad.updater.process_id += 1,
        }
        assert!(
            validate_pre_sql_cleanup_challenge(&e, &c, &abort, &bad).is_err(),
            "fault {fault}"
        );
    }
    let mut ready = c.clone();
    ready.reentry.launch.phase = KeeperLaunchPhase::ReadyConfirmed;
    assert!(validate_pre_sql_cleanup_challenge(&e, &ready, &abort, &q).is_err());
}
#[test]
fn pre_sql_confirmation_binds_original_worker_and_nonce_after_startup_expiry() {
    let (e, _, _, q) = fixture();
    let w = UpdaterBridgePreSqlCleanupV2Confirmation {
        challenge_sha256: updater_bridge_pre_sql_cleanup_v2_sha256(&q).unwrap(),
        observation_id: uuid::Uuid::new_v4().to_string(),
        observed_at_ms: e.original.startup_deadline_at_ms + 1000,
        worker: e.original.worker.clone(),
    };
    validate_pre_sql_cleanup_confirmation(&e, &q, &w).unwrap();
    for fault in 0..7 {
        let mut bad = w.clone();
        match fault {
            0 => bad.challenge_sha256 = "a".repeat(64),
            1 => bad.worker.generation = uuid::Uuid::new_v4().to_string(),
            2 => bad.worker.process.birth = "999".into(),
            3 => bad.observed_at_ms = e.original.prepared_at_ms - 1,
            4 => bad.observation_id = q.closing_id.clone(),
            5 => bad.observation_id = q.abort.request_id.clone(),
            _ => bad.observed_at_ms = MAX + 1,
        }
        assert!(
            validate_pre_sql_cleanup_confirmation(&e, &q, &bad).is_err(),
            "fault {fault}"
        );
    }
}
#[test]
fn pre_sql_contract_never_decodes_opening_or_an_invented_sql_attempt_override() {
    let (_, _, _, q) = fixture();
    let raw = serde_json::to_vec(&q).unwrap();
    assert!(serde_json::from_slice::<UpdaterBridgeOpeningCleanupV2Challenge>(&raw).is_err());
    let mut v = serde_json::to_value(&q).unwrap();
    for field in ["opening", "sqlAttempted", "ownerRetained", "writeGrant"] {
        v[field] = serde_json::json!(true);
        assert!(
            serde_json::from_value::<UpdaterBridgePreSqlCleanupV2Challenge>(v.clone()).is_err()
        );
        v.as_object_mut().unwrap().remove(field);
    }
    let raw = String::from_utf8(raw).unwrap();
    assert!(
        serde_json::from_str::<UpdaterBridgePreSqlCleanupV2Challenge>(&format!(
            "{{\"closingId\":\"duplicate\",{}",
            &raw[1..]
        ))
        .is_err()
    );
    let launch = uuid::Uuid::new_v4().to_string();
    assert_ne!(
        updater_bridge_pre_sql_cleanup_v2_endpoint_id(&launch),
        updater_bridge_opening_cleanup_v2_endpoint_id(&launch)
    );
    assert_ne!(
        updater_bridge_pre_sql_cleanup_v2_sha256(&q).unwrap(),
        updater_bridge_opening_cleanup_v2_sha256(&q).unwrap()
    );
}

fn request(
    e: &UpdaterBridgeReentryBootstrap,
    c: &KeeperBridgeReentryCreationEvidence,
    abort: &UpdaterBridgeAbortBinding,
) -> UpdaterBridgePreSqlCleanupV2Request {
    UpdaterBridgePreSqlCleanupV2Request {
        bridge_pre_sql_cleanup_v2_version: UPDATER_BRIDGE_PRE_SQL_CLEANUP_V2_CONTRACT,
        request_id: uuid::Uuid::new_v4().to_string(),
        abort: abort.clone(),
        creation_sha256: keeper_bridge_reentry_creation_sha256(c).unwrap(),
        token_sha256: e.original.token_sha256.clone(),
        command: UpdaterBridgePreSqlCleanupV2Command::Prepare {},
    }
}
fn confirmation(
    e: &UpdaterBridgeReentryBootstrap,
    q: &UpdaterBridgePreSqlCleanupV2Challenge,
) -> UpdaterBridgePreSqlCleanupV2Confirmation {
    UpdaterBridgePreSqlCleanupV2Confirmation {
        challenge_sha256: updater_bridge_pre_sql_cleanup_v2_sha256(q).unwrap(),
        observation_id: uuid::Uuid::new_v4().to_string(),
        observed_at_ms: e.original.startup_deadline_at_ms + 1,
        worker: e.original.worker.clone(),
    }
}
#[test]
fn pre_sql_producer_retains_same_challenge_confirmation_and_report_across_lost_acks() {
    let (e, c, abort, _) = fixture();
    let mut p = Producer::default();
    assert_eq!(p.diagnostics()["phase"], "unprepared");
    assert!(p.report(&e, &c).is_err());
    let mut q = request(&e, &c, &abort);
    assert!(p.receive(&e, &c, &abort, &q).is_err());
    p.prepare(&e, &c, &abort).unwrap();
    let first = p.challenge().unwrap().clone();
    let _lost = p.receive(&e, &c, &abort, &q).unwrap();
    p.prepare(&e, &c, &abort).unwrap();
    assert_eq!(p.challenge(), Some(&first));
    q.request_id = uuid::Uuid::new_v4().to_string();
    q.command = UpdaterBridgePreSqlCleanupV2Command::Observe {
        challenge_sha256: Some(updater_bridge_pre_sql_cleanup_v2_sha256(&first).unwrap()),
    };
    p.receive(&e, &c, &abort, &q).unwrap();
    assert_eq!(p.diagnostics()["phase"], "prepared");
    let w = confirmation(&e, &first);
    q.command = UpdaterBridgePreSqlCleanupV2Command::Confirm {
        confirmation: Box::new(w.clone()),
    };
    let _lost = p.receive(&e, &c, &abort, &q).unwrap();
    let report = p.report(&e, &c).unwrap();
    assert_eq!(p.diagnostics()["phase"], "confirmed");
    q.request_id = uuid::Uuid::new_v4().to_string();
    q.command = UpdaterBridgePreSqlCleanupV2Command::Observe {
        challenge_sha256: None,
    };
    let r = p.receive(&e, &c, &abort, &q).unwrap();
    let UpdaterBridgePreSqlCleanupV2Result::Status {
        challenge,
        confirmation,
    } = r.result
    else {
        panic!()
    };
    assert_eq!(challenge.as_deref(), Some(&first));
    assert_eq!(confirmation.as_deref(), Some(&w));
    assert_eq!(p.report(&e, &c).unwrap(), report);
    assert_eq!(report.original_owner.owner_epoch, 5);
    assert_eq!(first.current_owner.owner_epoch, 7);
    assert!(matches!(
        report.subject,
        KeeperBridgeClosingV2Subject::NoOwnerWrite {
            sql_attempted: false,
            ..
        }
    ));
    // The SAME existing closing client observes an unknown direct ACK; no
    // normal exit/keeper ACK is claimed by this synthetic data test.
    let mut closing = crate::bootstrap::bridge::closing_v2_client::ClosingV2Client::new(
        report,
        e.original.keeper.clone(),
    )
    .unwrap();
    let _lost = closing.request();
    assert!(matches!(
        closing.request().command,
        KeeperBridgeClosingV2Command::Observe { .. }
    ));
    assert!(!closing.acknowledged());
}
#[test]
fn pre_sql_producer_rejected_frames_never_replace_the_first_confirmed_state() {
    let (e, c, abort, _) = fixture();
    let mut p = Producer::default();
    p.prepare(&e, &c, &abort).unwrap();
    let w = confirmation(&e, p.challenge().unwrap());
    let mut q = request(&e, &c, &abort);
    q.command = UpdaterBridgePreSqlCleanupV2Command::Confirm {
        confirmation: Box::new(w.clone()),
    };
    p.receive(&e, &c, &abort, &q).unwrap();
    let original = p.report(&e, &c).unwrap();
    for fault in 0..7 {
        let mut bad = q.clone();
        match fault {
            0 => bad.bridge_pre_sql_cleanup_v2_version = 1,
            1 => bad.token_sha256 = "a".repeat(64),
            2 => bad.creation_sha256 = "a".repeat(64),
            3 => bad.abort.request_id = uuid::Uuid::new_v4().to_string(),
            4 => {
                let mut changed = w.clone();
                changed.observation_id = uuid::Uuid::new_v4().to_string();
                bad.command = UpdaterBridgePreSqlCleanupV2Command::Confirm {
                    confirmation: Box::new(changed),
                }
            }
            5 => {
                bad.command = UpdaterBridgePreSqlCleanupV2Command::Observe {
                    challenge_sha256: Some("a".repeat(64)),
                }
            }
            _ => {
                let mut changed = w.clone();
                changed.worker.process.birth = "999".into();
                bad.command = UpdaterBridgePreSqlCleanupV2Command::Confirm {
                    confirmation: Box::new(changed),
                }
            }
        }
        assert!(p.receive(&e, &c, &abort, &bad).is_err(), "fault {fault}");
        assert_eq!(p.report(&e, &c).unwrap(), original);
    }
    let mut other = abort.clone();
    other.request_id = uuid::Uuid::new_v4().to_string();
    assert!(p.prepare(&e, &c, &other).is_err());
    p.prepare(&e, &c, &abort).unwrap();
    p.receive(&e, &c, &abort, &q).unwrap();
    assert_eq!(p.report(&e, &c).unwrap(), original);
}

#[test]
fn pre_sql_client_lost_acks_observe_same_effect_and_reject_reordered_replies() {
    let (e, c, abort, _) = fixture();
    let mut p = Producer::default();
    p.prepare(&e, &c, &abort).unwrap();
    let mut client = Client::new(&e, &c, &abort).unwrap();
    assert_eq!(client.creation(), &c);
    let first = client.prepare().unwrap();
    let lost = p.receive(&e, &c, &abort, &first).unwrap();
    assert!(client.prepare().is_err());
    let query = client.observe().unwrap();
    assert!(client.accept(&e, &c, &first, lost).is_err());
    client
        .accept(&e, &c, &query, p.receive(&e, &c, &abort, &query).unwrap())
        .unwrap();
    let challenge = client.challenge().unwrap().clone();
    let w = confirmation(&e, &challenge);
    let confirm = client.confirm(&e, w.clone()).unwrap();
    let lost = p.receive(&e, &c, &abort, &confirm).unwrap();
    assert!(client.confirm(&e, w.clone()).is_err());
    assert!(client.confirmation_issued());
    assert_eq!(client.diagnostics()["confirmationAcknowledged"], false);
    let query = client.observe().unwrap();
    assert!(client.accept(&e, &c, &confirm, lost).is_err());
    client
        .accept(&e, &c, &query, p.receive(&e, &c, &abort, &query).unwrap())
        .unwrap();
    assert_eq!(client.challenge(), Some(&challenge));
    assert_eq!(client.confirmation(), Some(&w));
    assert_eq!(client.diagnostics()["confirmationAcknowledged"], true);
    assert!(client.diagnostics()["pendingRequestId"].is_null());
    assert!(
        serde_json::from_value::<UpdaterBridgeOpeningCleanupV2Request>(
            serde_json::to_value(query).unwrap()
        )
        .is_err()
    );
}

#[test]
fn pre_sql_client_rejected_ack_never_changes_context_or_first_confirmation() {
    let (e, c, abort, _) = fixture();
    let mut p = Producer::default();
    p.prepare(&e, &c, &abort).unwrap();
    let mut client = Client::new(&e, &c, &abort).unwrap();
    let q = client.prepare().unwrap();
    client
        .accept(&e, &c, &q, p.receive(&e, &c, &abort, &q).unwrap())
        .unwrap();
    let w = confirmation(&e, client.challenge().unwrap());
    let q = client.confirm(&e, w.clone()).unwrap();
    let good = p.receive(&e, &c, &abort, &q).unwrap();
    let before = client.diagnostics();
    for fault in 0..6 {
        let mut r = good.clone();
        match fault {
            0 => r.bridge_pre_sql_cleanup_v2_version = 1,
            1 => r.request_id = Some(uuid::Uuid::new_v4().to_string()),
            _ => {
                let UpdaterBridgePreSqlCleanupV2Result::Status {
                    challenge,
                    confirmation,
                } = &mut r.result
                else {
                    panic!()
                };
                match fault {
                    2 => *confirmation = None,
                    3 => {
                        confirmation.as_mut().unwrap().observation_id =
                            uuid::Uuid::new_v4().to_string()
                    }
                    4 => challenge.as_mut().unwrap().current_owner.owner_epoch = 8,
                    _ => challenge.as_mut().unwrap().updater.birth = "999".into(),
                }
            }
        }
        assert!(client.accept(&e, &c, &q, r).is_err(), "fault {fault}");
        assert_eq!(client.diagnostics(), before);
        assert_eq!(client.confirmation(), Some(&w));
    }
    let mut other = e.clone();
    other.original.request.idempotency_key = "other".into();
    assert!(client.accept(&other, &c, &q, good.clone()).is_err());
    assert_eq!(client.diagnostics(), before);
    client.accept(&e, &c, &q, good).unwrap();
    assert_eq!(client.diagnostics()["confirmationAcknowledged"], true);
}

#[test]
fn pre_sql_client_cannot_adopt_outside_confirmation_or_confirm_over_unknown_read() {
    let (e, c, abort, _) = fixture();
    let mut p = Producer::default();
    p.prepare(&e, &c, &abort).unwrap();
    let mut client = Client::new(&e, &c, &abort).unwrap();
    let q = client.prepare().unwrap();
    let mut foreign = p.receive(&e, &c, &abort, &q).unwrap();
    let UpdaterBridgePreSqlCleanupV2Result::Status {
        confirmation: outside,
        ..
    } = &mut foreign.result
    else {
        panic!()
    };
    *outside = Some(Box::new(confirmation(&e, p.challenge().unwrap())));
    assert!(client.accept(&e, &c, &q, foreign).is_err());
    assert!(client.challenge().is_none());
    client
        .accept(&e, &c, &q, p.receive(&e, &c, &abort, &q).unwrap())
        .unwrap();
    let w = confirmation(&e, client.challenge().unwrap());
    let q = client.observe().unwrap();
    assert!(client.confirm(&e, w.clone()).is_err());
    client
        .accept(&e, &c, &q, p.receive(&e, &c, &abort, &q).unwrap())
        .unwrap();
    let before = client.diagnostics();
    let mut other = e.clone();
    other.original.worker.generation = uuid::Uuid::new_v4().to_string();
    assert!(client.confirm(&other, w.clone()).is_err());
    assert_eq!(client.diagnostics(), before);
    client.confirm(&e, w).unwrap();
    let mut ready = c.clone();
    ready.reentry.launch.phase = KeeperLaunchPhase::ReadyConfirmed;
    assert!(Client::new(&e, &ready, &abort).is_err());
}
