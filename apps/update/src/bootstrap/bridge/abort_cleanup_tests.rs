//! Synthetic wire/causal metadata only; no actual peer or cleanup grant.
use super::super::abort_cleanup::*;
use super::*;

pub(super) fn data() -> (
    Fixture,
    UpdaterBridgeBootstrap,
    KeeperCreationEvidence,
    UpdaterBridgeAbortBinding,
    UpdaterBridgeAbortCleanupChallenge,
    UpdaterBridgeAbortWorkerConfirmation,
) {
    let (f, e, envelope, _) = super::abort_tests::data();
    let creation = KeeperCreationEvidence {
        session_id: e.session_id.clone(),
        launch_id: e.launch_id.clone(),
        ticket_sha256: "a".repeat(64),
        envelope_sha256: envelope.clone(),
        process: SupervisorProcess {
            process_id: e.worker.process.process_id + 50001,
            birth: "123456".into(),
            host_id: e.worker.process.host_id.clone(),
            session_id: e.worker.process.session_id,
        },
        expires_at_ms: e.startup_deadline_at_ms,
        image: e.image.clone(),
        config: e.updater_config.clone(),
        excluded_job: e.excluded_job.clone(),
        predecessor: None,
    };
    let abort = UpdaterBridgeAbortBinding {
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id: e.session_id.clone(),
        launch_id: e.launch_id.clone(),
        envelope_sha256: envelope,
    };
    let c = UpdaterBridgeAbortCleanupChallenge {
        challenge_id: uuid::Uuid::new_v4().to_string(),
        abort: abort.clone(),
        updater: creation.process.clone(),
        subject: UpdaterBridgeAbortCleanupSubject::BeforeSource {
            update_id: uuid::Uuid::new_v4().to_string(),
            owner_id: uuid::Uuid::new_v4().to_string(),
            owner_epoch: e.keeper_owner_epoch
                + if e.original_journal_schema == e.updater_journal_schema {
                    1
                } else {
                    2
                },
            updater_journal_schema: e.updater_journal_schema,
            intent_sha256: "b".repeat(64),
        },
    };
    let w = UpdaterBridgeAbortWorkerConfirmation {
        challenge_sha256: updater_bridge_abort_cleanup_sha256(&c).unwrap(),
        observation_id: uuid::Uuid::new_v4().to_string(),
        observed_at_ms: e.prepared_at_ms + 5,
        lease: None,
    };
    (f, e, creation, abort, c, w)
}
fn reply(
    b: &UpdaterBridgeAbortBinding,
    result: UpdaterBridgeAbortResult,
) -> UpdaterBridgeAbortResponse {
    UpdaterBridgeAbortResponse {
        bridge_abort_version: 1,
        request_id: Some(b.request_id.clone()),
        result,
    }
}
#[test]
fn bridge_abort_cleanup_client_retains_one_prepare_and_confirmation_across_unknown_ack_without_regression(
) {
    let (_f, e, creation, b, c, w) = data();
    let mut s = CleanupClient::default();
    assert!(s.challenge().is_none());
    assert!(!s.confirmation_issued());
    assert!(s.observe().is_err());
    assert!(s
        .accept(
            &e,
            &creation,
            &b,
            reply(
                &b,
                UpdaterBridgeAbortResult::CleanupPrepared {
                    challenge: Box::new(c.clone())
                }
            )
        )
        .is_err());
    s.prepare().unwrap();
    assert!(s.prepare().is_err());
    s.observe().unwrap();
    s.accept(
        &e,
        &creation,
        &b,
        reply(
            &b,
            UpdaterBridgeAbortResult::CleanupPrepared {
                challenge: Box::new(c.clone()),
            },
        ),
    )
    .unwrap();
    assert!(s
        .accept(
            &e,
            &creation,
            &b,
            reply(
                &b,
                UpdaterBridgeAbortResult::WorkerConfirmed {
                    confirmation: Box::new(w.clone())
                }
            )
        )
        .is_err());
    s.confirm(&e, w.clone()).unwrap();
    assert_eq!(s.challenge(), Some(&c));
    assert!(s.confirmation_issued());
    assert!(s.confirm(&e, w.clone()).is_err());
    s.observe().unwrap();
    s.accept(
        &e,
        &creation,
        &b,
        reply(
            &b,
            UpdaterBridgeAbortResult::WorkerConfirmed {
                confirmation: Box::new(w.clone()),
            },
        ),
    )
    .unwrap();
    let known = s.observation().unwrap();
    assert!(s
        .accept(
            &e,
            &creation,
            &b,
            reply(
                &b,
                UpdaterBridgeAbortResult::CleanupPrepared {
                    challenge: Box::new(c)
                }
            )
        )
        .is_err());
    assert!(s
        .accept(
            &e,
            &creation,
            &b,
            reply(&b, UpdaterBridgeAbortResult::Pending { binding: b.clone() })
        )
        .is_err());
    assert!(s
        .accept(
            &e,
            &creation,
            &b,
            reply(
                &b,
                UpdaterBridgeAbortResult::Rejected {
                    message: "late RPC failure".into()
                }
            )
        )
        .is_err());
    assert_eq!(s.observation(), Some(known));
}
#[test]
fn bridge_abort_cleanup_rejects_foreign_process_binding_owner_schema_receipt_and_unsolicited_confirmation(
) {
    let (_f, e, creation, b, c, w) = data();
    validate_bridge_abort_cleanup_challenge(&e, &creation, &b, &c).unwrap();
    for fault in 0..7 {
        let mut bad = c.clone();
        match fault {
            0 => bad.challenge_id = b.request_id.clone(),
            1 => bad.abort.envelope_sha256 = "0".repeat(64),
            2 => bad.updater.process_id += 1,
            _ => {
                if let UpdaterBridgeAbortCleanupSubject::BeforeSource {
                    update_id,
                    owner_id,
                    owner_epoch,
                    updater_journal_schema,
                    ..
                } = &mut bad.subject
                {
                    match fault {
                        3 => *update_id = e.keeper.update_id.clone(),
                        4 => *owner_id = e.keeper_owner_id.clone(),
                        5 => *owner_epoch += 1,
                        _ => *updater_journal_schema += 1,
                    }
                }
            }
        }
        assert!(validate_bridge_abort_cleanup_challenge(&e, &creation, &b, &bad).is_err());
    }
    for fault in 0..3 {
        let mut bad = w.clone();
        match fault {
            0 => bad.challenge_sha256 = "0".repeat(64),
            1 => bad.observation_id = "bad".into(),
            _ => bad.observed_at_ms = MAX + 1,
        }
        assert!(validate_bridge_abort_worker_confirmation(&e, &c, &bad).is_err());
    }
}
#[test]
fn bridge_abort_cleanup_release_is_only_the_matching_source_pending_cas_and_no_sql_cannot_invent_owner_or_lease(
) {
    let (_f, e, creation, b, c, mut w) = data();
    let UpdaterBridgeAbortCleanupSubject::BeforeSource {
        update_id,
        owner_id,
        owner_epoch,
        ..
    } = &c.subject
    else {
        unreachable!()
    };
    let before = WorkerUpdateLease {
        spec: WorkerUpdateSpec {
            update_id: update_id.clone(),
            instance_id: e.worker.context.instance_id.clone(),
            journal_incarnation: e.worker.context.journal_incarnation.clone(),
            worker_generation: e.worker.generation.clone(),
            updater_owner_id: owner_id.clone(),
            updater_epoch: *owner_epoch,
            source_directory: "synthetic-own-source".into(),
            baseline_manifest_sha256: e.request.expected.baseline_manifest_sha256.clone(),
            target_manifest_sha256: e.request.source.manifest_sha256.clone(),
            projects: vec!["source".into()],
        },
        revision: 0,
        phase: WorkerUpdatePhase::SourcePending,
        accepted_at_ms: e.prepared_at_ms + 1,
        updated_at_ms: e.prepared_at_ms + 1,
        reason: "accepted".into(),
    };
    let q = WorkerUpdateCommand {
        command_id: format!("abort-release-{}", update_id),
        expected_revision: 0,
        action: WorkerUpdateAction::Release,
        source_manifest_sha256: None,
        reason: BRIDGE_ABORT_RELEASE_REASON.into(),
    };
    let after = WorkerUpdateLease {
        phase: WorkerUpdatePhase::Released,
        revision: 1,
        updated_at_ms: e.prepared_at_ms + 3,
        reason: q.reason.clone(),
        ..before.clone()
    };
    w.lease = Some(UpdaterBridgeAbortLeaseRelease {
        before,
        command: q,
        released_revision: 1,
        released_at_ms: after.updated_at_ms,
        released_reason: after.reason.clone(),
        receipt_sha256: updater_bridge_abort_cleanup_sha256(&after).unwrap(),
    });
    validate_bridge_abort_worker_confirmation(&e, &c, &w).unwrap();
    for fault in 0..7 {
        let mut bad = w.clone();
        let r = bad.lease.as_mut().unwrap();
        match fault {
            0 => r.before.spec.updater_epoch += 1,
            1 => r.before.phase = WorkerUpdatePhase::SourceHeld,
            2 => r.command.action = WorkerUpdateAction::AcquireSource,
            3 => r.command.source_manifest_sha256 = Some("a".repeat(64)),
            4 => r.receipt_sha256 = "0".repeat(64),
            5 => r.released_revision += 1,
            _ => r.before.spec.journal_incarnation = uuid::Uuid::new_v4().to_string(),
        }
        assert!(validate_bridge_abort_worker_confirmation(&e, &c, &bad).is_err());
    }
    let mut no_sql = c.clone();
    no_sql.subject = UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {};
    validate_bridge_abort_cleanup_challenge(&e, &creation, &b, &no_sql).unwrap();
    assert_eq!(
        serde_json::to_value(&no_sql.subject).unwrap(),
        serde_json::json!({"kind":"no_sql_attempt"})
    );
    w.challenge_sha256 = updater_bridge_abort_cleanup_sha256(&no_sql).unwrap();
    assert!(validate_bridge_abort_worker_confirmation(&e, &no_sql, &w).is_err());
    w.lease = None;
    validate_bridge_abort_worker_confirmation(&e, &no_sql, &w).unwrap();
    let q = UpdaterBridgeAbortRequest {
        bridge_abort_version: 1,
        binding: b,
        token: "e".repeat(64),
        command: UpdaterBridgeAbortCommand::ConfirmWorker {
            confirmation: Box::new(w),
        },
    };
    let mut v = serde_json::to_value(&q).unwrap();
    v["command"]["confirmation"]["cleanupVerified"] = serde_json::Value::Bool(true);
    assert!(serde_json::from_value::<UpdaterBridgeAbortRequest>(v).is_err());
}
