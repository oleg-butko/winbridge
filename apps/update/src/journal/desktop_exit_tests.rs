//! Real SQLite transactions with synthetic graph/GUI metadata. These cases do
//! not prove execution, a GUI save, or an OS exit and never mint a physical guard.
use super::*;
#[test]
fn headless_snapshot_requires_original_supervisor_owner_and_no_desktop_history() {
    let mut f = Fixture::new();
    let root = f.j.get(&f.s.spec.update_id).unwrap();
    assert_eq!(f.j.headless_desktop_snapshot(&f.a, &f.s).unwrap(), root);
    let mut foreign = f.s.clone();
    foreign.revision += 1;
    assert!(f.j.headless_desktop_snapshot(&f.a, &foreign).is_err());
    let other = Fixture::new();
    assert!(f.j.headless_desktop_snapshot(&other.a, &f.s).is_err());
    let permit = f.admit();
    let prepared = f.current();
    assert!(f.j.headless_desktop_snapshot(&f.a, &f.s).is_err());
    assert_eq!(f.current(), prepared);
    f.j.cancel_desktop_before_exit(&f.a, &f.s, &permit, "No command issued".into())
        .unwrap();
    let cancelled = f.current();
    assert!(f.j.headless_desktop_snapshot(&f.a, &f.s).is_err());
    assert_eq!(f.current(), cancelled);
    assert_eq!(f.j.get(&f.s.spec.update_id).unwrap(), root);
}
#[test]
fn desktop_shutdown_scope_rejects_different_worker_owner_runtime_or_earlier_edge() {
    let mut fixture = Fixture::new();
    let desktop = fixture.admit().intent.binding;
    // Synthetic metadata only; this test cannot construct physical exit custody.
    let mut shutdown = crate::shutdown::tests::fixture().0.binding;
    shutdown.update_id = desktop.update_id.clone();
    shutdown.launch_id = desktop.launch_id.clone();
    shutdown.owner_id = desktop.owner_id.clone();
    shutdown.owner_epoch = desktop.owner_epoch;
    shutdown.worker = desktop.worker.clone();
    shutdown.loaded_worker.runtime_identity = desktop.desktop.runtime_identity.clone();
    shutdown.parent_revision = desktop.root_revision + 2;
    shutdown.admitted_at_ms = desktop.admitted_at_ms + 1;
    desktop.require_shutdown_scope(&shutdown).unwrap();
    for fault in 0..9 {
        let mut bad = shutdown.clone();
        match fault {
            0 => bad.update_id = Uuid::new_v4().to_string(),
            1 => bad.launch_id = Uuid::new_v4().to_string(),
            2 => bad.owner_id = Uuid::new_v4().to_string(),
            3 => bad.owner_epoch += 1,
            4 => bad.worker.process.birth.push('0'),
            5 => bad.worker.config_sha256 = "f".repeat(64),
            6 => bad.loaded_worker.runtime_identity.push('x'),
            7 => bad.parent_revision = desktop.root_revision,
            _ => bad.admitted_at_ms = desktop.admitted_at_ms - 1,
        }
        assert!(
            desktop.require_shutdown_scope(&bad).is_err(),
            "fault {fault}"
        );
    }
}
struct Fixture {
    j: UpdateJournal,
    a: UpdateAuthority,
    s: SupervisorRecord,
    desktop: DesktopSessionBinding,
    _root: tempfile::TempDir,
}
impl Fixture {
    fn new() -> Self {
        let (mut j, a, s, root) = super::super::runtime_baseline::tests::shared_fixture();
        let intent = j.admit_runtime_baseline(&a, &s).unwrap().intent.unwrap();
        let expected = j.get(&s.spec.update_id).unwrap().request.expected;
        let baseline = super::super::runtime_baseline::tests::fixture_receipt(
            &root.path().join("runtime").canonicalize().unwrap(),
            &expected,
            &intent,
        );
        j.complete_runtime_baseline(&a, &s, &baseline).unwrap();
        for (driver, event) in [
            (Driver::Lifecycle, UpdateEvent::BeginPreparation),
            (Driver::Source, UpdateEvent::BeginSourceApply),
            (Driver::Source, UpdateEvent::SourceVerified),
            (Driver::Candidate, UpdateEvent::BuildSucceeded),
            (Driver::Health, UpdateEvent::CandidateAccepted),
        ] {
            let current = j.get(&s.spec.update_id).unwrap();
            j.advance_with_driver(
                &a,
                &s.spec.update_id,
                &UpdateCommand {
                    idempotency_key: format!("fixture-step-{}", current.revision),
                    expected_revision: current.revision,
                    event,
                    reason: "Synthetic graph only, no executable health proof".into(),
                },
                driver,
                |_, _| Ok(()),
            )
            .unwrap();
        }
        let desktop = DesktopSessionBinding {
            session_id: Uuid::new_v4().to_string(),
            process: baseline.loaded_worker.process.clone(),
            descriptor: baseline.installed.manifest.artifacts[2].descriptor.clone(),
            runtime_directory: baseline.installed.runtime_directory,
            runtime_identity: baseline.installed.runtime_identity,
        };
        Self {
            j,
            a,
            s,
            desktop,
            _root: root,
        }
    }
    fn admit(&mut self) -> DesktopExitPermit {
        self.admit_with_window(ExitWindow::Extended)
    }
    fn admit_with_window(&mut self, window: ExitWindow) -> DesktopExitPermit {
        let DesktopExitAdmission::Fresh(p) = self
            .j
            .admit_desktop_exit_with_window(
                &self.a,
                &self.s,
                Uuid::new_v4().to_string(),
                self.desktop.clone(),
                "Сохранить интерфейс для обновления".into(),
                window,
            )
            .unwrap()
        else {
            panic!("Fresh fixture missing")
        };
        *p
    }
    fn saved(p: &DesktopExitPermit) -> DesktopSavedReceipt {
        DesktopSavedReceipt {
            schema_version: 1,
            request_id: p.intent.request_id.clone(),
            intent_sha256: p.intent.intent_sha256.clone(),
            desktop: p.intent.binding.desktop.clone(),
            state_file: winbridge_protocol::RuntimeImageEvidence {
                path: Path::new(&p.intent.binding.desktop.runtime_directory)
                    .join(winbridge_core::desktop_state::DESKTOP_STATE_FILE)
                    .to_str()
                    .unwrap()
                    .into(),
                bytes: 100,
                sha256: "a".repeat(64),
                file_identity: "state-file-fixture".into(),
                query_supported: false,
            },
            saved_at_ms: now_ms().unwrap(),
        }
    }
    fn current(&self) -> DesktopExitRecord {
        read(&self.j.connection, &self.s.spec.update_id)
            .unwrap()
            .unwrap()
    }
    fn abort_spec(&self) -> crate::abort::AbortSpec {
        let root = record(&self.j.connection, &self.s.spec.update_id).unwrap();
        let (source_digest, build_digest, candidate_digest) =
            self.j.abort_evidence(&root.update_id).unwrap();
        crate::abort::AbortSpec {
            update_id: root.update_id,
            owner_id: self.a.owner_id().into(),
            owner_epoch: self.a.epoch(),
            original_phase: root.phase,
            runtime_directory: self.desktop.runtime_directory.clone(),
            runtime_identity: self.desktop.runtime_identity.clone(),
            source_digest,
            build_digest,
            candidate_digest,
            accepted_at_ms: now_ms().unwrap(),
        }
    }
}
#[test]
fn outbox_keeps_root_revision_blocks_unrelated_transition_and_cancel_never_authorizes_drain() {
    let mut f = Fixture::new();
    let before = f.j.get(&f.s.spec.update_id).unwrap();
    let p = f.admit();
    assert_eq!(f.j.get(&f.s.spec.update_id).unwrap(), before);
    let command = UpdateCommand {
        idempotency_key: "drain".into(),
        expected_revision: before.revision,
        event: UpdateEvent::BeginDrain,
        reason: "No GUI dispatch while pending".into(),
    };
    assert_eq!(
        f.j.advance_with_driver(
            &f.a,
            &f.s.spec.update_id,
            &command,
            Driver::Drain,
            |_, _| Ok(())
        )
        .unwrap_err()
        .code,
        JournalErrorCode::InstallationBusy
    );
    f.j.cancel_desktop_before_exit(&f.a, &f.s, &p, "Отмена до выдачи команды".into())
        .unwrap();
    assert!(before_root(
        &f.j.connection,
        &f.s.spec.update_id,
        UpdateEvent::BeginDrain
    )
    .is_err());
    assert!(before_root(
        &f.j.connection,
        &f.s.spec.update_id,
        UpdateEvent::BeginAbort
    )
    .is_ok());
}
#[test]
fn preparation_accepts_legacy_deadlines_but_rejects_an_unbounded_window() {
    let mut f = Fixture::new();
    let p = f.admit();
    let mut binding = p.intent.binding.clone();
    assert_eq!(
        binding.deadline_at_ms - binding.admitted_at_ms,
        winbridge_protocol::update::DESKTOP_PREPARATION_WINDOW_MS
    );
    for (window, allowed) in [
        (30_000, true),
        (60_000, true),
        (120_000, true),
        (300_000, true),
        (600_000, true),
        (600_001, false),
    ] {
        binding.deadline_at_ms = binding.admitted_at_ms + window;
        assert_eq!(
            DesktopExitIntent::new(
                p.intent.request_id.clone(),
                binding.clone(),
                p.intent.reason.clone(),
            )
            .is_ok(),
            allowed
        );
    }
}

#[test]
fn duplicate_admission_and_lost_save_ack_return_observations_not_new_dispatch_permits() {
    let mut f = Fixture::new();
    let p = f.admit();
    assert!(matches!(
        f.j.admit_desktop_exit(
            &f.a,
            &f.s,
            p.intent.request_id.clone(),
            f.desktop.clone(),
            p.intent.reason.clone(),
        )
        .unwrap(),
        DesktopExitAdmission::Observed(_)
    ));
    let first = f.j.issue_desktop_save(&f.a, &f.s, &p).unwrap();
    assert!(matches!(first, DesktopSaveIssue::Fresh(_)));
    let issued = f.current();
    assert!(matches!(
        f.j.issue_desktop_save(&f.a, &f.s, &p).unwrap(),
        DesktopSaveIssue::Observed(_)
    ));
    assert_eq!(f.current(), issued);
    f.j.mark_desktop_exit_uncertain(&f.a, &f.s, &p, "Save ACK lost".into())
        .unwrap();
    assert!(matches!(
        f.j.issue_desktop_save(&f.a, &f.s, &p).unwrap(),
        DesktopSaveIssue::Observed(_)
    ));
    assert!(f
        .j
        .cancel_desktop_before_exit(&f.a, &f.s, &p, "Unknown save is not cancelled".into())
        .is_err());
}
#[test]
fn saved_receipt_does_not_imply_exit_and_exit_issue_is_single_use() {
    let mut f = Fixture::new();
    let p = f.admit();
    f.j.issue_desktop_save(&f.a, &f.s, &p).unwrap();
    let receipt = Fixture::saved(&p);
    f.j.acknowledge_desktop_saved(&f.a, &f.s, &p, receipt.clone())
        .unwrap();
    let saved = f.current();
    assert!(matches!(saved.delivery, DesktopExitDelivery::Saved { .. }));
    f.j.acknowledge_desktop_saved(&f.a, &f.s, &p, receipt)
        .unwrap();
    assert_eq!(f.current(), saved);
    assert!(matches!(
        f.j.issue_desktop_exit(&f.a, &f.s, &p).unwrap(),
        DesktopExitIssue::Fresh(_)
    ));
    let issued = f.current();
    assert!(matches!(
        f.j.issue_desktop_exit(&f.a, &f.s, &p).unwrap(),
        DesktopExitIssue::Observed(_)
    ));
    assert_eq!(f.current(), issued);
    assert!(f
        .j
        .cancel_desktop_before_exit(&f.a, &f.s, &p, "Exit ACK unknown".into())
        .is_err());
    f.j.mark_desktop_exit_uncertain(
        &f.a,
        &f.s,
        &p,
        "Exit ACK lost; observe SAME original process".into(),
    )
    .unwrap();
    assert!(matches!(
        f.j.issue_desktop_exit(&f.a, &f.s, &p).unwrap(),
        DesktopExitIssue::Observed(_)
    ));
    let scope = f.j.info().unwrap().scope_sha256;
    let id = &f.s.spec.update_id;
    let timing = UpdateJournal::inspect_desktop_timing(&f.j.directory, &scope, id).unwrap();
    let history = timing["desktop"]["events"].as_array().unwrap();
    let states: Vec<_> = history
        .iter()
        .map(|event| event["state"].as_str().unwrap())
        .collect();
    assert_eq!(
        states,
        [
            "prepared",
            "save_issued",
            "saved",
            "exit_issued",
            "exit_uncertain"
        ]
    );
    assert_eq!(timing["rootPhase"], "candidate_verified");
    assert_eq!(timing["desktop"]["requestId"], p.intent().request_id);
    assert!(history[2]["savedAtMs"].is_number());
    assert!(history[3]["remainingMs"].as_i64().unwrap() > 0);
    assert!(history
        .iter()
        .all(|event| event["processExitObservedAtMs"].is_null()));
    assert!(UpdateJournal::inspect_desktop_timing(&f.j.directory, "different-scope", id).is_err());
}
#[test]
fn ignored_history_insert_rolls_back_save_issue_and_never_returns_a_permit() {
    let mut f = Fixture::new();
    let p = f.admit();
    f.j.connection.execute_batch("CREATE TRIGGER fixture_ignore_desktop_history BEFORE INSERT ON desktop_exit_history WHEN NEW.revision=1 BEGIN SELECT RAISE(IGNORE);END;").unwrap();
    assert!(f.j.issue_desktop_save(&f.a, &f.s, &p).is_err());
    assert_eq!(f.current().revision, 0);
    assert_eq!(
        f.j.connection
            .query_row("SELECT count(*) FROM desktop_exit_history", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
}
#[test]
fn original_monotonic_deadline_cannot_be_recreated_from_saved_rows() {
    let mut f = Fixture::new();
    let mut p = f.admit();
    p.deadline = Instant::now();
    assert!(f.j.issue_desktop_save(&f.a, &f.s, &p).is_err());
    assert_eq!(f.current().revision, 0);
    assert!(matches!(
        f.j.admit_desktop_exit(
            &f.a,
            &f.s,
            p.intent.request_id.clone(),
            f.desktop.clone(),
            p.intent.reason.clone(),
        )
        .unwrap(),
        DesktopExitAdmission::Observed(_)
    ));
}
#[test]
fn receipt_mutations_are_refused_without_changing_original_delivery() {
    let mut f = Fixture::new();
    let p = f.admit();
    f.j.issue_desktop_save(&f.a, &f.s, &p).unwrap();
    let before = f.current();
    for fault in 0..6 {
        let mut receipt = Fixture::saved(&p);
        match fault {
            0 => receipt.request_id = Uuid::new_v4().to_string(),
            1 => receipt.desktop.process.birth.push('0'),
            2 => receipt.state_file.bytes = 0,
            3 => receipt.state_file.path.push_str("/other"),
            4 => receipt.intent_sha256 = "0".repeat(64),
            _ => receipt.saved_at_ms = p.intent.binding.deadline_at_ms,
        }
        assert!(f
            .j
            .acknowledge_desktop_saved(&f.a, &f.s, &p, receipt)
            .is_err());
        assert_eq!(f.current(), before);
    }
}

#[test]
fn saved_timestamp_must_follow_original_issue_even_after_uncertain_ack() {
    let mut f = Fixture::new();
    let p = f.admit();
    let at = p.intent.binding.admitted_at_ms;
    let issued = DesktopExitRecord::prepared(p.intent.clone())
        .unwrap()
        .issue_save(at + 2)
        .unwrap();
    let uncertain = issued.uncertain(at + 4, "ACK not received".into()).unwrap();
    let mut receipt = Fixture::saved(&p);
    receipt.saved_at_ms = at + 1;
    assert!(issued.saved(at + 5, receipt.clone()).is_err());
    assert!(uncertain.saved(at + 5, receipt.clone()).is_err());
    // Saving before the uncertainty was recorded is legitimate, as long as
    // it followed this same original issue. Do not use uncertainty as issue time.
    receipt.saved_at_ms = at + 3;
    issued.saved(at + 5, receipt.clone()).unwrap();
    uncertain.saved(at + 5, receipt.clone()).unwrap();
    let mut forged = uncertain.clone();
    if let DesktopExitDelivery::SaveUncertain { issued_at_ms, .. } = &mut forged.delivery {
        *issued_at_ms = at + 1;
    }
    assert!(valid_step(&issued, &forged).is_err());
}

#[test]
fn original_abort_before_exit_issue_fences_the_live_permit_without_rewriting_save_outcome() {
    for stage in 0..4 {
        let mut f = Fixture::new();
        let p = f.admit();
        if stage >= 1 {
            f.j.issue_desktop_save(&f.a, &f.s, &p).unwrap();
        }
        if stage >= 2 {
            f.j.mark_desktop_exit_uncertain(&f.a, &f.s, &p, "Save ACK unknown".into())
                .unwrap();
        }
        if stage == 3 {
            f.j.acknowledge_desktop_saved(&f.a, &f.s, &p, Fixture::saved(&p))
                .unwrap();
        }
        let before = f.current();
        let root = f.j.get(&f.s.spec.update_id).unwrap();
        let spec = f.abort_spec();
        let (abort, fresh) = f.j.admit_abort(&f.a, spec).unwrap();
        assert!(fresh);
        assert_eq!(abort.phase, crate::abort::AbortPhase::Intent);
        let aborted = f.j.get(&root.update_id).unwrap();
        assert_eq!(aborted.phase, UpdatePhase::Aborting);
        assert_eq!(f.current(), before, "Root abort is not GUI cancellation");
        assert!(f.j.issue_desktop_exit(&f.a, &f.s, &p).is_err());
        assert!(f.j.issue_desktop_save(&f.a, &f.s, &p).is_err());
        assert_eq!(f.current(), before);
    }
}

#[test]
fn committed_exit_issue_blocks_abort_and_keeps_the_exact_original_root_and_delivery() {
    for uncertain in [false, true] {
        let mut f = Fixture::new();
        let p = f.admit();
        f.j.issue_desktop_save(&f.a, &f.s, &p).unwrap();
        f.j.acknowledge_desktop_saved(&f.a, &f.s, &p, Fixture::saved(&p))
            .unwrap();
        assert!(matches!(
            f.j.issue_desktop_exit(&f.a, &f.s, &p).unwrap(),
            DesktopExitIssue::Fresh(_)
        ));
        if uncertain {
            f.j.mark_desktop_exit_uncertain(&f.a, &f.s, &p, "Exit ACK unknown".into())
                .unwrap();
        }
        let before = f.current();
        let root = f.j.get(&f.s.spec.update_id).unwrap();
        let spec = f.abort_spec();
        let error = f.j.admit_abort(&f.a, spec).unwrap_err();
        assert_eq!(error.code, JournalErrorCode::InstallationBusy);
        assert_eq!(f.j.get(&f.s.spec.update_id).unwrap(), root);
        assert_eq!(f.current(), before);
        assert_eq!(
            f.j.connection
                .query_row(
                    "SELECT count(*) FROM update_aborts WHERE id=?1",
                    [&root.update_id],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            0
        );
    }
}

fn synthetic_schema26() -> (
    UpdateJournal,
    UpdateAuthority,
    tempfile::TempDir,
    UpdateRecord,
) {
    // Synthetic prior-schema fixture, NOT a genuine SDK26 binary/NoSQL proof.
    let root = tempfile::tempdir().unwrap();
    let mut j = UpdateJournal::open(root.path(), &"a".repeat(64)).unwrap();
    let a = j.acquire_owner().unwrap();
    let info = j.info().unwrap();
    let expected = UpdateInstallationPin {
        installation_id: info.installation_id,
        scope_sha256: info.scope_sha256,
        worker_build_id: "migration-fixture".into(),
        worker_config_sha256: "b".repeat(64),
        baseline_manifest_sha256: "c".repeat(64),
    };
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: "prior-root".into(),
        source: UpdateSourcePin {
            archive_name: "fixture.zip".into(),
            archive_sha256: "d".repeat(64),
            manifest_sha256: "e".repeat(64),
            source_commit: "f".repeat(40),
        },
        expected: expected.clone(),
    };
    let record = j.accept(&a, &request, &expected).unwrap();
    synthetic_prior_schema(&j.connection, 26);
    j.connection
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .unwrap();
    (j, a, root, record)
}
#[test]
fn schema26_to27_migration_keeps_root_history_and_consistent_original_backup() {
    let (mut j, a, root, original) = synthetic_schema26();
    let before = j.info().unwrap();
    drop(j);
    drop(a);
    let mut j = UpdateJournal::open(root.path(), &before.scope_sha256).unwrap();
    let after = j.info().unwrap();
    assert_eq!(after.schema_version, 27);
    assert_eq!(after.installation_id, before.installation_id);
    assert_eq!(after.owner_epoch, before.owner_epoch + 1);
    assert_eq!(after.last_sequence, before.last_sequence);
    assert_eq!(
        record(&j.connection, &original.update_id).unwrap(),
        original
    );
    let backups = fs::read_dir(root.path())
        .unwrap()
        .map(|r| r.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("updates-v26-")
        })
        .collect::<Vec<_>>();
    assert_eq!(backups.len(), 1);
    let backup = connection(&backups[0], true).unwrap();
    assert_eq!(schema(&backup).unwrap(), 26);
    assert_eq!(info(&backup).unwrap(), before);
    assert_eq!(record(&backup, &original.update_id).unwrap(), original);
    assert_eq!(
        backup
            .query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    assert!(
        UpdateJournal::inspect_desktop_exit(root.path(), &original.update_id)
            .unwrap()
            .is_none()
    );
    drop(backup);
    drop(j);
}
#[test]
fn schema26_live_owner_prevents_migration_before_backup_or_epoch_write() {
    let (mut j, a, root, original) = synthetic_schema26();
    let before = j.info().unwrap();
    let bytes = fs::read(root.path().join("updates.sqlite")).unwrap();
    let error = match UpdateJournal::open(root.path(), &before.scope_sha256) {
        Ok(_) => panic!("Migration accepted a live original owner"),
        Err(error) => error,
    };
    assert_eq!(error.code, JournalErrorCode::OwnerBusy);
    assert_eq!(fs::read(root.path().join("updates.sqlite")).unwrap(), bytes);
    assert_eq!(j.info().unwrap(), before);
    assert_eq!(
        record(&j.connection, &original.update_id).unwrap(),
        original
    );
    assert!(!fs::read_dir(root.path()).unwrap().any(|p| p
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with("updates-v26-")));
    drop(j);
    drop(a);
}

#[test]
fn original_images_select_a_mutually_readable_save_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let full_worker = [WORKER_SAVE_300_MARKER, WORKER_SAVE_600_MARKER].concat();
    let full_desktop = [DESKTOP_SAVE_300_MARKER, DESKTOP_SAVE_600_MARKER].concat();
    for (worker, desktop, expected) in [
        (full_worker.as_slice(), full_desktop.as_slice(), 600_000),
        (WORKER_SAVE_300_MARKER, &full_desktop, 300_000),
        (&full_worker, DESKTOP_SAVE_300_MARKER, 300_000),
        (&full_worker, b"legacy", 120_000),
        (b"legacy", &full_desktop, 120_000),
    ] {
        let pin = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            crate::artifact::pin(&path).unwrap()
        };
        let selected = ExitWindow::installed(&pin("w", worker), &pin("d", desktop)).unwrap();
        assert_eq!(selected.millis(), expected);
    }
    for (worker, desktop, expected) in [
        (false, false, 120_000),
        (false, true, 120_000),
        (true, false, 120_000),
        (true, true, 300_000),
    ] {
        let image = |name: &str, marker: &[u8], present: bool| {
            let path = dir.path().join(name);
            std::fs::write(&path, if present { marker } else { b"legacy" }).unwrap();
            crate::artifact::pin(&path).unwrap()
        };
        let selected = ExitWindow::installed(
            &image("worker", WORKER_SAVE_300_MARKER, worker),
            &image("desktop", DESKTOP_SAVE_300_MARKER, desktop),
        )
        .unwrap();
        let mut f = Fixture::new();
        let permit = f.admit_with_window(selected);
        let binding = &permit.intent.binding;
        assert_eq!(binding.deadline_at_ms - binding.admitted_at_ms, expected);
        assert_eq!(f.current().intent.binding, *binding);
        assert!(permit.deadline <= Instant::now() + Duration::from_millis(expected));
    }
}
