//! Actual Active W1 creates the next coordinator. The enclosing native case
//! Job is an explicit fixture guardian, not either excluded production Job.
use super::*;
use winbridge_platform::infrastructure::PinnedProcess;

pub(super) struct Started {
    pub context: Generation,
    pub child: PinnedProcess,
    pub original_keeper: PinnedProcess,
    pub proof: serde_json::Value,
}

pub(super) fn begin(
    input: &GateInput,
    root: &FixtureLayout,
    keeper: &serde_json::Value,
    outer_job: &str,
    requested_source: &UpdateSourcePin,
    prepared_helper: Option<&Path>,
) -> Started {
    let binding: KeeperBinding =
        serde_json::from_value(keeper["first"]["binding"].clone()).unwrap();
    let p0 = PinnedProcess::live(&binding.coordinator).unwrap();
    // If this fails, do not trigger any creation. No breakaway flags are used
    // by P0's production spawn: every attempted B remains in this owned Job.
    p0.require_job_membership(outer_job)
        .expect("Explicit native fixture guardian missing before bootstrap");
    let project = root.join("bootstrap-fixture");
    let image = project.join("winbridge-update.exe");
    let cached = winbridge_update::build_cache::validation_compiler_cache(&input.validation_cache)
        .expect("Verified validation cache layout required")
        .workspace_target
        .join("debug/winbridge-update.exe");
    assert!(
        prepared_helper.is_some() || requested_source == &input.target,
        "A distinct requested snapshot requires its own prepared helper"
    );
    let built = prepared_helper.unwrap_or(&cached);
    fs::copy(built, &image).unwrap();
    let copied = inspect_image(&image).unwrap();
    assert_eq!(copied.sha256, cached_build_sha256(built));
    let directory = root.runtime().join("update-state");
    let info = UpdateJournal::inspect(&directory).unwrap();
    let manifest: InstalledSetManifest =
        serde_json::from_slice(&fs::read(root.runtime().join(MANIFEST_NAME)).unwrap()).unwrap();
    let worker = manifest
        .artifacts
        .iter()
        .find(|a| a.descriptor.role == ArtifactRole::Worker)
        .unwrap();
    let request = UpdateRequest {
        contract_version: 1,
        idempotency_key: format!("main32-next-{}", uuid::Uuid::new_v4()),
        source: requested_source.clone(),
        expected: UpdateInstallationPin {
            installation_id: info.installation_id.clone(),
            scope_sha256: info.scope_sha256.clone(),
            worker_build_id: worker.descriptor.build.build_id.clone(),
            worker_config_sha256: winbridge_update::sha256(
                &fs::read(root.runtime().join("winbridge-worker.local.json")).unwrap(),
            ),
            baseline_manifest_sha256: input.target.manifest_sha256.clone(),
        },
    };
    let path = project.join("trigger.json");
    let trigger = json!({"schemaVersion":1,"projectId":"bootstrap-fixture","image":"winbridge-update.exe","worker":binding.worker,"generation":binding.generation,"request":request});
    write(&path, &trigger);
    let sha = winbridge_update::sha256(&fs::read(&path).unwrap());
    use std::io::Write;
    let mut marker = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.with_extension("ready"))
        .unwrap();
    marker
        .write_all(sha.as_bytes())
        .and_then(|()| marker.sync_all())
        .unwrap();
    let until = Instant::now() + Duration::from_secs(120);
    let ready = path.with_extension("result.ready.json");
    while !ready.is_file() {
        assert!(
            Instant::now() < until,
            "Active bootstrap report pending; original object remains resident"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let bytes = fs::read(path.with_extension("result.json")).unwrap();
    let marker: serde_json::Value = serde_json::from_slice(&fs::read(ready).unwrap()).unwrap();
    assert_eq!(marker["sha256"], winbridge_update::sha256(&bytes));
    let report: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    write(&root.join("bootstrap-observed.json"), &report);
    assert_eq!(
        report["passed"], true,
        "Actual Active bootstrap failed: {report}"
    );
    let sup: SupervisorRecord = serde_json::from_value(report["supervisor"].clone()).unwrap();
    let actual = sup.process.as_ref().unwrap();
    let child = PinnedProcess::live(actual).unwrap();
    child.require_job_membership(outer_job).unwrap();
    child.require_outside_job(&binding.job_name).unwrap();
    child
        .require_outside_job(sup.spec.excluded_domain.as_deref().unwrap())
        .unwrap();
    assert_eq!(sup.phase, SupervisorPhase::Active);
    assert_eq!(sup.spec.parent, binding.worker);
    let reservation = UpdateJournal::inspect_bootstrap(&directory, &sup.spec.launch_id)
        .unwrap()
        .unwrap();
    assert_eq!(reservation.intent.previous, binding);
    assert_eq!(reservation.intent.update.request, request);
    assert_eq!(reservation.supervisor.spec, sup.spec);
    let before_stop = UpdateJournal::read_snapshot(&directory, Some(&sup.spec.update_id)).unwrap();
    assert_eq!(
        before_stop.1.as_ref().unwrap(),
        &reservation.intent.update,
        "Bootstrap itself must leave the original Requested root unchanged"
    );
    let private: SupervisorRequest =
        serde_json::from_slice(&fs::read(path.with_extension("control.private")).unwrap()).unwrap();
    let context = Generation::next(sup.clone(), private).unwrap();
    p0.require_live().unwrap();
    let proof = json!({"report":report,"request":request,"image":copied,"reservation":reservation,"beforeEffects":before_stop,"originalKeeperAliveAtHandoff":true,"outsideOriginalJob":true,"outsideTaskDomain":true,"insideFixtureGuardian":true,"bootstrapCreationProved":true});
    Started {
        context,
        child,
        original_keeper: p0,
        proof,
    }
}

pub(super) fn execute(
    input: &GateInput,
    root: &FixtureLayout,
    keeper: &serde_json::Value,
    outer_job: &str,
) -> serde_json::Value {
    let Started {
        context,
        child,
        original_keeper,
        proof,
    } = begin(input, root, keeper, outer_job, &input.target, None);
    let sup = &context;
    let actual = sup.process.as_ref().unwrap();
    let directory = root.runtime().join("update-state");
    let original: UpdateRecord =
        serde_json::from_value(proof["reservation"]["intent"]["update"].clone()).unwrap();
    let before_stop = &proof["beforeEffects"];
    let control = context.request(1, SupervisorAction::Stop).unwrap();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let stopped: SupervisorResponse = rt
        .block_on(winbridge_transport::supervisor::call_with_timeout(
            &sup.spec.endpoint,
            actual.process_id,
            &control,
            Duration::from_secs(10),
        ))
        .unwrap();
    assert!(
        stopped.error.is_none(),
        "Owned next coordinator stop failed: {stopped:?}"
    );
    assert_eq!(
        stopped.record.as_ref().unwrap().phase,
        SupervisorPhase::Stopped
    );
    let until = Instant::now() + Duration::from_secs(10);
    while !child.exited().unwrap() {
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(20));
    }
    let after = UpdateJournal::read_snapshot(&directory, Some(&sup.spec.update_id)).unwrap();
    let mut expected = original;
    expected.phase = UpdatePhase::FailedBeforeCutover;
    expected.revision += 1;
    expected.updated_at_ms = after.1.as_ref().unwrap().updated_at_ms;
    expected.reason = Some(stopped.record.as_ref().unwrap().reason.clone());
    assert!(expected.updated_at_ms >= before_stop[1]["updatedAtMs"].as_u64().unwrap());
    assert_eq!(
        after.1.as_ref().unwrap(),
        &expected,
        "Explicit Stop must record only the pre-cutover failure transition"
    );
    original_keeper.require_live().unwrap();
    let result = json!({"report":proof["report"],"request":proof["request"],"image":proof["image"],"reservation":proof["reservation"],"beforeStop":before_stop,"stopped":stopped.record,"after":after,"originalKeeperAlive":true,"actualChildExited":true,"outsideOriginalJob":true,"outsideTaskDomain":true,"insideFixtureGuardian":true,"bootstrapCreationProved":true,"secondUpdaterWorkflowProved":false});
    write(&root.join("bootstrap-complete.json"), &result);
    result
}
