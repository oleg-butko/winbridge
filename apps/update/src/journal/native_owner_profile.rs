//! Paired startup measurements on disposable SQLite backups, never on a live
//! installation. No supervisor transition, process, IPC or runtime effect.
use super::*;
use std::{io::Write, time::Instant};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    schema_version: u16,
    directory: PathBuf,
    database_sha256: String,
    update_id: String,
    launch_id: String,
    previous_update_id: String,
    proof: PathBuf,
}

#[test]
#[ignore = "Explicit pinned cold-copy input; disposable owner comparison only"]
fn existing_owner_comparison_preserves_history_on_disposable_backups() {
    let input_path = PathBuf::from(
        std::env::var_os("WINBRIDGE_JOURNAL_STARTUP_PROFILE").expect("Explicit input required"),
    );
    let input: Input = serde_json::from_slice(&crate::read(&input_path, 65536).unwrap()).unwrap();
    assert_eq!(input.schema_version, 1);
    let directory = input.directory.canonicalize().unwrap();
    assert_eq!(directory.file_name().unwrap(), "journal-read-copy");
    let database = directory.join("updates.sqlite");
    let digest = || crate::sha256(&crate::read(&database, 256 * 1024 * 1024).unwrap());
    assert_eq!(digest(), input.database_sha256);
    assert!(!directory.join("owner.lock").exists());
    let before = UpdateJournal::supervisor_snapshot(&directory, &input.launch_id).unwrap();
    assert_eq!(before.0.schema_version, UPDATE_SCHEMA_VERSION);
    assert_eq!(before.1.spec.update_id, input.update_id);
    let cold = connection(&database, true).unwrap();
    assert!(matches!(
        activation_finalization::read(&cold, &input.previous_update_id)
            .unwrap()
            .unwrap()
            .1
            .state,
        crate::activation::finalization::ActivationFinalizationState::Confirmed { .. }
    ));
    let mut samples = Vec::new();
    for round in 0..3 {
        // AB/BA/AB: every sample gets an independent consistent backup. VACUUM
        // INTO writes only its new destination, using SQLite's snapshot logic.
        for combined in if round % 2 == 0 {
            [false, true]
        } else {
            [true, false]
        } {
            let sample = directory
                .parent()
                .unwrap()
                .join(format!("journal-owner-{round}-{combined}"));
            fs::create_dir(&sample).unwrap();
            let copy = sample.join("updates.sqlite");
            cold.execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
                .unwrap();
            let c = connection(&copy, false).unwrap();
            c.execute_batch("PRAGMA journal_mode=WAL").unwrap();
            drop(c);
            let baseline = UpdateJournal::supervisor_snapshot(&sample, &input.launch_id).unwrap();
            assert_eq!(baseline, before);
            assert!(!sample.join("owner.lock").exists());
            let loads = activation_controller::graph_loads();
            let began = Instant::now();
            let (mut journal, authority) = if combined {
                UpdateJournal::open_existing_owned(&sample, &before.0.scope_sha256).unwrap()
            } else {
                let mut j = UpdateJournal::open(&sample, &before.0.scope_sha256).unwrap();
                let a = j.acquire_owner().unwrap();
                (j, a)
            };
            let elapsed = began.elapsed().as_nanos();
            let prefix_loads = activation_controller::graph_loads() - loads;
            assert_eq!(prefix_loads, if combined { 1 } else { 2 });
            let mut expected = before.0.clone();
            expected.owner_epoch += 1;
            assert_eq!(journal.info().unwrap(), expected);
            assert_eq!(journal.supervisor(&input.launch_id).unwrap(), before.1);
            assert_eq!(journal.get(&input.update_id).unwrap(), before.2);
            check_authority(&journal.connection, &authority).unwrap();
            let owner_epoch = authority.epoch();
            journal.close_owned(&authority).unwrap();
            drop(authority);
            samples.push(serde_json::json!({
                "round":round,"operation":if combined {"existing_owned"} else {"open_then_acquire"},
                "elapsedNs":elapsed,"prefixLoads":prefix_loads,"ownerEpoch":owner_epoch,
                "historyUnchanged":true,"nativeLockReleased":true
            }));
        }
    }
    drop(cold);
    assert_eq!(digest(), input.database_sha256);
    assert!(!directory.join("owner.lock").exists());
    assert_eq!(
        UpdateJournal::supervisor_snapshot(&directory, &input.launch_id).unwrap(),
        before
    );
    let proof = serde_json::json!({
        "schemaVersion":1,"kind":"disposable_journal_owner_profile","passed":true,
        "build":winbridge_protocol::build_identity(),"databaseSha256":input.database_sha256,
        "updateId":input.update_id,"launchId":input.launch_id,
        "previousUpdateId":input.previous_update_id,"installation":before.0,"samples":samples,
        "originalWriterOpened":false,"originalOwnerCreated":false,"disposableCopiesOnly":true,
        "runtimeApplied":false,"networkStarted":false,"supervisorAdvanced":false
    });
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
