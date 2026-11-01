//! Opt-in readonly experiment on a completed owned-test runtime archive.
//! This cannot bind a running identity, enter Active or open either journal.
use super::*;
use serde::Deserialize;
use std::{fs, io::Write, time::Instant};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Reference {
    schema_version: u16,
    archived_run: String,
    source_report_sha256: String,
    archive_directory: PathBuf,
    archive_plan_sha256: String,
    manifest_sha256: String,
    target_source_commit: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    schema_version: u16,
    reference: Reference,
    proof: PathBuf,
}

#[test]
#[ignore = "Explicit completed runtime archive and proof output; readonly Windows timing only"]
fn archived_runtime_serial_and_parallel_keep_identical_full_content_checks() {
    let input: Input = serde_json::from_slice(
        &crate::read(
            &PathBuf::from(
                std::env::var_os("WINBRIDGE_RUNTIME_REVALIDATION_INPUT")
                    .expect("Explicit native input required"),
            ),
            65536,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(input.schema_version, 1);
    let r = &input.reference;
    assert_eq!(r.schema_version, 1);
    let archive = &r.archive_directory;
    let id = archive
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix("runtime-archive-")
        .expect("Only retained owned-test archives");
    assert_eq!(uuid::Uuid::parse_str(id).unwrap().to_string(), id);
    for sha in [
        &r.source_report_sha256,
        &r.archive_plan_sha256,
        &r.manifest_sha256,
    ] {
        assert!(winbridge_core::update::valid_hash(sha, &[64]));
    }
    let plan_bytes = crate::read(&archive.join("plan.json"), 1024 * 1024).unwrap();
    assert_eq!(crate::sha256(&plan_bytes), r.archive_plan_sha256);
    let plan: serde_json::Value = serde_json::from_slice(&plan_bytes).unwrap();
    assert_eq!(plan["kind"], "winbridge_test_runtime_archive");
    assert_eq!(plan["schemaVersion"], 1);
    assert_eq!(
        plan["archiveDirectory"],
        serde_json::to_value(archive).unwrap()
    );
    assert_eq!(plan["entries"].as_array().unwrap().len(), 10);
    let complete: serde_json::Value =
        serde_json::from_slice(&crate::read(&archive.join("complete.json"), 65536).unwrap())
            .unwrap();
    assert_eq!(complete["passed"], true);
    assert_eq!(complete["oldPathsNotRewritten"], true);
    assert_eq!(complete["planSha256"], r.archive_plan_sha256);
    assert_eq!(complete["entries"], 10);
    let manifest_bytes = crate::read(&archive.join(MANIFEST_NAME), MAX_MANIFEST_BYTES).unwrap();
    assert_eq!(crate::sha256(&manifest_bytes), r.manifest_sha256);
    let manifest: InstalledSetManifest = serde_json::from_slice(&manifest_bytes).unwrap();
    assert_eq!(
        manifest.artifacts[0]
            .descriptor
            .build
            .source_commit
            .as_deref(),
        Some(r.target_source_commit.as_str())
    );
    let set =
        pin_installed_set(archive, &manifest.installation_id, &manifest.scope_sha256).unwrap();
    let before = set.observation().clone();
    let expected_bytes: u64 =
        before.images.iter().map(|i| i.bytes).sum::<u64>() + 2 * before.manifest_file.bytes;
    let mut samples = Vec::new();
    // Alternate order to avoid assigning all cache warm-up to one algorithm.
    // Pin construction already validated every file before measurement.
    for round in 0..3 {
        let modes = if round % 2 == 0 {
            ["serial", "parallel"]
        } else {
            ["parallel", "serial"]
        };
        for mode in modes {
            let counters = crate::artifact::hash_counters();
            let started = Instant::now();
            if mode == "serial" {
                set.revalidate_using(|images| images.iter().try_for_each(revalidation::image))
                    .unwrap();
            } else {
                set.revalidate().unwrap();
            }
            let elapsed_ns = started.elapsed().as_nanos();
            let after = crate::artifact::hash_counters();
            let delta: [u64; 3] =
                std::array::from_fn(|i| after[i].checked_sub(counters[i]).unwrap());
            assert_eq!(
                delta[0], 6,
                "Both algorithms must hash four images and the manifest twice"
            );
            assert_eq!(delta[1], expected_bytes);
            let sample = serde_json::json!({"round":round,"mode":mode,"elapsedNs":elapsed_ns,
                "processHashCallsDelta":delta[0],"processHashBytesDelta":delta[1],"processHashNsDelta":delta[2]});
            eprintln!("WinBridge runtime revalidation {sample}");
            samples.push(sample);
        }
    }
    assert_eq!(set.observation(), &before);
    assert_eq!(
        crate::sha256(&crate::read(&archive.join("plan.json"), 1024 * 1024).unwrap()),
        r.archive_plan_sha256
    );
    assert_eq!(
        crate::sha256(&crate::read(&archive.join(MANIFEST_NAME), MAX_MANIFEST_BYTES).unwrap()),
        r.manifest_sha256
    );
    let proof = serde_json::json!({"schemaVersion":1,"kind":"runtime_revalidation_native_proof","platform":"windows",
        "benchmarkBuild":winbridge_protocol::build_identity(),"reference":r,"runtimeManifest":manifest,
        "images":before.images,"manifestBytes":before.manifest_file.bytes,"samples":samples,
        "allChecksPassed":true,"processWideHashDurations":true,"archiveUnchanged":true,
        "runtimeApplied":false,"installedRuntimeApplied":false,"windowsOpened":false,"networkStarted":false,
        "liveAdmissionProved":false,"bootstrapCreationProved":false});
    winbridge_platform::require_safe_path(&input.proof).unwrap();
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&input.proof)
        .unwrap();
    output
        .write_all(&serde_json::to_vec_pretty(&proof).unwrap())
        .unwrap();
    output.sync_all().unwrap();
}
