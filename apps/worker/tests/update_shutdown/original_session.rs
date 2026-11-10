//! Native first-scenario parent, distinct from Main32/33 and production support.
use super::*;
use winbridge_platform::infrastructure::PinnedProcess;
#[path = "../support/original_session_phase.rs"]
mod phase_policy;
#[path = "../support/keeper_prefix_projection.rs"]
mod prefix_projection;
#[path = "../support/original_session_signal.rs"]
mod signal_policy;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Candidate {
    pub source: UpdateSourcePin,
    pub archive: PathBuf,
    pub image: PathBuf,
    pub image_sha256: String,
}
impl Candidate {
    pub(super) fn validate(&self) {
        let verified = winbridge_update::archive::verify_archive(
            &self.archive,
            &self.source.archive_sha256,
            &self.source.manifest_sha256,
        )
        .unwrap();
        assert_eq!(verified.source.source_commit, self.source.source_commit);
        assert_eq!(cached_build_sha256(&self.image), self.image_sha256);
        let image = query_image(&self.image, ArtifactRole::Updater).unwrap();
        assert_eq!(image.image.sha256, self.image_sha256);
        assert_eq!(
            image.descriptor.build.source_commit.as_ref(),
            Some(&self.source.source_commit)
        );
        assert_eq!(
            image.descriptor.build.source_manifest_sha256.as_ref(),
            Some(&self.source.manifest_sha256)
        );
        assert!(!image.descriptor.build.source_dirty);
        let support = winbridge_update::bootstrap_support::inspect(&image.image, &image.descriptor)
            .unwrap()
            .unwrap();
        assert_eq!(support.support.updater_journal_schema, 26);
        assert_eq!(support.support.future_schema_bridge_contract, Some(1));
        assert_eq!(support.support.build_flavor, UpdaterBuildFlavor::Validation);
        let reentry =
            winbridge_update::bootstrap_support::inspect_reentry(&image.image, &image.descriptor)
                .unwrap()
                .unwrap();
        assert_eq!(reentry.reentry_contract, Some(2));
        assert_eq!(reentry.updater_journal_schema, 26);
        assert_eq!(reentry.build_flavor, UpdaterBuildFlavor::Validation);
    }
}

fn barrier(path: &Path, extension: &str, sha: &str) {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.with_extension(extension))
        .unwrap();
    f.write_all(sha.as_bytes())
        .and_then(|()| f.sync_all())
        .unwrap();
}

// Data-only retirement evidence, durably closed BEFORE the first SQL26 attempt.
// It can scope OS-empty queries later; it never recreates an owner or custody.
pub(super) fn save_activation_jobs(root: &FixtureLayout, jobs: &[serde_json::Value]) {
    use std::io::Write;
    let path = root.join("original-activation-jobs.json");
    let bytes = serde_json::to_vec_pretty(jobs).unwrap();
    assert!(bytes.len() <= 65536);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .unwrap();
    drop(file);
    let mut marker = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.with_extension("ready"))
        .unwrap();
    marker
        .write_all(winbridge_update::sha256(&bytes).as_bytes())
        .and_then(|()| marker.sync_all())
        .unwrap();
}

pub(super) fn execute(
    input: &GateInput,
    root: &FixtureLayout,
    keeper: &serde_json::Value,
    guardian: &str,
    baseline: &UpdateSourcePin,
) -> serde_json::Value {
    let candidate = input.original_session.as_ref().unwrap();
    let binding: KeeperBinding =
        prefix_projection::binding(keeper).expect("Actual first KeeperStatus binding");
    let selected: winbridge_update::journal::KeeperSelection =
        serde_json::from_value(keeper["selection"].clone()).unwrap();
    assert_eq!(
        selected.selected.owner_epoch,
        Some(5),
        "Original session requires genuine second-generation keeper5"
    );
    assert_eq!(
        keeper["actualNewOwnerAcquired"], false,
        "Final parent must not be advanced by the diagnostic owner probe"
    );
    let keeper_pin = PinnedProcess::live(&binding.coordinator).unwrap();
    keeper_pin.require_job_membership(guardian).unwrap();
    let project = root.join("bootstrap-fixture");
    let image = project.join("winbridge-bridge-fixture.exe");
    fs::copy(&candidate.image, &image).unwrap();
    assert_eq!(
        inspect_image(&image).unwrap().sha256,
        candidate.image_sha256
    );
    let directory = root.runtime().join("update-state");
    write(
        &root.join("original-roots-before.json"),
        &root_records(&directory),
    );
    write(
        &root.join("original-worker-rows-before.json"),
        &journal_rows(&root.join("state/journal.sqlite")),
    );

    let (info, record) =
        UpdateJournal::read_snapshot(&directory, Some(&binding.update_id)).unwrap();
    let previous = record.unwrap();
    assert_eq!(info.schema_version, 25);
    assert_eq!(
        info.owner_epoch, 5,
        "Current SDK25 owner must remain the original selected keeper5"
    );
    let manifest: InstalledSetManifest =
        serde_json::from_slice(&fs::read(root.runtime().join(MANIFEST_NAME)).unwrap()).unwrap();
    let loaded = manifest
        .artifacts
        .iter()
        .find(|a| a.descriptor.role == ArtifactRole::Worker)
        .unwrap();
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: format!("original-session-{}", uuid::Uuid::new_v4()),
        source: candidate.source.clone(),
        expected: UpdateInstallationPin {
            installation_id: info.installation_id,
            scope_sha256: info.scope_sha256,
            worker_build_id: loaded.descriptor.build.build_id.clone(),
            worker_config_sha256: winbridge_update::sha256(
                &fs::read(root.runtime().join("winbridge-worker.local.json")).unwrap(),
            ),
            baseline_manifest_sha256: baseline.manifest_sha256.clone(),
        },
    };
    let mut reentry = request.clone();
    reentry.idempotency_key = previous.request.idempotency_key.clone();
    assert_ne!(
        reentry, previous.request,
        "Real admission conflict requires a changed payload"
    );
    assert_ne!(reentry.idempotency_key, request.idempotency_key);
    let path = project.join("original-trigger.json");
    write(
        &path,
        &json!({"schemaVersion":1,"kind":"winbridge_original_session_validation",
        "projectId":"bootstrap-fixture","image":"winbridge-bridge-fixture.exe",
        "worker":binding.worker,"generation":binding.generation,"firstRequest":request,"reentryRequest":reentry}),
    );
    let trigger_sha = winbridge_update::sha256(&fs::read(&path).unwrap());
    barrier(&path, "ready", &trigger_sha);
    let until = Instant::now() + Duration::from_secs(300);
    let mut seen = std::collections::BTreeSet::new();
    let mut children = Vec::new();
    let mut phases = Vec::new();
    let mut v2_stderr = None;
    let mut abort_sent = false;
    let ready = path.with_extension("result.ready.json");
    while !ready.is_file() {
        assert!(Instant::now()<until,"Original session pending: preserve SAME attempt, partial phase files and owned processes");
        keeper_pin.require_live().unwrap();
        for entry in fs::read_dir(&project).unwrap() {
            let p = entry.unwrap().path();
            let name = p.file_name().unwrap().to_str().unwrap();
            if !phase_policy::belongs_to_trigger(&path, name) || seen.contains(name) {
                continue;
            }
            // Publication is create-new; a concurrent partial frame is not final.
            let Ok(phase) = serde_json::from_slice::<serde_json::Value>(&fs::read(&p).unwrap())
            else {
                continue;
            };
            let step = phase["step"].as_str().unwrap();
            eprintln!(
                "Original session phase {}: {step}; error={}",
                name, phase["error"]
            );
            assert_ne!(
                step, "blocked",
                "Original session blocked with SAME owners retained: {}",
                phase["error"]
            );
            let (field, extension) = match step {
                "wait_guardian_v1" => (Some("v1"), "v1-child-pinned.ready"),
                "wait_guardian_v2" => (Some("v2"), "v2-child-pinned.ready"),
                _ => (None, ""),
            };
            if let Some(field) = field {
                let node = &phase[field];
                let stamp = if field == "v1" {
                    &node["details"]["status"]["process"]
                } else {
                    &node["attempt"]["observed"]["launch"]["process"]
                };
                let stamp: SupervisorProcess = serde_json::from_value(stamp.clone()).unwrap();
                let pin = PinnedProcess::live(&stamp).unwrap();
                pin.require_job_membership(guardian).unwrap();
                pin.require_outside_job(&binding.job_name).unwrap();
                if field == "v2" {
                    let session = node["sessionId"].as_str().unwrap();
                    v2_stderr = Some(
                        root.runtime()
                            .join("update-bridge")
                            .join(session)
                            .join("supervisor/stderr.log"),
                    );
                }
                children.push((stamp, pin));
                barrier(&path, extension, &trigger_sha);
            }
            seen.insert(name.to_owned());
            phases.push(phase);
        }
        if let Some(stderr) = &v2_stderr {
            if !abort_sent && stderr.is_file() {
                let bytes = fs::read(stderr).unwrap();
                assert!(bytes.len() <= 8 * 1024 * 1024);
                let mut signal = false;
                for value in String::from_utf8_lossy(&bytes)
                    .lines()
                    .filter_map(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                {
                    assert!(
                        !signal_policy::opening_failed_after_sql(&value),
                        "Original V2 opening failed before the planned admission conflict: {}",
                        value["message"]
                    );
                    // Published after startup/admit returns; the typed receipt
                    // requires later abort/PrepareCleanup, never this barrier.
                    signal |= signal_policy::failed_sql_returned(&value);
                }
                if signal {
                    barrier(&path, "v2-abort.ready", &trigger_sha);
                    abort_sent = true;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let bytes = fs::read(path.with_extension("result.json")).unwrap();
    let marker: serde_json::Value = serde_json::from_slice(&fs::read(&ready).unwrap()).unwrap();
    assert_eq!(marker["sha256"], winbridge_update::sha256(&bytes));
    let report: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(report["passed"], true);
    assert_eq!(report["triggerSha256"], trigger_sha);
    assert!(abort_sent);
    assert_eq!(children.len(), 2);
    for (_, pin) in &children {
        assert!(pin.exited().unwrap());
    }
    keeper_pin.require_live().unwrap();
    write(&root.join("original-session-observed.json"), &report);
    json!({"report":report,"triggerSha256":trigger_sha,"firstRequest":request,"reentryRequest":reentry,
        "phaseFiles":phases,"children":children.iter().map(|(stamp,_)|stamp).collect::<Vec<_>>(),
        "source":candidate.source,"imageSha256":candidate.image_sha256,"originalKeeperAlive":true,
        "guardianMembershipCheckedBeforeAuthorization":true,"actualNoAdmissionSignalObserved":true,
        "publicInstallEnabled":false,"fullWorkflowProved":false})
}

// Fixture parent only, AFTER actual guardian/activation Job exit. No SDK26
// UpdateJournal constructor, owner claim, migration, live worker callback or grant.
fn root_records(directory: &Path) -> Vec<String> {
    let c = rusqlite::Connection::open_with_flags(
        directory.join("updates.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let mut q=c.prepare("SELECT id,record,key,payload,payload_sha,phase,revision,active FROM updates ORDER BY id").unwrap();
    let rows = q
        .query_map([], |r| {
            let values = (0..8)
                .map(|i| r.get::<_, rusqlite::types::Value>(i))
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(format!("{values:?}"))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    rows
}
pub(super) fn after_owned_exit(root: &FixtureLayout) -> serde_json::Value {
    let directory = root.runtime().join("update-state");
    let before: Vec<String> =
        serde_json::from_slice(&fs::read(root.join("original-roots-before.json")).unwrap())
            .unwrap();
    let after = root_records(&directory);
    assert!(!before.is_empty());
    assert_eq!(before, after);
    let worker_before: (String, usize, usize) =
        serde_json::from_slice(&fs::read(root.join("original-worker-rows-before.json")).unwrap())
            .unwrap();
    let worker_after = journal_rows(&root.join("state/journal.sqlite"));
    assert_eq!(worker_before, worker_after);
    let c = rusqlite::Connection::open_with_flags(
        directory.join("updates.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let schema: i64 = c
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(schema, 26);
    let current: (String, i64) = c
        .query_row(
            "SELECT owner,epoch FROM installation WHERE singleton=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(current.1, 7);
    json!({"schemaVersion":1,"kind":"original_session_after_owned_exit","updaterSchema":schema,
        "currentOwnerId":current.0,"currentOwnerEpoch":current.1,"legacyRootRecordsSha256":winbridge_update::sha256(&serde_json::to_vec(&after).unwrap()),
        "rootCount":after.len(),"rootRecordsUnchanged":true,"workerRows":worker_after,"workerRowsUnchanged":true,
        "sdk25FutureReaderUsed":false,"fixtureReadOnlySqlite":true,"nativeGrantCreated":false})
}
