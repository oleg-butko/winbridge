//! Real SQLite selection/rollback with synthetic process metadata; not custody.
use super::*;
use crate::journal::keeper::{self, KeeperSelectionPermit};
#[path = "keeper_tests/admission_attempt_tests.rs"]
mod admission_attempt_tests;
#[path = "keeper_tests/handoff_tests.rs"]
mod handoff_tests;
#[cfg(windows)]
#[path = "keeper_tests/opening_retirement_tests.rs"]
mod opening_retirement_tests;
fn setup() -> (Fixture, SupervisorRecord, KeeperSelectionPermit, u64) {
    setup_for_epoch(None)
}
fn setup_for_epoch(epoch: Option<u64>) -> (Fixture, SupervisorRecord, KeeperSelectionPermit, u64) {
    let mut f = fixture_for_epoch(epoch);
    let pending = commit(&mut f).unwrap();
    let at = f.data.receipt.compatibility.observed_at_ms + 2;
    let confirmed = pending
        .confirmed(f.data.receipt.clone(), &f.data.shutdown, at)
        .unwrap();
    persist(&mut f, &confirmed).unwrap();
    supervisor::migrate(&f.c).unwrap();
    f.c.pragma_update(None, "user_version", UPDATE_SCHEMA_VERSION)
        .unwrap();
    let b = &f.data.command.binding.lifetime_command.binding;
    let s = SupervisorRecord {
        schema_version: 1,
        spec: SupervisorSpec {
            launch_id: b.launch_id.clone(),
            update_id: b.update_id.clone(),
            parent: f
                .data
                .snapshot
                .controller
                .physical
                .intent
                .context
                .previous_worker
                .clone(),
            parent_owner_id: uuid::Uuid::new_v4().to_string(),
            parent_epoch: b.updater_epoch - 1,
            token_sha256: "a".repeat(64),
            config_path: "K:\\fixture\\config.json".into(),
            config_sha256: "b".repeat(64),
            runtime_directory: "K:\\fixture".into(),
            image_path: "K:\\fixture\\updater.exe".into(),
            image_sha256: "c".repeat(64),
            image_identity: "fixture".into(),
            excluded_domain: None,
            endpoint: "fixture".into(),
            accepted_at_ms: 1,
            startup_deadline_at_ms: None,
            worker: Some(f.data.shutdown.intent.binding.worker.clone()),
        },
        phase: SupervisorPhase::Active,
        revision: 3,
        process: Some(b.keeper.clone()),
        owner_id: Some(f.a.owner_id().into()),
        owner_epoch: Some(f.a.epoch()),
        updated_at_ms: at,
        reason: "Synthetic active coordinator".into(),
    };
    f.c.execute(
        "INSERT INTO supervisor_launches VALUES(?1,?2,?3,?4,1,?5)",
        params![
            s.spec.update_id,
            s.spec.launch_id,
            encode(&s.spec).unwrap(),
            s.revision as i64,
            encode(&s).unwrap()
        ],
    )
    .unwrap();
    f.c.execute(
        "INSERT INTO supervisor_receipts VALUES(?1,?2,?3)",
        params![
            s.spec.launch_id,
            encode(&SupervisorPhase::Active).unwrap(),
            encode(&s).unwrap()
        ],
    )
    .unwrap();
    let query = ActivationFinalizationQuery {
        finalization_observation_version: 1,
        request_id: uuid::Uuid::new_v4().to_string(),
        command: f.data.command.clone(),
    };
    let permit = KeeperSelectionPermit {
        capture: FinalizationConfirmationPermit {
            observation: ActivationFinalizationObservation {
                finalization_observation_version: 1,
                request_id: Some(query.request_id.clone()),
                result: ActivationFinalizationObservationResult::Observed {
                    receipt: Box::new(f.data.receipt.clone()),
                    observed_at_ms: at + 1,
                },
            },
            query,
            observation_deadline: std::time::Instant::now() + winbridge_transport::IPC_TIMEOUT,
        },
    };
    assert_eq!(supervisor::read(&f.c, &s.spec.launch_id).unwrap(), s);
    (f, s, permit, at + 2)
}
fn selected(
    f: &mut Fixture,
    s: &SupervisorRecord,
    p: &KeeperSelectionPermit,
    at: u64,
) -> Result<keeper::KeeperSelection> {
    let tx = f.c.transaction().unwrap();
    let result = keeper::select(
        &tx,
        &f.a,
        s,
        &f.data.snapshot,
        &f.data.shutdown,
        p,
        || Ok(at),
        || Ok(()),
    )?;
    tx.commit().map_err(storage)?;
    Ok(result)
}
#[test]
fn selected_keeper_releases_only_the_coordinator_slot_and_is_immutable_history() {
    let (mut f, s, p, at) = setup();
    let root = record(&f.c, &s.spec.update_id).unwrap();
    let finalization = get(&f).unwrap();
    let role = selected(&mut f, &s, &p, at).unwrap();
    assert_eq!(role.selected.phase, SupervisorPhase::Keeper);
    assert_eq!(role.selected.revision, s.revision + 1);
    assert_eq!(
        supervisor::read(&f.c, &s.spec.launch_id).unwrap(),
        role.selected
    );
    assert!(!supervisor::active(&f.c).unwrap());
    assert_eq!(record(&f.c, &s.spec.update_id).unwrap(), root);
    assert_eq!(get(&f).unwrap(), finalization);
    assert!(
        selected(&mut f, &s, &p, at).is_err(),
        "A row is not another selection permit"
    );
    assert!(f
        .c
        .execute("UPDATE keeper_selections SET selection=selection", [])
        .is_err());
    assert!(f.c.execute("DELETE FROM keeper_selections", []).is_err());
    assert!(f
        .c
        .execute("UPDATE supervisor_launches SET revision=revision+1", [])
        .is_err());
}
#[test]
fn readonly_keeper_nomination_survives_next_owner_without_adopting_it() {
    let (mut f, s, p, at) = setup();
    let selection = selected(&mut f, &s, &p, at).unwrap();
    // A later owner does not rewrite the historical keeper's selected epoch.
    f.c.execute(
        "UPDATE installation SET epoch=epoch+1,owner=?1",
        [uuid::Uuid::new_v4().to_string()],
    )
    .unwrap();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("updates.sqlite");
    let mut c = Connection::open(&path).unwrap();
    rusqlite::backup::Backup::new(&f.c, &mut c)
        .unwrap()
        .run_to_completion(64, Duration::from_millis(1), None)
        .unwrap();
    let before = installation_info(&c).unwrap();
    for id in [&s.spec.update_id, &s.spec.launch_id] {
        assert_eq!(
            UpdateJournal::inspect_keeper_selection(directory.path(), id).unwrap(),
            Some(selection.clone())
        );
    }
    assert!(UpdateJournal::inspect_keeper_selection(
        directory.path(),
        &uuid::Uuid::new_v4().to_string()
    )
    .unwrap()
    .is_none());
    assert_eq!(installation_info(&c).unwrap(), before);
    // A format that predates keeper selection must be refused, never migrated
    // by this readonly route, even when a copied table happens to exist.
    c.pragma_update(None, "user_version", 23).unwrap();
    assert_eq!(
        UpdateJournal::inspect_keeper_selection(directory.path(), &s.spec.launch_id)
            .unwrap_err()
            .code,
        JournalErrorCode::UnsupportedSchema
    );
    assert_eq!(schema(&c).unwrap(), 23);
}
#[test]
fn failed_last_checkpoint_or_ignored_selection_never_retires_the_coordinator() {
    for fault in 0..4 {
        let (mut f, s, p, at) = setup();
        if fault == 0 {
            f.c.execute_batch("CREATE TRIGGER ignore_keeper BEFORE INSERT ON keeper_selections BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        }
        if fault == 1 {
            f.c.execute_batch("CREATE TRIGGER ignore_keeper_receipt BEFORE INSERT ON supervisor_receipts BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        }
        let tx = f.c.transaction().unwrap();
        let mut checks = 0;
        let result = keeper::select(
            &tx,
            &f.a,
            &s,
            &f.data.snapshot,
            &f.data.shutdown,
            &p,
            || Ok(at),
            || {
                checks += 1;
                if checks == 2 {
                    if fault == 2 {
                        return Err("Original child lost after selection writes".into());
                    }
                    if fault == 3 {
                        tx.execute("UPDATE installation SET epoch=epoch+1", [])
                            .unwrap();
                    }
                }
                Ok(())
            },
        );
        assert!(result.is_err(), "fault {fault}");
        drop(tx);
        assert_eq!(supervisor::read(&f.c, &s.spec.launch_id).unwrap(), s);
        assert!(supervisor::active(&f.c).unwrap());
        let rows: i64 =
            f.c.query_row("SELECT count(*) FROM keeper_selections", [], |r| r.get(0))
                .unwrap();
        assert_eq!(rows, 0);
    }
}
#[test]
fn stale_capture_and_clock_rollback_cannot_retire_the_original_owner() {
    for fault in 0..4 {
        let (mut f, s, mut p, at) = setup();
        if fault == 0 {
            p.capture.observation_deadline = std::time::Instant::now();
        }
        if fault == 1 {
            p.capture.query.request_id = uuid::Uuid::new_v4().to_string();
        }
        if fault == 2 {
            f.c.execute("UPDATE installation SET epoch=epoch+1", [])
                .unwrap();
        }
        let tx = f.c.transaction().unwrap();
        let mut ticks = 0;
        let result = keeper::select(
            &tx,
            &f.a,
            &s,
            &f.data.snapshot,
            &f.data.shutdown,
            &p,
            || {
                ticks += 1;
                Ok(if fault == 3 && ticks > 1 { at - 3 } else { at })
            },
            || Ok(()),
        );
        assert!(result.is_err(), "fault {fault}");
        drop(tx);
        assert_eq!(supervisor::read(&f.c, &s.spec.launch_id).unwrap(), s);
        assert!(supervisor::active(&f.c).unwrap());
    }
}
#[test]
fn retained_keeper_without_its_exact_selection_or_fact_fails_closed() {
    for fault in 0..2 {
        let (mut f, s, p, at) = setup();
        let role = selected(&mut f, &s, &p, at).unwrap();
        if fault == 0 {
            f.c.execute_batch(
                "DROP TRIGGER keeper_selection_retained;DELETE FROM keeper_selections;",
            )
            .unwrap();
        } else {
            f.c.execute_batch("DROP TRIGGER activation_finalization_record_identity;UPDATE activation_finalization_records SET record=json_set(record,'$.updatedAtMs',0);").unwrap();
        }
        assert!(supervisor::read(&f.c, &role.selected.spec.launch_id).is_err());
    }
}

#[test]
fn schema23_copy_migration_preserves_root_epoch_backup_and_invents_no_keeper() {
    let root = tempfile::tempdir().unwrap();
    let scope = "a".repeat(64);
    let mut old = UpdateJournal::open(root.path(), &scope).unwrap();
    let a = old.acquire_owner().unwrap();
    let installed = old.info().unwrap();
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: "keeper-schema23".into(),
        source: UpdateSourcePin {
            archive_name: "fixture.zip".into(),
            archive_sha256: "b".repeat(64),
            manifest_sha256: "c".repeat(64),
            source_commit: "d".repeat(40),
        },
        expected: UpdateInstallationPin {
            installation_id: installed.installation_id,
            scope_sha256: scope.clone(),
            worker_build_id: "fixture".into(),
            worker_config_sha256: "e".repeat(64),
            baseline_manifest_sha256: "f".repeat(64),
        },
    };
    let saved = old.accept(&a, &request, &request.expected).unwrap();
    old.connection
        .execute_batch(
            "DROP TABLE desktop_exit_history;DROP TABLE desktop_exit_records;DROP TABLE desktop_exit_intents;DROP TABLE IF EXISTS bridge_admissions;DROP TABLE bootstrap_reservations;DROP TABLE keeper_selections;PRAGMA user_version=23;PRAGMA wal_checkpoint(TRUNCATE);",
        )
        .unwrap();
    let before = old.info().unwrap();
    assert_eq!(
        UpdateJournal::open(root.path(), &scope).err().unwrap().code,
        JournalErrorCode::OwnerBusy
    );
    assert_eq!(old.info().unwrap(), before);
    fs2::FileExt::unlock(a.lock.as_ref()).unwrap();
    let mut new = UpdateJournal::open(root.path(), &scope).unwrap();
    let after = new.info().unwrap();
    assert_eq!(after.schema_version, UPDATE_SCHEMA_VERSION);
    assert_eq!(after.installation_id, before.installation_id);
    assert_eq!(after.owner_epoch, before.owner_epoch + 1);
    assert_eq!(after.last_sequence, before.last_sequence);
    assert_eq!(new.get(&saved.update_id).unwrap(), saved);
    let count: i64 = new
        .connection
        .query_row("SELECT count(*) FROM keeper_selections", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
    assert_eq!(
        old.accept(&a, &request, &request.expected)
            .unwrap_err()
            .code,
        JournalErrorCode::StaleOwner
    );
    let backups = std::fs::read_dir(root.path())
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("updates-v23-")
        })
        .collect::<Vec<_>>();
    assert_eq!(backups.len(), 1);
    let mut c = connection(&backups[0], true).unwrap();
    let tx = c.transaction().unwrap();
    assert_eq!(schema(&tx).unwrap(), 23);
    assert_eq!(record(&tx, &saved.update_id).unwrap(), saved);
    assert_eq!(info(&tx).unwrap(), before);
}

#[test]
fn bootstrap_data_binds_the_historical_keeper_without_recreating_live_authority() {
    let (mut f, s, p, at) = setup();
    let role = selected(&mut f, &s, &p, at).unwrap();
    let crate::activation::finalization::ActivationFinalizationState::Confirmed { receipt } =
        &role.finalization.state
    else {
        unreachable!()
    };
    let b = &role.finalization.command.binding;
    let old = &b.lifetime_command.binding;
    let mut intent = crate::bootstrap::tests::fixture();
    intent.previous = keeper_binding_from_receipt(
        old.update_id.clone(),
        old.launch_id.clone(),
        old.keeper.clone(),
        old.job_name.clone(),
        receipt,
        Some(role.sha256().unwrap()),
    );
    intent.update.request.expected.installation_id = b.installation_id.clone();
    intent.update.request.expected.scope_sha256 = b.scope_sha256.clone();
    intent.update.request.expected.worker_build_id = receipt
        .compatibility
        .identity
        .descriptor
        .build
        .build_id
        .clone();
    intent.update.request.expected.worker_config_sha256 =
        receipt.compatibility.worker_config_sha256.clone();
    intent.update.request.expected.baseline_manifest_sha256 = b.source_manifest_sha256.clone();
    intent.parent_epoch = old.updater_epoch + 1;
    intent.excluded_domain.host_id = old.compatibility.identity.process.host_id.clone();
    intent.excluded_domain.session_id = old.compatibility.identity.process.session_id;
    intent.update.accepted_at_ms = at + 1;
    intent.update.updated_at_ms = at + 1;
    intent.prepared_at_ms = at + 1;
    intent.validate_against(&role).unwrap();
    for fault in 0..6 {
        let mut changed = intent.clone();
        match fault {
            0 => changed.previous.selection_sha256 = Some("0".repeat(64)),
            1 => changed.update.request.expected.worker_build_id = "foreign".into(),
            2 => changed.update.request.expected.scope_sha256 = "0".repeat(64),
            3 => changed.parent_epoch = old.updater_epoch,
            4 => changed.parent_owner_id = old.updater_owner_id.clone(),
            _ => {
                changed.update.accepted_at_ms = at - 1;
                changed.update.updated_at_ms = at - 1;
            }
        }
        assert!(changed.validate_against(&role).is_err(), "fault {fault}");
    }
    // Pure data validation did not allocate a second supervisor or acquire owner.
    assert_eq!(
        supervisor::read(&f.c, &s.spec.launch_id).unwrap(),
        role.selected
    );
}

fn delegation_setup() -> (Fixture, crate::bootstrap::BootstrapIntent, SupervisorSpec) {
    let (mut f, s, p, at) = setup();
    let role = selected(&mut f, &s, &p, at).unwrap();
    let crate::activation::finalization::ActivationFinalizationState::Confirmed { receipt } =
        &role.finalization.state
    else {
        unreachable!()
    };
    let b = &role.finalization.command.binding;
    let old = &b.lifetime_command.binding;
    let mut intent = crate::bootstrap::tests::fixture();
    intent.previous = keeper_binding_from_receipt(
        old.update_id.clone(),
        old.launch_id.clone(),
        old.keeper.clone(),
        old.job_name.clone(),
        receipt,
        Some(role.sha256().unwrap()),
    );
    intent.update.request.expected.installation_id = b.installation_id.clone();
    intent.update.request.expected.scope_sha256 = b.scope_sha256.clone();
    intent.update.request.expected.worker_build_id = receipt
        .compatibility
        .identity
        .descriptor
        .build
        .build_id
        .clone();
    intent.update.request.expected.worker_config_sha256 =
        receipt.compatibility.worker_config_sha256.clone();
    intent.update.request.expected.baseline_manifest_sha256 = b.source_manifest_sha256.clone();
    intent.parent_epoch = old.updater_epoch + 1;
    intent.parent_owner_id = Uuid::new_v4().to_string();
    intent.excluded_domain.host_id = old.compatibility.identity.process.host_id.clone();
    intent.excluded_domain.session_id = old.compatibility.identity.process.session_id;
    intent.update.accepted_at_ms = at + 1;
    intent.update.updated_at_ms = at + 1;
    intent.prepared_at_ms = at + 1;
    f.a.epoch = intent.parent_epoch;
    f.a.owner_id = intent.parent_owner_id.clone();
    f.c.execute(
        "UPDATE installation SET epoch=?1,owner=?2",
        params![f.a.epoch as i64, f.a.owner_id],
    )
    .unwrap();
    let raw = encode(&intent.update).unwrap();
    let payload = encode(&intent.update.request).unwrap();
    f.c.execute(
        "INSERT INTO updates VALUES(?1,?2,?3,?4,?5,0,1,?6)",
        params![
            intent.update.update_id,
            intent.update.request.idempotency_key,
            payload,
            crate::sha256(payload.as_bytes()),
            encode(&UpdatePhase::Requested).unwrap(),
            raw
        ],
    )
    .unwrap();
    append_transition(
        &f.c,
        &UpdateTransition {
            sequence: 0,
            update_id: intent.update.update_id.clone(),
            revision: 0,
            previous_phase: None,
            phase: UpdatePhase::Requested,
            occurred_at_ms: at + 1,
            owner_epoch: f.a.epoch,
            owner_id: f.a.owner_id.clone(),
            command: None,
        },
        None,
        &raw,
    )
    .unwrap();
    let mut spec = s.spec;
    spec.update_id = intent.update.update_id.clone();
    spec.launch_id = intent.launch_id.clone();
    spec.parent = intent.previous.worker.clone();
    spec.parent_epoch = f.a.epoch;
    spec.parent_owner_id = f.a.owner_id.clone();
    spec.token_sha256 = intent.token_sha256.clone();
    spec.image_sha256 = intent.image.sha256.clone();
    spec.image_identity = intent.image.file_identity.clone();
    spec.config_sha256 = intent.config.sha256.clone();
    spec.config_path = format!("{}\\winbridge-update.local.json", spec.runtime_directory);
    spec.image_path = format!(
        "{}\\update\\{}\\supervisor\\winbridge-update.exe",
        spec.runtime_directory, intent.update.update_id
    );
    spec.excluded_domain = Some(intent.excluded_domain.job_name.clone());
    spec.accepted_at_ms = intent.prepared_at_ms;
    let worker = spec.worker.as_mut().unwrap();
    worker.process = intent.previous.worker.clone();
    worker.generation = intent.previous.generation.clone();
    worker.context = intent.previous.context.clone();
    worker.build = receipt.compatibility.identity.descriptor.build.clone();
    worker.config_sha256 = intent.update.request.expected.worker_config_sha256.clone();
    (f, intent, spec)
}
#[test]
fn bootstrap_reservation_and_supervisor_intent_commit_atomically_without_creation() {
    let (mut f, intent, spec) = delegation_setup();
    let predecessor = &intent.previous.launch_id;
    assert!(
        crate::journal::bootstrap::read_for_keeper(&f.c, predecessor)
            .unwrap()
            .is_none()
    );
    let tx = f.c.transaction().unwrap();
    let mut checks = 0;
    let crate::journal::bootstrap::ReservationWrite::New(saved) =
        crate::journal::bootstrap::reserve(
            &tx,
            &f.a,
            intent.clone(),
            spec.clone(),
            |_, ancestor| {
                assert!(ancestor.is_none());
                checks += 1;
                Ok(())
            },
        )
        .unwrap()
    else {
        panic!("A new transaction must identify its own writes")
    };
    assert_eq!(checks, 2);
    tx.commit().unwrap();
    let (_, launch, root) = crate::journal::bootstrap::startup_snapshot(&f.c, &saved).unwrap();
    assert_eq!(launch, saved.supervisor);
    assert_eq!(root, saved.intent.update);
    let mut changed = saved.clone();
    changed.intent.prepared_at_ms += 1;
    assert!(crate::journal::bootstrap::startup_snapshot(&f.c, &changed).is_err());
    assert_eq!(
        crate::journal::bootstrap::read(&f.c, &intent.launch_id).unwrap(),
        Some(saved.clone())
    );
    assert_eq!(
        crate::journal::bootstrap::read_for_keeper(&f.c, predecessor).unwrap(),
        Some(saved.clone())
    );
    assert!(
        crate::journal::bootstrap::read_for_keeper(&f.c, &intent.launch_id)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        supervisor::read(&f.c, &intent.launch_id).unwrap(),
        saved.supervisor
    );
    assert_eq!(saved.supervisor.phase, SupervisorPhase::Intent);
    assert!(saved.supervisor.process.is_none());
    // Outgoing A->B must not masquerade as the reservation that created A.
    // Otherwise a later B->C lookup can confuse generations and block progress.
    assert!(
        crate::journal::bootstrap::read(&f.c, &intent.previous.launch_id)
            .unwrap()
            .is_none()
    );
    let tx = f.c.transaction().unwrap();
    let crate::journal::bootstrap::ReservationWrite::Existing(existing) =
        crate::journal::bootstrap::reserve(&tx, &f.a, intent.clone(), spec.clone(), |_, _| {
            panic!("Existing data must not repeat an effect checkpoint")
        })
        .unwrap()
    else {
        panic!("Existing data must never identify a fresh write")
    };
    assert_eq!(existing, saved);
    tx.commit().unwrap();
    assert!(f
        .c
        .execute("UPDATE bootstrap_reservations SET record=record", [])
        .is_err());
    assert!(f
        .c
        .execute("DELETE FROM bootstrap_reservations", [])
        .is_err());
}
#[test]
fn bootstrap_failed_checkpoint_and_ignored_reservation_roll_back_supervisor_too() {
    for fault in 0..4 {
        let (mut f, intent, spec) = delegation_setup();
        if fault == 0 {
            f.c.execute_batch("CREATE TRIGGER ignore_bootstrap BEFORE INSERT ON bootstrap_reservations BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        }
        if fault == 1 {
            f.c.execute_batch("CREATE TRIGGER ignore_bootstrap_supervisor BEFORE INSERT ON supervisor_receipts BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        }
        let tx = f.c.transaction().unwrap();
        let mut checks = 0;
        assert!(
            crate::journal::bootstrap::reserve(&tx, &f.a, intent.clone(), spec, |_, _| {
                checks += 1;
                if checks == 2 {
                    if fault == 2 {
                        return Err("Original keeper lost after writes".into());
                    }
                    if fault == 3 {
                        tx.execute("UPDATE installation SET epoch=epoch+1", [])
                            .unwrap();
                    }
                }
                Ok(())
            })
            .is_err()
        );
        drop(tx);
        assert!(
            matches!(supervisor::read(&f.c,&intent.launch_id),Err(e)if e.code==JournalErrorCode::NotFound)
        );
        assert!(
            crate::journal::bootstrap::read(&f.c, &intent.update.update_id)
                .unwrap()
                .is_none()
        );
        assert!(!supervisor::active(&f.c).unwrap());
    }
}
#[test]
fn bootstrap_changed_payload_parent_or_current_root_cannot_get_another_reservation() {
    let (mut f, intent, spec) = delegation_setup();
    let tx = f.c.transaction().unwrap();
    crate::journal::bootstrap::reserve(&tx, &f.a, intent.clone(), spec.clone(), |_, _| Ok(()))
        .unwrap();
    tx.commit().unwrap();
    for fault in 0..5 {
        let mut changed = intent.clone();
        let mut next = spec.clone();
        match fault {
            0 => {
                changed.token_sha256 = "a".repeat(64);
                next.token_sha256 = changed.token_sha256.clone();
            }
            1 => changed.parent_epoch += 1,
            2 => changed.previous.selection_sha256 = Some("0".repeat(64)),
            3 => next.image_path = "K:\\other\\winbridge-update.exe".into(),
            _ => {
                changed.update.update_id = Uuid::new_v4().to_string();
                changed.launch_id = Uuid::new_v4().to_string();
                next.update_id = changed.update.update_id.clone();
                next.launch_id = changed.launch_id.clone();
            }
        }
        let tx = f.c.transaction().unwrap();
        assert!(
            crate::journal::bootstrap::reserve(&tx, &f.a, changed, next, |_, _| Ok(())).is_err()
        );
    }
}

#[test]
fn known_bootstrap_commit_is_not_recreated_after_caller_loss_or_owner_change() {
    use crate::journal::bootstrap::BootstrapReservationAdmission;
    let (f, intent, spec) = delegation_setup();
    let mut journal = UpdateJournal {
        database_pin: None,
        original_opening: None,
        directory: f.a.directory.clone(),
        connection: f.c,
    };
    let mut checks = 0;
    let BootstrapReservationAdmission::Committed(known) = journal
        .commit_bootstrap_reservation(&f.a, intent.clone(), spec.clone(), |_, _| {
            checks += 1;
            Ok(())
        })
        .unwrap()
    else {
        panic!("Only the original successful COMMIT returns a known fact")
    };
    assert_eq!(checks, 2);
    assert_eq!(known.reservation().intent, intent);
    journal.require_known_bootstrap(&f.a, &known).unwrap();
    let saved = known.reservation().clone(); // Serialisable data only.
    drop(known); // Model a caller losing its only opaque commit result.
    let BootstrapReservationAdmission::Existing(existing) = journal
        .commit_bootstrap_reservation(&f.a, intent.clone(), spec.clone(), |_, _| {
            panic!("A duplicate must not run live admission again")
        })
        .unwrap()
    else {
        panic!("Saved data must not reconstruct a fresh commit fact")
    };
    assert_eq!(*existing, saved);
    journal
        .connection
        .execute("UPDATE installation SET epoch=epoch+1", [])
        .unwrap();
    assert_eq!(
        journal
            .commit_bootstrap_reservation(&f.a, intent, spec, |_, _| Ok(()))
            .err()
            .unwrap()
            .error()
            .code,
        JournalErrorCode::StaleOwner
    );
}

#[test]
fn failed_actual_bootstrap_commit_returns_no_fact_and_rolls_back_both_records() {
    let (f, intent, spec) = delegation_setup();
    let mut journal = UpdateJournal {
        database_pin: None,
        original_opening: None,
        directory: f.a.directory.clone(),
        connection: f.c,
    };
    // A deferred FK error occurs at real SQLite COMMIT, after all reservation
    // writes/readback/checkpoints succeeded. No fake commit callback is used.
    journal.connection.execute_batch("CREATE TABLE bootstrap_commit_failure(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED); CREATE TRIGGER fail_bootstrap_commit AFTER INSERT ON bootstrap_reservations BEGIN INSERT INTO bootstrap_commit_failure VALUES('missing-root');END;").unwrap();
    let mut checks = 0;
    let error = journal
        .commit_bootstrap_reservation(&f.a, intent.clone(), spec.clone(), |_, _| {
            checks += 1;
            Ok(())
        })
        .err()
        .expect("Failed COMMIT must not mint an opaque fact");
    assert_eq!(
        checks, 2,
        "Failure must occur after both physical checkpoints"
    );
    assert!(error.to_string().contains("COMMIT unconfirmed"));
    assert!(
        error.into_parts().1.is_none(),
        "Failed COMMIT is never known"
    );
    assert!(journal.connection.is_autocommit());
    assert!(
        crate::journal::bootstrap::read(&journal.connection, &intent.launch_id)
            .unwrap()
            .is_none()
    );
    assert!(
        matches!(supervisor::read(&journal.connection,&intent.launch_id),Err(e)if e.code==JournalErrorCode::NotFound)
    );
    assert!(!supervisor::active(&journal.connection).unwrap());
    assert_eq!(
        journal.get(&intent.update.update_id).unwrap(),
        intent.update
    );
}

#[cfg(unix)]
#[test]
fn bootstrap_post_commit_directory_failure_retains_the_original_known_sql_fact() {
    let (f, intent, spec) = delegation_setup();
    let mut journal = UpdateJournal {
        database_pin: None,
        original_opening: None,
        directory: f.a.directory.clone(),
        connection: f.c,
    };
    let lock = f.a.directory.join("owner.lock");
    let original = f.a.directory.join("original-owner.lock");
    let mut checkpoints = 0;
    // Real filesystem failure after reservation writes, not a fake COMMIT:
    // the fixture's SQLite DB is in-memory, and the old OS lock stays held.
    let failure = journal
        .commit_bootstrap_reservation(&f.a, intent.clone(), spec.clone(), |_, _| {
            checkpoints += 1;
            if checkpoints == 2 {
                std::fs::rename(&lock, &original).unwrap();
                std::fs::write(&lock, b"different owner lock inode").unwrap();
            }
            Ok(())
        })
        .err()
        .expect("Post-COMMIT owner file identity must fail");
    assert_eq!(checkpoints, 2);
    assert!(journal.connection.is_autocommit());
    assert!(failure.to_string().contains("COMMIT is known"));
    let (error, known) = failure.into_parts();
    assert_eq!(error.code, JournalErrorCode::StaleOwner);
    let known = known.expect("Successful SQLite COMMIT must survive validation failure");
    assert_eq!(known.reservation().intent, intent);
    assert_eq!(
        crate::journal::bootstrap::read(&journal.connection, &intent.launch_id)
            .unwrap()
            .as_ref(),
        Some(known.reservation())
    );
    assert!(
        journal.require_known_bootstrap(&f.a, &known).is_err(),
        "Retained fact does not bypass current fencing"
    );
    // Restore ONLY this test's generated lock pathname, then prove that a
    // duplicate remains historical data and cannot mint the known fact again.
    std::fs::remove_file(&lock).unwrap();
    std::fs::rename(&original, &lock).unwrap();
    journal.require_known_bootstrap(&f.a, &known).unwrap();
    assert!(matches!(
        journal
            .commit_bootstrap_reservation(&f.a, intent, spec, |_, _| panic!(
                "No replay of admission"
            ))
            .unwrap(),
        crate::journal::BootstrapReservationAdmission::Existing(_)
    ));
}

#[test]
fn known_bootstrap_fact_requires_original_owner_root_and_unstarted_supervisor() {
    use crate::journal::BootstrapReservationAdmission;
    eprintln!(
        "WinBridge bootstrap SQL build {}",
        serde_json::to_string(&crate::build_identity()).unwrap()
    );
    for fault in 0..3 {
        let (f, intent, spec) = delegation_setup();
        let mut journal = UpdateJournal {
            database_pin: None,
            original_opening: None,
            directory: f.a.directory.clone(),
            connection: f.c,
        };
        let BootstrapReservationAdmission::Committed(known) = journal
            .commit_bootstrap_reservation(&f.a, intent.clone(), spec, |_, _| Ok(()))
            .unwrap()
        else {
            panic!("New reservation must commit")
        };
        match fault {
            0 => {
                journal
                    .connection
                    .execute("UPDATE installation SET epoch=epoch+1", [])
                    .unwrap();
            }
            1 => {
                let mut next = known.reservation().supervisor.clone();
                next.phase = SupervisorPhase::Spawned;
                next.revision += 1;
                next.updated_at_ms += 1;
                next.process = Some(intent.previous.coordinator.clone());
                supervisor::persist(&journal.connection, &known.reservation().supervisor, &next)
                    .unwrap();
            }
            _ => {
                // Advance only synthetic SQL metadata. This is neither a
                // baseline admission nor evidence of physical preparation.
                let mut next = intent.update.clone();
                next.phase = UpdatePhase::Preparing;
                next.revision = 1;
                next.updated_at_ms += 1;
                let raw = encode(&next).unwrap();
                let tx = journal.connection.transaction().unwrap();
                tx.execute(
                    "UPDATE updates SET phase=?1,revision=1,record=?2 WHERE id=?3",
                    params![encode(&next.phase).unwrap(), raw, next.update_id],
                )
                .unwrap();
                append_transition(
                    &tx,
                    &UpdateTransition {
                        sequence: 0,
                        update_id: next.update_id.clone(),
                        revision: 1,
                        previous_phase: Some(UpdatePhase::Requested),
                        phase: next.phase,
                        occurred_at_ms: next.updated_at_ms,
                        owner_epoch: f.a.epoch,
                        owner_id: f.a.owner_id.clone(),
                        command: None,
                    },
                    None,
                    &raw,
                )
                .unwrap();
                tx.commit().unwrap();
            }
        }
        // Immutable reservation remains readable; it is not an effect permit.
        assert!(
            crate::journal::bootstrap::read(&journal.connection, &intent.launch_id)
                .unwrap()
                .is_some()
        );
        assert!(
            journal.require_known_bootstrap(&f.a, &known).is_err(),
            "fault {fault}"
        );
    }
}

#[test]
fn known_spawned_guard_requires_the_original_commit_directory_owner_and_exact_receipt() {
    use crate::journal::BootstrapReservationAdmission;
    for fault in 0..3 {
        let (f, intent, spec) = delegation_setup();
        let mut journal = UpdateJournal {
            database_pin: None,
            original_opening: None,
            directory: f.a.directory.clone(),
            connection: f.c,
        };
        let BootstrapReservationAdmission::Committed(known) = journal
            .commit_bootstrap_reservation(&f.a, intent.clone(), spec, |_, _| Ok(()))
            .unwrap()
        else {
            panic!("Only original COMMIT creates a known bootstrap fact")
        };
        let mut process = intent.previous.coordinator.clone();
        process.process_id += 100;
        process.birth.push('1');
        let mut checks = 0;
        let spawned = journal
            .commit_bootstrap_spawned(&f.a, &known, &process, || {
                checks += 1;
                Ok(())
            })
            .unwrap();
        assert_eq!(checks, 2);
        assert_eq!(spawned.record().process.as_ref(), Some(&process));
        journal
            .require_bootstrap_spawned(&f.a, &known, &spawned)
            .unwrap();
        assert!(
            journal.require_known_bootstrap(&f.a, &known).is_err(),
            "Original Intent guard remains strict after Spawned"
        );
        assert!(journal
            .commit_bootstrap_spawned(&f.a, &known, &process, || panic!(
                "Existing Spawned must not mint another fact"
            ))
            .is_err());
        match fault {
            0 => journal.directory = journal.directory.join("copied-headers"),
            1 => {
                journal
                    .connection
                    .execute("UPDATE installation SET epoch=epoch+1", [])
                    .unwrap();
            }
            _ => {
                journal
                    .advance_supervisor(
                        &f.a,
                        &intent.launch_id,
                        1,
                        SupervisorPhase::Indeterminate,
                        None,
                        "Independent terminal change",
                    )
                    .unwrap();
            }
        }
        assert!(
            journal
                .require_bootstrap_spawned(&f.a, &known, &spawned)
                .is_err(),
            "fault {fault}"
        );
    }
}
#[cfg(unix)]
#[test]
fn spawned_post_commit_directory_failure_preserves_the_original_fact_without_replay() {
    use crate::journal::BootstrapReservationAdmission;
    let (f, intent, spec) = delegation_setup();
    let mut journal = UpdateJournal {
        database_pin: None,
        original_opening: None,
        directory: f.a.directory.clone(),
        connection: f.c,
    };
    let BootstrapReservationAdmission::Committed(known) = journal
        .commit_bootstrap_reservation(&f.a, intent.clone(), spec, |_, _| Ok(()))
        .unwrap()
    else {
        panic!("Only original reservation COMMIT creates a fact")
    };
    let lock = f.a.directory.join("owner.lock");
    let original = f.a.directory.join("original-owner.lock");
    let mut process = intent.previous.coordinator.clone();
    process.process_id += 100;
    process.birth.push('1');
    let mut checks = 0;
    let failure = journal
        .commit_bootstrap_spawned(&f.a, &known, &process, || {
            checks += 1;
            if checks == 2 {
                // SQLite COMMIT still succeeds; the next directory check must
                // reject this pathname while the original lock stays held.
                std::fs::rename(&lock, &original).unwrap();
                std::fs::write(&lock, b"different owner inode").unwrap();
            }
            Ok(())
        })
        .err()
        .expect("Post-COMMIT current owner check must refuse");
    assert_eq!(checks, 2);
    assert!(journal.connection.is_autocommit());
    assert!(failure.to_string().contains("COMMIT is known"));
    let (error, spawned) = failure.into_parts();
    assert_eq!(error.code, JournalErrorCode::StaleOwner);
    let spawned = spawned.expect("Successful Spawned COMMIT must stay known");
    assert_eq!(spawned.record().process.as_ref(), Some(&process));
    assert_eq!(
        journal.supervisor(&intent.launch_id).unwrap(),
        *spawned.record()
    );
    assert!(journal
        .require_bootstrap_spawned(&f.a, &known, &spawned)
        .is_err());
    // Restore only generated fixture state; retained fact never bypasses the
    // current owner checks and a second write must still be rejected.
    std::fs::remove_file(&lock).unwrap();
    std::fs::rename(&original, &lock).unwrap();
    journal
        .require_bootstrap_spawned(&f.a, &known, &spawned)
        .unwrap();
    let duplicate = journal
        .commit_bootstrap_spawned(&f.a, &known, &process, || panic!("No replay"))
        .err()
        .expect("Existing Spawned is not a fresh fact");
    assert!(duplicate.into_parts().1.is_none());
}
#[test]
fn failed_original_spawned_commit_keeps_bootstrap_intent_without_a_fact() {
    use crate::journal::BootstrapReservationAdmission;
    let (f, intent, spec) = delegation_setup();
    let mut journal = UpdateJournal {
        database_pin: None,
        original_opening: None,
        directory: f.a.directory.clone(),
        connection: f.c,
    };
    let BootstrapReservationAdmission::Committed(known) = journal
        .commit_bootstrap_reservation(&f.a, intent.clone(), spec, |_, _| Ok(()))
        .unwrap()
    else {
        panic!()
    };
    journal.connection.execute_batch(r#"CREATE TABLE spawned_commit_failure(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED);
CREATE TRIGGER fail_spawned_commit AFTER INSERT ON supervisor_receipts WHEN NEW.phase='"spawned"' BEGIN INSERT INTO spawned_commit_failure VALUES('missing-root');END;"#).unwrap();
    let mut checks = 0;
    let error = journal
        .commit_bootstrap_spawned(&f.a, &known, &intent.previous.coordinator, || {
            checks += 1;
            Ok(())
        })
        .err()
        .expect("Actual COMMIT failure must not mint a fact");
    assert_eq!(checks, 2);
    assert!(error.to_string().contains("COMMIT unconfirmed"));
    assert!(error.into_parts().1.is_none(), "Failed COMMIT is not known");
    assert!(journal.connection.is_autocommit());
    journal.require_known_bootstrap(&f.a, &known).unwrap();
    assert_eq!(
        journal.supervisor(&intent.launch_id).unwrap().phase,
        SupervisorPhase::Intent
    );
    let count: i64 = journal
        .connection
        .query_row(
            "SELECT count(*) FROM supervisor_receipts WHERE launch_id=?1 AND phase=?2",
            params![intent.launch_id, encode(&SupervisorPhase::Spawned).unwrap()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
}
#[test]
fn original_spawned_checkpoints_rollback_the_bootstrap_receipt_on_either_failure() {
    use crate::journal::BootstrapReservationAdmission;
    for failure in 1..=2 {
        let (f, intent, spec) = delegation_setup();
        let mut journal = UpdateJournal {
            database_pin: None,
            original_opening: None,
            directory: f.a.directory.clone(),
            connection: f.c,
        };
        let BootstrapReservationAdmission::Committed(known) = journal
            .commit_bootstrap_reservation(&f.a, intent.clone(), spec, |_, _| Ok(()))
            .unwrap()
        else {
            panic!()
        };
        let mut checks = 0;
        assert!(journal
            .commit_bootstrap_spawned(&f.a, &known, &intent.previous.coordinator, || {
                checks += 1;
                if checks == failure {
                    Err("Physical scope changed".into())
                } else {
                    Ok(())
                }
            })
            .is_err());
        assert_eq!(checks, failure);
        journal.require_known_bootstrap(&f.a, &known).unwrap();
        assert_eq!(
            journal.supervisor(&intent.launch_id).unwrap(),
            known.reservation().supervisor
        );
    }
}

// New SDK admission owns real SQLite/lock; process metadata here remains synthetic.
fn bridge_fixture() -> (
    tempfile::TempDir,
    UpdateJournal,
    UpdateAuthority,
    crate::journal::BridgeAdmissionSpec,
    SupervisorProcess,
) {
    bridge_fixture_for_epoch(None)
}
fn bridge_fixture_for_epoch(
    epoch: Option<u64>,
) -> (
    tempfile::TempDir,
    UpdateJournal,
    UpdateAuthority,
    crate::journal::BridgeAdmissionSpec,
    SupervisorProcess,
) {
    let (mut f, s, p, at) = setup_for_epoch(epoch);
    let role = selected(&mut f, &s, &p, at).unwrap();
    let ActivationFinalizationState::Confirmed { receipt } = &role.finalization.state else {
        unreachable!()
    };
    let b = &role.finalization.command.binding;
    let old = &b.lifetime_command.binding;
    let keeper = keeper_binding_from_receipt(
        old.update_id.clone(),
        old.launch_id.clone(),
        old.keeper.clone(),
        old.job_name.clone(),
        receipt,
        Some(role.sha256().unwrap()),
    );
    let worker = SupervisorWorkerBinding {
        context: keeper.context.clone(),
        generation: keeper.generation.clone(),
        build: receipt.compatibility.identity.descriptor.build.clone(),
        process: keeper.worker.clone(),
        config_sha256: receipt.compatibility.worker_config_sha256.clone(),
        endpoint: "fixture-original-worker".into(),
    };
    let prepared = now_ms().unwrap();
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: "bridge-next".into(),
        source: winbridge_protocol::update::UpdateSourcePin {
            archive_name: "next.zip".into(),
            archive_sha256: "d".repeat(64),
            manifest_sha256: "e".repeat(64),
            source_commit: "f".repeat(40),
        },
        expected: UpdateInstallationPin {
            installation_id: b.installation_id.clone(),
            scope_sha256: b.scope_sha256.clone(),
            worker_build_id: worker.build.build_id.clone(),
            worker_config_sha256: worker.config_sha256.clone(),
            baseline_manifest_sha256: b.source_manifest_sha256.clone(),
        },
    };
    let mut fresh = keeper.coordinator.clone();
    fresh.process_id += 100;
    fresh.birth = "999999999".into();
    let spec = crate::journal::BridgeAdmissionSpec {
        session_id: Uuid::new_v4().to_string(),
        launch_id: Uuid::new_v4().to_string(),
        envelope_sha256: "a".repeat(64),
        request,
        worker,
        keeper,
        prepared_at_ms: prepared,
        startup_deadline_at_ms: prepared + 20_000,
    };
    let directory = f.a.directory.clone();
    let epoch = f.a.epoch + 1;
    let owner_id = Uuid::new_v4().to_string();
    let installation_id = f.a.installation_id.clone();
    let scope_sha256 = f.a.scope_sha256.clone();
    f.c.execute(
        "UPDATE installation SET epoch=?1,owner=?2",
        params![epoch as i64, owner_id],
    )
    .unwrap();
    drop(f.a);
    // This component fixture retains synthetic causal prefix data. The owner
    // lock is real; full prefix verification is exercised by integration gates.
    let owner = UpdateAuthority {
        lock: Arc::new(owner_lock(&directory).unwrap()),
        bridge_action: Arc::default(),
        bridge_action_permit: None,
        bridge_abort: Arc::default(),
        bridge_abort_permit: None,
        directory: directory.clone(),
        installation_id,
        scope_sha256,
        epoch,
        owner_id,
    };
    let journal = UpdateJournal {
        connection: f.c,
        directory,
        database_pin: None,
        original_opening: None,
    };
    (f._directory, journal, owner, spec, fresh)
}
fn admitted_at() -> Result<u64> {
    Ok(now_ms()? + 1000)
}
#[test]
fn bridge_admission_atomically_binds_root_and_original_session_without_a_handoff_grant() {
    let (_root, mut j, a, spec, fresh) = bridge_fixture();
    let crate::journal::BridgeAdmissionOutcome::Committed(commit) = j
        .accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, admitted_at)
        .unwrap()
    else {
        panic!("New original SQL commit required")
    };
    let saved = commit.record().clone();
    assert_eq!(saved.owner_epoch, a.epoch());
    assert_eq!(saved.spec, spec);
    assert_eq!(j.get(&saved.update.update_id).unwrap(), saved.update);
    let crate::journal::BridgeAdmissionOutcome::Existing(old) = j
        .accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, admitted_at)
        .unwrap()
    else {
        panic!("Historical rows must not mint a new commit fact")
    };
    assert_eq!(*old, saved);
    let command = UpdateCommand {
        idempotency_key: "no-legacy-effects".into(),
        expected_revision: 0,
        event: winbridge_protocol::update::UpdateEvent::Fail,
        reason: "No original Handoff".into(),
    };
    assert_eq!(
        j.advance(&a, &saved.update.update_id, &command)
            .err()
            .unwrap()
            .code,
        JournalErrorCode::InstallationBusy
    );
    let mut changed = spec.clone();
    changed.request.idempotency_key.push('x');
    assert_eq!(
        j.accept_bridge_fixture(&a, &changed, &changed.request.expected, &fresh, admitted_at)
            .err()
            .unwrap()
            .code,
        JournalErrorCode::KeyConflict
    );
    assert!(j
        .connection
        .execute("DELETE FROM bridge_admissions", [])
        .is_err());
    assert!(j
        .connection
        .execute("UPDATE bridge_admissions SET record_sha256='changed'", [])
        .is_err());
    assert_eq!(j.get(&saved.update.update_id).unwrap(), saved.update);
}
#[test]
fn bridge_admission_failures_roll_back_both_root_and_session_and_keep_the_owner() {
    for mode in ["ignore", "deferred"] {
        let (root, mut j, a, spec, fresh) = bridge_fixture();
        let before: (i64, i64) = j
            .connection
            .query_row(
                "SELECT (SELECT count(*) FROM updates),(SELECT count(*) FROM transitions)",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        if mode == "ignore" {
            j.connection.execute_batch("CREATE TRIGGER ignore_bridge BEFORE INSERT ON bridge_admissions BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        } else {
            j.connection.execute_batch("CREATE TABLE bridge_commit_fault(id TEXT REFERENCES updates(id) DEFERRABLE INITIALLY DEFERRED);CREATE TRIGGER deferred_bridge AFTER INSERT ON bridge_admissions BEGIN INSERT INTO bridge_commit_fault VALUES('missing-root');END;").unwrap();
        }
        assert!(
            j.accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, admitted_at)
                .is_err(),
            "{mode}"
        );
        assert!(j.connection.is_autocommit());
        let after: (i64, i64) = j
            .connection
            .query_row(
                "SELECT (SELECT count(*) FROM updates),(SELECT count(*) FROM transitions)",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(before, after);
        let count: i64 = j
            .connection
            .query_row("SELECT count(*) FROM bridge_admissions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
        assert_eq!(
            owner_lock(root.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
    }
}
#[test]
fn bridge_admission_rejects_wrong_original_bindings_and_expiry_before_root_effects() {
    let (_root, mut j, a, spec, fresh) = bridge_fixture();
    for fault in 0..11 {
        let mut bad = spec.clone();
        let mut process = fresh.clone();
        match fault {
            0 => bad.worker.config_sha256 = "1".repeat(64),
            1 => bad.keeper.selection_sha256 = Some("2".repeat(64)),
            2 => bad.request.expected.baseline_manifest_sha256 = "3".repeat(64),
            3 => bad.worker.generation = Uuid::new_v4().to_string(),
            4 => bad.envelope_sha256 = "broken".into(),
            5 => bad.launch_id = bad.session_id.clone(),
            6 => bad.worker.build.source_dirty = true,
            7 => bad.request.source.archive_name = "../foreign.zip".into(),
            8 => process = bad.worker.process.clone(),
            9 => process.host_id = "4".repeat(64),
            _ => bad.startup_deadline_at_ms = bad.prepared_at_ms + 20_001,
        }
        assert!(
            j.accept_bridge_fixture(&a, &bad, &bad.request.expected, &process, admitted_at)
                .is_err(),
            "fault {fault}"
        );
        let count: i64 = j
            .connection
            .query_row("SELECT count(*) FROM bridge_admissions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
    assert!(j
        .accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, || Ok(
            spec.startup_deadline_at_ms
        ))
        .is_err());
    assert!(matches!(
        j.accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, admitted_at)
            .unwrap(),
        crate::journal::BridgeAdmissionOutcome::Committed(_)
    ));
}

fn original_bridge_parent_fixture() -> (
    tempfile::TempDir,
    UpdateJournal,
    UpdateAuthority,
    crate::journal::BridgeAdmissionSpec,
    crate::journal::BridgeParentExpectation,
) {
    let (root, j, a, spec, _) = bridge_fixture();
    let parent = keeper::read(&j.connection, &spec.keeper.launch_id)
        .unwrap()
        .unwrap();
    let original = crate::journal::BridgeParentExpectation {
        owner_id: parent.selected.owner_id.clone().unwrap(),
        owner_epoch: parent.selected.owner_epoch.unwrap(),
    };
    j.connection
        .execute(
            "UPDATE installation SET owner=?1,epoch=?2",
            params![original.owner_id, original.owner_epoch as i64],
        )
        .unwrap();
    (root, j, a, spec, original)
}
#[test]
fn bridge_parent_preflight_validates_retained_role_and_exact_old_owner_before_migration() {
    // Synthetic causal prefix, real SQL, no process/session or migration claim.
    for version in [25, 26] {
        let (_root, mut j, _a, spec, original) = original_bridge_parent_fixture();
        crate::journal::desktop_exit::synthetic_prior_schema(&j.connection, version);
        crate::journal::bridge_preflight::validate_parent_snapshot(
            &mut j.connection,
            &spec,
            &original,
            version,
        )
        .unwrap();
        for fault in 0..7 {
            let (mut changed, mut old) = (spec.clone(), original.clone());
            match fault {
                0 => old.owner_id = Uuid::new_v4().to_string(),
                1 => old.owner_epoch += 1,
                2 => changed.keeper.launch_id = Uuid::new_v4().to_string(),
                3 => changed.keeper.selection_sha256 = Some("0".repeat(64)),
                4 => {
                    changed.worker.build.build_id = "foreign".into();
                    changed.request.expected.worker_build_id = "foreign".into();
                }
                5 => {
                    changed.worker.process.birth = "777".into();
                    changed.keeper.worker.birth = "777".into();
                }
                _ => {
                    changed.worker.config_sha256 = "1".repeat(64);
                    changed.request.expected.worker_config_sha256 = "1".repeat(64);
                }
            }
            assert!(
                crate::journal::bridge_preflight::validate_parent_snapshot(
                    &mut j.connection,
                    &changed,
                    &old,
                    version
                )
                .is_err(),
                "{version}/{fault}"
            );
        }
        assert_eq!(schema(&j.connection).unwrap(), version);
        crate::journal::bridge_preflight::validate_parent_snapshot(
            &mut j.connection,
            &spec,
            &original,
            version,
        )
        .unwrap();
    }
}
#[test]
fn bridge_parent_live_scope_refusal_precedes_every_sql_open_or_owner_lock() {
    let (_root, _j, _a, spec, original) = original_bridge_parent_fixture();
    let target = tempfile::tempdir().unwrap();
    let path = target.path().join("updates.sqlite");
    fs::write(&path, b"not SQLite: caller must refuse before opening").unwrap();
    let mut checks = 0;
    let failure = UpdateJournal::open_existing_for_bridge_admission(
        target.path(),
        &spec,
        &original,
        25,
        || {
            checks += 1;
            Err(fail(
                JournalErrorCode::PreconditionsChanged,
                "Original live authorization lost",
            ))
        },
    )
    .err()
    .unwrap();
    assert_eq!(checks, 1);
    assert_eq!(failure.error().code, JournalErrorCode::PreconditionsChanged);
    assert!(!failure.lease_retained());
    assert!(failure.possible_backup().is_none());
    assert_eq!(
        fs::read(path).unwrap(),
        b"not SQLite: caller must refuse before opening"
    );
    assert!(!target.path().join("owner.lock").exists());
}
#[test]
fn bridge_parent_missing_or_stale_preflight_cannot_backup_migrate_or_claim_a_new_owner() {
    for fault in 0..3 {
        let (_root, _j, _a, mut spec, _) = original_bridge_parent_fixture();
        let target = tempfile::tempdir().unwrap();
        let j = UpdateJournal::open(target.path(), &"a".repeat(64)).unwrap();
        let mut j = j;
        let a = j.acquire_owner().unwrap();
        let before = j.info().unwrap();
        let original = crate::journal::BridgeParentExpectation {
            owner_id: a.owner_id.clone(),
            owner_epoch: a.epoch,
        };
        drop(j);
        drop(a);
        let c = connection(&target.path().join("updates.sqlite"), false).unwrap();
        crate::journal::desktop_exit::synthetic_prior_schema(&c, 25);
        drop(c);
        spec.request.expected.installation_id = before.installation_id;
        spec.request.expected.scope_sha256 = before.scope_sha256;
        let mut old = original.clone();
        if fault == 1 {
            old.owner_id = Uuid::new_v4().to_string();
        } else if fault == 2 {
            old.owner_epoch += 1;
        }
        let failure = UpdateJournal::open_existing_for_bridge_admission(
            target.path(),
            &spec,
            &old,
            25,
            || Ok(()),
        )
        .err()
        .unwrap();
        assert!(failure.lease_retained());
        assert!(failure.possible_backup().is_none());
        assert_eq!(
            owner_lock(target.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        let c = connection(&target.path().join("updates.sqlite"), true).unwrap();
        assert_eq!(schema(&c).unwrap(), 25);
        let (owner, epoch): (String, i64) = c
            .query_row("SELECT owner,epoch FROM installation", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(owner, original.owner_id);
        assert_eq!(epoch as u64, original.owner_epoch);
        assert_eq!(
            c.query_row("SELECT count(*) FROM updates", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
        drop(c);
        drop(failure);
        assert!(owner_lock(target.path()).is_ok());
    }
}

#[test]
fn original_bridge_ready_check_requires_same_known_commit_owner_and_requested_root_without_effects()
{
    for changed in [false, true] {
        let (_root, mut j, a, spec, fresh) = bridge_fixture();
        let crate::journal::BridgeAdmissionOutcome::Committed(commit) = j
            .accept_bridge_fixture(&a, &spec, &spec.request.expected, &fresh, admitted_at)
            .unwrap()
        else {
            panic!("New COMMIT required")
        };
        j.require_original_bridge_admission(&a, &commit).unwrap();
        let record = commit.record().update.clone();
        let error = j
            .advance(
                &a,
                &record.update_id,
                &UpdateCommand {
                    idempotency_key: "no-bridge-handoff".into(),
                    expected_revision: 0,
                    event: winbridge_protocol::update::UpdateEvent::Fail,
                    reason: "No lifecycle grant from Ready".into(),
                },
            )
            .unwrap_err();
        assert_eq!(error.code, JournalErrorCode::InstallationBusy);
        if changed {
            j.connection
                .execute("UPDATE installation SET epoch=epoch+1", [])
                .unwrap();
        } else {
            j.connection
                .execute(
                    "UPDATE installation SET owner=?1",
                    [Uuid::new_v4().to_string()],
                )
                .unwrap();
        }
        assert_eq!(
            j.require_original_bridge_admission(&a, &commit)
                .unwrap_err()
                .code,
            JournalErrorCode::StaleOwner
        );
        assert_eq!(j.get(&record.update_id).unwrap(), record);
        assert_eq!(
            owner_lock(&j.directory).unwrap_err().code,
            JournalErrorCode::OwnerBusy
        );
    }
}
