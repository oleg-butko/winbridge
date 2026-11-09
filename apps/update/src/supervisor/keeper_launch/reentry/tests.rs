//! Synthetic actor state only. No original peer, child or SQL authority proof.
use super::*;
use std::cell::Cell;

pub(super) fn fixture(sql: bool) -> (Machine, KeeperBinding, KeeperBridgeReentryTicket, String) {
    let (b, _, t) = super::super::bridge::tests::fixture();
    let child = SupervisorProcess {
        process_id: b.worker.process_id + 99,
        birth: "123456".into(),
        host_id: b.worker.host_id.clone(),
        session_id: b.worker.session_id,
    };
    let mut m = Machine::default();
    let s = m
        .start_bridge(&b, &t, t.prepared_at_ms, || Ok(child.clone()))
        .unwrap();
    let original = uuid::Uuid::new_v4().to_string();
    let report = KeeperBridgeClosingReport {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation: KeeperCreationEvidence {
            session_id: t.session_id.clone(),
            launch_id: t.launch_id.clone(),
            ticket_sha256: s.ticket_sha256.clone(),
            envelope_sha256: t.envelope.sha256.clone(),
            process: child,
            expires_at_ms: t.startup_deadline_at_ms,
            image: t.image.clone(),
            config: t.config.clone(),
            excluded_job: t.excluded_job.clone(),
            predecessor: t.predecessor.clone(),
        },
        abort: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: t.session_id.clone(),
            launch_id: t.launch_id.clone(),
            envelope_sha256: t.envelope.sha256.clone(),
        },
        original_owner_id: original.clone(),
        original_owner_epoch: 5,
        original_journal_schema: 25,
        token_sha256: sha256(t.token.as_bytes()),
        subject: if sql {
            KeeperBridgeClosingSubject::BeforeSourceAborted {
                update_id: uuid::Uuid::new_v4().to_string(),
                owner_id: uuid::Uuid::new_v4().to_string(),
                owner_epoch: 7,
                updater_journal_schema: 26,
                abort_record_sha256: "a".repeat(64),
                root_record_sha256: "b".repeat(64),
                worker_confirmation_sha256: "c".repeat(64),
            }
        } else {
            KeeperBridgeClosingSubject::NoSqlAttempt {
                worker_confirmation_sha256: "c".repeat(64),
            }
        },
    };
    m.successor_confirmed = true;
    m.closing = Some(closing::ClosingMemory {
        observation: KeeperBridgeClosingObservation {
            report_sha256: keeper_bridge_closing_report_sha256(&report).unwrap(),
            report: report.clone(),
            normal_exit_observed: true,
            reason: None,
        },
    });
    let mut launch = t;
    launch.session_id = uuid::Uuid::new_v4().to_string();
    launch.launch_id = uuid::Uuid::new_v4().to_string();
    launch.prepared_at_ms += 30_000;
    launch.startup_deadline_at_ms += 30_000;
    let ticket = KeeperBridgeReentryTicket {
        launch,
        previous: report.binding(),
        previous_report_sha256: keeper_bridge_closing_report_sha256(&report).unwrap(),
    };
    (m, b, ticket, original)
}
fn child(b: &KeeperBinding, n: u32) -> SupervisorProcess {
    SupervisorProcess {
        process_id: b.worker.process_id + n,
        birth: n.to_string(),
        host_id: b.worker.host_id.clone(),
        session_id: b.worker.session_id,
    }
}
fn close_test_reentry(m: &mut Machine, sql: bool) -> KeeperBridgeReentryTicket {
    let c = m.reentry.current.as_ref().unwrap();
    let t = &c.ticket.launch;
    let s = m.slot.as_ref().unwrap();
    let mut report = m.reentry.retired[0].report.clone();
    report.closing_id = uuid::Uuid::new_v4().to_string();
    report.abort.request_id = uuid::Uuid::new_v4().to_string();
    report.abort.session_id = t.session_id.clone();
    report.abort.launch_id = t.launch_id.clone();
    report.abort.envelope_sha256 = t.envelope.sha256.clone();
    report.creation.session_id = t.session_id.clone();
    report.creation.launch_id = t.launch_id.clone();
    report.creation.ticket_sha256 = s.ticket_sha256.clone();
    report.creation.process = s.process.clone().unwrap();
    report.creation.expires_at_ms = t.startup_deadline_at_ms;
    report.subject = if sql {
        KeeperBridgeClosingSubject::BeforeSourceAborted {
            update_id: uuid::Uuid::new_v4().to_string(),
            owner_id: uuid::Uuid::new_v4().to_string(),
            owner_epoch: c.owner.owner_epoch + 1,
            updater_journal_schema: c.owner.journal_schema,
            abort_record_sha256: "d".repeat(64),
            root_record_sha256: "e".repeat(64),
            worker_confirmation_sha256: "f".repeat(64),
        }
    } else {
        KeeperBridgeClosingSubject::NoSqlAttempt {
            worker_confirmation_sha256: "f".repeat(64),
        }
    };
    let hash = keeper_bridge_closing_report_sha256(&report).unwrap();
    m.closing = Some(closing::ClosingMemory {
        observation: KeeperBridgeClosingObservation {
            report: report.clone(),
            report_sha256: hash.clone(),
            normal_exit_observed: true,
            reason: None,
        },
    });
    let mut launch = t.clone();
    launch.session_id = uuid::Uuid::new_v4().to_string();
    launch.launch_id = uuid::Uuid::new_v4().to_string();
    launch.prepared_at_ms += 30_000;
    launch.startup_deadline_at_ms += 30_000;
    KeeperBridgeReentryTicket {
        launch,
        previous: report.binding(),
        previous_report_sha256: hash,
    }
}
#[test]
fn reentry_records_current_owner_separately_from_parent_and_resets_old_ready_before_failed_create()
{
    let (mut m, b, t, original) = fixture(true);
    let calls = Cell::new(0);
    let s = m
        .start_reentry(&b, &t, (&original, 5, 25), t.launch.prepared_at_ms, || {
            calls.set(calls.get() + 1);
            Err(CreationFailure {
                reason: "Unknown OS creation".into(),
                may_have_created: true,
            })
        })
        .unwrap();
    assert_eq!(s.current_owner.owner_epoch, 7);
    assert_eq!(s.current_owner.journal_schema, 26);
    assert_ne!(s.current_owner.owner_id, original);
    assert!(s.current_owner.sql_closing.is_some());
    assert_eq!(s.launch.phase, KeeperLaunchPhase::Indeterminate);
    assert!(!m.successor_confirmed && m.closing.is_none());
    assert_eq!(m.reentry.retired.len(), 1);
    assert_eq!(m.reentry.retired[0].status.phase, KeeperLaunchPhase::Exited);
    let retry = m
        .start_reentry(
            &b,
            &t,
            (&original, 5, 25),
            t.launch.startup_deadline_at_ms + 1,
            || panic!("Repeated uncertain create"),
        )
        .unwrap();
    assert_eq!(retry, s);
    assert_eq!(
        m.observe_reentry(&s.launch.launch_id, &s.launch.ticket_sha256)
            .unwrap(),
        s
    );
    assert_eq!(calls.get(), 1);
    let mut changed = t.clone();
    changed.launch.token = "0".repeat(64);
    assert!(m
        .start_reentry(
            &b,
            &changed,
            (&original, 5, 25),
            t.launch.prepared_at_ms,
            || panic!("Changed create")
        )
        .is_err());
    changed.launch.launch_id = uuid::Uuid::new_v4().to_string();
    assert!(m
        .start_reentry(
            &b,
            &changed,
            (&original, 5, 25),
            t.launch.prepared_at_ms,
            || panic!("Second create after unknown")
        )
        .is_err());
}
#[test]
fn reentry_no_sql_preserves_last_genuine_sql_owner_through_multiple_retired_attempts() {
    let (mut m, b, t, original) = fixture(true);
    let first = m
        .start_reentry(&b, &t, (&original, 5, 25), t.launch.prepared_at_ms, || {
            Ok(child(&b, 200))
        })
        .unwrap();
    for i in 0..3 {
        let next = close_test_reentry(&mut m, false);
        let s = m
            .start_reentry(
                &b,
                &next,
                (&original, 5, 25),
                next.launch.prepared_at_ms,
                || Ok(child(&b, 201 + i)),
            )
            .unwrap();
        assert_eq!(s.current_owner, first.current_owner);
        let mut alias = next.clone();
        alias.launch.session_id = m.reentry.retired[0].report.creation.session_id.clone();
        alias.launch.launch_id = uuid::Uuid::new_v4().to_string();
        assert!(m
            .start_reentry(
                &b,
                &alias,
                (&original, 5, 25),
                alias.launch.prepared_at_ms,
                || panic!("Retired session reused")
            )
            .is_err());

        assert_eq!(
            m.observe_reentry(&first.launch.launch_id, &first.launch.ticket_sha256)
                .unwrap()
                .current_owner,
            first.current_owner
        );
        let saved = m
            .start_reentry(&b, &t, (&original, 5, 25), 0, || {
                panic!("Retired reentry created again")
            })
            .unwrap();
        assert_eq!(saved.launch.phase, KeeperLaunchPhase::Exited);
    }
    let next = close_test_reentry(&mut m, true);
    let s = m
        .start_reentry(
            &b,
            &next,
            (&original, 5, 25),
            next.launch.prepared_at_ms,
            || Ok(child(&b, 300)),
        )
        .unwrap();
    assert_eq!(s.current_owner.owner_epoch, 8);
    assert_eq!(s.current_owner.journal_schema, 26);
    assert_ne!(s.current_owner.owner_id, first.current_owner.owner_id);
}
#[test]
fn reentry_initial_no_sql_keeps_parent_owner_without_inventing_a_sql_receipt() {
    let (mut m, b, t, original) = fixture(false);
    let s = m
        .start_reentry(&b, &t, (&original, 5, 25), t.launch.prepared_at_ms, || {
            Ok(child(&b, 200))
        })
        .unwrap();
    assert_eq!(
        s.current_owner,
        KeeperBridgeCurrentOwner {
            owner_id: original,
            owner_epoch: 5,
            journal_schema: 25,
            sql_closing: None
        }
    );
}
#[test]
fn reentry_rejects_unknown_closure_changed_receipts_parent_and_expired_new_window_without_retiring_slot(
) {
    for fault in 0..12 {
        let (mut m, b, mut t, original) = fixture(true);
        let slot = m.slot.clone();
        match fault {
            0 => m.closing.as_mut().unwrap().observation.normal_exit_observed = false,
            1 => m.closing.as_mut().unwrap().observation.reason = Some("Unknown exit".into()),
            2 => t.previous_report_sha256 = "0".repeat(64),
            3 => t.previous.abort_request_id = uuid::Uuid::new_v4().to_string(),
            4 => {
                m.closing
                    .as_mut()
                    .unwrap()
                    .observation
                    .report
                    .creation
                    .process
                    .process_id += 1
            }
            5 => {
                m.closing
                    .as_mut()
                    .unwrap()
                    .observation
                    .report
                    .original_owner_epoch = 6
            }
            6 => m.slot_contract = Some(LaunchProtocol::Legacy(2)),
            7 => {
                t.launch.session_id = t.previous.session_id.clone();
            }
            9 => {
                if let KeeperBridgeClosingSubject::BeforeSourceAborted { owner_epoch, .. } =
                    &mut m.closing.as_mut().unwrap().observation.report.subject
                {
                    *owner_epoch = 6;
                }
            }
            10 => {
                if let KeeperBridgeClosingSubject::BeforeSourceAborted {
                    updater_journal_schema,
                    ..
                } = &mut m.closing.as_mut().unwrap().observation.report.subject
                {
                    *updater_journal_schema = 24;
                }
            }
            11 => {
                t.launch.session_id = m
                    .closing
                    .as_ref()
                    .unwrap()
                    .observation
                    .report
                    .abort
                    .request_id
                    .clone()
            }
            _ => {}
        }
        if [4, 5, 9, 10].contains(&fault) {
            let o = &mut m.closing.as_mut().unwrap().observation;
            o.report_sha256 = keeper_bridge_closing_report_sha256(&o.report).unwrap();
            t.previous_report_sha256 = o.report_sha256.clone();
        }
        let at = if fault == 8 {
            t.launch.startup_deadline_at_ms
        } else {
            t.launch.prepared_at_ms
        };
        assert!(
            m.start_reentry(&b, &t, (&original, 5, 25), at, || panic!(
                "Invalid closure created"
            ))
            .is_err(),
            "fault {fault}"
        );
        assert_eq!(m.slot, slot);
        assert!(m.reentry.retired.is_empty() && m.reentry.current.is_none());
    }
}
#[test]
fn reentry_wire_is_separate_strict_and_redacts_the_original_ticket_token() {
    let (_, b, t, _) = fixture(true);
    let raw = serde_json::to_string(&t).unwrap();
    assert!(!format!("{t:?}").contains(&t.launch.token));
    let mut changed = t.clone();
    changed.previous_report_sha256 = "0".repeat(64);
    assert_ne!(
        keeper_bridge_reentry_ticket_sha256(&t).unwrap(),
        keeper_bridge_reentry_ticket_sha256(&changed).unwrap()
    );
    assert_ne!(
        keeper_bridge_reentry_ticket_sha256(&t).unwrap(),
        bridge::ticket_sha(&t.launch).unwrap()
    );
    let q = KeeperBridgeReentryRequest {
        keeper_bridge_reentry_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b,
        command: KeeperBridgeReentryCommand::Start {
            ticket: Box::new(t),
        },
    };
    validate_request(&q).unwrap();
    let response = super::rejected(Some(&q), "Unavailable");
    assert_eq!(response.keeper_bridge_reentry_version, 2);
    assert_eq!(response.request_id.as_ref(), Some(&q.request_id));
    let mut bad = q.clone();
    bad.keeper_bridge_reentry_version = 1;
    assert!(validate_request(&bad).is_err());
    bad = q.clone();
    bad.request_id = "untrusted-correlation".into();
    assert!(validate_request(&bad).is_err());
    assert_eq!(super::rejected(Some(&bad), "Unavailable").request_id, None);
    let rawq = serde_json::to_string(&q).unwrap();
    assert!(serde_json::from_str::<KeeperBridgeLaunchRequest>(&rawq).is_err());
    for bad in [
        rawq.replacen('{', "{\"unexpected\":true,", 1),
        rawq.replacen(
            "\"keeperBridgeReentryVersion\":2",
            "\"keeperBridgeReentryVersion\":2,\"keeperBridgeReentryVersion\":2",
            1,
        ),
    ] {
        assert!(serde_json::from_str::<KeeperBridgeReentryRequest>(&bad).is_err());
    }
    assert!(
        serde_json::from_str::<KeeperBridgeReentryTicket>(&raw.replace(
            "\"previousReportSha256\"",
            "\"previousReportSha256Changed\""
        ))
        .is_err()
    );
}

pub(in crate::supervisor::keeper_launch) fn started_closing_v2_fixture(
) -> (Machine, KeeperBinding, String, SupervisorProcess) {
    let (mut m, b, t, original) = fixture(true);
    let child = child(&b, 777);
    m.start_reentry(&b, &t, (&original, 5, 25), t.launch.prepared_at_ms, || {
        Ok(child.clone())
    })
    .unwrap();
    (m, b, original, child)
}
