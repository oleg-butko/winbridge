//! Synthetic slot/SQL receipts only. No native peer/SQL/retirement permission.
use super::*;
fn initial() -> (
    Machine,
    KeeperBinding,
    KeeperBridgeLaunchTicket,
    KeeperBridgeClosingReport,
    Context,
) {
    let (m, b, t, old) = super::super::closing::tests::fixture();
    let ctx = m
        .closing_v2_context(
            &b,
            Some(&t),
            &old.creation.process,
            (&old.original_owner_id, 5, 25),
            &uuid::Uuid::new_v4().to_string(),
        )
        .unwrap();
    (m, b, t, old, ctx)
}
fn report(ctx: &Context, phase: KeeperBridgeOpeningPhaseV2) -> KeeperBridgeClosingV2Report {
    let mut current = ctx.before.clone();
    match phase {
        KeeperBridgeOpeningPhaseV2::Unchanged => {}
        KeeperBridgeOpeningPhaseV2::Migrated => {
            current.owner_id = uuid::Uuid::new_v4().to_string();
            current.owner_epoch += 1;
            current.journal_schema = 26;
        }
        KeeperBridgeOpeningPhaseV2::Claimed => {
            current.owner_id = uuid::Uuid::new_v4().to_string();
            current.owner_epoch += if current.journal_schema == 26 { 1 } else { 2 };
            current.journal_schema = 26;
        }
    }
    KeeperBridgeClosingV2Report {
        closing_id: uuid::Uuid::new_v4().to_string(),
        creation: ctx.creation.clone(),
        origin: ctx.origin.clone(),
        original_owner: ctx.original.clone(),
        updater_journal_schema: 26,
        abort: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: ctx.creation.session_id.clone(),
            launch_id: ctx.creation.launch_id.clone(),
            envelope_sha256: ctx.creation.envelope_sha256.clone(),
        },
        token_sha256: ctx.token_sha256.clone(),
        subject: KeeperBridgeClosingV2Subject::OpenedWithoutAdmission {
            opening: KeeperBridgeOpeningReceiptV2 {
                installation_id: uuid::Uuid::new_v4().to_string(),
                scope_sha256: "a".repeat(64),
                before: ctx.before.clone(),
                current,
                phase,
                before_history_sha256: "b".repeat(64),
                current_history_sha256: "b".repeat(64),
            },
            worker_confirmation_sha256: "c".repeat(64),
        },
    }
}
#[test]
fn closing_v2_accepts_unchanged_migration6_claim7_and_reentry_claim8_without_parent_rewrite() {
    for phase in [
        KeeperBridgeOpeningPhaseV2::Unchanged,
        KeeperBridgeOpeningPhaseV2::Migrated,
        KeeperBridgeOpeningPhaseV2::Claimed,
    ] {
        let (mut m, _, _, _, ctx) = initial();
        let r = report(&ctx, phase);
        let o = m.record_closing_v2(&r, &ctx).unwrap();
        assert_eq!(o.report.original_owner.owner_epoch, 5);
        assert!(!o.normal_exit_observed);
    }
    let (mut m, b, original, child) = super::super::reentry::tests::started_closing_v2_fixture();
    let ctx = m
        .closing_v2_context(
            &b,
            None,
            &child,
            (&original, 5, 25),
            &uuid::Uuid::new_v4().to_string(),
        )
        .unwrap();
    assert_eq!(ctx.before.owner_epoch, 7);
    assert_eq!(ctx.original.owner_epoch, 5);
    let r = report(&ctx, KeeperBridgeOpeningPhaseV2::Claimed);
    let KeeperBridgeClosingV2Subject::OpenedWithoutAdmission { opening, .. } = &r.subject else {
        panic!()
    };
    assert_eq!(opening.current.owner_epoch, 8);
    m.record_closing_v2(&r, &ctx).unwrap();
    // A report alone never changes the original keeper's current-owner ledger.
    let again = m
        .closing_v2_context(
            &b,
            None,
            &child,
            (&original, 5, 25),
            &uuid::Uuid::new_v4().to_string(),
        )
        .unwrap();
    assert_eq!(again.before.owner_epoch, 7);
    assert!(matches!(
        r.origin,
        KeeperBridgeClosingOriginV2::Reentry { .. }
    ));
}
#[test]
fn closing_v2_lost_ack_keeps_same_report_and_requires_original_normal_exit() {
    let (mut m, _, _, _, ctx) = initial();
    let r = report(&ctx, KeeperBridgeOpeningPhaseV2::Migrated);
    assert!(m
        .observe_closing_v2(&r.binding(), None, &ctx)
        .unwrap()
        .is_none());
    let o = m.record_closing_v2(&r, &ctx).unwrap();
    assert!(!o.normal_exit_observed);
    assert_eq!(m.record_closing_v2(&r, &ctx).unwrap(), o);
    let mut changed = r.clone();
    changed.closing_id = uuid::Uuid::new_v4().to_string();
    assert!(m.record_closing_v2(&changed, &ctx).is_err());
    m.observe_closing_exit(Some(0));
    assert!(
        m.observe_closing_v2(&r.binding(), Some(&o.report_sha256), &ctx)
            .unwrap()
            .unwrap()
            .normal_exit_observed
    );
    assert!(m
        .observe_closing_v2(&r.binding(), Some(&"0".repeat(64)), &ctx)
        .is_err());
    let (mut bad, _, _, _, ctx) = initial();
    let r = report(&ctx, KeeperBridgeOpeningPhaseV2::Claimed);
    bad.record_closing_v2(&r, &ctx).unwrap();
    bad.observe_closing_exit(Some(9));
    let o = bad
        .observe_closing_v2(&r.binding(), None, &ctx)
        .unwrap()
        .unwrap();
    assert!(!o.normal_exit_observed);
    assert!(o.reason.is_some());
}
#[test]
fn closing_v2_refuses_foreign_creator_current_owner_phase_scope_and_receipts() {
    for fault in 0..18 {
        let (mut m, _, _, _, ctx) = initial();
        let mut r = report(&ctx, KeeperBridgeOpeningPhaseV2::Migrated);
        match fault {
            0 => r.creation.process.birth = "999".into(),
            1 => r.creation.envelope_sha256 = "0".repeat(64),
            2 => r.original_owner.owner_epoch = 6,
            3 => r.token_sha256 = "0".repeat(64),
            4 => r.abort.launch_id = uuid::Uuid::new_v4().to_string(),
            5 => r.closing_id = r.abort.request_id.clone(),
            6 => {
                r.origin = KeeperBridgeClosingOriginV2::Reentry {
                    creation_sha256: "e".repeat(64),
                    previous: r.binding(),
                    previous_report_sha256: "e".repeat(64),
                }
            }
            7 => r.updater_journal_schema = 25,
            _ => {
                let KeeperBridgeClosingV2Subject::OpenedWithoutAdmission {
                    opening,
                    worker_confirmation_sha256,
                } = &mut r.subject
                else {
                    panic!()
                };
                match fault {
                    8 => opening.before.owner_epoch += 1,
                    9 => opening.current.owner_epoch += 1,
                    10 => opening.current.owner_id = opening.before.owner_id.clone(),
                    11 => opening.current.journal_schema = 25,
                    12 => opening.phase = KeeperBridgeOpeningPhaseV2::Unchanged,
                    13 => opening.installation_id = "bad".into(),
                    14 => opening.scope_sha256 = "bad".into(),
                    15 => opening.before_history_sha256 = "bad".into(),
                    16 => opening.current_history_sha256 = "bad".into(),
                    _ => *worker_confirmation_sha256 = "bad".into(),
                }
            }
        }
        assert!(m.record_closing_v2(&r, &ctx).is_err(), "fault {fault}");
        assert!(m.closing_v2.is_none());
    }
}
#[test]
fn closing_v2_wire_is_separate_strict_and_mixed_versions_cannot_replace_a_report() {
    let (mut m, b, t, old, ctx) = initial();
    let r = report(&ctx, KeeperBridgeOpeningPhaseV2::Claimed);
    let q = KeeperBridgeClosingV2Request {
        keeper_bridge_closing_v2_version: 2,
        request_id: uuid::Uuid::new_v4().to_string(),
        binding: b.clone(),
        command: KeeperBridgeClosingV2Command::Report {
            report: Box::new(r.clone()),
        },
    };
    validate_request(&q).unwrap();
    let refusal = rejected(Some(&q), "Synthetic refusal");
    assert_eq!(refusal.keeper_bridge_closing_v2_version, 2);
    assert_eq!(refusal.request_id, Some(q.request_id.clone()));

    let raw = serde_json::to_string(&q).unwrap();
    assert!(serde_json::from_str::<KeeperBridgeClosingRequest>(&raw).is_err());
    let duplicate = raw.replacen(
        "\"keeperBridgeClosingV2Version\":2",
        "\"keeperBridgeClosingV2Version\":2,\"keeperBridgeClosingV2Version\":1",
        1,
    );
    assert!(serde_json::from_str::<KeeperBridgeClosingV2Request>(&duplicate).is_err());
    let mut bad = q.clone();
    bad.keeper_bridge_closing_v2_version = 1;
    assert!(validate_request(&bad).is_err());
    m.record_closing_v2(&r, &ctx).unwrap();
    assert!(super::super::closing::tests::record(&mut m, &b, &t, &old).is_err());
    let (mut m, b, t, old, ctx) = initial();
    super::super::closing::tests::record(&mut m, &b, &t, &old).unwrap();
    assert!(m
        .record_closing_v2(&report(&ctx, KeeperBridgeOpeningPhaseV2::Claimed), &ctx)
        .is_err());
}

#[test]
fn pre_sql_v2_report_preserves_the_actual_closed_owner7_and_original_child_slot() {
    let (mut m, b, original, child) = super::super::reentry::tests::started_closing_v2_fixture();
    let token = uuid::Uuid::new_v4().to_string();
    let ctx = m
        .closing_v2_context(&b, None, &child, (&original, 5, 25), &token)
        .unwrap();
    let before = ctx.before.clone();
    let slot = m.slot.clone();
    assert_eq!(before.owner_epoch, 7);
    assert_eq!(ctx.original.owner_epoch, 5);
    let mut r = report(&ctx, KeeperBridgeOpeningPhaseV2::Unchanged);
    r.subject = KeeperBridgeClosingV2Subject::NoOwnerWrite {
        sql_attempted: false,
        worker_confirmation_sha256: "a".repeat(64),
    };
    let first = m.record_closing_v2(&r, &ctx).unwrap();
    assert!(!first.normal_exit_observed);
    let after = m
        .closing_v2_context(&b, None, &child, (&original, 5, 25), &token)
        .unwrap();
    assert_eq!(after.before, before);
    assert_eq!(after.origin, ctx.origin);
    assert_eq!(after.previous_update_id, ctx.previous_update_id);
    assert_eq!(m.slot, slot);
    assert_eq!(m.record_closing_v2(&r, &ctx).unwrap(), first);
    assert!(m.closing.is_none());
}

#[test]
fn closing_v2_no_owner_write_keeps_lineage_and_old_closed_root_cannot_become_new_abort() {
    for sql_attempted in [false, true] {
        let (mut m, _, _, _, ctx) = initial();
        let mut r = report(&ctx, KeeperBridgeOpeningPhaseV2::Unchanged);
        r.subject = KeeperBridgeClosingV2Subject::NoOwnerWrite {
            sql_attempted,
            worker_confirmation_sha256: "a".repeat(64),
        };
        m.record_closing_v2(&r, &ctx).unwrap();
        assert_eq!(ctx.before, ctx.original);
    }
    let (mut m, b, original, child) = super::super::reentry::tests::started_closing_v2_fixture();
    let ctx = m
        .closing_v2_context(
            &b,
            None,
            &child,
            (&original, 5, 25),
            &uuid::Uuid::new_v4().to_string(),
        )
        .unwrap();
    let mut r = report(&ctx, KeeperBridgeOpeningPhaseV2::Claimed);
    let KeeperBridgeClosingV2Subject::OpenedWithoutAdmission { opening, .. } = &r.subject else {
        panic!()
    };
    let owner = opening.current.clone();
    r.subject = KeeperBridgeClosingV2Subject::BeforeSourceAborted {
        update_id: ctx.previous_update_id.clone().unwrap(),
        owner,
        abort_record_sha256: "a".repeat(64),
        root_record_sha256: "b".repeat(64),
        worker_confirmation_sha256: "c".repeat(64),
    };
    assert!(m.record_closing_v2(&r, &ctx).is_err());
    let KeeperBridgeClosingV2Subject::BeforeSourceAborted { update_id, .. } = &mut r.subject else {
        panic!()
    };
    *update_id = uuid::Uuid::new_v4().to_string();
    m.record_closing_v2(&r, &ctx).unwrap();
}
