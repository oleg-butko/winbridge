//! Owned GUI validation: a dedicated IPC-only fixture and explicit SDK27 Main33 preparation.
use super::*;
use winbridge_platform::ManagedChild;
use winbridge_protocol::{LocalRequest, LocalResponse, ResolvedCommand, WorkerInfo};
mod late_exit;

pub fn attach(worker: &Arc<Worker>) -> Result<Option<tokio::task::JoinHandle<Result<()>>>> {
    let path = std::env::var_os("WINBRIDGE_DESKTOP_MAIN_INPUT");
    let sha = std::env::var("WINBRIDGE_DESKTOP_MAIN_INPUT_SHA256").ok();
    let (path, sha) = match (path, sha) {
        (None, None) => return Ok(None),
        (Some(p), Some(h)) => (PathBuf::from(p), h),
        _ => return Err("Both desktop fixture input and SHA required".into()),
    };
    if std::env::var_os("WINBRIDGE_SHUTDOWN_MAIN_INPUT").is_some()
        || crate::build_identity().source_dirty
        || crate::build_identity().source_manifest_sha256.is_none()
    {
        return Err("Separate clean desktop fixture required".into());
    }
    winbridge_platform::require_safe_path(&path).map_err(|e| e.to_string())?;
    winbridge_platform::require_local_disk(&path).map_err(|e| e.to_string())?;
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    if bytes.len() > 65536 || winbridge_update::sha256(&bytes) != sha {
        return Err("Desktop fixture input changed/oversized".into());
    }
    let input: Input = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let layout = input.fixture_layout()?;
    let runtime = layout.runtime();
    let cfg_path = runtime.join("winbridge-update.local.json");
    let cfg = winbridge_update::load_config(&cfg_path)?;
    let actual = worker
        .config_path
        .lock()
        .map_err(|_| "Config lock poisoned")?
        .clone()
        .ok_or("File-backed worker required")?;
    if input.kind != "winbridge_desktop_main_validation"
        || input.schema_version != 1
        || input.runtime.is_some()
        || input.controller_url.is_some()
        || !matches!(input.fault, Fault::None | Fault::DesktopReservationLostAck)
        || input.backup_fault != BackupFault::None
        || input.request.expected.worker_config_sha256 != input.worker_config_sha256
        || input.final_backup
        || input.candidate_support
        || input.compatible_drain
        || input.desktop_preparation
        || input.headless_preparation
        || !worker.config.instance_id.starts_with("desktop-gate-205-")
        || worker.config.node_id != "desktop-validation"
        || worker.config.worker.topology()?.is_some()
        || worker.config.projects.len() != 2
        || path.canonicalize().map_err(|e| e.to_string())? != layout.join("desktop-input.json")
        || actual.canonicalize().map_err(|e| e.to_string())?
            != runtime.join("winbridge-worker.local.json")
        || std::env::current_exe()
            .map_err(|e| e.to_string())?
            .canonicalize()
            .map_err(|e| e.to_string())?
            != runtime.join("winbridge-worker.exe")
        || cfg
            .runtime_directory
            .canonicalize()
            .map_err(|e| e.to_string())?
            != runtime
        || cfg
            .source_directory
            .canonicalize()
            .map_err(|e| e.to_string())?
            != layout
                .parent()
                .ok_or("Fixture parent missing")?
                .join("source")
        || worker
            .config
            .state_directory
            .canonicalize()
            .map_err(|e| e.to_string())?
            != layout.join("state")
        || hash_config(&actual)? != input.worker_config_sha256
    {
        return Err("Desktop fixture escapes original owned runtime/config/source scope".into());
    }
    let image_sha =
        winbridge_update::supervisor::image_sha256(&runtime.join("winbridge-update.exe"))?;
    worker.enable_update_control(&cfg_path, &image_sha)?;
    let reg = worker.control_registration()?;
    let worker = worker.clone();
    Ok(Some(owner_stack::spawn(move || async move {
        let _layout = layout;
        let result = drive(worker.clone(), &reg, &input).await;
        if let Err(error) = &result {
            let _ = publish(
                &input.root,
                "desktop-validation-error.json",
                &serde_json::json!({"passed":false,"error":error,"runtimeApplied":false,"preserveOriginalContext":true}),
            );
        }
        worker.stop();
        result
    })?))
}

struct Gui {
    child: ManagedChild,
    readers: Vec<std::thread::JoinHandle<std::io::Result<u64>>>,
}
impl Gui {
    fn spawn(root: &Path, runtime: &Path, name: &str, args: Vec<String>) -> Result<Self> {
        let command = ResolvedCommand {
            executable: runtime
                .join("winbridge-desktop.exe")
                .to_string_lossy()
                .into(),
            arguments: args,
            working_directory: runtime.to_string_lossy().into(),
            timeout_ms: 120000,
        };
        let job = format!(
            "WinBridge-desktop-fixture-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        );
        let image = winbridge_update::artifact::inspect_image(Path::new(&command.executable))?;
        let (child, mut out, mut err) =
            ManagedChild::prepare_atomic_executable(&command, Some(&job), None)
                .map_err(|e| e.to_string())?;
        let stdout = fs::File::create_new(root.join(format!("{name}-stdout.log")))
            .map_err(|e| e.to_string())?;
        let stderr = fs::File::create_new(root.join(format!("{name}-stderr.log")))
            .map_err(|e| e.to_string())?;
        let readers = vec![
            std::thread::spawn(move || std::io::copy(&mut out, &mut { stdout })),
            std::thread::spawn(move || std::io::copy(&mut err, &mut { stderr })),
        ];
        publish(
            root,
            &format!("{name}-process.json"),
            &serde_json::json!({"pid":child.id(),"identity":child.identity(),"jobName":job,"image":image,"command":command}),
        )?;
        let mut gui = Self { child, readers };
        gui.child.resume().map_err(|e| e.to_string())?;
        Ok(gui)
    }
    async fn closed(&mut self, seconds: u64) -> Result<std::process::ExitStatus> {
        let until = Instant::now() + Duration::from_secs(seconds);
        loop {
            let status = self.child.try_wait().map_err(|e| e.to_string())?;
            if let Some(status) = status {
                if self.child.tree_is_empty().map_err(|e| e.to_string())? {
                    for reader in self.readers.drain(..) {
                        reader
                            .join()
                            .map_err(|_| "GUI output reader panicked")?
                            .map_err(|e| e.to_string())?;
                    }
                    return Ok(status);
                }
            }
            if Instant::now() >= until {
                return Err("Owned GUI process/Job cleanup unconfirmed; retain original context, no slot reuse".into());
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }
}
async fn marker(path: &Path, seconds: u64) -> Result<serde_json::Value> {
    let until = Instant::now() + Duration::from_secs(seconds);
    loop {
        if path.is_file() {
            let bytes = fs::read(path).map_err(|e| e.to_string())?;
            if bytes.len() > 4 * 1024 * 1024 {
                return Err("Oversized GUI marker".into());
            }
            return serde_json::from_slice(&bytes).map_err(|e| e.to_string());
        }
        if Instant::now() >= until {
            return Err(format!("Original GUI marker missing: {}", path.display()));
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
async fn phase(
    h: &mut SupervisorHandle,
    id: &str,
    wanted: DesktopSupervisorPhase,
) -> Result<DesktopSupervisorReply> {
    // Headless performs bounded readonly support probes and full file/scope
    // checks. This observation budget does not renew any updater startup window.
    let seconds = if wanted == DesktopSupervisorPhase::Headless {
        90
    } else {
        45
    };
    let until = Instant::now() + Duration::from_secs(seconds);
    loop {
        let view = h
            .desktop_control(DesktopSupervisorCommand::Observe {
                request_id: id.into(),
            })
            .await?;
        if view.phase == wanted && !view.driver_active {
            return Ok(view);
        }
        if !view.driver_active && view.error.is_some() {
            return Err(format!(
                "Original desktop operation unconfirmed: {:?}",
                view.error
            ));
        }
        if Instant::now() >= until {
            return Err("Original desktop supervisor observation timed out; no replay".into());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
/// Lose only the ACK body, after the original server has accepted/authenticated
/// our frame. Closing before reading a response header could lose the request.
/// This never parses an ACK or resends; subsequent calls observe the SAME root.
async fn drain_without_ack(h: &SupervisorHandle) -> Result<serde_json::Value> {
    use tokio::io::AsyncReadExt;
    let parent =
        winbridge_platform::infrastructure::stamp(std::process::id()).map_err(|e| e.to_string())?;
    if parent != h.record.spec.parent {
        return Err("Lost-ACK fixture requires the SAME original supervisor parent".into());
    }
    let mut request = h.validation_private_client()?;
    request.contract_version = 13;
    request.action = SupervisorAction::DrainCandidate;
    let payload = serde_json::to_vec(&request).map_err(|e| e.to_string())?;
    let server = h
        .record
        .process
        .as_ref()
        .ok_or("Original supervisor process missing")?;
    let mut stream =
        winbridge_transport::supervisor::connect(&h.record.spec.endpoint, server.process_id)
            .await
            .map_err(|e| e.to_string())?;
    let bytes = tokio::time::timeout(Duration::from_secs(15), async {
        winbridge_transport::write_frame(&mut stream, &payload).await?;
        stream.read_u32_le().await
    })
    .await
    .map_err(|_| "Original drain ACK unavailable; observe same attempt, no resend")?
    .map_err(|e| e.to_string())?;
    // No response body byte is consumed. Even a rejected request is unknown
    // here; only original later physical/SQL observations may settle it.
    drop(stream);
    if bytes == 0 || bytes > 64 * 1024 {
        return Err("Original drain ACK frame bound differs; no resend".into());
    }
    Ok(serde_json::json!({
        "kind":"desktop_drain_lost_ack","contractVersion":request.contract_version,
        "action":request.action,"launchId":request.launch_id,
        "expectedSupervisorRevision":request.expected_revision,
        "originalParent":parent,"originalServer":server,
        "initialRequestFramesSent":1,"requestSha256":winbridge_update::sha256(&payload),
        "replyHeaderBytesRead":4,"replyBodyBytesRead":0,"replyBodyBytesDiscarded":bytes
    }))
}
async fn drive(worker: Arc<Worker>, reg: &Arc<Registration>, input: &Input) -> Result<()> {
    let until = Instant::now() + Duration::from_secs(15);
    while !reg.ready.load(Ordering::Acquire) {
        if Instant::now() >= until {
            return Err("Desktop fixture normal worker not ready".into());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let WorkerSupervisorLaunch::Started(mut h) =
        worker.launch_supervisor_inner(&input.request, true).await?
    else {
        return Err("Desktop fixture requires a fresh actual supervisor".into());
    };
    let mut guis = Vec::new();
    let mut teardown_issued = false;
    let mut desktop_request = None;
    let result = drive_session(
        &worker,
        input,
        &mut h,
        &mut guis,
        &mut teardown_issued,
        &mut desktop_request,
    )
    .await;
    if result.is_err() {
        let cleanup = cleanup_original(
            &input.root.join("runtime/update-state"),
            &mut h,
            &mut guis,
            teardown_issued,
            desktop_request.as_deref(),
        )
        .await;
        publish(
            &input.root,
            "desktop-cleanup.json",
            &serde_json::json!({"confirmed":cleanup.is_ok(),"error":cleanup.as_ref().err(),"originalSupervisor":h.record,"guiPids":guis.iter().map(|g|g.child.id()).collect::<Vec<_>>()}),
        )?;
        if cleanup.is_err() {
            // Keep the SAME process handles and namespace alive. This fixture
            // never starts another attempt after an indeterminate cleanup.
            // Its enclosing validation Job remains the final bounded owner.
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
    result
}
async fn drive_session(
    worker: &Arc<Worker>,
    input: &Input,
    h: &mut SupervisorHandle,
    guis: &mut Vec<Gui>,
    teardown_issued: &mut bool,
    desktop_request: &mut Option<String>,
) -> Result<()> {
    let root = &input.root;
    let runtime = root.join("runtime");
    publish(root, "desktop-supervisor.json", &h.record)?;
    h.runtime_baseline(true).await?;
    publish(root, "desktop-01-baseline.json", &idle(h, None, 60).await?)?;
    h.runtime_preimages(true).await?;
    publish(root, "desktop-02-preimages.json", &idle(h, None, 60).await?)?;
    h.preparation(true).await?;
    publish(
        root,
        "desktop-03-source.json",
        &idle(h, Some(UpdatePhase::Building), 600).await?,
    )?;
    h.build_candidate().await?;
    publish(
        root,
        "desktop-04-build.json",
        &idle(h, Some(UpdatePhase::Building), 600).await?,
    )?;
    h.verify_candidate_artifacts().await?;
    publish(
        root,
        "desktop-05-artifacts.json",
        &idle(h, Some(UpdatePhase::ValidatingCandidate), 90).await?,
    )?;
    h.candidate_health(true).await?;
    publish(
        root,
        "desktop-06-health.json",
        &idle(h, Some(UpdatePhase::CandidateVerified), 90).await?,
    )?;
    let id = uuid::Uuid::new_v4().to_string();
    *desktop_request = Some(id.clone());
    let reason = "Автоматическая проверка: сохранение Unicode форм перед обновлением";
    let private = h.validation_private_client()?;
    let request = DesktopSupervisorRequest {
        desktop_supervisor_version: 1,
        launch_id: h.record.spec.launch_id.clone(),
        expected_revision: h.record.revision,
        token: private.token,
        command: DesktopSupervisorCommand::StartSave {
            request_id: id.clone(),
            reason: reason.into(),
        },
    };
    // Local private fixture only: never export the nonce file in report lists.
    publish(
        root,
        "gui-parent-probe.private.json",
        &serde_json::json!({"endpoint":winbridge_transport::desktop_supervisor::endpoint(&runtime.join("update-state"),&h.record.spec.launch_id).map_err(|e|e.to_string())?,"serverPid":h.record.process.as_ref().ok_or("Supervisor process missing")?.process_id,"request":request}),
    )?;
    let ready = root.join("gui-prepare.json");
    guis.push(Gui::spawn(
        root,
        &runtime,
        "gui-prepare",
        vec![
            "--validate-desktop-prepare".into(),
            ready.to_string_lossy().into(),
        ],
    )?);
    let armed = marker(&ready, 45).await?;
    if armed["passed"] != true || armed["wrongParentRefusedBeforeSql"] != true {
        return Err("GUI fixture did not arm real queues/refuse wrong parent".into());
    }
    if UpdateJournal::inspect_desktop_exit(&runtime.join("update-state"), &h.record.spec.update_id)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Err("Wrong parent probe created a desktop intent".into());
    }
    let lost_reservation_ack = input.fault == Fault::DesktopReservationLostAck;
    let ack_marker = root.join("desktop-drop-reserve-ack");
    if lost_reservation_ack {
        fs::File::create_new(&ack_marker).map_err(|error| error.to_string())?;
    }
    let start = h
        .desktop_control(DesktopSupervisorCommand::StartSave {
            request_id: id.clone(),
            reason: reason.into(),
        })
        .await?;
    publish(root, "desktop-save-accepted.json", &start)?;
    let saved = phase(h, &id, DesktopSupervisorPhase::Saved).await?;
    publish(root, "desktop-save-confirmed.json", &saved)?;
    let reservation_ack_proof = if lost_reservation_ack {
        if ack_marker.try_exists().map_err(|error| error.to_string())? {
            return Err("Lost reservation ACK hook did not execute".into());
        }
        let log = Path::new(&h.record.spec.image_path)
            .parent()
            .ok_or("Supervisor helper directory missing")?
            .join("stderr.log");
        let prefix = "WinBridge Desktop reservation ";
        let events: Vec<serde_json::Value> = fs::read_to_string(log)
            .map_err(|error| error.to_string())?
            .lines()
            .filter_map(|line| line.strip_prefix(prefix))
            .map(serde_json::from_str)
            .collect::<std::result::Result<_, _>>()
            .map_err(|error| error.to_string())?;
        let events: Vec<_> = events
            .into_iter()
            .filter(|event| event["updateId"] == h.record.spec.update_id)
            .collect();
        if events.len() != 2
            || events[0]["observationOnly"] != false
            || events[1]["observationOnly"] != true
        {
            return Err("Lost reservation ACK did not use exactly one Reserve then Observe".into());
        }
        serde_json::json!({"ackDiscarded":true,"reservationExchanges":events,"savedRevision":saved.outbox.as_ref().and_then(|outbox|outbox.get("revision"))})
    } else {
        serde_json::Value::Null
    };
    publish(
        root,
        "desktop-reservation-ack-proof.json",
        &reservation_ack_proof,
    )?;

    let gui_saved = marker(&ready.with_extension("saved.json"), 5).await?;
    if gui_saved["passed"] != true {
        return Err("GUI did not confirm exact scoped state".into());
    }
    let before_drain = h.candidate_drain(false).await?;
    let drain_before =
        UpdateJournal::inspect_drain(&runtime.join("update-state"), &h.record.spec.update_id)
            .map_err(|e| e.to_string())?;
    let worker_before_drain = h.worker_drain_observation().await?;
    let early_error = h
        .candidate_drain(true)
        .await
        .err()
        .ok_or("Drain admitted before original GUI Exit")?;
    let compatible_error = h
        .compatible_drain(true)
        .await
        .err()
        .ok_or("Compatible drain bypassed original GUI Exit")?;
    let after_drain = h.candidate_drain(false).await?;
    let drain_after =
        UpdateJournal::inspect_drain(&runtime.join("update-state"), &h.record.spec.update_id)
            .map_err(|e| e.to_string())?;
    let worker_after_drain = h.worker_drain_observation().await?;
    if drain_before != drain_after
        || drain_after.intent.is_some()
        || !drain_after.commands.is_empty()
        || before_drain.update != after_drain.update
        || before_drain.update.phase != UpdatePhase::CandidateVerified
        || after_drain
            .candidate_drain
            .as_ref()
            .is_none_or(|v| v.phase != CandidateDrainPhase::NotAdmitted)
        || worker_before_drain.lease != worker_after_drain.lease
        || worker_after_drain
            .lease
            .as_ref()
            .is_none_or(|v| v.phase != WorkerUpdatePhase::SourceHeld)
    {
        return Err("Early drain refusal changed the root or original worker lease".into());
    }
    publish(
        root,
        "desktop-early-drain-refused.json",
        &serde_json::json!({
            "before":before_drain,"after":after_drain,"workerBefore":worker_before_drain,
        "workerAfter":worker_after_drain,"drainBefore":drain_before,"drainAfter":drain_after,"error":early_error,"compatibleError":compatible_error
        }),
    )?;
    let exit = h
        .desktop_control(DesktopSupervisorCommand::RequestExit {
            request_id: id.clone(),
        })
        .await?;
    publish(root, "desktop-exit-accepted.json", &exit)?;
    let late_exit = root.join("desktop-delay-exit").is_file();
    let exited = if late_exit {
        late_exit::reconcile(h, &mut guis[0], root, &id).await?
    } else {
        phase(h, &id, DesktopSupervisorPhase::Exited).await?
    };
    publish(root, "desktop-exit-confirmed.json", &exited)?;
    if !exited.exit_custody_held || !guis[0].closed(15).await?.success() {
        return Err("Original GUI/Job or held gate not confirmed".into());
    }
    if !late_exit {
        confirm_drain(h, root, &id, &exited).await?;
    }
    let state = fs::read(runtime.join(winbridge_protocol::DESKTOP_STATE_FILE))
        .map_err(|e| e.to_string())?;
    let state_sha = winbridge_update::sha256(&state);
    for (name, args) in [
        ("gui-blocked-foreground", vec![]),
        ("gui-blocked-background", vec!["--background".into()]),
    ] {
        guis.push(Gui::spawn(root, &runtime, name, args)?);
        if guis.last_mut().unwrap().closed(15).await?.success() {
            return Err("GUI relaunched while original exclusive gate held".into());
        }
        if winbridge_update::sha256(
            &fs::read(runtime.join(winbridge_protocol::DESKTOP_STATE_FILE))
                .map_err(|e| e.to_string())?,
        ) != state_sha
        {
            return Err("Blocked launch changed saved state".into());
        }
    }
    let before = worker_info(worker)?;
    *teardown_issued = true;
    let aborted = h.abort_before_cutover().await?;
    if !aborted.cleanup_verified
        || aborted
            .worker_released
            .as_ref()
            .is_none_or(|lease| lease.phase != WorkerUpdatePhase::Released)
    {
        return Err(
            "Original abort did not confirm compiler/source cleanup and worker lease release"
                .into(),
        );
    }
    publish(root, "desktop-abort.json", &aborted)?;
    let until = Instant::now() + Duration::from_secs(15);
    while !h.validation_original_process_exited()? {
        if Instant::now() >= until {
            return Err("Original supervisor cleanup unconfirmed; no runtime slot reuse".into());
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let restored = root.join("gui-restored.json");
    guis.push(Gui::spawn(
        root,
        &runtime,
        "gui-restored",
        vec![
            "--validate-desktop-restore".into(),
            restored.to_string_lossy().into(),
        ],
    )?);
    let restored = marker(&restored, 45).await?;
    if restored["passed"] != true || !guis.last_mut().unwrap().closed(15).await?.success() {
        return Err("Restored GUI/Job unconfirmed".into());
    }
    let after = worker_info(worker)?;
    if before.generation != after.generation
        || before.active_task_count != Some(0)
        || after.active_task_count != Some(0)
    {
        return Err("GUI quit changed worker generation or submitted tasks".into());
    }
    publish(
        root,
        "desktop-validation.json",
        &serde_json::json!({"schemaVersion":1,"kind":"winbridge_desktop_save_exit_native","lateExit":late_exit,"lostReservationAck":lost_reservation_ack,"reservationAckProof":reservation_ack_proof,"passed":true,"runtimeApplied":false,"networkStarted":false,"windowsOpened":true,"endToEndUpdateValidated":false,"genuineSdkCompatibilityValidated":false,"requestId":id,"saved":saved,"exited":exited,"stateSha256":state_sha,"blockedForegroundAndBackground":true,"restoredAfterGateRelease":true,"ownedGuiJobsEmpty":true,"originalSupervisorExited":true,"workerSurvivedGuiQuit":true,"sourceBuild":crate::build_identity()}),
    )?;
    Ok(())
}

async fn confirm_drain(
    h: &mut SupervisorHandle,
    root: &Path,
    id: &str,
    exited: &DesktopSupervisorReply,
) -> Result<()> {
    let runtime = root.join("runtime");
    publish(
        root,
        "desktop-drain-unacknowledged.json",
        &drain_without_ack(h).await?,
    )?;
    idle(h, Some(UpdatePhase::Quiesced), 60).await?;
    let quiesced = h.candidate_drain(false).await?;
    let held = h
        .desktop_control(DesktopSupervisorCommand::Observe {
            request_id: id.into(),
        })
        .await?;
    if quiesced
        .candidate_drain
        .as_ref()
        .is_none_or(|v| v.phase != CandidateDrainPhase::Quiesced || v.confirmed_commands != 3)
        || !held.exit_custody_held
        || held.driver_active
        || held.outbox != exited.outbox
    {
        return Err("Original GUI exit custody did not survive drain/quiescence".into());
    }
    let duplicate = h.candidate_drain(true).await?;
    if duplicate.update != quiesced.update || duplicate.driver_active {
        return Err("Duplicate drain changed original quiesced attempt".into());
    }
    let drain_record =
        UpdateJournal::inspect_drain(&runtime.join("update-state"), &h.record.spec.update_id)
            .map_err(|e| e.to_string())?;
    publish(
        root,
        "desktop-drain-confirmed.json",
        &serde_json::json!({"quiesced":quiesced,"desktop":held,"duplicate":duplicate,"record":drain_record}),
    )?;
    Ok(())
}

fn worker_info(worker: &Worker) -> Result<Box<WorkerInfo>> {
    match worker.handle(LocalRequest::Info) {
        LocalResponse::Info { info } => Ok(info),
        _ => Err("Original worker Info unavailable".into()),
    }
}

async fn cleanup_original(
    journal: &Path,
    h: &mut SupervisorHandle,
    guis: &mut [Gui],
    teardown_issued: bool,
    desktop_request: Option<&str>,
) -> Result<()> {
    // Terminate only Jobs created and still owned by this exact fixture.
    // Always confirm both the parent handle and Job accounting before return.
    for gui in guis {
        gui.child.terminate_tree().map_err(|e| e.to_string())?;
        gui.closed(15).await?;
    }
    if h.validation_original_process_exited()? {
        return Ok(());
    }
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let view = h.candidate_shutdown(false).await?;
        if !view.driver_active {
            break;
        }
        if Instant::now() >= until {
            return Err(
                "Original supervisor work still active; retain same cleanup context".into(),
            );
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    if !teardown_issued {
        use super::super::management_status;
        if let Some(id) = desktop_request {
            if management_status::has_pending_desktop_exit(journal, &h.record.spec.update_id)? {
                management_status::reconcile_desktop_exit_before_abort(h, id).await?;
            }
        }
        // Exactly one original abort issue. It owns source/compiler cleanup,
        // worker lease release and supervisor Stop; unknown ACK is not replayed.
        let _ack = h.abort_before_cutover().await;
    }
    let until = Instant::now() + Duration::from_secs(15);
    while !h.validation_original_process_exited()? {
        if Instant::now() >= until {
            return Err("Original supervisor exit unconfirmed; no slot reuse".into());
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    Ok(())
}

/// First Main33 cycle only. A normal hidden GUI participates in the ORIGINAL
/// supervisor's Save/Exit; no renderer automation, private restore grant or new
/// desktop is created after cutover. The existing Main33 guardian owns cleanup.
pub(super) async fn prepare_cutover(h: &mut SupervisorHandle, input: &Input) -> Result<()> {
    use winbridge_update::{
        desktop_exit::{DesktopExitDelivery, DesktopExitRecord},
        installed_set,
    };
    let layout = input.fixture_layout()?;
    let runtime = layout.runtime();
    if !input.desktop_preparation || winbridge_update::journal::UPDATE_SCHEMA_VERSION != 27 {
        return Err("Explicit Desktop schema27 fixture required".into());
    }
    let cfg = winbridge_update::load_config(&runtime.join("winbridge-update.local.json"))?;
    let installed = installed_set::pin_installed_set(
        runtime,
        &input.request.expected.installation_id,
        &input.request.expected.scope_sha256,
    )?;
    let mut gui = Gui::spawn(&input.root, runtime, "main33", vec!["--background".into()])?;
    let original = gui
        .child
        .identity()
        .cloned()
        .ok_or("Original GUI identity missing")?;
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        match winbridge_update::desktop_session::observe(&installed).await {
            Ok(session) => {
                if session.binding().process.process_id != gui.child.id() {
                    return Err("Main33 GUI discovery selected another original process".into());
                }
                break;
            }
            Err(error) => {
                if Instant::now() >= until
                    || gui.child.try_wait().map_err(|e| e.to_string())?.is_some()
                {
                    return Err(format!("Original Main33 GUI session unavailable: {error}"));
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }
    // This local verification reader must NOT remain open through replacement.
    drop(installed);
    let id = uuid::Uuid::new_v4().to_string();
    h.desktop_control(DesktopSupervisorCommand::StartSave {
        request_id: id.clone(),
        reason: "Main33: сохранить Desktop перед обновлением worker".into(),
    })
    .await?;
    let saved = phase(h, &id, DesktopSupervisorPhase::Saved).await?;
    publish(&input.root, "desktop-cutover-saved.json", &saved)?;
    h.desktop_control(DesktopSupervisorCommand::RequestExit {
        request_id: id.clone(),
    })
    .await?;
    let exited = phase(h, &id, DesktopSupervisorPhase::Exited).await?;
    publish(&input.root, "desktop-cutover-exited.json", &exited)?;
    let record: DesktopExitRecord =
        serde_json::from_value(exited.outbox.clone().ok_or("GUI outbox missing")?)
            .map_err(|e| e.to_string())?;
    let DesktopExitDelivery::Exited {
        receipt, physical, ..
    } = &record.delivery
    else {
        return Err("Original Main33 GUI kernel exit unconfirmed".into());
    };
    if physical.process.process_id != original.process_id
        || !physical.exact_process_exited
        || receipt.state_file.path
            != runtime
                .join(winbridge_core::desktop_state::DESKTOP_STATE_FILE)
                .to_string_lossy()
        || !exited.exit_custody_held
        || record.intent.binding.update_id != h.record.spec.update_id
    {
        return Err("Main33 original GUI/state scope changed".into());
    }
    let status = gui.closed(15).await?;
    if !status.success() {
        return Err("Original Main33 GUI exited unsuccessfully".into());
    }
    let lease = fs::File::open(runtime.join("update-state/desktop-launch.lock"))
        .map_err(|e| e.to_string())?;
    let lease_id = winbridge_platform::file_identity(&lease).map_err(|e| e.to_string())?;
    drop(lease);
    publish(
        &input.root,
        "desktop-cutover.json",
        &serde_json::json!({
            "schemaVersion":1,"kind":"main33_original_desktop_exit","passed":true,
            "background":true,"automaticReopen":false,"originalGui":original,
            "saved":saved,"exited":exited,"stateFile":receipt.state_file,
            "launchLeaseIdentity":lease_id,"ownedGuiJobEmpty":true,"runtimeDirectory":cfg.runtime_directory,
        }),
    )
}

/// Real first-cycle headless preparation. The original worker alone calls its
/// supervisor mailbox; the harness cannot substitute its own PID/nonce.
pub(super) async fn prepare_headless_cutover(
    h: &mut SupervisorHandle,
    input: &Input,
) -> Result<()> {
    use winbridge_update::{artifact, journal::UpdateJournal};
    let layout = input.fixture_layout()?;
    let runtime = layout.runtime();
    if !input.headless_preparation
        || input.desktop_preparation
        || winbridge_update::journal::UPDATE_SCHEMA_VERSION != 27
    {
        return Err("Explicit headless schema27 fixture required".into());
    }
    // Materialize a valid pre-existing draft. The updater must never save or
    // rewrite this fixture; no GUI Saved receipt is manufactured for it.
    let state_path = runtime.join(winbridge_protocol::DESKTOP_STATE_FILE);
    let state: winbridge_protocol::DesktopDraftState =
        serde_json::from_value(serde_json::json!({"schemaVersion":1,"drafts":[]}))
            .map_err(|e| e.to_string())?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&state_path)
        .map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut file, &state).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    let original_state = artifact::inspect_image(&state_path)?;
    let directory = runtime.join("update-state");
    let id = uuid::Uuid::new_v4().to_string();
    let before = UpdateJournal::read_snapshot(&directory, Some(&h.record.spec.update_id))
        .map_err(|e| e.to_string())?
        .1
        .ok_or("Original headless root missing")?;
    if before.phase != UpdatePhase::CandidateVerified {
        return Err("Headless preparation must precede drain".into());
    }
    let command = DesktopSupervisorCommand::PrepareHeadless {
        request_id: id.clone(),
        reason: "Main33: закрытый Desktop, удержать исходный launch gate".into(),
    };
    let preparation_started = Instant::now();
    h.desktop_control(command.clone()).await?;
    let prepared = phase(h, &id, DesktopSupervisorPhase::Headless).await?;
    let preparation_elapsed_ms = preparation_started.elapsed().as_millis() as u64;
    let duplicate = h.desktop_control(command).await?;
    if prepared != duplicate || prepared.outbox.is_some() || prepared.exit_custody_held {
        return Err("Headless duplicate changed scope or claimed GUI Save/Exit".into());
    }
    let rejected_gui_reply = h
        .desktop_control(DesktopSupervisorCommand::StartSave {
            request_id: uuid::Uuid::new_v4().to_string(),
            reason: "Must not replace original headless mode".into(),
        })
        .await?;
    // A successfully transported reply may contain an application refusal.
    // Transport success does not mean StartSave was accepted by the actor.
    let rejected_gui = rejected_gui_reply
        .error
        .clone()
        .ok_or("GUI Save accepted after headless selection")?;
    let after_rejected_gui = h
        .desktop_control(DesktopSupervisorCommand::Observe {
            request_id: id.clone(),
        })
        .await?;
    if rejected_gui_reply.outbox.is_some()
        || rejected_gui_reply.driver_active
        || rejected_gui_reply.exit_custody_held
        || after_rejected_gui != prepared
    {
        return Err("Rejected GUI request changed the original headless attempt".into());
    }
    let registration =
        winbridge_platform::desktop_launch_gate::DesktopPresenceLease::try_register(&directory)
            .err()
            .ok_or("Original headless gate failed to reject a new registration")?;
    if registration.raw_os_error() != fs2::lock_contended_error().raw_os_error() {
        return Err(format!(
            "Registration refused for an unrelated reason: {registration}"
        ));
    }
    let mut launches = Vec::new();
    for (name, args) in [
        ("headless-blocked-foreground", vec![]),
        ("headless-blocked-background", vec!["--background".into()]),
    ] {
        let mut gui = Gui::spawn(&input.root, runtime, name, args.clone())?;
        let identity = gui
            .child
            .identity()
            .cloned()
            .ok_or("Owned blocked GUI identity missing")?;
        let status = gui.closed(15).await?;
        let stderr_path = input.root.join(format!("{name}-stderr.log"));
        if fs::metadata(&stderr_path).map_err(|e| e.to_string())?.len() > 32768 {
            return Err("Unexpected blocked-launch diagnostics; preserve original logs".into());
        }
        let stderr = fs::read_to_string(&stderr_path).map_err(|e| e.to_string())?;
        if status.code() != Some(3)
            || !stderr.contains("WinBridge interface could not register its runtime:")
            || !stderr.contains("stopped before opening state or UI")
            || artifact::inspect_image(&state_path)? != original_state
        {
            return Err("Headless GUI refusal/state preservation not proved".into());
        }
        launches.push(
            serde_json::json!({"name":name,"arguments":args,"identity":identity,
            "exitCode":3,"ownedJobEmpty":true,"stderr":stderr}),
        );
    }
    if UpdateJournal::inspect_desktop_exit(&directory, &h.record.spec.update_id)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Err("Headless preparation unexpectedly created a GUI outbox".into());
    }
    let after = UpdateJournal::read_snapshot(&directory, Some(&h.record.spec.update_id))
        .map_err(|e| e.to_string())?
        .1
        .ok_or("Original headless root disappeared")?;
    if after != before {
        return Err("Headless preparation changed the original root before drain".into());
    }
    let lease = fs::File::open(directory.join("desktop-launch.lock")).map_err(|e| e.to_string())?;
    let lease_id = winbridge_platform::file_identity(&lease).map_err(|e| e.to_string())?;
    publish(
        &input.root,
        "headless-cutover.json",
        &serde_json::json!({
            "schemaVersion":1,"kind":"main33_original_headless_preparation","passed":true,
            "automaticReopen":false,"noGuiSaveOrExit":true,"prepared":prepared,"duplicate":duplicate,
        "preparationElapsedMs":preparation_elapsed_ms,
            "rejectedGuiStart":rejected_gui,"rejectedGuiReply":rejected_gui_reply,
            "afterRejectedGuiStart":after_rejected_gui,"registrationError":registration.raw_os_error(),
            "blockedLaunches":launches,"stateFile":original_state,"launchLeaseIdentity":lease_id,
            "runtimeDirectory":runtime,"rootBefore":before,"rootAfter":after,
            "worker":h.record.spec.worker,"supervisor":h.record.process,"launchId":h.record.spec.launch_id,
            "ownerId":h.record.owner_id,"ownerEpoch":h.record.owner_epoch,
        }),
    )
}
