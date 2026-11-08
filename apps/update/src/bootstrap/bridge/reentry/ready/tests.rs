//! Synthetic DTO/correlation tests; no actual child, SQL or native permission.
use super::*;
fn fixture() -> (
    UpdaterBridgeReentryBootstrap,
    KeeperBridgeReentryCreationEvidence,
    UpdaterBridgeReentryReady,
) {
    let (e, _, r, _) = super::super::tests::fixture();
    let KeeperBridgeReentryCreationResult::Attested { evidence: creation } = r.result else {
        panic!()
    };
    let b = &e.original;
    let ready = UpdaterBridgeReentryReady {
        bridge_reentry_ready_version: 2,
        creation: *creation.clone(),
        original: UpdaterBridgeReady {
            bridge_ready_version: 1,
            creation: creation.creation.clone(),
            worker: b.worker.clone(),
            request: b.request.clone(),
            original_owner_id: b.keeper_owner_id.clone(),
            original_owner_epoch: 5,
            from_schema: 26,
            to_schema: 26,
            owner_id: uuid::Uuid::new_v4().to_string(),
            owner_epoch: 8,
            update_id: uuid::Uuid::new_v4().to_string(),
            admitted_at_ms: b.prepared_at_ms + 1,
        },
    };
    (e, *creation, ready)
}
#[test]
fn reentry_ready_uses_closed7_to8_while_preserving_historical5_and_v1_rules() {
    let (e, c, r) = fixture();
    let at = e.original.prepared_at_ms + 2;
    validate_bridge_reentry_ready(&e, &c, &r, at).unwrap();
    assert!(
        crate::bootstrap::validate_bridge_ready(&e.original, &c.creation, &r.original, at).is_err()
    );
    assert_eq!(r.original.original_owner_epoch, 5);
    assert_eq!(r.original.owner_epoch, 8);
    let launch = &e.original.launch_id;
    let endpoint = updater_bridge_reentry_ready_endpoint_id(launch);
    assert_ne!(&endpoint, launch);
    assert_ne!(endpoint, updater_bridge_handoff_endpoint_id(launch));
    assert_ne!(endpoint, updater_bridge_reentry_abort_endpoint_id(launch));
}
#[test]
fn reentry_ready_no_sql_keeps_parent5_and_requires_actual_migration_to7() {
    let (mut e, mut c, mut r) = fixture();
    let mut previous = *c.reentry.current_owner.sql_closing.clone().unwrap();
    previous.subject = KeeperBridgeClosingSubject::NoSqlAttempt {
        worker_confirmation_sha256: "a".repeat(64),
    };
    e.previous_report_sha256 = keeper_bridge_closing_report_sha256(&previous).unwrap();
    c.reentry.previous_report_sha256 = e.previous_report_sha256.clone();
    let current = &mut c.reentry.current_owner;
    current.owner_id = e.original.keeper_owner_id.clone();
    current.owner_epoch = 5;
    current.journal_schema = 25;
    current.sql_closing = None;
    // The immediately preceding closed attempt did no SQL; it cannot invent7.
    r.creation = c.clone();
    r.original.from_schema = 25;
    r.original.owner_epoch = 7;
    let at = e.original.prepared_at_ms + 2;
    validate_bridge_reentry_ready(&e, &c, &r, at).unwrap();
    r.original.owner_epoch = 8;
    assert!(validate_bridge_reentry_ready(&e, &c, &r, at).is_err());
    e.original.original_journal_schema = 26;
    assert!(validate_bridge_reentry_ready(&e, &c, &r, at).is_err());
}
#[test]
fn reentry_ready_rejects_changed_creator_owner_schema_request_and_budget() {
    for fault in 0..15 {
        let (e, c, mut r) = fixture();
        let at = e.original.prepared_at_ms + 2;
        match fault {
            0 => r.bridge_reentry_ready_version = 1,
            1 => r.original.owner_epoch = 7,
            2 => r.original.owner_id = c.reentry.current_owner.owner_id.clone(),
            3 => r.original.original_owner_epoch = 7,
            4 => r.original.from_schema = 25,
            5 => r.original.creation.process.birth = "999".into(),
            6 => r.creation.creation.ticket_sha256 = "0".repeat(64),
            7 => r.creation.reentry.current_owner.owner_epoch = 8,
            8 => r.original.request.idempotency_key = "different".into(),
            9 => r.original.update_id = e.original.session_id.clone(),
            10 => r.original.admitted_at_ms = at + 1,
            11 => r.original.to_schema = 25,
            12 => r.original.worker.config_sha256 = "0".repeat(64),
            13 => {
                let KeeperBridgeClosingSubject::BeforeSourceAborted { update_id, .. } = &c
                    .reentry
                    .current_owner
                    .sql_closing
                    .as_ref()
                    .unwrap()
                    .subject
                else {
                    panic!()
                };
                r.original.update_id = update_id.clone();
            }
            _ => r.original.update_id = e.previous.session_id.clone(),
        }
        assert!(
            validate_bridge_reentry_ready(&e, &c, &r, at).is_err(),
            "fault{fault}"
        );
    }
    let (e, c, r) = fixture();
    assert!(validate_bridge_reentry_ready(&e, &c, &r, e.original.startup_deadline_at_ms).is_err());
}
#[test]
fn reentry_ready_outer_correlation_and_wire_are_strict_without_v1_fallback() {
    let (e, c, r) = fixture();
    let b = &e.original;
    let at = b.prepared_at_ms + 2;
    let q = UpdaterBridgeReentryReadyRequest {
        bridge_reentry_ready_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id: b.session_id.clone(),
        launch_id: b.launch_id.clone(),
        creation_sha256: keeper_bridge_reentry_creation_sha256(&c).unwrap(),
        token_sha256: b.token_sha256.clone(),
    };
    let response = UpdaterBridgeReentryReadyResponse {
        bridge_reentry_ready_version: 2,
        request_id: Some(q.request_id.clone()),
        result: UpdaterBridgeReentryReadyResult::Ready {
            evidence: Box::new(r.clone()),
        },
    };
    assert_eq!(accept_ready(&e, &c, &q, response.clone(), at).unwrap(), r);
    for fault in 0..7 {
        let (mut changed, mut reply) = (q.clone(), response.clone());
        match fault {
            0 => changed.bridge_reentry_ready_version = 1,
            1 => changed.creation_sha256 = "0".repeat(64),
            2 => changed.token_sha256 = "0".repeat(64),
            3 => changed.session_id = b.launch_id.clone(),
            4 => reply.request_id = None,
            5 => reply.bridge_reentry_ready_version = 1,
            _ => changed.launch_id = b.session_id.clone(),
        }
        assert!(
            accept_ready(&e, &c, &changed, reply, at).is_err(),
            "fault{fault}"
        );
    }
    let raw = serde_json::to_string(&q).unwrap();
    assert!(serde_json::from_str::<UpdaterBridgeReadyRequest>(&raw).is_err());
    assert!(
        serde_json::from_str::<UpdaterBridgeReentryReadyRequest>(&raw.replacen(
            '{',
            "{\"extra\":true,",
            1
        ))
        .is_err()
    );
    assert!(
        serde_json::from_str::<UpdaterBridgeReentryReadyRequest>(&raw.replacen(
            '{',
            "{\"bridgeReentryReadyVersion\":2,",
            1
        ))
        .is_err()
    );
    let legacy = serde_json::to_string(&r.original).unwrap();
    assert!(serde_json::from_str::<UpdaterBridgeReentryReady>(&legacy).is_err());
}

#[test]
fn reentry_ready_client_keeps_first_valid_commit_for_late_checks_and_changed_replies() {
    let (e, c, r) = fixture();
    let b = &e.original;
    let at = b.prepared_at_ms + 2;
    let q = UpdaterBridgeReentryReadyRequest {
        bridge_reentry_ready_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id: b.session_id.clone(),
        launch_id: b.launch_id.clone(),
        creation_sha256: keeper_bridge_reentry_creation_sha256(&c).unwrap(),
        token_sha256: b.token_sha256.clone(),
    };
    let response = |ready: UpdaterBridgeReentryReady| UpdaterBridgeReentryReadyResponse {
        bridge_reentry_ready_version: 2,
        request_id: Some(q.request_id.clone()),
        result: UpdaterBridgeReentryReadyResult::Ready {
            evidence: Box::new(ready),
        },
    };
    let mut client = ReadyClient::default();
    let mut invalid = r.clone();
    invalid.bridge_reentry_ready_version = 1;
    assert!(client.accept(&e, &c, &q, response(invalid), at).is_err());
    assert!(!client.observed());
    assert_eq!(
        client.accept(&e, &c, &q, response(r.clone()), at).unwrap(),
        r
    );
    assert!(client.observed());
    // A later final native check can fail; this first receipt is already held.
    let mut changed = r.clone();
    changed.original.update_id = uuid::Uuid::new_v4().to_string();
    validate_bridge_reentry_ready(&e, &c, &changed, at).unwrap();
    assert!(client.accept(&e, &c, &q, response(changed), at).is_err());
    assert_eq!(
        client.accept(&e, &c, &q, response(r.clone()), at).unwrap(),
        r
    );
    assert!(client
        .accept(&e, &c, &q, response(r.clone()), b.startup_deadline_at_ms)
        .is_err());
    assert_eq!(client.first.as_deref(), Some(&r));
}
