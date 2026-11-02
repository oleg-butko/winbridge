//! Real current-schema SQLite views; metadata validation, no process authority.
#[path = "support/pipeline_reply.rs"]
mod pipeline_reply;
use winbridge_protocol::update::*;
use winbridge_update::journal::UpdateJournal;

fn fixture(version: u16) -> (String, SupervisorRequest, SupervisorResponse) {
    let temp = tempfile::tempdir().unwrap();
    let mut journal = UpdateJournal::open(temp.path(), &"a".repeat(64)).unwrap();
    let owner = journal.acquire_owner().unwrap();
    let info = journal.info().unwrap();
    let expected = UpdateInstallationPin {
        installation_id: info.installation_id,
        scope_sha256: info.scope_sha256,
        worker_build_id: "fixture".into(),
        worker_config_sha256: "b".repeat(64),
        baseline_manifest_sha256: "c".repeat(64),
    };
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: "second-observer".into(),
        expected: expected.clone(),
        source: UpdateSourcePin {
            archive_name: "fixture.zip".into(),
            archive_sha256: "d".repeat(64),
            manifest_sha256: "e".repeat(64),
            source_commit: "f".repeat(40),
        },
    };
    let id = journal
        .accept(&owner, &request, &expected)
        .unwrap()
        .update_id;
    use SupervisorAction as A;
    let (action, view) = match version {
        2 => (
            A::ObservePreparation,
            UpdateJournal::preparation_snapshot(temp.path(), &id, false, None),
        ),
        7 => (
            A::ObserveRuntimeBaseline,
            UpdateJournal::runtime_preparation_snapshot(temp.path(), &id, false, None),
        ),
        8 => (
            A::ObserveRuntimePreimages,
            UpdateJournal::preimages_preparation_snapshot(temp.path(), &id, false, None),
        ),
        10 => (
            A::ObserveCandidateHealth,
            UpdateJournal::health_preparation_snapshot(temp.path(), &id, false, None),
        ),
        15 => (
            A::ObserveStateBackup,
            UpdateJournal::backup_preparation_snapshot(temp.path(), &id, false, None),
        ),
        13 => (
            A::ObserveCandidateDrain,
            UpdateJournal::drain_preparation_snapshot(temp.path(), &id, false, None),
        ),
        18 => (
            A::ObserveCandidateSupport,
            UpdateJournal::candidate_support_snapshot(temp.path(), &id, false, None),
        ),
        19 => (
            A::ObserveCompatibleDrain,
            UpdateJournal::compatible_drain_snapshot(temp.path(), &id, false, None),
        ),
        _ => unreachable!(),
    };
    let query = SupervisorRequest {
        contract_version: version,
        launch_id: uuid::Uuid::new_v4().to_string(),
        expected_revision: 3,
        action,
        token: "synthetic-not-for-transport".into(),
        worker_command: None,
    };
    let response = SupervisorResponse {
        contract_version: version,
        launch_id: query.launch_id.clone(),
        record: None,
        error: None,
        worker_control: None,
        preparation: Some(view.unwrap()),
    };
    (id, query, response)
}
#[test]
fn readonly_pipeline_observer_accepts_each_existing_typed_view_and_busy_reply() {
    for version in [2, 7, 8, 10, 13, 15, 18, 19] {
        let (id, q, response) = fixture(version);
        let v = pipeline_reply::validate(&id, &q, response.clone())
            .unwrap()
            .unwrap();
        assert_eq!(v.update.update_id, id);
        let mut busy = response;
        busy.preparation = None;
        assert!(pipeline_reply::validate(&id, &q, busy).unwrap().is_none());
    }
}
#[test]
fn readonly_pipeline_observer_rejects_scope_drift_effect_actions_and_missing_blocks() {
    for version in [2, 7, 8, 10, 13, 15, 18, 19] {
        let (id, q, response) = fixture(version);
        for fault in 0..8 {
            let mut q = q.clone();
            let mut r = response.clone();
            match fault {
                0 => r.contract_version += 1,
                1 => r.launch_id = "foreign".into(),
                2 => r.preparation.as_mut().unwrap().schema_version += 1,
                3 => r.preparation.as_mut().unwrap().update.update_id = "foreign".into(),
                4 => q.action = SupervisorAction::PrepareSource,
                5 => q.worker_command = Some(WorkerUpdateControlCommand::Observe),
                6 => r.error = Some("prior actor failed; preserve its command".into()),
                7 => q.contract_version = 29,
                _ => unreachable!(),
            }
            assert!(pipeline_reply::validate(&id, &q, r).is_err());
        }
        if version != 2 {
            let mut r = response;
            let v = r.preparation.as_mut().unwrap();
            match version {
                7 => v.runtime_baseline = None,
                8 => v.runtime_preimages = None,
                10 => v.candidate_health = None,
                13 => v.candidate_drain = None,
                15 => v.candidate_state_backup = None,
                18 => v.candidate_support = None,
                19 => v.compatible_drain = None,
                _ => unreachable!(),
            }
            assert!(pipeline_reply::validate(&id, &q, r).is_err());
        }
    }
}
