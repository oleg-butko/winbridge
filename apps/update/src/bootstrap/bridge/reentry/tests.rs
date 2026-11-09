//! Data-only original-session fixtures, never actual creator or SQL authority.
use super::*;
pub(super) fn fixture() -> (
    UpdaterBridgeReentryBootstrap,
    KeeperBridgeReentryCreationRequest,
    KeeperBridgeReentryCreationResponse,
    SupervisorProcess,
) {
    let (mut base, mut created, _, _, _) = super::super::tests::closing_observer_data();
    base.original_journal_schema = 25;
    base.updater_journal_schema = 26;
    base.keeper_owner_epoch = 5;
    base.prepared_at_ms += 30_000;
    base.startup_deadline_at_ms += 30_000;
    created.expires_at_ms = base.startup_deadline_at_ms;
    let mut old = created.clone();
    old.session_id = uuid::Uuid::new_v4().to_string();
    old.launch_id = uuid::Uuid::new_v4().to_string();
    old.process.process_id += 1;
    old.process.birth = "777".into();
    old.ticket_sha256 = "a".repeat(64);
    let report = KeeperBridgeClosingReport {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation: old.clone(),
        abort: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: old.session_id.clone(),
            launch_id: old.launch_id.clone(),
            envelope_sha256: old.envelope_sha256.clone(),
        },
        original_owner_id: base.keeper_owner_id.clone(),
        original_owner_epoch: 5,
        original_journal_schema: 25,
        token_sha256: "b".repeat(64),
        subject: KeeperBridgeClosingSubject::BeforeSourceAborted {
            update_id: uuid::Uuid::new_v4().to_string(),
            owner_id: uuid::Uuid::new_v4().to_string(),
            owner_epoch: 7,
            updater_journal_schema: 26,
            abort_record_sha256: "c".repeat(64),
            root_record_sha256: "d".repeat(64),
            worker_confirmation_sha256: "e".repeat(64),
        },
    };
    let KeeperBridgeClosingSubject::BeforeSourceAborted { owner_id, .. } = &report.subject else {
        panic!()
    };
    let owner = KeeperBridgeCurrentOwner {
        owner_id: owner_id.clone(),
        owner_epoch: 7,
        journal_schema: 26,
        sql_closing: Some(Box::new(report.clone())),
    };
    let e = UpdaterBridgeReentryBootstrap {
        reentry_version: 2,
        original: base.clone(),
        previous: report.binding(),
        previous_report_sha256: keeper_bridge_closing_report_sha256(&report).unwrap(),
    };
    created.ticket_sha256 = "f".repeat(64);
    let s = KeeperBridgeReentryStatus {
        launch: KeeperLaunchStatus {
            launch_id: base.launch_id.clone(),
            ticket_sha256: created.ticket_sha256.clone(),
            phase: KeeperLaunchPhase::Created,
            process: Some(created.process.clone()),
            expires_at_ms: base.startup_deadline_at_ms,
            reason: None,
        },
        previous: e.previous.clone(),
        previous_report_sha256: e.previous_report_sha256.clone(),
        current_owner: owner,
    };
    let q = KeeperBridgeReentryCreationRequest {
        keeper_bridge_reentry_creation_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: base.keeper.clone(),
        command: KeeperBridgeReentryCreationCommand::Attest {
            session_id: base.session_id.clone(),
            launch_id: base.launch_id.clone(),
            envelope_sha256: created.envelope_sha256.clone(),
            token_sha256: base.token_sha256.clone(),
        },
    };
    let actual = created.process.clone();
    let response = KeeperBridgeReentryCreationResponse {
        keeper_bridge_reentry_creation_version: 2,
        request_id: Some(q.request_id.clone()),
        result: KeeperBridgeReentryCreationResult::Attested {
            evidence: Box::new(KeeperBridgeReentryCreationEvidence {
                original_owner_id: base.keeper_owner_id,
                original_owner_epoch: 5,
                original_journal_schema: 25,
                reentry: s,
                creation: created,
            }),
        },
    };
    (e, q, response, actual)
}
#[test]
fn reentry_creator_data_keeps_historical_parent_and_current_sql_owner_without_minting_a_new_owner()
{
    let (e, q, r, actual) = fixture();
    let v = validate_bridge_reentry_creation(&q, r, &e, &actual).unwrap();
    assert_eq!(v.original_owner_epoch, 5);
    assert_eq!(v.reentry.current_owner.owner_epoch, 7);
    assert_eq!(v.reentry.current_owner.journal_schema, 26);
    assert_eq!(e.original.original_journal_schema, 25);
    assert!(v.reentry.current_owner.sql_closing.is_some());
}
#[test]
fn reentry_creator_data_rejects_old_protocol_response_changed_origin_input_receipts_and_current_owner(
) {
    for fault in 0..20 {
        let (mut e, q, mut r, actual) = fixture();
        if fault == 0 {
            r.keeper_bridge_reentry_creation_version = 1;
        } else if fault == 1 {
            r.request_id = Some(uuid::Uuid::new_v4().to_string());
        } else if let KeeperBridgeReentryCreationResult::Attested { evidence: v } = &mut r.result {
            match fault {
                2 => v.original_owner_epoch = 7,
                3 => v.original_journal_schema = 26,
                4 => v.creation.process.process_id += 1,
                5 => v.creation.config.sha256 = "0".repeat(64),
                6 => v.creation.expires_at_ms += 1,
                7 => v.reentry.previous_report_sha256 = "0".repeat(64),
                8 => v.reentry.current_owner.owner_epoch = 8,
                9 => v.reentry.current_owner.journal_schema = 25,
                10 => v.reentry.current_owner.sql_closing = None,
                11 => {
                    v.reentry
                        .current_owner
                        .sql_closing
                        .as_mut()
                        .unwrap()
                        .subject = KeeperBridgeClosingSubject::NoSqlAttempt {
                        worker_confirmation_sha256: "0".repeat(64),
                    }
                }
                12 => {
                    v.reentry
                        .current_owner
                        .sql_closing
                        .as_mut()
                        .unwrap()
                        .original_owner_epoch = 6
                }
                13 => {
                    v.reentry
                        .current_owner
                        .sql_closing
                        .as_mut()
                        .unwrap()
                        .abort
                        .launch_id = uuid::Uuid::new_v4().to_string()
                }
                14 => v.reentry.launch.phase = KeeperLaunchPhase::Indeterminate,
                15 => v.creation.ticket_sha256 = e.previous.ticket_sha256.clone(),
                16 => e.original.updater_journal_schema = 25,
                17 => v.reentry.current_owner.owner_id = uuid::Uuid::new_v4().to_string(),
                18 => {
                    v.reentry
                        .current_owner
                        .sql_closing
                        .as_mut()
                        .unwrap()
                        .creation
                        .process = actual.clone()
                }
                _ => {
                    let report = v.reentry.current_owner.sql_closing.as_mut().unwrap();
                    report.creation.session_id = e.original.session_id.clone();
                    report.abort.session_id = report.creation.session_id.clone();
                }
            }
        }
        assert!(
            validate_bridge_reentry_creation(&q, r, &e, &actual).is_err(),
            "fault {fault}"
        );
    }
}
#[test]
fn reentry_no_sql_must_keep_the_original_or_last_sql_owner_instead_of_inventing_a_new_one() {
    let (e, q, mut r, actual) = fixture();
    if let KeeperBridgeReentryCreationResult::Attested { evidence: v } = &mut r.result {
        v.reentry.current_owner = KeeperBridgeCurrentOwner {
            owner_id: e.original.keeper_owner_id.clone(),
            owner_epoch: 5,
            journal_schema: 25,
            sql_closing: None,
        };
    }
    assert!(validate_bridge_reentry_creation(&q, r, &e, &actual).is_ok());
    // A later no-SQL closing has another correlation; the last SQL7 receipt is
    // preserved by the actual keeper. This test only checks returned data.
    let (mut e, q, mut r, actual) = fixture();
    e.previous.session_id = uuid::Uuid::new_v4().to_string();
    e.previous.launch_id = uuid::Uuid::new_v4().to_string();
    e.previous.abort_request_id = uuid::Uuid::new_v4().to_string();
    e.previous_report_sha256 = "0".repeat(64);
    if let KeeperBridgeReentryCreationResult::Attested { evidence: v } = &mut r.result {
        v.reentry.previous = e.previous.clone();
        v.reentry.previous_report_sha256 = e.previous_report_sha256.clone();
    }
    assert_eq!(
        validate_bridge_reentry_creation(&q, r, &e, &actual)
            .unwrap()
            .reentry
            .current_owner
            .owner_epoch,
        7
    );
}
#[test]
fn reentry_wrapper_rejects_v1_deserialization_owner_overrides_unknown_fields_and_reused_old_ids() {
    let (e, _, _, _) = fixture();
    validate_bridge_reentry_bootstrap(&e).unwrap();
    let raw = serde_json::to_string(&e).unwrap();
    assert!(serde_json::from_str::<UpdaterBridgeBootstrap>(&raw).is_err());
    for extra in ["\"currentOwner\":{},", "\"reentryVersion\":2,"] {
        assert!(
            serde_json::from_str::<UpdaterBridgeReentryBootstrap>(&raw.replacen(
                '{',
                &format!("{{{extra}"),
                1
            ))
            .is_err()
        );
    }
    for fault in 0..3 {
        let mut bad = e.clone();
        match fault {
            0 => bad.reentry_version = 1,
            1 => bad.original.session_id = bad.previous.launch_id.clone(),
            _ => bad.previous.ticket_sha256 = "bad".into(),
        };
        assert!(validate_bridge_reentry_bootstrap(&bad).is_err());
    }
}

#[test]
fn reentry_worker_authorization_keeps_actual_creator_lineage_and_rejects_changed_origin_or_budget()
{
    let (e, _, r, actual) = fixture();
    let KeeperBridgeReentryCreationResult::Attested { evidence: c } = r.result else {
        panic!()
    };
    let q = WorkerBridgeReentryAuthorizationRequest {
        worker_bridge_reentry_authorization_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: e.original.worker.clone(),
        creation: *c.clone(),
        token_sha256: e.original.token_sha256.clone(),
    };
    let at = e.original.prepared_at_ms;
    let good =
        validate_worker_bridge_reentry_authorization(&e, &c, &q, actual.process_id, at).unwrap();
    assert_eq!(good.creation.original_owner_epoch, 5);
    assert_eq!(good.creation.reentry.current_owner.owner_epoch, 7);
    let response = WorkerBridgeReentryAuthorizationResponse {
        worker_bridge_reentry_authorization_version: 2,
        request_id: Some(q.request_id.clone()),
        result: WorkerBridgeReentryAuthorizationResult::Authorized {
            evidence: Box::new(good.clone()),
        },
    };
    assert_eq!(
        authorization::accept_response(&e, &c, &q, response.clone(), at).unwrap(),
        good
    );
    for fault in 0..3 {
        let mut r = response.clone();
        match fault {
            0 => r.worker_bridge_reentry_authorization_version = 1,
            1 => r.request_id = Some(uuid::Uuid::new_v4().to_string()),
            _ => {
                if let WorkerBridgeReentryAuthorizationResult::Authorized { evidence } =
                    &mut r.result
                {
                    evidence.creation.reentry.current_owner.owner_epoch += 1;
                }
            }
        }
        assert!(authorization::accept_response(&e, &c, &q, r, at).is_err());
    }
    for fault in 0..12 {
        let (mut changed, mut peer, mut now) = (q.clone(), actual.process_id, at);
        match fault {
            0 => changed.worker_bridge_reentry_authorization_version = 1,
            1 => changed.request_id = "invalid".into(),
            2 => changed.binding.generation = uuid::Uuid::new_v4().to_string(),
            3 => changed.token_sha256 = "0".repeat(64),
            4 => peer += 1,
            5 => now = e.original.startup_deadline_at_ms,
            6 => now -= 1,
            7 => changed.creation.original_owner_epoch = 7,
            8 => changed.creation.reentry.current_owner.owner_epoch = 8,
            9 => changed.creation.reentry.previous_report_sha256 = "0".repeat(64),
            10 => changed.creation.creation.process.birth = "999".into(),
            _ => changed.creation.creation.envelope_sha256 = "0".repeat(64),
        }
        assert!(
            validate_worker_bridge_reentry_authorization(&e, &c, &changed, peer, now).is_err(),
            "fault {fault}"
        );
    }
    let raw = serde_json::to_string(&q).unwrap();
    assert!(serde_json::from_str::<WorkerBridgeAuthorizationRequest>(&raw).is_err());
    for added in [
        "\"workerBridgeReentryAuthorizationVersion\":2,",
        "\"ownerOverride\":7,",
    ] {
        assert!(
            serde_json::from_str::<WorkerBridgeReentryAuthorizationRequest>(&raw.replacen(
                '{',
                &format!("{{{added}"),
                1
            ))
            .is_err()
        );
    }
    let mut forged = c.clone();
    forged.creation.expires_at_ms += 1;
    let mut consistent = q.clone();
    consistent.creation = *forged.clone();
    assert!(validate_worker_bridge_reentry_authorization(
        &e,
        &forged,
        &consistent,
        actual.process_id,
        at
    )
    .is_err());
}

#[test]
fn reentry_abort_binds_outer_lineage_and_only_preserves_same_pending_intent_without_startup_authority(
) {
    let (mut e, _, r, actual) = fixture();
    let token = "9".repeat(64);
    e.original.token_sha256 = crate::sha256(token.as_bytes());
    let KeeperBridgeReentryCreationResult::Attested { evidence: c } = r.result else {
        panic!()
    };
    let q = UpdaterBridgeReentryAbortRequest {
        bridge_reentry_abort_version: 2,
        creation_sha256: keeper_bridge_reentry_creation_sha256(&c).unwrap(),
        original: UpdaterBridgeAbortRequest {
            bridge_abort_version: 1,
            binding: UpdaterBridgeAbortBinding {
                request_id: uuid::Uuid::new_v4().to_string(),
                session_id: e.original.session_id.clone(),
                launch_id: e.original.launch_id.clone(),
                envelope_sha256: c.creation.envelope_sha256.clone(),
            },
            token: token.clone(),
            command: UpdaterBridgeAbortCommand::Request {},
        },
    };
    validate_bridge_reentry_abort(&e, &c, &q).unwrap();
    assert!(!format!("{q:?}").contains(&token));
    assert_ne!(
        updater_bridge_reentry_abort_endpoint_id(&e.original.launch_id),
        updater_bridge_abort_endpoint_id(&e.original.launch_id)
    );
    let raw = serde_json::to_string(&q).unwrap();
    assert!(serde_json::from_str::<UpdaterBridgeAbortRequest>(&raw).is_err());
    for fault in 0..7 {
        let mut q = q.clone();
        match fault {
            0 => q.bridge_reentry_abort_version = 1,
            1 => q.creation_sha256 = "0".repeat(64),
            2 => q.original.bridge_abort_version = 2,
            3 => q.original.token = "0".repeat(64),
            4 => q.original.binding.launch_id = uuid::Uuid::new_v4().to_string(),
            5 => q.original.binding.envelope_sha256 = "0".repeat(64),
            _ => q.original.binding.request_id = "invalid".into(),
        }
        assert!(
            validate_bridge_reentry_abort(&e, &c, &q).is_err(),
            "fault {fault}"
        );
    }
    let auth = WorkerBridgeReentryAuthorizationRequest {
        worker_bridge_reentry_authorization_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: e.original.worker.clone(),
        creation: *c.clone(),
        token_sha256: e.original.token_sha256.clone(),
    };
    assert!(validate_worker_bridge_reentry_authorization(
        &e,
        &c,
        &auth,
        actual.process_id,
        e.original.startup_deadline_at_ms
    )
    .is_err());
    // Abort data has no startup timestamp/admission override. The native receiver
    // additionally requires retained physical pins and the actual old-worker peer.
    let mut latch = super::super::abort::AbortLatch::default();
    let pending = latch.receive(&q.original).unwrap();
    assert!(latch.pending());
    let response = UpdaterBridgeReentryAbortResponse {
        bridge_reentry_abort_version: 2,
        creation_sha256: q.creation_sha256.clone(),
        original: UpdaterBridgeAbortResponse {
            bridge_abort_version: 1,
            request_id: Some(q.original.binding.request_id.clone()),
            result: pending,
        },
    };
    assert!(authorization::accept_abort_response(&q.creation_sha256, response.clone()).is_ok());
    let mut wrong = response.clone();
    wrong.bridge_reentry_abort_version = 1;
    assert!(authorization::accept_abort_response(&q.creation_sha256, wrong).is_err());
    assert!(authorization::accept_abort_response(&"0".repeat(64), response).is_err());
    let mut observe = q.clone();
    observe.original.command = UpdaterBridgeAbortCommand::Observe {};
    validate_bridge_reentry_abort(&e, &c, &observe).unwrap();
    latch.receive(&observe.original).unwrap();
    observe.original.binding.request_id = uuid::Uuid::new_v4().to_string();
    assert!(latch.receive(&observe.original).is_err());
    assert_eq!(latch.binding(), Some(&q.original.binding));
}
