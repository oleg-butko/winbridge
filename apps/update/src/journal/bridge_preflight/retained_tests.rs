//! Explicit genuine SDK25 history; no live origin/Active/Start reconstruction.
use super::*;
use std::io::Write;
use winbridge_protocol::update::{
    keeper_binding_from_receipt, SupervisorWorkerBinding, UpdateSourcePin,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    directory: PathBuf,
    database_sha256: String,
    proof: PathBuf,
}
#[test]
#[ignore = "Explicit pinned cold SDK25 history; rejects stale parent without migration or runtime effects"]
fn genuine_sdk25_history_refuses_retired_parent_owner_before_backup_or_migration() {
    let path = std::env::var_os("WINBRIDGE_BRIDGE_PARENT_COLD_INPUT")
        .expect("Explicit pinned cold-copy input required");
    let input: Input =
        serde_json::from_slice(&crate::read(Path::new(&path), 65536).unwrap()).unwrap();
    let database = input.directory.join("updates.sqlite");
    let original_bytes = crate::read(&database, 256 * 1024 * 1024).unwrap();
    assert_eq!(crate::sha256(&original_bytes), input.database_sha256);
    assert!(!input.directory.join("owner.lock").exists());
    let cold = connection(&database, true).unwrap();
    assert_eq!(schema(&cold).unwrap(), 25);
    let before = info(&cold).unwrap();
    assert!(before.active_update_id.is_none());
    let current_owner: String = cold
        .query_row("SELECT owner FROM installation", [], |r| r.get(0))
        .unwrap();
    let launches = cold
        .prepare("SELECT launch_id FROM keeper_selections ORDER BY launch_id")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .collect::<std::result::Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        launches.len(),
        2,
        "Exact complete two-generation SDK25 history required"
    );
    let mut checks = Vec::new();
    for launch in launches {
        let parent = keeper::read(&cold, &launch).unwrap().unwrap();
        keeper::require_selected_role(&cold, &parent.selected).unwrap();
        let crate::activation::finalization::ActivationFinalizationState::Confirmed { receipt } =
            &parent.finalization.state
        else {
            panic!("Original Active required")
        };
        let b = &parent.finalization.command.binding;
        let old = &b.lifetime_command.binding;
        let keeper = keeper_binding_from_receipt(
            old.update_id.clone(),
            old.launch_id.clone(),
            old.keeper.clone(),
            old.job_name.clone(),
            receipt,
            Some(parent.sha256().unwrap()),
        );
        let worker = SupervisorWorkerBinding {
            context: keeper.context.clone(),
            generation: keeper.generation.clone(),
            build: receipt.compatibility.identity.descriptor.build.clone(),
            process: keeper.worker.clone(),
            config_sha256: receipt.compatibility.worker_config_sha256.clone(),
            endpoint: "SQL component only; no live worker authority".into(),
        };
        let at = now_ms().unwrap();
        let spec = BridgeAdmissionSpec {
            session_id: Uuid::new_v4().to_string(),
            launch_id: Uuid::new_v4().to_string(),
            envelope_sha256: "a".repeat(64),
            request: UpdateRequest {
                contract_version: 1,
                idempotency_key: "retained-parent-preflight-refusal".into(),
                expected: UpdateInstallationPin {
                    installation_id: b.installation_id.clone(),
                    scope_sha256: b.scope_sha256.clone(),
                    worker_build_id: worker.build.build_id.clone(),
                    worker_config_sha256: worker.config_sha256.clone(),
                    baseline_manifest_sha256: b.source_manifest_sha256.clone(),
                },
                source: UpdateSourcePin {
                    archive_name: "next.zip".into(),
                    archive_sha256: "b".repeat(64),
                    manifest_sha256: "c".repeat(64),
                    source_commit: "d".repeat(40),
                },
            },
            worker,
            keeper,
            prepared_at_ms: at,
            startup_deadline_at_ms: at + 20_000,
        };
        spec.require_parent(&cold).unwrap();
        let expected = BridgeParentExpectation {
            owner_id: parent.selected.owner_id.clone().unwrap(),
            owner_epoch: parent.selected.owner_epoch.unwrap(),
        };
        assert!(before.owner_epoch > expected.owner_epoch);
        assert_ne!(current_owner, expected.owner_id);
        let target = tempfile::tempdir().unwrap();
        let copy = target.path().join("updates.sqlite");
        cold.execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
            .unwrap();
        let failure = UpdateJournal::open_existing_for_bridge_admission(
            target.path(),
            &spec,
            &expected,
            25,
            || Ok(()),
        )
        .err()
        .unwrap();
        assert_eq!(failure.error().code, JournalErrorCode::StaleOwner);
        assert!(failure.lease_retained());
        assert!(failure.possible_backup().is_none());
        assert_eq!(
            owner_lock(target.path()).err().unwrap().code,
            JournalErrorCode::OwnerBusy
        );
        let c = connection(&copy, true).unwrap();
        assert_eq!(schema(&c).unwrap(), 25);
        assert_eq!(info(&c).unwrap(), before);
        assert_eq!(keeper::read(&c, &launch).unwrap().as_ref(), Some(&parent));
        assert_eq!(
            c.query_row("SELECT owner FROM installation", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            current_owner
        );
        drop(c);
        drop(failure);
        assert!(owner_lock(target.path()).is_ok());
        checks.push(serde_json::json!({"launchId":launch,"retainedParentEpoch":expected.owner_epoch,"currentEpoch":before.owner_epoch,"refusal":"stale_owner","backupCreated":false,"schemaChanged":false,"ownerChanged":false,"leaseRetainedUntilClose":true}));
    }
    assert_eq!(info(&cold).unwrap(), before);
    assert_eq!(fs::read(&database).unwrap(), original_bytes);
    assert!(!input.directory.join("owner.lock").exists());
    let proof = serde_json::json!({"kind":"genuine_sdk25_parent_preflight_sql_refusal","passed":true,"build":crate::build_identity(),"databaseSha256":input.database_sha256,"installation":before,"checks":checks,"sourceBytesUnchanged":true,"disposableConsistentCopiesOnly":true,"actualLiveWorkerAuthorized":false,"mixedSdkWorkflowProved":false,"runtimeApplied":false,"networkStarted":false,"windowsOpened":false});
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(input.proof)
        .unwrap();
    output
        .write_all(&serde_json::to_vec_pretty(&proof).unwrap())
        .unwrap();
    output.sync_all().unwrap();
}
