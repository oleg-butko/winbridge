//! Native first-scenario parent, distinct from Main32/33 and production support.
use super::*;
use winbridge_platform::infrastructure::PinnedProcess;
#[path = "../../src/bootstrap_validation/original_session/mode.rs"]
mod mode;
#[path = "../support/original_session_phase.rs"]
mod phase_policy;
#[path = "../support/keeper_prefix_projection.rs"]
mod prefix_projection;
#[path = "../support/original_session_signal.rs"]
mod signal_policy;
pub(super) use mode::{FirstMode, ReentryMode};

pub(super) fn proof_kind(first: FirstMode, reentry: ReentryMode) -> &'static str {
    match (first, reentry) {
        (FirstMode::NoSqlAttempt, ReentryMode::OpeningConflict) => {
            "original_session_parent5_native_proof"
        }
        (FirstMode::AdmittedBeforeSource, ReentryMode::OpeningConflict) => {
            "original_session_admitted_parent5_native_proof"
        }
        (FirstMode::NoSqlAttempt, ReentryMode::PreSqlAbort) => {
            "original_session_pre_sql_parent5_native_proof"
        }
        (FirstMode::AdmittedBeforeSource, ReentryMode::PreSqlAbort) => {
            "original_session_admitted_pre_sql_parent5_native_proof"
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Candidate {
    #[serde(default)]
    pub first_mode: FirstMode,
    #[serde(default)]
    pub reentry_mode: ReentryMode,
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
        if self.reentry_mode == ReentryMode::PreSqlAbort {
            let pre_sql = winbridge_update::bootstrap_support::inspect_pre_sql_cleanup(
                &image.image,
                &image.descriptor,
            )
            .unwrap()
            .expect("Explicit pre-SQL query3 required");
            assert_eq!(pre_sql.pre_sql_cleanup_contract, Some(2));
            assert_eq!(pre_sql.updater_journal_schema, 26);
            assert_eq!(pre_sql.build_flavor, UpdaterBuildFlavor::Validation);
            println!(
                "Original pre-SQL helper discovery: {}",
                serde_json::to_string(&pre_sql).unwrap()
            );
        }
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
    let mut trigger = json!({"schemaVersion":1,"kind":"winbridge_original_session_validation",
        "projectId":"bootstrap-fixture","image":"winbridge-bridge-fixture.exe",
        "worker":binding.worker,"generation":binding.generation,"firstRequest":request,"reentryRequest":reentry});
    // Old receivers intentionally reject unknown fields. Preserve the original
    // no-SQL wire shape; only the explicit new selector emits its new contract.
    candidate.first_mode.add_to_trigger(&mut trigger).unwrap();
    candidate.reentry_mode.add_to_record(&mut trigger).unwrap();
    write(&path, &trigger);
    let trigger_sha = winbridge_update::sha256(&fs::read(&path).unwrap());
    barrier(&path, "ready", &trigger_sha);
    let until = Instant::now() + Duration::from_secs(300);
    let mut seen = std::collections::BTreeSet::new();
    let mut children = Vec::new();
    let mut phases = Vec::new();
    let mut v1_stderr = None;
    let mut v1_admitted = false;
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
                if field == "v1" && candidate.first_mode == FirstMode::AdmittedBeforeSource {
                    let session = node["sessionId"].as_str().unwrap();
                    v1_stderr = Some(
                        root.runtime()
                            .join("update-bridge")
                            .join(session)
                            .join("supervisor/stderr.log"),
                    );
                }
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
        if let Some(stderr) = &v1_stderr {
            if !v1_admitted && stderr.is_file() {
                let bytes = fs::read(stderr).unwrap();
                assert!(bytes.len() <= 8 * 1024 * 1024);
                let observed = String::from_utf8_lossy(&bytes)
                    .lines()
                    .filter_map(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                    .any(|v| signal_policy::admitted_before_source(&v));
                if observed {
                    barrier(&path, "v1-admitted.ready", &trigger_sha);
                    v1_admitted = true;
                }
            }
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
                    match candidate.reentry_mode {
                        ReentryMode::OpeningConflict => {
                            assert!(
                                !signal_policy::opening_failed_after_sql(&value),
                                "Original V2 opening failed before the planned admission conflict: {}",
                                value["message"]
                            );
                            signal |= signal_policy::failed_sql_returned(&value);
                        }
                        ReentryMode::PreSqlAbort => {
                            assert!(
                                value["state"]["sqlAttempted"] != true,
                                "Pre-SQL child attempted SQL while authorization was withheld"
                            );
                            signal |= signal_policy::pre_sql_receivers_bound(&value);
                        }
                    }
                }
                if signal {
                    let extension = match candidate.reentry_mode {
                        ReentryMode::OpeningConflict => "v2-abort.ready",
                        ReentryMode::PreSqlAbort => "v2-pre-sql-receiver.ready",
                    };
                    barrier(&path, extension, &trigger_sha);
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
    match candidate.first_mode {
        FirstMode::AdmittedBeforeSource => {
            assert_eq!(report["firstMode"], "admitted_before_source")
        }
        FirstMode::NoSqlAttempt => assert!(report
            .get("firstMode")
            .is_none_or(|m| m == "no_sql_attempt")),
    }
    let first = &report["v2"]["previousAttempt"]["closing"]["report"];
    let subject: KeeperBridgeClosingSubject =
        serde_json::from_value(first["subject"].clone()).unwrap();
    assert!(candidate
        .first_mode
        .matches_first_subject(&subject, first["originalOwnerId"].as_str().unwrap()));
    match candidate.reentry_mode {
        ReentryMode::OpeningConflict => {
            assert!(report.get("reentryMode").is_none());
            let opening: KeeperBridgeOpeningReceiptV2 = serde_json::from_value(
                report["v2"]["openingClosing"]["report"]["subject"]["opening"].clone(),
            )
            .unwrap();
            assert!(candidate.first_mode.matches_opening(&opening));
        }
        ReentryMode::PreSqlAbort => verify_pre_sql_result(&report, &binding),
    }
    assert!(abort_sent);
    assert_eq!(
        v1_admitted,
        candidate.first_mode == FirstMode::AdmittedBeforeSource
    );
    assert_eq!(children.len(), 2);
    for (_, pin) in &children {
        assert!(pin.exited().unwrap());
    }
    keeper_pin.require_live().unwrap();
    write(&root.join("original-session-observed.json"), &report);
    let mut result = json!({"report":report,"triggerSha256":trigger_sha,"firstRequest":request,"reentryRequest":reentry,
        "phaseFiles":phases,"children":children.iter().map(|(stamp,_)|stamp).collect::<Vec<_>>(),
        "source":candidate.source,"imageSha256":candidate.image_sha256,"firstMode":candidate.first_mode,"actualV1AdmissionObserved":v1_admitted,"keeperBinding":binding,"originalKeeperAlive":true,
        "guardianMembershipCheckedBeforeAuthorization":true,
        "actualNoAdmissionSignalObserved":candidate.reentry_mode == ReentryMode::OpeningConflict,
        "publicInstallEnabled":false,"fullWorkflowProved":false});
    if candidate.reentry_mode == ReentryMode::PreSqlAbort {
        result["preSqlReceiversObserved"] = json!(true);
        candidate.reentry_mode.add_to_record(&mut result).unwrap();
    }
    result
}

fn verify_pre_sql_result(report: &serde_json::Value, binding: &KeeperBinding) {
    assert_eq!(report["reentryMode"], "pre_sql_abort");
    let v2 = &report["v2"];
    assert_eq!(v2["authorization"]["originalV2GrantHeld"], false);
    assert_eq!(v2["attempt"]["readyObserved"], false);
    assert_eq!(v2["attempt"]["abortIssued"], true);
    assert!(v2["openingClosing"].is_null());
    assert!(v2["openingCleanup"].is_null());
    assert!(v2["openingWorker"].is_null());
    let challenge: UpdaterBridgePreSqlCleanupV2Challenge =
        serde_json::from_value(v2["preSqlCleanup"]["challenge"].clone()).unwrap();
    let worker: UpdaterBridgePreSqlCleanupV2Confirmation =
        serde_json::from_value(v2["fixturePreSqlWorkerConfirmation"].clone()).unwrap();
    let closing: KeeperBridgeClosingV2Observation =
        serde_json::from_value(v2["preSqlClosing"].clone()).unwrap();
    assert_eq!(
        v2["attempt"]["abortObservation"],
        serde_json::to_value(UpdaterBridgeAbortResult::Pending {
            binding: challenge.abort.clone()
        })
        .unwrap()
    );
    assert!(closing.normal_exit_observed && closing.reason.is_none());
    assert_eq!(closing.report.closing_id, challenge.closing_id);
    assert_eq!(closing.report.abort, challenge.abort);
    assert_eq!(closing.report.creation.process, challenge.updater);
    assert_eq!(worker.worker.process, binding.worker);
    assert_eq!(worker.worker.generation, binding.generation);
    assert_eq!(
        serde_json::to_value(&worker.worker.build).unwrap(),
        report["build"]
    );
    assert_eq!(
        worker.challenge_sha256,
        updater_bridge_pre_sql_cleanup_v2_sha256(&challenge).unwrap()
    );
    assert_eq!(
        closing.report.subject,
        KeeperBridgeClosingV2Subject::NoOwnerWrite {
            sql_attempted: false,
            worker_confirmation_sha256: updater_bridge_pre_sql_cleanup_v2_sha256(&worker).unwrap(),
        }
    );
    assert_eq!(
        closing.report_sha256,
        keeper_bridge_closing_v2_report_sha256(&closing.report).unwrap()
    );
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
pub(super) fn after_owned_exit(
    root: &FixtureLayout,
    candidate: &Candidate,
    original: &serde_json::Value,
) -> serde_json::Value {
    let mode = candidate.first_mode;
    let (expected_schema, expected_epoch) = candidate.reentry_mode.final_journal(mode);
    let directory = root.runtime().join("update-state");
    let before: Vec<String> =
        serde_json::from_slice(&fs::read(root.join("original-roots-before.json")).unwrap())
            .unwrap();
    let after = root_records(&directory);
    assert!(!before.is_empty());
    if mode == FirstMode::NoSqlAttempt {
        assert_eq!(before, after);
    } else {
        assert_eq!(
            after.len(),
            before.len() + 1,
            "Exactly one new V1 root is required"
        );
        assert!(
            before.iter().all(|row| after.contains(row)),
            "Previous root bytes changed"
        );
    }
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
    assert_eq!(schema, expected_schema);
    let current: (String, i64) = c
        .query_row(
            "SELECT owner,epoch FROM installation WHERE singleton=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(current.1, expected_epoch);
    if candidate.reentry_mode == ReentryMode::PreSqlAbort {
        let stamp: KeeperBridgeOwnerStampV2 = serde_json::from_value(
            original["report"]["v2"]["preSqlCleanup"]["challenge"]["currentOwner"].clone(),
        )
        .unwrap();
        assert_eq!(current.0, stamp.owner_id);
        assert_eq!(current.1, i64::try_from(stamp.owner_epoch).unwrap());
        assert_eq!(schema, i64::from(stamp.journal_schema));
        let first = &original["report"]["v2"]["previousAttempt"]["closing"]["report"];
        let expected_id = match mode {
            FirstMode::NoSqlAttempt => &first["originalOwnerId"],
            FirstMode::AdmittedBeforeSource => &first["subject"]["ownerId"],
        };
        assert_eq!(expected_id.as_str(), Some(current.0.as_str()));
    }
    let admitted =
        (mode == FirstMode::AdmittedBeforeSource).then(|| read_admitted_root(&c, original));
    json!({"schemaVersion":1,"kind":"original_session_after_owned_exit","updaterSchema":schema,
        "currentOwnerId":current.0,"currentOwnerEpoch":current.1,"legacyRootRecordsSha256":winbridge_update::sha256(&serde_json::to_vec(&before).unwrap()),
        "rootCount":after.len(),"rootRecordsUnchanged":mode == FirstMode::NoSqlAttempt,
        "previousRootCount":before.len(),"previousRootRecordsUnchanged":true,
        "previousRootRows":if mode == FirstMode::AdmittedBeforeSource {Some(&before)} else {None},
        "rootRows":if mode == FirstMode::AdmittedBeforeSource {Some(&after)} else {None},"admittedRoot":admitted,"workerRows":worker_after,"workerRowsUnchanged":true,
        "sdk25FutureReaderUsed":false,"fixtureReadOnlySqlite":true,"nativeGrantCreated":false})
}

// Data-only future row projection AFTER actual owned exit. No SDK26 owner,
// schema constructor, migration, path adoption or native action is available.
fn read_admitted_root(c: &rusqlite::Connection, original: &serde_json::Value) -> serde_json::Value {
    let first = &original["report"]["v2"]["previousAttempt"]["closing"]["report"];
    let report: KeeperBridgeClosingReport = serde_json::from_value(first.clone()).unwrap();
    assert!(FirstMode::AdmittedBeforeSource
        .matches_first_subject(&report.subject, &report.original_owner_id));
    let KeeperBridgeClosingSubject::BeforeSourceAborted {
        update_id,
        owner_id,
        owner_epoch,
        root_record_sha256,
        abort_record_sha256,
        ..
    } = &report.subject
    else {
        unreachable!()
    };
    let (raw, active): (String, i64) = c
        .query_row(
            "SELECT record,active FROM updates WHERE id=?1",
            [update_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let root: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(active, 0);
    assert_eq!(root["phase"], "failed_before_cutover");
    assert_eq!(root["updateId"], *update_id);
    assert_eq!(root["request"], original["firstRequest"]);
    assert_eq!(
        updater_bridge_abort_cleanup_sha256(&root).unwrap(),
        *root_record_sha256
    );
    let raw: String = c
        .query_row(
            "SELECT record FROM update_aborts WHERE id=?1",
            [update_id],
            |r| r.get(0),
        )
        .unwrap();
    let abort: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(abort["spec"]["updateId"], *update_id);
    assert_eq!(abort["spec"]["ownerId"], *owner_id);
    assert_eq!(abort["spec"]["ownerEpoch"], *owner_epoch);
    assert_eq!(abort["phase"], "completed");
    assert_eq!(abort["cleanupVerified"], true);
    for key in ["sourceDigest", "buildDigest"] {
        assert_eq!(abort["spec"].get(key), Some(&serde_json::Value::Null));
    }
    assert!(abort["spec"]
        .get("candidateDigest")
        .is_none_or(serde_json::Value::is_null));
    assert_eq!(
        updater_bridge_abort_cleanup_sha256(&abort).unwrap(),
        *abort_record_sha256
    );
    let mut statement = c
        .prepare("SELECT revision,record FROM update_abort_receipts WHERE id=?1 ORDER BY revision")
        .unwrap();
    let rows = statement
        .query_map([update_id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(!rows.is_empty() && rows.len() <= 6);
    let history = rows
        .into_iter()
        .enumerate()
        .map(|(index, (revision, raw))| {
            let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
            assert_eq!(revision, index as i64);
            assert_eq!(value["revision"], revision);
            assert_eq!(value["spec"], abort["spec"]);
            value
        })
        .collect::<Vec<_>>();
    assert_eq!(history.last(), Some(&abort));
    let phases = original["phaseFiles"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["step"] == "confirm_cleanup_v1")
        .collect::<Vec<_>>();
    assert_eq!(phases.len(), 1);
    let challenge = &phases[0]["v1"]["fixtureCleanupObservation"]["challenge"];
    assert!(history
        .iter()
        .any(|v| updater_bridge_abort_cleanup_sha256(v).unwrap()
            == challenge["subject"]["intentSha256"]));
    let (raw, sha): (String, String) = c
        .query_row(
            "SELECT record,record_sha256 FROM bridge_admissions WHERE update_id=?1",
            [update_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(winbridge_update::sha256(raw.as_bytes()), sha);
    let admission: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(admission["schemaVersion"], 1);
    assert_eq!(admission["ownerId"], *owner_id);
    assert_eq!(admission["ownerEpoch"], *owner_epoch);
    assert_eq!(admission["update"]["updateId"], *update_id);
    assert_eq!(admission["update"]["phase"], "requested");
    assert_eq!(admission["update"]["revision"], 0);
    assert_eq!(admission["update"]["request"], root["request"]);
    assert_eq!(admission["update"]["acceptedAtMs"], root["acceptedAtMs"]);
    let spec = &admission["spec"];
    assert_eq!(spec["sessionId"], first["creation"]["sessionId"]);
    assert_eq!(spec["launchId"], first["creation"]["launchId"]);
    assert_eq!(spec["envelopeSha256"], first["creation"]["envelopeSha256"]);
    assert_eq!(
        spec["startupDeadlineAtMs"],
        first["creation"]["expiresAtMs"]
    );
    assert_eq!(spec["keeper"], original["keeperBinding"]);
    assert_eq!(spec["request"], root["request"]);
    assert_eq!(admission["updater"], first["creation"]["process"]);
    let count: i64 = c
        .query_row("SELECT count(*) FROM bridge_admissions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(
        original["report"]["v2"]["fixturePreviousWorkerConfirmation"]["lease"],
        serde_json::Value::Null
    );
    json!({"root":root,"abort":abort,"abortHistory":history,"admission":admission,"rawAdmissionSha256":sha,"rawAdmission":raw,
        "oldRootsPreserved":true,"newRootCount":1,"sourceDispatched":false,"readOnlyProjection":true,"nativeGrantCreated":false})
}
