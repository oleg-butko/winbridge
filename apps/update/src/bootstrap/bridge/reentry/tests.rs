//! Data-only original-session fixtures, never actual creator or SQL authority.
use super::*;
fn fixture() -> (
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
