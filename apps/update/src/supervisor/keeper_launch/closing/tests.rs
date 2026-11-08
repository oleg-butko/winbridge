//! Synthetic Start/peer/SQL metadata. Pure memory tests never prove native custody.
use super::*;
pub(in crate::supervisor::keeper_launch) fn fixture() -> (
    Machine,
    KeeperBinding,
    KeeperBridgeLaunchTicket,
    KeeperBridgeClosingReport,
) {
    let (b, _, t) = super::super::bridge::tests::fixture();
    let child = SupervisorProcess {
        process_id: b.worker.process_id + 99,
        birth: "123456".into(),
        host_id: b.worker.host_id.clone(),
        session_id: b.worker.session_id,
    };
    let mut m = Machine::default();
    let status = m
        .start_bridge(&b, &t, t.prepared_at_ms, || Ok(child.clone()))
        .unwrap();
    let creation = creation::attestation(
        &KeeperCreationRequest {
            keeper_creation_version: 1,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: b.clone(),
            command: KeeperCreationCommand::Attest {
                session_id: t.session_id.clone(),
                launch_id: t.launch_id.clone(),
                envelope_sha256: t.envelope.sha256.clone(),
                token_sha256: sha256(t.token.as_bytes()),
            },
        },
        &b,
        child.process_id,
        &t,
        &status,
        &child,
    )
    .unwrap();
    let report = KeeperBridgeClosingReport {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation,
        abort: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: t.session_id.clone(),
            launch_id: t.launch_id.clone(),
            envelope_sha256: t.envelope.sha256.clone(),
        },
        original_owner_id: uuid::Uuid::new_v4().to_string(),
        original_owner_epoch: 5,
        original_journal_schema: 25,
        token_sha256: sha256(t.token.as_bytes()),
        subject: KeeperBridgeClosingSubject::BeforeSourceAborted {
            update_id: uuid::Uuid::new_v4().to_string(),
            owner_id: uuid::Uuid::new_v4().to_string(),
            owner_epoch: 7,
            updater_journal_schema: 26,
            abort_record_sha256: "a".repeat(64),
            root_record_sha256: "b".repeat(64),
            worker_confirmation_sha256: "c".repeat(64),
        },
    };
    (m, b, t, report)
}
pub(in crate::supervisor::keeper_launch) fn record(
    m: &mut Machine,
    b: &KeeperBinding,
    t: &KeeperBridgeLaunchTicket,
    r: &KeeperBridgeClosingReport,
) -> Result<KeeperBridgeClosingObservation> {
    m.record_closing(r, b, t, &r.creation.process, (&r.original_owner_id, 5, 25))
}
#[test]
fn closing_report_lost_ack_retains_same_report_and_never_reopens_start_or_ready() {
    let (mut m, b, t, r) = fixture();
    assert!(m.observe_closing(&r.binding(), None, &t).unwrap().is_none());
    let before = record(&mut m, &b, &t, &r).unwrap();
    assert!(!before.normal_exit_observed);
    assert_eq!(record(&mut m, &b, &t, &r).unwrap(), before);
    assert_eq!(
        m.observe_closing(&r.binding(), Some(&before.report_sha256), &t)
            .unwrap(),
        Some(before)
    );
    assert!(m
        .ready_bridge(
            &t.launch_id,
            &bridge::ticket_sha(&t).unwrap(),
            &r.creation.process,
            t.prepared_at_ms + 1
        )
        .is_err());
    let next = KeeperBridgeLaunchTicket {
        launch_id: uuid::Uuid::new_v4().to_string(),
        ..t.clone()
    };
    assert!(m
        .start_bridge(&b, &next, t.prepared_at_ms + 1, || panic!(
            "No new creation from closing DTO"
        ))
        .is_err());
}
#[test]
fn closing_report_rejects_changed_original_ticket_input_process_owner_and_receipt() {
    for fault in 0..13 {
        let (mut m, b, t, r) = fixture();
        let mut changed = r.clone();
        match fault {
            0 => changed.creation.process.process_id += 1,
            1 => changed.creation.envelope_sha256 = "0".repeat(64),
            2 => changed.token_sha256 = "0".repeat(64),
            3 => changed.abort.launch_id = uuid::Uuid::new_v4().to_string(),
            4 => changed.abort.request_id = "bad".into(),
            5 => changed.original_owner_epoch = 6,
            6 => changed.original_journal_schema = 26,
            7 => changed.creation.image.sha256 = "0".repeat(64),
            8 => changed.creation.excluded_job = "different".into(),
            9 => changed.original_owner_id = uuid::Uuid::new_v4().to_string(),
            _ => {
                if let KeeperBridgeClosingSubject::BeforeSourceAborted {
                    owner_epoch,
                    updater_journal_schema,
                    abort_record_sha256,
                    ..
                } = &mut changed.subject
                {
                    match fault {
                        10 => *owner_epoch = 6,
                        11 => *updater_journal_schema = 24,
                        _ => *abort_record_sha256 = "bad".into(),
                    }
                }
            }
        }
        assert!(
            m.record_closing(
                &changed,
                &b,
                &t,
                &r.creation.process,
                (&r.original_owner_id, 5, 25)
            )
            .is_err(),
            "{fault}"
        );
        assert!(m.closing.is_none());
    }
}
#[test]
fn closing_exit_requires_original_normal_status_after_report_and_no_sql_has_no_current_owner() {
    let (mut m, b, t, mut r) = fixture();
    m.observe_closing_exit(Some(0)); // No issued report, no adoption.
    assert!(m.closing.is_none());
    r.subject = KeeperBridgeClosingSubject::NoSqlAttempt {
        worker_confirmation_sha256: "d".repeat(64),
    };
    record(&mut m, &b, &t, &r).unwrap();
    m.observe_closing_exit(Some(0));
    let o = m.observe_closing(&r.binding(), None, &t).unwrap().unwrap();
    assert!(o.normal_exit_observed && o.reason.is_none());
    assert!(matches!(
        o.report.subject,
        KeeperBridgeClosingSubject::NoSqlAttempt { .. }
    ));
    for code in [None, Some(101), Some(-1)] {
        let (mut m, b, t, r) = fixture();
        record(&mut m, &b, &t, &r).unwrap();
        m.observe_closing_exit(code);
        m.observe_closing_exit(Some(0));
        let o = m.observe_closing(&r.binding(), None, &t).unwrap().unwrap();
        assert!(!o.normal_exit_observed && o.reason.is_some());
    }
}
#[test]
fn closing_record_cannot_change_subject_after_ack_or_adopt_foreign_observation_digest() {
    let (mut m, b, t, r) = fixture();
    record(&mut m, &b, &t, &r).unwrap();
    let mut changed = r.clone();
    changed.subject = KeeperBridgeClosingSubject::NoSqlAttempt {
        worker_confirmation_sha256: "d".repeat(64),
    };
    assert!(record(&mut m, &b, &t, &changed).is_err());
    assert!(m
        .observe_closing(&r.binding(), Some(&"0".repeat(64)), &t)
        .is_err());
    let mut other = r.binding();
    other.abort_request_id = uuid::Uuid::new_v4().to_string();
    assert!(m.observe_closing(&other, None, &t).is_err());
    let mut json = serde_json::to_value(&r).unwrap();
    json["cleanupVerified"] = true.into();
    assert!(serde_json::from_value::<KeeperBridgeClosingReport>(json).is_err());
}

#[test]
fn closing_contract_rejects_legacy_version_invalid_nonce_and_unknown_or_duplicate_wire_fields() {
    let (_, b, _, r) = fixture();
    let mut q = KeeperBridgeClosingRequest {
        keeper_bridge_closing_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b,
        command: KeeperBridgeClosingCommand::Report {
            report: Box::new(r),
        },
    };
    validate_query(&q).unwrap();
    assert_eq!(
        rejected(Some(&q), "unavailable").request_id,
        Some(q.request_id.clone())
    );
    q.keeper_bridge_closing_version = 0;
    assert!(validate_query(&q).is_err());
    q.keeper_bridge_closing_version = 1;
    q.request_id = "invalid".into();
    assert!(validate_query(&q).is_err());
    assert!(rejected(Some(&q), "unavailable").request_id.is_none());
    let raw = serde_json::to_string(&q).unwrap();
    let duplicate = raw.replacen("{", "{\"keeperBridgeClosingVersion\":1,", 1);
    assert!(serde_json::from_str::<KeeperBridgeClosingRequest>(&duplicate).is_err());
}
