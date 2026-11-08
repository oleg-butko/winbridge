//! Synthetic data only; not actual keeper peer or a retirement permission.
use super::*;
fn report() -> (KeeperBinding, KeeperBridgeClosingReport) {
    super::super::tests::closing_client_data()
}
fn reply(
    q: &KeeperBridgeClosingRequest,
    r: &KeeperBridgeClosingReport,
) -> KeeperBridgeClosingResponse {
    KeeperBridgeClosingResponse {
        keeper_bridge_closing_version: 1,
        request_id: Some(q.request_id.clone()),
        result: KeeperBridgeClosingResult::Status {
            observation: Some(Box::new(KeeperBridgeClosingObservation {
                report: r.clone(),
                report_sha256: keeper_bridge_closing_report_sha256(r).unwrap(),
                normal_exit_observed: false,
                reason: None,
            })),
        },
    }
}
#[test]
fn closing_client_lost_ack_only_observes_same_report_and_never_reissues_report() {
    let (b, r) = report();
    let mut c = ClosingClient::new(r.clone(), b).unwrap();
    assert!(!c.issued() && !c.acknowledged());
    let q = c.request();
    assert!(matches!(
        q.command,
        KeeperBridgeClosingCommand::Report { .. }
    ));
    assert!(c.issued() && !c.acknowledged());
    let observation = c.request();
    assert!(matches!(
        observation.command,
        KeeperBridgeClosingCommand::Observe { .. }
    ));
    c.accept(&observation, reply(&observation, &r)).unwrap();
    assert!(c.acknowledged());
    c.accept(&observation, reply(&observation, &r)).unwrap();
    assert_eq!(c.report(), &r);
    assert_eq!(c.diagnostics()["keeperAcknowledged"], true);
}
#[test]
fn closing_client_rejects_foreign_correlation_receipts_and_early_exit_claim() {
    for fault in 0..5 {
        let (b, r) = report();
        let mut c = ClosingClient::new(r.clone(), b).unwrap();
        let q = c.request();
        let mut response = reply(&q, &r);
        if fault == 0 {
            response.request_id = Some(uuid::Uuid::new_v4().to_string());
        } else if let KeeperBridgeClosingResult::Status {
            observation: Some(o),
        } = &mut response.result
        {
            match fault {
                1 => o.report.closing_id = uuid::Uuid::new_v4().to_string(),
                2 => o.report_sha256 = "0".repeat(64),
                3 => o.normal_exit_observed = true,
                _ => o.reason = Some("unknown".into()),
            }
        }
        assert!(c.accept(&q, response).is_err());
        assert!(!c.acknowledged());
        assert!(matches!(
            c.request().command,
            KeeperBridgeClosingCommand::Observe { .. }
        ));
    }
}

#[test]
fn closing_observer_binds_original_worker_confirmation_and_never_rewrites_owner_or_no_sql_subject()
{
    let (e, creation, abort, challenge, w) = super::super::tests::closing_observer_data();
    let UpdaterBridgeAbortCleanupSubject::BeforeSource {
        update_id,
        owner_id,
        owner_epoch,
        updater_journal_schema,
        ..
    } = &challenge.subject
    else {
        panic!()
    };
    let r = KeeperBridgeClosingReport {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation: creation.clone(),
        abort: abort.clone(),
        original_owner_id: e.keeper_owner_id.clone(),
        original_owner_epoch: e.keeper_owner_epoch,
        original_journal_schema: e.original_journal_schema,
        token_sha256: e.token_sha256.clone(),
        subject: KeeperBridgeClosingSubject::BeforeSourceAborted {
            update_id: update_id.clone(),
            owner_id: owner_id.clone(),
            owner_epoch: *owner_epoch,
            updater_journal_schema: *updater_journal_schema,
            abort_record_sha256: "a".repeat(64),
            root_record_sha256: "b".repeat(64),
            worker_confirmation_sha256: updater_bridge_abort_cleanup_sha256(&w).unwrap(),
        },
    };
    let observation = KeeperBridgeClosingObservation {
        report_sha256: keeper_bridge_closing_report_sha256(&r).unwrap(),
        report: r,
        normal_exit_observed: false,
        reason: None,
    };
    validate_bridge_closing_observation(&e, &creation, &abort, &challenge, &w, &observation)
        .unwrap();
    for fault in 0..8 {
        let mut o = observation.clone();
        match fault {
            0 => o.report.original_journal_schema += 1,
            1 => o.report.creation.process.process_id += 1,
            2 => o.report.abort.request_id = uuid::Uuid::new_v4().to_string(),
            3 => {
                o.report.subject = KeeperBridgeClosingSubject::NoSqlAttempt {
                    worker_confirmation_sha256: "d".repeat(64),
                }
            }
            4 => {
                o.normal_exit_observed = true;
                o.reason = Some("unknown".into());
            }
            _ => {
                if let KeeperBridgeClosingSubject::BeforeSourceAborted {
                    owner_epoch,
                    root_record_sha256,
                    worker_confirmation_sha256,
                    ..
                } = &mut o.report.subject
                {
                    match fault {
                        5 => *owner_epoch += 1,
                        6 => *root_record_sha256 = "bad".into(),
                        _ => *worker_confirmation_sha256 = "0".repeat(64),
                    }
                }
            }
        }
        o.report_sha256 = keeper_bridge_closing_report_sha256(&o.report).unwrap();
        assert!(
            validate_bridge_closing_observation(&e, &creation, &abort, &challenge, &w, &o).is_err(),
            "{fault}"
        );
    }
    let mut observer = ClosingObserver::default();
    observer.remember(Some(observation.clone())).unwrap();
    let mut normal = observation.clone();
    normal.normal_exit_observed = true;
    observer.remember(Some(normal.clone())).unwrap();
    assert!(observer.remember(Some(observation)).is_err());
    assert!(observer.remember(None).is_err());
    assert_eq!(observer.observation(), Some(&normal));
}

#[test]
fn closing_no_sql_binds_same_confirmation_without_inventing_current_db_owner() {
    let (e, creation, abort, mut challenge, mut w) = super::super::tests::closing_observer_data();
    challenge.subject = UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {};
    w.challenge_sha256 = updater_bridge_abort_cleanup_sha256(&challenge).unwrap();
    let r = KeeperBridgeClosingReport {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation: creation.clone(),
        abort: abort.clone(),
        original_owner_id: e.keeper_owner_id.clone(),
        original_owner_epoch: e.keeper_owner_epoch,
        original_journal_schema: e.original_journal_schema,
        token_sha256: e.token_sha256.clone(),
        subject: KeeperBridgeClosingSubject::NoSqlAttempt {
            worker_confirmation_sha256: updater_bridge_abort_cleanup_sha256(&w).unwrap(),
        },
    };
    let mut observation = KeeperBridgeClosingObservation {
        report_sha256: keeper_bridge_closing_report_sha256(&r).unwrap(),
        report: r,
        normal_exit_observed: false,
        reason: None,
    };
    validate_bridge_closing_observation(&e, &creation, &abort, &challenge, &w, &observation)
        .unwrap();
    observation.report.subject = KeeperBridgeClosingSubject::NoSqlAttempt {
        worker_confirmation_sha256: "0".repeat(64),
    };
    observation.report_sha256 = keeper_bridge_closing_report_sha256(&observation.report).unwrap();
    assert!(validate_bridge_closing_observation(
        &e,
        &creation,
        &abort,
        &challenge,
        &w,
        &observation
    )
    .is_err());
}
