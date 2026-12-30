//! Real Store/seal/locks with synthetic keeper metadata. No native Job/bootstrap
//! creation or full updater workflow is claimed by these portable tests.
use super::super::{active_tests, finalization_service::active::ActiveReadiness};
use super::*;

#[cfg(windows)]
#[test]
fn original_keeper_observation_future_is_send() {
    fn check(scope: &ActiveWorkerBootstrap) {
        fn require_send(_: impl std::future::Future + Send) {}
        require_send(scope.observe_keeper());
    }
    let _: fn(&ActiveWorkerBootstrap) = check;
}

async fn active(root: &Path) -> (RunningLocalService, Arc<AtomicBool>) {
    let (mut running, pending, live) = active_tests::pending(root).await;
    let commit = active_tests::commit(&running, &pending);
    running
        .seal_active_commit(commit, ActiveReadiness::fixture(pending), || Ok(()))
        .unwrap();
    (running, live)
}

#[tokio::test]
async fn original_session_request_uses_sealed_active_installation_config_and_loaded_source() {
    let root = tempfile::tempdir().unwrap();
    let (running, _) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: "original-session-next-source".into(),
        source: UpdateSourcePin {
            archive_name: "future-updater.zip".into(),
            archive_sha256: "1".repeat(64),
            manifest_sha256: "2".repeat(64),
            source_commit: "3".repeat(40),
        },
        expected: witness.request_pin().unwrap(),
    };
    witness.require_request(&request).unwrap();
    let before = worker.store().unwrap().state_backup_authority().unwrap();
    for fault in 0..9 {
        let mut changed = request.clone();
        match fault {
            0 => changed.expected.installation_id = uuid::Uuid::new_v4().to_string(),
            1 => changed.expected.scope_sha256 = "4".repeat(64),
            2 => changed.expected.worker_build_id.push('x'),
            3 => changed.expected.worker_config_sha256 = "5".repeat(64),
            4 => changed.expected.baseline_manifest_sha256 = "6".repeat(64),
            5 => changed.contract_version = 2,
            6 => changed.source.archive_name = "../foreign.zip".into(),
            7 => changed.source.source_commit = "unknown".into(),
            _ => changed.idempotency_key.clear(),
        }
        assert!(witness.require_request(&changed).is_err(), "fault {fault}");
    }
    witness.require_request(&request).unwrap();
    assert_eq!(
        worker.store().unwrap().state_backup_authority().unwrap(),
        before
    );
    running.close().await.unwrap();
}

#[tokio::test]
async fn bootstrap_rejects_verification_pending_and_saved_release_without_active_seal() {
    let root = tempfile::tempdir().unwrap();
    let service = super::super::tests::fixture(root.path());
    assert!(ActiveModeWitness::capture(&service.worker).is_err());
    drop(service);

    let root = tempfile::tempdir().unwrap();
    let (running, pending, _) = active_tests::pending(root.path()).await;
    assert!(ActiveModeWitness::capture(&running.service.worker).is_err());
    drop(active_tests::commit(&running, &pending));
    assert!(
        ActiveModeWitness::capture(&running.service.worker).is_err(),
        "SQL release alone cannot reconstruct Active"
    );
    running.close().await.unwrap();
}

#[tokio::test]
async fn bootstrap_retains_exact_active_owner_and_allows_work_after_original_deadline() {
    let root = tempfile::tempdir().unwrap();
    let (running, live) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    worker
        .check_local_service_scope_at(running.service.deadline + Duration::from_secs(1))
        .unwrap();
    worker.active_jobs.store(1, Ordering::Release);
    witness.require_current(worker).unwrap();
    worker.active_jobs.store(0, Ordering::Release);

    live.store(false, Ordering::Release);
    assert!(witness.require_current(worker).is_err());
    live.store(true, Ordering::Release);
    witness.require_current(worker).unwrap();

    let scope = worker.local_activation.as_ref().unwrap();
    *scope.lifetime.lock().unwrap() = ServiceLifetime::Active(Arc::new(ActiveLifetime {
        resident: Arc::clone(&witness.active.resident),
        receipt: witness.active.receipt.clone(),
        installation: witness.active.installation.clone(),
    }));
    assert!(
        witness.require_current(worker).is_err(),
        "Equal metadata are not the original sealed owner"
    );
    *scope.lifetime.lock().unwrap() = ServiceLifetime::Active(Arc::clone(&witness.active));
    witness.require_current(worker).unwrap();
    running.close().await.unwrap();
}

#[tokio::test]
async fn bootstrap_checkpoints_refuse_contended_worker_locks_without_waiting() {
    let root = tempfile::tempdir().unwrap();
    let (running, _) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    let scope = worker.local_activation.as_ref().unwrap();
    {
        let _held = worker.store.lock().unwrap();
        assert!(matches!(
            ActiveModeWitness::capture(worker),
            Err(ActiveCheckFailure::Busy("Store"))
        ));
        assert!(matches!(
            witness.require_current(worker),
            Err(ActiveCheckFailure::Busy("Store"))
        ));
    }
    {
        let _held = scope.lifetime.lock().unwrap();
        assert!(ActiveModeWitness::capture(worker).is_err());
        let error = String::from(witness.require_current(worker).unwrap_err());
        assert!(error.contains("mode busy"));
    }
    {
        let _held = worker.unreconciled_tasks.lock().unwrap();
        assert!(ActiveModeWitness::capture(worker).is_err());
        let error = String::from(witness.require_current(worker).unwrap_err());
        assert!(error.contains("registry busy"));
    }
    witness.require_current(worker).unwrap();
    running.close().await.unwrap();
}

#[tokio::test]
async fn original_session_staging_retries_store_contention_and_rechecks_active_authority() {
    let root = tempfile::tempdir().unwrap();
    let (running, live) = active(root.path()).await;
    {
        let worker = &running.service.worker;
        let mut held = Some(worker.store.lock().unwrap());
        let witness = retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            let result = ActiveModeWitness::capture(worker);
            drop(held.take());
            result
        })
        .unwrap();
        witness.require_current(worker).unwrap();

        let mut held = Some(worker.store.lock().unwrap());
        let mut attempts = 0;
        let error = retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            attempts += 1;
            let result = witness.require_current(worker);
            if held.take().is_some() {
                live.store(false, Ordering::Release);
            }
            result
        })
        .unwrap_err();
        assert_ne!(error, "Bootstrap Store busy");
        assert_eq!(attempts, 2);
        live.store(true, Ordering::Release);
    }
    running.close().await.unwrap();
}

#[tokio::test]
async fn original_session_staging_waits_for_a_worker_store_commit() {
    let root = tempfile::tempdir().unwrap();
    let (running, _) = active(root.path()).await;
    let worker = &running.service.worker;
    std::thread::scope(|threads| {
        let (ready, held) = std::sync::mpsc::sync_channel(0);
        threads.spawn(move || {
            let _store = worker.store.lock().unwrap();
            ready.send(()).unwrap();
            // A real keeper self-submit exhausted the prior two-second wait.
            std::thread::sleep(Duration::from_millis(2200));
        });
        held.recv().unwrap();
        let mut observed_busy = false;
        let witness = retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            let result = ActiveModeWitness::capture(worker);
            observed_busy |= matches!(result, Err(ActiveCheckFailure::Busy("Store")));
            result
        })
        .unwrap();
        assert!(observed_busy);
        witness.require_current(worker).unwrap();
    });
    running.close().await.unwrap();
}

#[tokio::test]
async fn bootstrap_rejects_recovery_and_stopping_and_keeps_store_unchanged() {
    let root = tempfile::tempdir().unwrap();
    let (running, _) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    let before = worker.store().unwrap().state_backup_authority().unwrap();
    let mut changed = ActiveModeWitness {
        active: Arc::clone(&witness.active),
        authority: witness.authority.clone(),
    };
    changed.authority.authority_id = uuid::Uuid::new_v4().to_string();
    assert!(changed.require_current(worker).is_err());
    worker
        .unreconciled_tasks
        .lock()
        .unwrap()
        .insert("unknown-task".into(), "unknown outcome".into());
    assert!(witness.require_current(worker).is_err());
    worker.unreconciled_tasks.lock().unwrap().clear();
    worker.stop.store(true, Ordering::Release);
    assert!(witness.require_current(worker).is_err());
    worker.stop.store(false, Ordering::Release);
    witness.require_current(worker).unwrap();
    assert_eq!(
        worker.store().unwrap().state_backup_authority().unwrap(),
        before
    );
    running.close().await.unwrap();
}

#[tokio::test]
async fn staging_retries_mode_and_recovery_contention_without_changing_the_sealed_owner() {
    let root = tempfile::tempdir().unwrap();
    let (running, _) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    let before = worker.store().unwrap().state_backup_authority().unwrap();
    let scope = worker.local_activation.as_ref().unwrap();
    {
        let mut held = Some(scope.lifetime.lock().unwrap());
        let mut attempts = 0;
        retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            attempts += 1;
            let result = witness.require_current(worker);
            if attempts == 1 {
                assert!(matches!(result, Err(ActiveCheckFailure::Busy("mode"))));
                drop(held.take());
            }
            result
        })
        .unwrap();
        assert_eq!(attempts, 2);
    }
    {
        let mut held = Some(worker.unreconciled_tasks.lock().unwrap());
        let mut attempts = 0;
        retry_staging_checks(ORIGINAL_SESSION_STORE_WAIT, || {
            attempts += 1;
            let result = witness.require_current(worker);
            if attempts == 1 {
                assert!(matches!(
                    result,
                    Err(ActiveCheckFailure::Busy("recovery registry"))
                ));
                drop(held.take());
            }
            result
        })
        .unwrap();
        assert_eq!(attempts, 2);
    }
    assert_eq!(
        worker.store().unwrap().state_backup_authority().unwrap(),
        before
    );
    running.close().await.unwrap();
}

#[tokio::test]
async fn execution_domain_is_initialized_once_and_reads_do_not_block_active_checks() {
    let root = tempfile::tempdir().unwrap();
    let (running, live) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    let original = worker
        .execution_domain
        .get()
        .expect("Startup initialized domain");
    let authority = worker.store().unwrap().state_backup_authority().unwrap();
    assert!(worker
        .initialize_startup(false, || panic!(
            "Repeated initialization must stop before effects"
        ))
        .is_err());
    assert_eq!(
        worker.store().unwrap().state_backup_authority().unwrap(),
        authority
    );
    std::thread::scope(|threads| {
        let (ready, held) = std::sync::mpsc::sync_channel(0);
        let (release, wait) = std::sync::mpsc::sync_channel(0);
        threads.spawn(move || {
            let reader = worker.execution_domain.get().unwrap();
            ready.send(()).unwrap();
            wait.recv().unwrap();
            assert!(std::ptr::eq(reader, worker.execution_domain.get().unwrap()));
        });
        held.recv().unwrap();
        // Process creation/physical observations may retain a reference while
        // updater SQL checks the same original immutable execution domain.
        assert!(std::ptr::eq(
            original,
            worker.execution_domain.get().unwrap()
        ));
        assert!(worker.execution_domain.set(None).is_err());
        assert!(std::ptr::eq(
            original,
            worker.execution_domain.get().unwrap()
        ));
        witness.require_current(worker).unwrap();
        release.send(()).unwrap();
    });
    live.store(false, Ordering::Release);
    assert!(witness.require_current(worker).is_err());
    live.store(true, Ordering::Release);
    running.close().await.unwrap();
}

#[test]
fn busy_domain_checkpoint_stays_nonblocking_and_staging_has_a_finite_budget() {
    let domain = Mutex::new(());
    let _held = domain.lock().unwrap();
    assert!(matches!(
        try_bootstrap_lock(&domain, "execution domain"),
        Err(ActiveCheckFailure::Busy("execution domain"))
    ));
    let started = Instant::now();
    let error = retry_staging_checks(Duration::from_millis(30), || {
        try_bootstrap_lock(&domain, "execution domain").map(drop)
    })
    .unwrap_err();
    assert_eq!(error, "Bootstrap execution domain busy");
    assert!(started.elapsed() >= Duration::from_millis(30));
}

#[test]
fn poisoned_domain_is_not_retried_as_contention() {
    let domain = Mutex::new(());
    let _ = std::panic::catch_unwind(|| {
        let _held = domain.lock().unwrap();
        panic!("fixture poisons its private mutex");
    });
    let mut attempts = 0;
    let error = retry_staging_checks(Duration::from_secs(1), || {
        attempts += 1;
        try_bootstrap_lock(&domain, "execution domain").map(drop)
    })
    .unwrap_err();
    assert_eq!(attempts, 1);
    assert_eq!(error, "Bootstrap execution domain poisoned");
}

#[tokio::test]
async fn admission_uses_already_locked_store_and_rechecks_live_authority() {
    let root = tempfile::tempdir().unwrap();
    let (running, live) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    {
        // The admission holds this guard before acquiring updater SQL. The
        // ordinary checker would self-contend; the guard-aware one must not.
        let state = worker.store.lock().unwrap();
        assert!(matches!(
            witness.require_current(worker),
            Err(ActiveCheckFailure::Busy("Store"))
        ));
        witness.require_with_store(worker, &state).unwrap();
        live.store(false, Ordering::Release);
        assert!(witness.require_with_store(worker, &state).is_err());
        live.store(true, Ordering::Release);
        worker.stop.store(true, Ordering::Release);
        assert!(witness.require_with_store(worker, &state).is_err());
        worker.stop.store(false, Ordering::Release);
        witness.require_with_store(worker, &state).unwrap();
    }
    witness.require_current(worker).unwrap();
    running.close().await.unwrap();
}

#[tokio::test]
async fn spawned_publication_keeps_store_through_the_final_live_check() {
    let root = tempfile::tempdir().unwrap();
    let (running, live) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    let mut checks = 0;
    let timings = BootstrapStoreTimings::default();
    assert_eq!(timings.snapshot(), serde_json::json!({}));
    with_locked_bootstrap_store(
        worker,
        &timings,
        "bootstrap_publish_spawned",
        "fixture",
        |state| {
            checks += 1;
            witness
                .require_with_store(worker, state)
                .map_err(String::from)
        },
        |validate| {
            validate().unwrap();
            // Simulate another Store user arriving after the durable write.
            std::thread::scope(|scope| {
                scope
                    .spawn(|| {
                        assert!(matches!(
                            worker.store.try_lock(),
                            Err(TryLockError::WouldBlock)
                        ))
                    })
                    .join()
                    .unwrap();
            });
            validate().unwrap();
            live.store(false, Ordering::Release);
            assert!(validate().is_err());
        },
    )
    .unwrap();
    assert_eq!(checks, 4);
    let snapshot = timings.snapshot();
    let sample = &snapshot["publish_spawned"];
    assert_eq!(sample["released"], true);
    assert_eq!(sample["operationEntered"], true);
    assert!(sample["waitMs"].is_u64() && sample["heldMs"].is_u64());
    assert_eq!(sample.as_object().unwrap().len(), 4);
    assert!(snapshot.get("admission").is_none());
    live.store(true, Ordering::Release);
    witness.require_current(worker).unwrap();
    running.close().await.unwrap();
}

#[tokio::test]
async fn rejected_store_checkpoint_skips_publication_and_releases_store() {
    let root = tempfile::tempdir().unwrap();
    let (running, live) = active(root.path()).await;
    let worker = &running.service.worker;
    let witness = ActiveModeWitness::capture(worker).unwrap();
    let timings = BootstrapStoreTimings::default();
    // Entering a callback does not assert that its inner work succeeded.
    let inner = with_locked_bootstrap_store(
        worker,
        &timings,
        "bootstrap_admission",
        "fixture",
        |_| Ok(()),
        |_| Err::<(), _>("inner failure"),
    )
    .unwrap();
    assert_eq!(inner, Err("inner failure"));
    let first = timings.snapshot();
    assert_eq!(first["admission"]["operationEntered"], true);
    live.store(false, Ordering::Release);
    let refused: Result<()> = with_locked_bootstrap_store(
        worker,
        &timings,
        "bootstrap_publish_spawned",
        "fixture",
        |state| {
            witness
                .require_with_store(worker, state)
                .map_err(String::from)
        },
        |_| panic!("publication entered after losing Active"),
    );
    assert!(refused.is_err());
    let snapshot = timings.snapshot();
    assert_eq!(snapshot["admission"], first["admission"]);
    assert_eq!(snapshot["publish_spawned"]["released"], true);
    assert_eq!(snapshot["publish_spawned"]["operationEntered"], false);
    live.store(true, Ordering::Release);
    witness.require_current(worker).unwrap();
    running.close().await.unwrap();
}
