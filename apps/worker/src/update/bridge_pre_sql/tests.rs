//! Actual own journal/guard with test-only origin; never native creator authority.
use super::*;
use crate::update::bridge_abort::tests::Fixture;
use crate::update_control::OriginalNoAdmissionWorkerOrigin;
fn attempt(f: &Fixture) -> PreSqlWorkerAttempt {
    let binding = SupervisorWorkerBinding {
        context: f.worker.request_context().unwrap(),
        generation: f.worker.generation.clone(),
        build: crate::build_identity(),
        process: winbridge_platform::infrastructure::stamp(std::process::id()).unwrap(),
        config_sha256: "a".repeat(64),
        endpoint: "fixture-only-no-network".into(),
    };
    let challenge = UpdaterBridgePreSqlCleanupV2Challenge {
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
        current_owner: KeeperBridgeOwnerStampV2 {
            owner_id: uuid::Uuid::new_v4().to_string(),
            owner_epoch: 7,
            journal_schema: 26,
        },
    };
    PreSqlWorkerAttempt::new(OriginalPreSqlWorkerGrant::fixture(
        OriginalPreSqlWorkerScope {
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
fn pre_sql_worker_readonly_result_survives_lost_return_without_replacing_nonce() {
    let f = Fixture::new();
    let mut a = attempt(&f);
    let guard = fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap();
    let changes = f.worker.store().unwrap().connection.total_changes();
    let first = f.worker.observe_original_pre_sql_worker(&mut a).unwrap();
    assert_eq!(
        first.challenge_sha256,
        updater_bridge_pre_sql_cleanup_v2_sha256(a.challenge()).unwrap()
    );
    assert_eq!(a.confirmation(), Some(&first));
    assert_eq!(
        f.worker.observe_original_pre_sql_worker(&mut a).unwrap(),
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
    assert_eq!(a.diagnostics()["updaterJournalRead"], false);
    let other = Fixture::new();
    assert!(other
        .worker
        .observe_original_pre_sql_worker(&mut a)
        .is_err());
    assert_eq!(a.confirmation(), Some(&first));
}
#[test]
fn pre_sql_worker_scope_mutations_preserve_first_confirmation_and_never_write() {
    for fault in 0..7 {
        let f = Fixture::new();
        let mut a = attempt(&f);
        let first = f.worker.observe_original_pre_sql_worker(&mut a).unwrap();
        let changes = f.worker.store().unwrap().connection.total_changes();
        match fault {
            0 => a.scope.origin.binding.generation = uuid::Uuid::new_v4().to_string(),
            1 => a.scope.origin.binding.process.birth = "999".into(),
            2 => a.scope.origin.binding.build.build_id = "foreign".into(),
            3 => a.scope.origin.binding.context.instance_id = "foreign".into(),
            4 => {
                a.scope.origin.binding.context.journal_incarnation =
                    uuid::Uuid::new_v4().to_string()
            }
            5 => a.scope.origin.previous.updater_epoch += 1,
            _ => {
                let other = Fixture::new();
                a.scope.origin.authority =
                    other.worker.store().unwrap().journal_authority().clone();
            }
        }
        assert!(
            f.worker.observe_original_pre_sql_worker(&mut a).is_err(),
            "fault {fault}"
        );
        assert_eq!(a.confirmation(), Some(&first));
        assert_eq!(
            f.worker.store().unwrap().connection.total_changes(),
            changes
        );
        assert!(a.diagnostics()["firstError"].is_string());
    }
}
#[test]
fn pre_sql_worker_active_lease_is_not_released_or_hidden_by_cached_confirmation() {
    for known in [false, true] {
        let f = Fixture::new();
        let mut a = attempt(&f);
        let first = known.then(|| f.worker.observe_original_pre_sql_worker(&mut a).unwrap());
        let guard = fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap();
        let lease = f
            .worker
            .store()
            .unwrap()
            .begin_worker_update(f.spec.clone())
            .unwrap();
        let changes = f.worker.store().unwrap().connection.total_changes();
        assert!(f.worker.observe_original_pre_sql_worker(&mut a).is_err());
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
#[test]
fn pre_sql_worker_changed_guard_is_never_restored_and_known_nonce_is_retained() {
    let f = Fixture::new();
    let mut a = attempt(&f);
    let first = f.worker.observe_original_pre_sql_worker(&mut a).unwrap();
    let path = f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD);
    fs::write(&path, b"changed fixture guard").unwrap();
    assert!(f.worker.observe_original_pre_sql_worker(&mut a).is_err());
    assert_eq!(a.confirmation(), Some(&first));
    assert_eq!(fs::read(path).unwrap(), b"changed fixture guard");
}
