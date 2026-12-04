//! Main33 preparation: drive the already confirmed B over its existing IPC.
//! No cold SupervisorHandle constructor, launch replay or new execution grant.
use super::*;
use winbridge_platform::infrastructure::PinnedProcess;
use winbridge_protocol::*;
#[path = "../support/native_support.rs"]
mod native_support;
#[path = "../support/pipeline_reply.rs"]
mod pipeline_reply;
#[path = "second_workflow/queue_case.rs"]
mod queue_case;

struct Step {
    name: &'static str,
    begin: (u16, SupervisorAction),
    observe: (u16, u16, SupervisorAction),
    phase: UpdatePhase,
    seconds: u64,
}
fn step(
    root: &FixtureLayout,
    sup: &Generation,
    pin: &PinnedProcess,
    rt: &tokio::runtime::Runtime,
    spec: Step,
    complete: impl Fn(&UpdatePreparationView) -> bool,
) -> UpdatePreparationView {
    step_with_progress(root, sup, pin, rt, spec, complete, |_| {})
}
fn step_with_progress(
    root: &FixtureLayout,
    sup: &Generation,
    pin: &PinnedProcess,
    rt: &tokio::runtime::Runtime,
    spec: Step,
    complete: impl Fn(&UpdatePreparationView) -> bool,
    mut progress: impl FnMut(&UpdatePreparationView),
) -> UpdatePreparationView {
    assert_eq!(pin.identity(), sup.process.as_ref().unwrap());
    pin.require_live().unwrap();
    let request = sup.request(spec.begin.0, spec.begin.1).unwrap();
    let raw = serde_json::to_vec(&request).unwrap();
    // Save correlation before sending; never export the private request/nonce.
    write(
        &sup.report_path(root, &format!("{}-intent.json", spec.name)),
        &json!({
            "schemaVersion":1,"updateId":sup.spec.update_id,"launchId":request.launch_id,
            "expectedRevision":request.expected_revision,"contractVersion":request.contract_version,
            "action":request.action,"requestSha256":winbridge_update::sha256(&raw),"dispatchAttempt":1,"state":"prepared_before_send"
        }),
    );
    let pid = sup.process.as_ref().unwrap().process_id;
    let mut stream = rt
        .block_on(winbridge_transport::supervisor::connect(
            &sup.spec.endpoint,
            pid,
        ))
        .unwrap();
    rt.block_on(winbridge_transport::write_frame(&mut stream, &raw))
        .unwrap();
    drop(stream); // Deliberately lose only this dispatch ACK. Never resend it.
    write(
        &sup.report_path(root, &format!("{}-sent.json", spec.name)),
        &json!({
            "schemaVersion":1,"updateId":sup.spec.update_id,"launchId":request.launch_id,
            "action":request.action,"requestSha256":winbridge_update::sha256(&raw),
            "sendCount":1,"frameWritten":true,"replyDiscarded":true
        }),
    );
    let query = sup.request(spec.observe.0, spec.observe.2).unwrap();
    let until = Instant::now() + Duration::from_secs(spec.seconds);
    let mut last = Instant::now();
    let mut last_transport_error = None;
    loop {
        pin.require_live().unwrap();
        let reply: std::io::Result<SupervisorResponse> =
            rt.block_on(winbridge_transport::supervisor::call_with_timeout(
                &sup.spec.endpoint,
                pid,
                &query,
                winbridge_transport::supervisor::CONTROL_TIMEOUT,
            ));
        let observed = match reply {
            Ok(reply) => pipeline_reply::validate(&sup.spec.update_id, &query, reply).unwrap(),
            Err(reason) => {
                last_transport_error =
                    Some(reason.to_string().chars().take(2048).collect::<String>());
                None
            }
        };
        if let Some(view) = observed {
            assert_eq!(view.schema_version, spec.observe.1);
            assert_eq!(view.update.update_id, sup.spec.update_id);
            assert!(
                view.driver_error.is_none(),
                "Second pipeline {}: {:?}",
                spec.name,
                view.driver_error
            );
            progress(&view);
            if !view.driver_active && view.update.phase == spec.phase && complete(&view) {
                write(
                    &sup.report_path(root, &format!("{}.json", spec.name)),
                    &view,
                );
                return view;
            }
        }
        assert!(
            Instant::now() < until,
            "Observe the same second-pipeline {} attempt; no resend: {:?}",
            spec.name,
            last_transport_error
        );
        if last.elapsed() >= Duration::from_secs(15) {
            eprintln!(
                "Main33: observing the same {} / {}; last transport {:?}",
                spec.name, sup.spec.update_id, last_transport_error
            );
            last = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub(super) struct Completed {
    pub proof: serde_json::Value,
    pub worker: PinnedProcess,
}

fn observed_stage(
    name: &str,
    sup: &Generation,
    action: impl FnOnce() -> serde_json::Value,
) -> serde_json::Value {
    let started = Instant::now();
    eprintln!(
        "Main33 second pipeline: phase={name}; updateId={}; state=started",
        sup.spec.update_id
    );
    let proof = action();
    eprintln!(
        "Main33 second pipeline: phase={name}; updateId={}; state=completed; elapsedMs={}",
        sup.spec.update_id,
        started.elapsed().as_millis()
    );
    proof
}

pub(super) fn execute(
    input: &GateInput,
    root: &FixtureLayout,
    first: &Generation,
    keeper: &serde_json::Value,
    outer_job: &str,
    sentinel: &sentinel::Sentinel,
) -> Completed {
    let next = input
        .second_target
        .as_ref()
        .expect("Explicit third source required");
    let directory = root.runtime().join("update-state");
    let controller =
        UpdateJournal::inspect_activation_controller(&directory, &first.spec.update_id)
            .unwrap()
            .unwrap();
    let service_command = &controller.command.binding.service_command;
    let rt = tokio::runtime::Runtime::new().unwrap();
    let preflight_started = Instant::now();
    let LocalResponse::Info {
        info: original_info,
    } = activation_writer::service::normal(&rt, service_command, &LocalRequest::Info)
    else {
        panic!("First actual Active worker unavailable")
    };
    let connection = original_info
        .controller_connection
        .clone()
        .expect("Actual W1 controller required");
    assert!(matches!(connection.state, ConnectionState::Connected));
    assert!(connection.error.is_none() && connection.session_id.is_some());
    let at = u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap();
    assert!(connection
        .last_confirmed_at_ms
        .and_then(|t| at.checked_sub(t))
        .is_some_and(|age| age <= 10_000));
    assert_eq!(
        Some(connection.url.as_str()),
        input.controller_url.as_deref()
    );
    let preflight_elapsed = preflight_started.elapsed().as_millis();
    let binding: KeeperBinding =
        serde_json::from_value(keeper["first"]["binding"].clone()).unwrap();
    assert_eq!(original_info.generation, binding.generation);
    let sentinel_before = sentinel.observe(
        root,
        "before-second-workflow",
        &[outer_job, &binding.job_name],
    );
    let original_worker = PinnedProcess::live(&binding.worker).unwrap();
    let old_authority =
        winbridge_worker::store::Store::open_read_only(&root.join("state/journal.sqlite")).unwrap();
    let before_authority = old_authority.state_backup_authority().unwrap();
    drop(old_authority);
    let helper = bootstrap_helper::prepare(input, root);
    let started =
        next_bootstrap::begin(input, root, keeper, outer_job, &next.source, Some(&helper));
    let sup = &started.context;
    fs::create_dir(sup.report_path(root, "anchor.json").parent().unwrap()).unwrap();
    write(
        &sup.report_path(root, "00-controller-preflight.json"),
        &json!({
            "schemaVersion":1,"kind":"winbridge_main_controller_preflight",
            "instanceId":original_info.instance_id,"workerGeneration":original_info.generation,
            "connection":connection,"beforeSupervisorAdmission":true,"activationDeadlineRenewed":false,"elapsedMs":preflight_elapsed
        }),
    );
    let context = original_info
        .fenced_requests
        .as_ref()
        .unwrap()
        .context
        .clone();
    use SupervisorAction as A;
    let baseline = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "01-baseline",
            begin: (7, A::CaptureRuntimeBaseline),
            observe: (7, 2, A::ObserveRuntimeBaseline),
            phase: UpdatePhase::Requested,
            seconds: 60,
        },
        |v| {
            matches!(
                v.runtime_baseline,
                Some(RuntimeBaselineView::Verified { .. })
            )
        },
    );
    let preimages = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "02-preimages",
            begin: (8, A::ArchiveRuntimePreimages),
            observe: (8, 3, A::ObserveRuntimePreimages),
            phase: UpdatePhase::Requested,
            seconds: 60,
        },
        |v| {
            matches!(
                v.runtime_preimages,
                Some(RuntimePreimagesView::Verified { .. })
            )
        },
    );
    let source = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "03-source",
            begin: (2, A::PrepareSource),
            observe: (2, 1, A::ObservePreparation),
            phase: UpdatePhase::Building,
            seconds: 600,
        },
        |v| {
            v.source
                .as_ref()
                .is_some_and(|s| s.phase == SourceTransactionPhase::Verified)
        },
    );
    let build = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "04-build",
            begin: (3, A::BuildCandidate),
            observe: (2, 1, A::ObservePreparation),
            phase: UpdatePhase::Building,
            seconds: 360,
        },
        |v| {
            v.build.as_ref().is_some_and(|b| {
                b.phase == UpdateBuildPhase::Completed
                    && b.outcome == Some(UpdateBuildOutcome::Succeeded)
                    && b.cleanup_verified
            })
        },
    );
    let artifacts = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "05-artifacts",
            begin: (5, A::VerifyCandidateArtifacts),
            observe: (2, 1, A::ObservePreparation),
            phase: UpdatePhase::ValidatingCandidate,
            seconds: 60,
        },
        |_| true,
    );
    let health = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "06-health",
            begin: (10, A::ValidateCandidateHealth),
            observe: (10, 4, A::ObserveCandidateHealth),
            phase: UpdatePhase::CandidateVerified,
            seconds: 90,
        },
        |v| {
            v.candidate_health
                .as_ref()
                .is_some_and(|h| h.phase == CandidateHealthPhase::Verified)
        },
    );
    let support = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "07-support",
            begin: (18, A::CaptureCandidateSupport),
            observe: (18, 10, A::ObserveCandidateSupport),
            phase: UpdatePhase::CandidateVerified,
            seconds: 90,
        },
        |v| {
            v.candidate_support.as_ref().is_some_and(|s| {
                s.phase == CandidateSupportViewPhase::Checked
                    && s.cleanup_verified
                    && s.assessment.is_some()
                    && s.report.is_some()
            })
        },
    );
    let candidate_support = support.candidate_support.as_ref().unwrap();
    native_support::require_isolated_report(
        candidate_support.report.as_ref().unwrap(),
        candidate_support.assessment.as_ref().unwrap(),
        &next.source,
        winbridge_update::journal::UPDATE_SCHEMA_VERSION,
    )
    .unwrap();
    let expected_assessment = candidate_support.assessment.as_ref().unwrap();
    // This is the explicitly selected isolated native path. An existing v19
    // decision must NEVER be deleted, relabelled or bypassed through v13.
    assert!(
        UpdateJournal::inspect_compatible_drain(&directory, &sup.spec.update_id)
            .unwrap()
            .is_none()
    );
    let mut queue = queue_case::QueueCase::begin(root, sup, &rt, service_command, context);
    let drain = step_with_progress(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "08-drain",
            begin: (13, A::DrainCandidate),
            observe: (13, 5, A::ObserveCandidateDrain),
            phase: UpdatePhase::Quiesced,
            seconds: 90,
        },
        |v| {
            v.candidate_drain
                .as_ref()
                .is_some_and(|d| d.phase == CandidateDrainPhase::Quiesced)
        },
        |v| queue.observe(root, sup, &rt, v),
    );
    queue.before_shutdown(root, sup, &rt);
    let shutdown_view = step(
        root,
        sup,
        &started.child,
        &rt,
        Step {
            name: "09-shutdown",
            begin: (15, A::ShutdownCandidateForBackup),
            observe: (15, 7, A::ObserveStateBackup),
            phase: UpdatePhase::Replacing,
            seconds: 90,
        },
        |v| {
            v.candidate_shutdown.as_ref().is_some_and(|s| {
                s.phase == CandidateShutdownPhase::Exited && s.physical_custody_held
            })
        },
    );
    assert!(original_worker.exited().unwrap());
    let until = Instant::now() + Duration::from_secs(30);
    while !started.original_keeper.exited().unwrap() {
        assert!(
            Instant::now() < until,
            "Observe original K0/Job/readers; do not replace its handle or kill it"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    started.child.require_live().unwrap();
    let sentinel_after_previous =
        sentinel.observe(root, "after-previous-keeper-exit", &[outer_job]);
    let stderr = fs::read_to_string(
        Path::new(&first.spec.image_path)
            .parent()
            .unwrap()
            .join("stderr.log"),
    )
    .unwrap();
    let exited: serde_json::Value = stderr
        .lines()
        .filter_map(|l| l.strip_prefix("WinBridge keeper "))
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|v| v["event"] == "original_keeper_exit")
        .expect("Actual K0 drain/reader completion event required");
    assert_eq!(exited["keeperPid"], binding.coordinator.process_id);
    assert_eq!(exited["workerPid"], binding.worker.process_id);
    for key in ["successorReadyKnown", "jobTreeEmpty", "readersFinished"] {
        assert_eq!(exited[key], true);
    }
    assert_eq!(exited["workerAlive"], false);
    // The bounded diagnostic tail can be cropped after a completely drained
    // stream. A read failure is separate and must never be silently accepted.
    assert!(exited["outputIncomplete"].is_boolean());
    assert_eq!(exited["outputReadFailed"], false);
    let first_activation = UpdateJournal::inspect_activation(&directory, &first.spec.update_id)
        .unwrap()
        .unwrap();
    let previous_job = activation_process::job(&first_activation);
    assert_eq!(previous_job.job_name, binding.job_name);
    let previous_job_empty_reason =
        match winbridge_platform::process_identity::observe_process(&previous_job) {
            winbridge_platform::process_identity::ProcessObservation::Empty(reason) => reason,
            other => panic!("Original K0 Job exit is not independently confirmed: {other:?}"),
        };
    // Sample the retained original pins before backup/replacement can create
    // W2. This is evidence, not reconstructed custody or process enumeration.
    started.child.require_live().unwrap();
    let previous_retirement = json!({
        "schemaVersion":1,
        "observedAtMs":u64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()).unwrap(),
        "previousCoordinator":started.original_keeper.identity(),"previousWorker":original_worker.identity(),
        "coordinator":started.child.identity(),"previousJob":previous_job,
        "originalKeeperExited":true,"originalWorkerExited":true,"originalActivationJobEmpty":true,
        "newCoordinatorAlive":true,"beforeSecondWorkerCreated":true
    });
    write(
        &sup.report_path(root, "previous-retirement.json"),
        &previous_retirement,
    );
    let shutdown = UpdateJournal::inspect_shutdown(&directory, &sup.spec.update_id)
        .unwrap()
        .unwrap();
    let root_state = UpdateJournal::read_snapshot(&directory, Some(&sup.spec.update_id))
        .unwrap()
        .1
        .unwrap();
    let backup = final_backup(root, sup, BackupFault::None);
    let old_authority =
        winbridge_worker::store::Store::open_read_only(&root.join("state/journal.sqlite")).unwrap();
    assert_eq!(
        old_authority.state_backup_authority().unwrap(),
        before_authority
    );
    let files = prepare_runtime(root, sup, PreparationFault::None);
    let mut proof = json!({"shutdown":shutdown,"root":root_state,"finalStateBackup":backup,"runtimePreparation":files});
    let before_replacement = proof.clone();
    let replacement = replacement::execute(root, sup, &proof, false);
    let writer = observed_stage("activation-state", sup, || {
        activation_state::execute_service(root, sup, &replacement)
    });
    let process: SupervisorProcess =
        serde_json::from_value(writer["record"]["created"]["process"].clone()).unwrap();
    let worker = PinnedProcess::live(&process).unwrap();
    let connection = observed_stage("controller-confirmation", sup, || {
        activation_writer::controller::execute(root, sup, &writer)
    });
    let lifetime = observed_stage("lifetime", sup, || {
        let startup_timeout_ms = input
            .main33_startup_timeouts
            .map_or(240_000, |timeouts| timeouts[1]);
        activation_writer::lifetime::execute(root, sup, true, startup_timeout_ms)
    });
    let resident = observed_stage("resident-connection", sup, || {
        activation_writer::resident::execute(root, sup, &lifetime)
    });
    let finalization = observed_stage("finalization", sup, || {
        activation_writer::finalization::execute(
            root,
            sup,
            &lifetime,
            &root.runtime().join("winbridge-worker.local.json"),
            Some("bootstrap-fixture"),
        )
    });
    let selected = observed_stage("keeper-retirement", sup, || {
        activation_writer::keeper::execute(root, sup, &finalization, Some("bootstrap-fixture"))
    });
    let second_activation = UpdateJournal::inspect_activation(&directory, &sup.spec.update_id)
        .unwrap()
        .unwrap();
    let second_job = activation_process::job(&second_activation);
    let sentinel_after_second = sentinel.observe(
        root,
        "after-second-keeper",
        &[outer_job, &second_job.job_name],
    );
    let new_controller =
        UpdateJournal::inspect_activation_controller(&directory, &sup.spec.update_id)
            .unwrap()
            .unwrap();
    let queue_proof = observed_stage("queue-after-activation", sup, || {
        queue.after_activation(&rt, &new_controller.command.binding.service_command)
    });
    let current =
        winbridge_worker::store::Store::open_read_only(&root.join("state/journal.sqlite")).unwrap();
    let after_authority = current.state_backup_authority().unwrap();
    assert_eq!(after_authority.incarnation, before_authority.incarnation);
    assert_eq!(after_authority.epoch, before_authority.epoch + 1);
    assert!(old_authority.check_authority().is_err());
    proof.as_object_mut().unwrap().extend(json!({"baseline":baseline,"preimages":preimages,"source":source,"build":build,"artifacts":artifacts,"health":health,"support":support,"drain":drain,"shutdownView":shutdown_view,"replacement":replacement,"activationWriter":writer,"activationController":connection,"activationLifetime":lifetime,"activationResident":resident,"activationFinalization":finalization,"activationKeeper":selected,"bootstrap":started.proof,"previousKeeperExit":exited,"previousJob":previous_job,"previousJobEmpty":true,"previousJobEmptyReason":previous_job_empty_reason,"previousWorkerExited":true,"previousKeeperExited":true,"coordinatorSurvivedPreviousKeeper":true,"workerAuthorityBefore":before_authority,"workerAuthorityAfter":after_authority,"oldAuthorityRefused":true,"secondUpdaterWorkflowProved":true,"queue":queue_proof}).as_object().unwrap().clone());
    proof["sentinel"] = json!({"beforeSecondWorkflow":sentinel_before,"afterPreviousKeeperExit":sentinel_after_previous,"afterSecondKeeper":sentinel_after_second});
    proof["helperPreparation"] =
        serde_json::from_slice(&fs::read(root.join("helper-preparation.json")).unwrap()).unwrap();
    proof["beforeReplacement"] = before_replacement;
    proof["previousRetirement"] = previous_retirement;
    proof["admissionPolicy"] = json!({"mode":"isolated_native_v13","drainContract":13,"productionAdmissionPassed":false,"productionRefusalRequiredSeparately":true,"v19DecisionAbsentBeforeNativeDrain":true,"assessment":expected_assessment});
    write(&sup.report_path(root, "core-complete.json"), &proof);
    Completed { proof, worker }
}
