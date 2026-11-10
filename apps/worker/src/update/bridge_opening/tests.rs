//! Actual own Worker/SQLite/guard; test-only scope, no native session permission.
use super::*;
use crate::update::bridge_abort::tests::Fixture;
use crate::update_control::OriginalNoAdmissionWorkerOrigin;
fn attempt(f: &Fixture) -> OpeningWorkerAttempt {
    let binding = SupervisorWorkerBinding {
        context: f.worker.request_context().unwrap(),
        generation: f.worker.generation.clone(),
        build: crate::build_identity(),
        process: winbridge_platform::infrastructure::stamp(std::process::id()).unwrap(),
        config_sha256: "a".repeat(64),
        endpoint: "fixture-only-no-network".into(),
    };
    let challenge = UpdaterBridgeOpeningCleanupV2Challenge {
        challenge_id: uuid::Uuid::new_v4().to_string(),
        closing_id: uuid::Uuid::new_v4().to_string(),
        abort: UpdaterBridgeAbortBinding {
            request_id: uuid::Uuid::new_v4().to_string(),
            session_id: uuid::Uuid::new_v4().to_string(),
            launch_id: uuid::Uuid::new_v4().to_string(),
            envelope_sha256: "b".repeat(64),
        },
        creation_sha256: "c".repeat(64),
        updater: binding.process.clone(),
        updater_journal_schema: 26,
        opening: KeeperBridgeOpeningReceiptV2 {
            installation_id: uuid::Uuid::new_v4().to_string(),
            scope_sha256: "d".repeat(64),
            before: KeeperBridgeOwnerStampV2 {
                owner_id: uuid::Uuid::new_v4().to_string(),
                owner_epoch: 7,
                journal_schema: 26,
            },
            current: KeeperBridgeOwnerStampV2 {
                owner_id: uuid::Uuid::new_v4().to_string(),
                owner_epoch: 8,
                journal_schema: 26,
            },
            phase: KeeperBridgeOpeningPhaseV2::Claimed,
            before_history_sha256: "e".repeat(64),
            current_history_sha256: "e".repeat(64),
        },
    };
    OpeningWorkerAttempt::new(OriginalOpeningWorkerGrant::fixture(
        OriginalOpeningWorkerScope {
            challenge,
            origin: OriginalNoAdmissionWorkerOrigin {
                worker: f.worker.clone(),
                binding,
                previous: f.previous.clone(),
                authority: f.worker.store().unwrap().journal_authority().clone(),
                fixture_origin: true,
            },
        },
    ))
}
#[test]
fn opening_worker_confirmation_is_read_only_and_keeps_the_same_observation_after_lost_return() {
    let f = Fixture::new();
    let mut a = attempt(&f);
    let guard = fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap();
    let changes = f.worker.store().unwrap().connection.total_changes();
    let first = f.worker.observe_original_opening_worker(&mut a).unwrap();
    assert_eq!(a.confirmation(), Some(&first));
    assert_eq!(a.challenge(), &a.scope.challenge);
    assert_eq!(
        f.worker.observe_original_opening_worker(&mut a).unwrap(),
        first
    );
    assert_eq!(
        f.worker.store().unwrap().connection.total_changes(),
        changes
    );
    assert_eq!(
        fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap(),
        guard
    );
    assert_eq!(
        fs::read(f._root.path().join("updater-sqlite-sentinel")).unwrap(),
        b"future updater database; must never open"
    );
    assert_eq!(a.diagnostics()["workerWritesIssued"], false);
    let other = Fixture::new();
    assert!(other
        .worker
        .observe_original_opening_worker(&mut a)
        .is_err());
    assert_eq!(a.confirmation(), Some(&first));
}
#[test]
fn opening_worker_changed_guard_and_worker_scope_never_restore_or_replace_known_confirmation() {
    let f = Fixture::new();
    let mut a = attempt(&f);
    let first = f.worker.observe_original_opening_worker(&mut a).unwrap();
    let path = f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD);
    fs::write(&path, b"changed fixture guard").unwrap();
    assert!(f.worker.observe_original_opening_worker(&mut a).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"changed fixture guard");
    assert_eq!(a.confirmation(), Some(&first));
    a.scope.origin.binding.generation = uuid::Uuid::new_v4().to_string();
    assert!(f.worker.observe_original_opening_worker(&mut a).is_err());
    assert_eq!(a.confirmation(), Some(&first));
    assert!(a.diagnostics()["firstError"].is_string());
}

#[test]
fn opening_worker_active_lease_refuses_confirmation_without_release_or_guard_publication() {
    for known in [false, true] {
        let f = Fixture::new();
        let mut a = attempt(&f);
        let first = known.then(|| f.worker.observe_original_opening_worker(&mut a).unwrap());
        let guard = fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap();
        let lease = f
            .worker
            .store()
            .unwrap()
            .begin_worker_update(f.spec.clone())
            .unwrap();
        let changes = f.worker.store().unwrap().connection.total_changes();
        assert!(f.worker.observe_original_opening_worker(&mut a).is_err());
        assert_eq!(a.confirmation(), first.as_ref());
        assert_eq!(
            f.worker
                .store()
                .unwrap()
                .worker_update_lease(&f.spec.update_id)
                .unwrap(),
            lease
        );
        assert_eq!(
            f.worker.store().unwrap().connection.total_changes(),
            changes
        );
        assert_eq!(
            fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap(),
            guard
        );
    }
}
