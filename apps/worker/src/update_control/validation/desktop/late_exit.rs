use super::*;
use winbridge_update::{
    desktop_exit::{DesktopExitDelivery, DesktopExitRecord},
    journal::JournalErrorCode,
};

pub(super) async fn reconcile(
    handle: &mut SupervisorHandle,
    gui: &mut Gui,
    root: &Path,
    request_id: &str,
) -> Result<DesktopSupervisorReply> {
    let observe = DesktopSupervisorCommand::Observe {
        request_id: request_id.into(),
    };
    let until = Instant::now()
        + Duration::from_millis(winbridge_protocol::update::DESKTOP_PREPARATION_WINDOW_MS)
        + Duration::from_secs(15);
    let pending = loop {
        let view = handle.desktop_control(observe.clone()).await?;
        if !view.driver_active {
            break view;
        }
        if Instant::now() >= until {
            return Err("Original physical Exit wait did not finish".into());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    let record = outbox(&pending)?;
    let wall_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_millis();
    if pending.phase != DesktopSupervisorPhase::Indeterminate
        || pending.exit_custody_held
        || !matches!(&record.delivery, DesktopExitDelivery::ExitIssued { .. })
        || wall_ms < u128::from(record.intent.binding.deadline_at_ms)
    {
        return Err("Expected the acknowledged Exit to outlive its original deadline".into());
    }
    let held = marker(&root.join("gui-late-exit.held.json"), 5).await?;
    let desktop = &record.intent.binding.desktop;
    if held["process"] != serde_json::json!(desktop.process)
        || held["observation"]["requestId"] != request_id
        || held["observation"]["intentSha256"] != record.intent.intent_sha256
        || held["observation"]["phase"] != "exit_requested"
        || gui.child.id() != desktop.process.process_id
        || gui.child.try_wait().map_err(|e| e.to_string())?.is_some()
    {
        return Err("The originally authorized Desktop did not stay alive".into());
    }

    let before = handle.candidate_drain(false).await?;
    let worker_before = handle.worker_drain_observation().await?;
    let refusal = super::super::super::management_status::reconcile_desktop_exit_before_abort(
        handle, request_id,
    )
    .await
    .err()
    .ok_or("Abort preflight accepted a still-running Desktop")?;
    let after_refusal = handle.desktop_control(observe.clone()).await?;
    let after = handle.candidate_drain(false).await?;
    let worker_after = handle.worker_drain_observation().await?;
    let directory = root.join("runtime/update-state");
    let absent = UpdateJournal::inspect_abort(&directory, &handle.record.spec.update_id)
        .is_err_and(|error| error.code == JournalErrorCode::NotFound);
    if !refusal.starts_with("Original operation remains unconfirmed")
        || before.update.phase != UpdatePhase::CandidateVerified
        || before.update != after.update
        || worker_before.lease != worker_after.lease
        || after_refusal.outbox != pending.outbox
        || after_refusal.exit_custody_held
        || after_refusal.driver_active
        || gui.child.try_wait().map_err(|e| e.to_string())?.is_some()
        || !absent
    {
        return Err("Abort preflight changed the original attempt while Desktop was alive".into());
    }
    publish(
        root,
        "desktop-late-exit-refused.json",
        &serde_json::json!({"pending":pending,"afterRefusal":after_refusal,"refusal":refusal,
            "beforeRoot":before.update,"afterRoot":after.update,"beforeLease":worker_before.lease,
            "afterLease":worker_after.lease,"abortAbsent":absent,"originalGuiAlive":true}),
    )?;

    fs::File::create_new(root.join("gui-late-exit.release")).map_err(|e| e.to_string())?;
    if !gui.closed(15).await?.success() {
        return Err("Original Desktop did not finish its acknowledged Exit".into());
    }
    super::super::super::management_status::reconcile_desktop_exit_before_abort(handle, request_id)
        .await?;
    let exited = handle.desktop_control(observe).await?;
    let completed = outbox(&exited)?;
    let DesktopExitDelivery::Exited { physical, .. } = completed.delivery else {
        return Err("Original late Desktop Exit confirmation missing".into());
    };
    if completed.intent != record.intent
        || physical.process != desktop.process
        || physical.observed_at_ms < record.intent.binding.deadline_at_ms
        || !exited.exit_custody_held
    {
        return Err("Late Desktop Exit did not preserve original custody".into());
    }
    Ok(exited)
}

fn outbox(view: &DesktopSupervisorReply) -> Result<DesktopExitRecord> {
    serde_json::from_value(view.outbox.clone().ok_or("Missing original Exit outbox")?)
        .map_err(|e| e.to_string())
}
