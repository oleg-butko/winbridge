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
