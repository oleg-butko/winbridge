//! Real own journal/guard/Worker; test-only grant, synthetic original Active.
//! No network, process spawn, updater SQL or original-session authorization proof.
use super::*;
pub(in crate::update) struct Fixture {
    pub(in crate::update) worker: Arc<Worker>,
    pub(in crate::update) spec: WorkerUpdateSpec,
    pub(in crate::update) previous: WorkerUpdateSpec,
    pub(in crate::update) _root: tempfile::TempDir,
}
impl Fixture {
    pub(in crate::update) fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        fs::create_dir(&source).unwrap();
        let cfg=serde_json::from_value(serde_json::json!({"schemaVersion":1,"instanceId":"bridge-abort-worker","nodeId":"test",
            "stateDirectory":root.path().join("state"),"worker":{"keepRunningOnUiExit":true},
            "projects":[{"id":"source","workspaceRoot":source,"allowDirectCommands":true,"maxConcurrentMutations":1,"recipes":[]}]})).unwrap();
        let worker = Worker::open(cfg).unwrap();
        let spec = worker
            .update_source_spec(
                &uuid::Uuid::new_v4().to_string(),
                &uuid::Uuid::new_v4().to_string(),
                7,
                &source,
                (&"a".repeat(64), &"b".repeat(64)),
            )
            .unwrap();
        let mut previous = spec.clone();
        previous.update_id = uuid::Uuid::new_v4().to_string();
        previous.updater_owner_id = uuid::Uuid::new_v4().to_string();
        previous.updater_epoch = 5;
        write_guard(&worker.config.state_directory, &previous, None).unwrap();
        fs::write(
            root.path().join("updater-sqlite-sentinel"),
            b"future updater database; must never open",
        )
        .unwrap();
        Self {
            worker,
            spec,
            previous,
            _root: root,
        }
    }
    fn attempt(&self, no_sql: bool) -> BridgeAbortWorkerAttempt {
        let subject = if no_sql {
            UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {}
        } else {
            UpdaterBridgeAbortCleanupSubject::BeforeSource {
                update_id: self.spec.update_id.clone(),
                owner_id: self.spec.updater_owner_id.clone(),
                owner_epoch: self.spec.updater_epoch,
                updater_journal_schema: 26,
                intent_sha256: "c".repeat(64),
            }
        };
        let challenge = UpdaterBridgeAbortCleanupChallenge {
            challenge_id: uuid::Uuid::new_v4().to_string(),
            abort: UpdaterBridgeAbortBinding {
                request_id: uuid::Uuid::new_v4().to_string(),
                session_id: uuid::Uuid::new_v4().to_string(),
                launch_id: uuid::Uuid::new_v4().to_string(),
                envelope_sha256: "d".repeat(64),
            },
            updater: winbridge_platform::infrastructure::stamp(std::process::id()).unwrap(),
            subject,
        };
        BridgeAbortWorkerAttempt::new(OriginalBridgeAbortWorkerGrant::fixture(
            OriginalBridgeAbortWorkerScope {
                worker: self.worker.clone(),
                challenge,
                expected: (!no_sql).then(|| self.spec.clone()),
                previous: Some(self.previous.clone()),
                authority: self.worker.store().unwrap().journal_authority().clone(),
                fixture_origin: true,
            },
        ))
        .unwrap()
    }
    fn pending(&self) {
        write_guard(
            &self.worker.config.state_directory,
            &self.spec,
            Some(&self.previous),
        )
        .unwrap();
        self.worker
            .store()
            .unwrap()
            .begin_worker_update(self.spec.clone())
            .unwrap();
    }
}
#[test]
fn original_bridge_worker_absence_confirms_only_its_same_snapshot_and_retains_original_startup_guard(
) {
    for no_sql in [true, false] {
        let f = Fixture::new();
        let mut a = f.attempt(no_sql);
        assert!(f
            .worker
            .observe_original_bridge_abort_worker(&mut a)
            .is_err());
        f.worker.issue_original_bridge_abort_worker(&mut a).unwrap();
        let first = a.confirmation().unwrap().clone();
        assert!(first.lease.is_none());
        assert!(f.worker.issue_original_bridge_abort_worker(&mut a).is_err());
        assert_eq!(
            f.worker
                .observe_original_bridge_abort_worker(&mut a)
                .unwrap(),
            Some(first)
        );
        assert_eq!(
            read_guard(&f.worker.config.state_directory)
                .unwrap()
                .unwrap()
                .spec,
            f.previous
        );
        assert_eq!(
            fs::read(f._root.path().join("updater-sqlite-sentinel")).unwrap(),
            b"future updater database; must never open"
        );
    }
}
#[test]
fn original_bridge_worker_release_commits_once_and_atomically_restores_original_active_guard() {
    let f = Fixture::new();
    f.pending();
    let mut a = f.attempt(false);
    f.worker.issue_original_bridge_abort_worker(&mut a).unwrap();
    assert_eq!(a.diagnostics()["workerConfirmed"], true);
    let first = a.confirmation().unwrap().clone();
    let release = first.lease.as_ref().unwrap();
    assert_eq!(release.before.phase, WorkerUpdatePhase::SourcePending);
    assert_eq!(release.released_revision, 1);
    assert_eq!(
        read_guard(&f.worker.config.state_directory)
            .unwrap()
            .unwrap()
            .spec,
        f.previous
    );
    assert_eq!(
        f.worker
            .store()
            .unwrap()
            .worker_update_lease(&f.spec.update_id)
            .unwrap()
            .phase,
        WorkerUpdatePhase::Released
    );
    assert!(f.worker.issue_original_bridge_abort_worker(&mut a).is_err());
    assert_eq!(
        f.worker
            .observe_original_bridge_abort_worker(&mut a)
            .unwrap(),
        Some(first)
    );
}
#[test]
fn original_bridge_worker_commit_failure_retains_guard_and_cannot_retry_after_fault_removal() {
    for deferred in [true, false] {
        let f = Fixture::new();
        f.pending();
        let mut a = f.attempt(false);
        if deferred {
            f.worker.store().unwrap().connection.execute_batch("CREATE TABLE worker_abort_fault(id TEXT REFERENCES worker_update_leases(id) DEFERRABLE INITIALLY DEFERRED);CREATE TRIGGER worker_abort_fault_trigger AFTER UPDATE ON worker_update_leases BEGIN INSERT INTO worker_abort_fault VALUES('missing-lease');END;").unwrap();
        } else {
            f.worker.store().unwrap().connection.execute_batch("CREATE TRIGGER worker_abort_fault_trigger BEFORE UPDATE ON worker_update_leases BEGIN SELECT RAISE(IGNORE);END;").unwrap();
        }
        assert!(f.worker.issue_original_bridge_abort_worker(&mut a).is_err());
        assert_eq!(a.expected.is_some(), deferred);
        assert!(f
            .worker
            .observe_original_bridge_abort_worker(&mut a)
            .unwrap()
            .is_none());
        f.worker
            .store()
            .unwrap()
            .connection
            .execute_batch("DROP TRIGGER worker_abort_fault_trigger;")
            .unwrap();
        assert!(f.worker.issue_original_bridge_abort_worker(&mut a).is_err());
        assert_eq!(
            read_guard(&f.worker.config.state_directory)
                .unwrap()
                .unwrap()
                .spec,
            f.spec
        );
        assert_eq!(
            f.worker
                .store()
                .unwrap()
                .worker_update_lease(&f.spec.update_id)
                .unwrap()
                .phase,
            WorkerUpdatePhase::SourcePending
        );
    }
}
#[test]
fn original_bridge_worker_unknown_guard_restore_observes_same_release_without_reissuing_publication(
) {
    let f = Fixture::new();
    f.pending();
    let mut a = f.attempt(false);
    a.fault_restore_before = true;
    assert!(f.worker.issue_original_bridge_abort_worker(&mut a).is_err());
    assert!(a.expected.is_some() && a.restore_issued);
    a.fault_restore_before = false;
    assert!(f
        .worker
        .observe_original_bridge_abort_worker(&mut a)
        .is_err());
    assert_eq!(
        read_guard(&f.worker.config.state_directory)
            .unwrap()
            .unwrap()
            .spec,
        f.spec
    );
    // Manual reconciliation of that exact expected publication, no driver retry.
    write_guard(&f.worker.config.state_directory, &f.previous, Some(&f.spec)).unwrap();
    assert!(f
        .worker
        .observe_original_bridge_abort_worker(&mut a)
        .unwrap()
        .is_some());
    let g = Fixture::new();
    g.pending();
    let mut b = g.attempt(false);
    b.fault_restore_after = true;
    assert!(g.worker.issue_original_bridge_abort_worker(&mut b).is_err());
    b.fault_restore_after = false;
    assert!(g
        .worker
        .observe_original_bridge_abort_worker(&mut b)
        .unwrap()
        .is_some());
}
#[test]
fn original_bridge_worker_refuses_foreign_lease_journal_epoch_and_absence_regression() {
    let f = Fixture::new();
    let mut a = f.attempt(false);
    f.worker.issue_original_bridge_abort_worker(&mut a).unwrap();
    f.pending();
    assert!(f
        .worker
        .observe_original_bridge_abort_worker(&mut a)
        .is_err());
    let mut b = f.attempt(true);
    assert!(f.worker.issue_original_bridge_abort_worker(&mut b).is_err());
    let mut c = f.attempt(false);
    c.scope.expected.as_mut().unwrap().updater_epoch += 1;
    assert!(f.worker.issue_original_bridge_abort_worker(&mut c).is_err());
    let g = Fixture::new();
    let mut d = g.attempt(false);
    g.worker.store().unwrap().begin_authority().unwrap();
    assert!(g.worker.issue_original_bridge_abort_worker(&mut d).is_err());
}

#[test]
fn original_bridge_worker_cold_attempt_cannot_adopt_prior_release_or_another_worker_process() {
    let f = Fixture::new();
    f.pending();
    let mut original = f.attempt(false);
    f.worker
        .issue_original_bridge_abort_worker(&mut original)
        .unwrap();
    let known = original.confirmation().unwrap().clone();
    let mut cold = f.attempt(false);
    cold.scope.challenge = original.scope.challenge.clone();
    assert!(f
        .worker
        .issue_original_bridge_abort_worker(&mut cold)
        .is_err());
    assert!(cold.expected.is_none() && cold.confirmation().is_none());
    assert!(f
        .worker
        .observe_original_bridge_abort_worker(&mut cold)
        .is_err());

    let other = Fixture::new();
    assert!(other
        .worker
        .observe_original_bridge_abort_worker(&mut original)
        .is_err());
    original.process.birth.push('0');
    assert!(f
        .worker
        .observe_original_bridge_abort_worker(&mut original)
        .is_err());
    assert_eq!(original.confirmation(), Some(&known));
    assert_eq!(
        read_guard(&f.worker.config.state_directory)
            .unwrap()
            .unwrap()
            .spec,
        f.previous
    );
}

#[test]
fn original_bridge_worker_reentry_revalidation_only_reads_known_same_receipt_and_guard() {
    for lease in [false, true] {
        let f = Fixture::new();
        if lease {
            f.pending();
        }
        let mut a = f.attempt(!lease);
        assert!(f
            .worker
            .revalidate_completed_bridge_abort_worker(&mut a)
            .is_err());
        f.worker.issue_original_bridge_abort_worker(&mut a).unwrap();
        let known = a.confirmation().unwrap().clone();
        let guard = fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap();
        let restored = a.restore_issued;
        let identity = winbridge_platform::file_identity(
            &File::open(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap(),
        )
        .unwrap();
        let changes = f.worker.store().unwrap().connection.total_changes();
        for _ in 0..2 {
            assert_eq!(
                f.worker
                    .revalidate_completed_bridge_abort_worker(&mut a)
                    .unwrap(),
                known
            );
        }
        assert_eq!(
            f.worker.store().unwrap().connection.total_changes(),
            changes
        );
        assert_eq!(
            fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap(),
            guard
        );
        assert_eq!(a.restore_issued, restored);
        assert_eq!(
            winbridge_platform::file_identity(
                &File::open(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap()
            )
            .unwrap(),
            identity
        );
        if lease {
            // A cached DTO is not permission to publish another guard.
            a.restore_issued = false;
            assert!(f
                .worker
                .revalidate_completed_bridge_abort_worker(&mut a)
                .is_err());
            assert_eq!(
                fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap(),
                guard
            );
        }
    }
}
#[test]
fn original_bridge_worker_reentry_revalidation_refuses_changed_guard_without_restoring_it() {
    for lease in [false, true] {
        let f = Fixture::new();
        if lease {
            f.pending();
        }
        let mut a = f.attempt(!lease);
        f.worker.issue_original_bridge_abort_worker(&mut a).unwrap();
        let known = a.confirmation().unwrap().clone();
        let mut foreign = f.previous.clone();
        foreign.updater_owner_id = uuid::Uuid::new_v4().to_string();
        write_guard(
            &f.worker.config.state_directory,
            &foreign,
            Some(&f.previous),
        )
        .unwrap();
        let changed = fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap();
        let changes = f.worker.store().unwrap().connection.total_changes();
        assert!(f
            .worker
            .revalidate_completed_bridge_abort_worker(&mut a)
            .is_err());
        assert_eq!(a.confirmation(), Some(&known));
        assert_eq!(
            f.worker.store().unwrap().connection.total_changes(),
            changes
        );
        assert_eq!(
            fs::read(f.worker.config.state_directory.join(UPDATE_STARTUP_GUARD)).unwrap(),
            changed
        );
    }
}
