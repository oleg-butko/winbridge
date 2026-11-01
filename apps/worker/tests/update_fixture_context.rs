//! Synthetic client metadata only: no supervisor process, IPC or update effects.
#[path = "support/supervisor_client.rs"]
mod supervisor_client;
use serde_json::json;
use winbridge_protocol::update::*;

fn fixture() -> (SupervisorRecord, SupervisorRequest) {
    let token = "a".repeat(64);
    let process = json!({"hostId":"b".repeat(64),"processId":123,"birth":"456","sessionId":1});
    let record: SupervisorRecord = serde_json::from_value(json!({
        "schemaVersion":1,"revision":3,"phase":"active","process":process,
        "ownerId":uuid::Uuid::new_v4().to_string(),"ownerEpoch":2,"updatedAtMs":10,
        "reason":"synthetic Active metadata",
        "spec":{
            "updateId":uuid::Uuid::new_v4().to_string(),"launchId":uuid::Uuid::new_v4().to_string(),
            "parent":process,"parentEpoch":1,"parentOwnerId":uuid::Uuid::new_v4().to_string(),
            "runtimeDirectory":"unused","configPath":"unused","configSha256":"c".repeat(64),
            "imagePath":"unused","imageIdentity":"unused","imageSha256":"d".repeat(64),
            "endpoint":"unused","tokenSha256":winbridge_update::sha256(token.as_bytes()),"acceptedAtMs":1
        }
    })).unwrap();
    let private = SupervisorRequest {
        contract_version: 1,
        launch_id: record.spec.launch_id.clone(),
        expected_revision: 0,
        action: SupervisorAction::Observe,
        token,
        worker_command: None,
    };
    (record, private)
}

#[test]
fn private_client_binds_both_origins_to_the_confirmed_generation() {
    let (record, private) = fixture();
    for (version, action, revision) in [
        (1, SupervisorAction::Observe, 0),
        (15, SupervisorAction::ObserveStateBackup, 3),
    ] {
        let mut p = private.clone();
        p.contract_version = version;
        p.action = action;
        p.expected_revision = revision;
        let client = supervisor_client::Client::bind(&record, p).unwrap();
        let q = client.request(1, SupervisorAction::Stop);
        assert_eq!(q.launch_id, record.spec.launch_id);
        assert_eq!(q.expected_revision, 3);
        assert_eq!(q.token, private.token);
        assert_eq!(q.action, SupervisorAction::Stop);
        assert_eq!(q.contract_version, 1);
        assert!(q.worker_command.is_none());
    }
}

#[test]
fn foreign_nonce_launch_and_unconfirmed_metadata_never_create_a_client() {
    let (record, private) = fixture();
    for fault in 0..11 {
        let mut r = record.clone();
        let mut p = private.clone();
        match fault {
            0 => p.launch_id = uuid::Uuid::new_v4().to_string(),
            1 => p.token = "b".repeat(64),
            2 => p.expected_revision = 4,
            3 => p.action = SupervisorAction::Stop,
            4 => p.contract_version = 15,
            5 => r.phase = SupervisorPhase::Ready,
            6 => r.revision = 4,
            7 => r.process = None,
            8 => p.worker_command = Some(WorkerUpdateControlCommand::Observe),
            9 => r.schema_version = 0,
            10 => p.token.clear(),
            _ => unreachable!(),
        }
        let reason = supervisor_client::Client::bind(&r, p).err().unwrap();
        assert!(!reason.contains(&private.token));
    }
}
