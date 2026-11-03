//! Real guard files/SQL and original Active seal; synthetic keeper/runtime only.
use super::active_tests::{commit, pending};
use super::finalization_service::active::ActiveReadiness;
use super::*;
use std::path::PathBuf;

fn guard(worker: &Worker, spec: &WorkerUpdateSpec) -> PathBuf {
    let path = worker
        .config
        .state_directory
        .join(crate::UPDATE_STARTUP_GUARD);
    std::fs::write(
        &path,
        serde_json::to_vec(&serde_json::json!({"schemaVersion":1,"spec":spec})).unwrap(),
    )
    .unwrap();
    path
}
fn next(worker: &Worker) -> WorkerUpdateSpec {
    worker
        .update_source_spec(
            &uuid::Uuid::new_v4().to_string(),
            &uuid::Uuid::new_v4().to_string(),
            1,
            &worker.config.projects[0].workspace_root,
            (&"2".repeat(64), &"3".repeat(64)),
        )
        .unwrap()
}

#[tokio::test]
async fn active_rotates_exact_old_guard_and_next_sql_lease_without_a_restart_gap() {
    let root = tempfile::tempdir().unwrap();
    let (mut running, owner, _) = pending(root.path()).await;
    let worker = Arc::clone(&running.service.worker);
    let sql = commit(&running, &owner);
    let old = sql.lease().spec.clone();
    let path = guard(&worker, &old);
    let before = std::fs::read(&path).unwrap();
    running
        .seal_active_commit(sql, ActiveReadiness::fixture(owner), || Ok(()))
        .unwrap();
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "Active alone retains the startup barrier"
    );
    let spec = next(&worker);
    let lease = worker.begin_source_update(spec.clone()).unwrap();
    assert_eq!(lease.phase, WorkerUpdatePhase::SourcePending);
    assert_eq!(
        worker
            .store()
            .unwrap()
            .worker_update_lease(&old.update_id)
            .unwrap()
            .phase,
        WorkerUpdatePhase::Released
    );
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["spec"], serde_json::to_value(&spec).unwrap());
    assert!(crate::update::reject_start(&worker.config.state_directory).is_err());
    assert_eq!(
        worker.begin_source_update(spec).unwrap(),
        lease,
        "Retry is the same lease"
    );
    assert!(!std::fs::read_dir(&worker.config.state_directory)
        .unwrap()
        .any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".pending-")));
    drop(worker);
    running.close().await.unwrap();
}

#[tokio::test]
async fn sql_release_without_original_active_seal_cannot_replace_the_guard() {
    let root = tempfile::tempdir().unwrap();
    let (running, owner, _) = pending(root.path()).await;
    let worker = Arc::clone(&running.service.worker);
    let sql = commit(&running, &owner);
    let path = guard(&worker, &sql.lease().spec);
    let before = std::fs::read(&path).unwrap();
    assert!(worker
        .begin_source_update(next(&worker))
        .unwrap_err()
        .contains("startup guard"));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(worker
        .store()
        .unwrap()
        .active_worker_update()
        .unwrap()
        .is_none());
    drop(sql);
    drop(worker);
    running.close().await.unwrap();
}

#[tokio::test]
async fn original_active_cannot_rotate_foreign_guard_or_use_a_dead_keeper() {
    for foreign in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (mut running, owner, live) = pending(root.path()).await;
        let worker = Arc::clone(&running.service.worker);
        let sql = commit(&running, &owner);
        let mut old = sql.lease().spec.clone();
        running
            .seal_active_commit(sql, ActiveReadiness::fixture(owner), || Ok(()))
            .unwrap();
        if foreign {
            old.update_id = uuid::Uuid::new_v4().to_string();
        }
        let path = guard(&worker, &old);
        let before = std::fs::read(&path).unwrap();
        if !foreign {
            live.store(false, Ordering::Release);
        }
        assert!(worker.begin_source_update(next(&worker)).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(worker
            .store()
            .unwrap()
            .active_worker_update()
            .unwrap()
            .is_none());
        drop(worker);
        running.close().await.unwrap();
    }
}

#[tokio::test]
async fn sql_failure_after_guard_rotation_retains_barrier_and_exact_retry() {
    let root = tempfile::tempdir().unwrap();
    let (mut running, owner, _) = pending(root.path()).await;
    let worker = Arc::clone(&running.service.worker);
    let sql = commit(&running, &owner);
    let path = guard(&worker, &sql.lease().spec);
    running
        .seal_active_commit(sql, ActiveReadiness::fixture(owner), || Ok(()))
        .unwrap();
    worker.store().unwrap().connection.execute_batch("CREATE TRIGGER deny_next BEFORE INSERT ON worker_update_leases BEGIN SELECT RAISE(ABORT, 'injected'); END;").unwrap();
    let spec = next(&worker);
    assert!(worker.begin_source_update(spec.clone()).is_err());
    assert!(worker
        .store()
        .unwrap()
        .active_worker_update()
        .unwrap()
        .is_none());
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["spec"], serde_json::to_value(&spec).unwrap());
    assert!(crate::update::reject_start(&worker.config.state_directory).is_err());
    worker
        .store()
        .unwrap()
        .connection
        .execute_batch("DROP TRIGGER deny_next")
        .unwrap();
    worker.begin_source_update(spec).unwrap();
    drop(worker);
    running.close().await.unwrap();
}
