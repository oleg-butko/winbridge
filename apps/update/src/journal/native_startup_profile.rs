//! Historical reads on a fresh, verified cold copy. Never open a writer,
//! acquire an owner, resume an update or open the original archived SQLite.
use super::*;
use std::{io::Write, time::Instant};
use winbridge_protocol::update::SupervisorPhase;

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

fn measured<T: Serialize>(
    samples: &mut Vec<serde_json::Value>,
    round: usize,
    operation: &str,
    action: impl FnOnce() -> Result<T>,
) -> T {
    // Each historical measurement must exercise the full cold validation path.
    activation_finalization::reset_cold_sample();
    let began = Instant::now();
    let loads = activation_controller::graph_loads();
    let value = action().unwrap();
    let elapsed = began.elapsed().as_nanos();
    samples.push(serde_json::json!({
        "round":round,"operation":operation,"elapsedNs":elapsed,
        "prefixLoads":activation_controller::graph_loads().saturating_sub(loads),
        "resultSha256":crate::sha256(&serde_json::to_vec(&value).unwrap())
    }));
    value
}

#[test]
#[ignore = "Explicit pinned cold-copy input; Windows readonly journal CPU timing only"]
fn historical_journal_reads_keep_validation_without_owner_or_effects() {
    let path = PathBuf::from(
        std::env::var_os("WINBRIDGE_JOURNAL_STARTUP_PROFILE")
            .expect("Explicit local diagnostic input required"),
    );
    let input: Input = serde_json::from_slice(&crate::read(&path, 65536).unwrap()).unwrap();
    assert_eq!(input.schema_version, 1);
    let directory = input.directory.canonicalize().unwrap();
    assert_eq!(directory.file_name().unwrap(), "journal-read-copy");
    let database = directory.join("updates.sqlite");
    let digest = || crate::sha256(&crate::read(&database, 256 * 1024 * 1024).unwrap());
    assert_eq!(digest(), input.database_sha256);
    assert!(!directory.join("owner.lock").exists());
    let mut samples = Vec::new();
    let mut reference = None;
    for round in 0..3 {
        let mut c = connection(&database, true).unwrap();
        let tx = c.transaction().unwrap();
        let base = measured(&mut samples, round, "installation_info", || {
            installation_info(&tx)
        });
        let blocking = measured(&mut samples, round, "finalization_blocking", || {
            activation_finalization::blocking(&tx)
        });
        let full = measured(&mut samples, round, "info", || info(&tx));
        let old = measured(&mut samples, round, "confirmed_finalization", || {
            activation_finalization::read(&tx, &input.previous_update_id)
        });
        let row = measured(&mut samples, round, "supervisor_row", || {
            supervisor::read(&tx, &input.launch_id)
        });
        tx.commit().unwrap();
        drop(c);
        let snapshot = measured(&mut samples, round, "supervisor_snapshot", || {
            UpdateJournal::supervisor_snapshot(&directory, &input.launch_id)
        });
        let update = measured(&mut samples, round, "read_snapshot", || {
            UpdateJournal::read_snapshot(&directory, Some(&input.update_id))
        });
        assert_eq!(base.schema_version, UPDATE_SCHEMA_VERSION);
        assert_eq!(
            base.active_update_id.as_deref(),
            Some(input.update_id.as_str())
        );
        assert_eq!(blocking, None);
        assert_eq!(base, full);
        assert!(matches!(
            old.unwrap().1.state,
            crate::activation::finalization::ActivationFinalizationState::Confirmed { .. }
        ));
        assert_eq!(row.phase, SupervisorPhase::Spawned);
        assert_eq!(row.spec.update_id, input.update_id);
        assert_eq!(snapshot.0, full);
        assert_eq!(snapshot.1, row);
        assert_eq!(snapshot.2.phase, UpdatePhase::Requested);
        assert_eq!(update.0, full);
        assert_eq!(update.1.as_ref(), Some(&snapshot.2));
        let current = serde_json::to_value((&full, &row, &snapshot.2)).unwrap();
        if let Some(reference) = &reference {
            assert_eq!(&current, reference);
        } else {
            reference = Some(current);
        }
    }
    assert_eq!(digest(), input.database_sha256);
    assert!(!directory.join("owner.lock").exists());
    for sample in &samples {
        let expected = if matches!(
            sample["operation"].as_str().unwrap(),
            "installation_info" | "supervisor_row"
        ) {
            0
        } else {
            1
        };
        assert_eq!(
            sample["prefixLoads"], expected,
            "Each complete read validates its own prefix once"
        );
    }
    let proof = serde_json::json!({
        "schemaVersion":1,"kind":"historical_journal_read_profile","passed":true,
        "build":crate::build_identity(),"databaseSha256":input.database_sha256,
        "updateId":input.update_id,"launchId":input.launch_id,
        "previousUpdateId":input.previous_update_id,"samples":samples,
        "snapshot":reference,"writerOpened":false,"ownerCreated":false,
        "physicalGrantCreated":false,"runtimeApplied":false,"networkStarted":false,
        "graphPrefixCounters":true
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
