//! Explicit GUI scenario. No debugger/listener, no commands/tasks submitted.
use super::*;
use std::{fs::OpenOptions, io::Write, path::Path};
use winbridge_protocol::update::*;
pub(super) const ARGUMENTS: &str = "[\"echo\", \"Сохранить формы ✓ 🚀\"]";
const PROFILE: &str = "{\"projectId\":\"source\",\"native\":\"Именованный профиль ✓ 🧪\"}";
const DRAFT: &str = "{\"native\":\"Незаконченный черновик 🚀\"";
const NAME: &str = "Профиль 保存 🧪";
pub(super) fn publish(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?)
        .and_then(|()| file.sync_all())
        .map_err(|e| e.to_string())
}
async fn dropdown(app: &tauri::AppHandle, id: &str, value: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(&format!("[data-testid=\"{id}\"]")).map_err(|e| e.to_string())?;
    ui_value(app, "desktop-delivery-scroll", &format!("const field=document.querySelector({selector});if(!field || field.disabled)return false;field.scrollIntoView({{block:'center'}});return true;")).await?;
    pause().await;
    click(app, "main", id).await?;
    let value = serde_json::to_string(value).map_err(|e| e.to_string())?;
    let selection = format!(
        "const field=document.querySelector({selector});const expected={value};{}",
        include_str!("desktop_select.js")
    );
    ui_value(app, "desktop-delivery-option", &selection).await?;
    // An attempted click is not proof that the controlled field accepted it.
    // Fail before starting updater Save when the real producer did not change.
    ui_value(
        app,
        "desktop-delivery-selected",
        &format!("return document.querySelector({selector})?.value === {value};"),
    )
    .await?;
    Ok(())
}
pub(super) async fn run(
    app: &tauri::AppHandle,
    address: Result<String, String>,
    store: Result<Arc<DesktopDraftStore>, String>,
    report: &Path,
    restore: bool,
) -> Result<(), String> {
    let address = address?;
    let store = store?;
    let runtime = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("GUI runtime missing")?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let root = runtime.parent().ok_or("GUI fixture root missing")?;
    let LocalResponse::Info { info } = call(&address, LocalRequest::Info).await? else {
        return Err("Fixture worker Info missing".into());
    };
    if super::installed_forms::matches(&runtime, report, &info)? {
        return super::installed_forms::run(app, store, report, restore).await;
    }
    if report
        .parent()
        .and_then(|p| p.canonicalize().ok())
        .as_deref()
        != Some(root)
        || !info.instance_id.starts_with("desktop-gate-205-")
        || info.node_id != "desktop-validation"
        || info.projects.len() != 2
        || !app.state::<Validation>().enabled
    {
        return Err(
            "Refusing desktop scenario outside explicit owned worker/runtime/report scope".into(),
        );
    }
    let main_window = app
        .get_webview_window("main")
        .ok_or("Main window missing")?;
    if !main_window
        .is_minimized()
        .map_err(|error| error.to_string())?
    {
        return Err("Save/Exit automation requires its main window to stay minimized".into());
    }
    app.state::<Validation>().progress(
        "Проверка настоящих очередей форм; команды не выполняются",
        None,
    );
    ui_value(app,"desktop-form-ready","const command=document.querySelector('[data-testid=command-executable]');return !!command && !command.disabled && !!document.querySelector('[data-testid=prepare-workflow-json]');").await?;
    if restore {
        ui_value(
            app,
            "desktop-command-restored",
            &format!(
                "return document.querySelector('[data-testid=command-arguments]')?.value === {};",
                serde_json::to_string(ARGUMENTS).map_err(|e| e.to_string())?
            ),
        )
        .await?;
        ui_value(app,"desktop-workflow-restored",&format!("return document.querySelector('[data-testid=prepare-workflow-json]')?.value === {};",serde_json::to_string(DRAFT).map_err(|e| e.to_string())?)).await?;
        ui_value(app,"desktop-delivery-restored","return document.querySelector('[data-testid=prepare-delivery-project]')?.value === 'secondary';").await?;
        ui_value(
            app,
            "desktop-preferences-restored",
            "return document.querySelector('[data-testid=prepare-volume]')?.value === '37';",
        )
        .await?;
        let state = store.load()?;
        require_state(&state)?;
        publish(
            report,
            &serde_json::json!({"passed":true,"kind":"desktop_restored_after_gate_release","windowMinimized":main_window.is_minimized().map_err(|e|e.to_string())?,"actualDomCommand":true,"actualDomWorkflow":true,"actualDomDelivery":true,"actualDomPreferences":true,"state":state,"process":winbridge_platform::infrastructure::stamp(std::process::id()).map_err(|e|e.to_string())?}),
        )?;
        app.state::<Validation>()
            .allow_close
            .store(true, Ordering::SeqCst);
        click(app, "main", "companion-quit").await?;
        return Ok(());
    }
    // The fixture's real supervisor/nonce is supplied locally by its owner.
    // This actual GUI OS peer MUST be refused as the wrong parent before SQL.
    let probe: serde_json::Value = serde_json::from_slice(
        &std::fs::read(root.join("gui-parent-probe.private.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let request: DesktopSupervisorRequest =
        serde_json::from_value(probe["request"].clone()).map_err(|e| e.to_string())?;
    let endpoint = probe["endpoint"].as_str().ok_or("Probe endpoint missing")?;
    let pid: u32 = probe["serverPid"]
        .as_u64()
        .and_then(|n| n.try_into().ok())
        .ok_or("Probe original server PID missing")?;
    let refused: DesktopSupervisorReply =
        winbridge_transport::supervisor::call(endpoint, pid, &request)
            .await
            .map_err(|e| e.to_string())?;
    if refused.error.is_none()
        || refused.outbox.is_some()
        || refused.driver_active
        || refused.exit_custody_held
    {
        return Err("Wrong GUI parent was admitted or learned outbox state".into());
    }
    if root.join("desktop-delay-exit").exists() {
        if root.file_name().and_then(|name| name.to_str()) != Some("desktop-case")
            || report.file_name().and_then(|name| name.to_str()) != Some("gui-prepare.json")
        {
            return Err("Late Exit requires the dedicated GUI case".into());
        }
        *app.state::<Validation>()
            .late_exit_release
            .lock()
            .map_err(|_| "Late Exit fixture lock poisoned")? =
            Some(root.join("gui-late-exit.release"));
    }
    app.state::<Validation>()
        .hold_next_save_ack
        .store(true, Ordering::SeqCst);
    set_text(app, "command-executable", "cmd.exe").await?;
    wait("first real save ACK held", || {
        Ok(app
            .state::<Validation>()
            .save_ack_waiting
            .load(Ordering::SeqCst))
    })
    .await?;
    set_text(app, "command-arguments", ARGUMENTS).await?;
    dropdown(app, "prepare-delivery-project", "secondary").await?;
    set_text(app, "prepare-workflow-json", PROFILE).await?;
    set_text(app, "prepare-profile-name", NAME).await?;
    click(app, "main", "prepare-profile-save").await?;
    set_text(app, "prepare-workflow-json", DRAFT).await?;
    set_text(app, "prepare-volume", "37").await?;
    publish(
        report,
        &serde_json::json!({"passed":true,"kind":"desktop_queues_armed","windowMinimized":main_window.is_minimized().map_err(|e|e.to_string())?,"wrongParentRefusedBeforeSql":true,"ackHeld":true,"process":winbridge_platform::infrastructure::stamp(std::process::id()).map_err(|e|e.to_string())?,"expectedArguments":ARGUMENTS,"expectedProfile":PROFILE,"expectedDraft":DRAFT,"expectedName":NAME}),
    )?;
    wait("original updater waits for frontend", || {
        Ok(super::super::desktop_prepare::validation_observation(app)?
            .is_some_and(|v| v.phase == DesktopGuiPhase::WaitingFrontend))
    })
    .await?;
    ui_value(app,"desktop-admission-closed","const pane=document.querySelector('#desktop-update-preparation');if(!pane)return false;pane.scrollIntoView({block:'center'});const box=pane.getBoundingClientRect();return box.height>0 && box.top<innerHeight && box.bottom>0 && document.querySelector('[data-testid=command-arguments]').disabled && document.querySelector('[data-testid=prepare-workflow-json]').disabled;").await?;
    let before = store.load()?;
    if before
        .drafts
        .iter()
        .any(|draft| draft.arguments_json == ARGUMENTS)
    {
        return Err("Held queue tail was unexpectedly acknowledged before release".into());
    }
    publish(
        &report.with_extension("waiting.json"),
        &serde_json::json!({"frontendAdmissionClosed":true,"backendNotSaved":true,"state":before}),
    )?;
    app.state::<Validation>().progress(
        "Updater ждёт очереди; исходный save ACK освобождается",
        None,
    );
    app.state::<Validation>().save_ack_release.notify_one();
    wait("backend original Saved", || {
        Ok(super::super::desktop_prepare::validation_observation(app)?
            .is_some_and(|v| v.phase == DesktopGuiPhase::Saved))
    })
    .await?;
    ui_value(app,"desktop-saved-visible","const pane=document.querySelector('#desktop-update-preparation');const box=pane?.getBoundingClientRect();return pane?.textContent.includes('Файл сохранён.') && box.height>0 && box.top<innerHeight && box.bottom>0 && document.querySelector('[data-testid=command-arguments]').disabled && document.querySelector('[data-testid=prepare-workflow-json]').disabled;").await?;
    let state = store.load()?;
    require_state(&state)?;
    let observed = super::super::desktop_prepare::validation_observation(app)?
        .ok_or("Original Saved observation missing")?;
    publish(
        &report.with_extension("saved.json"),
        &serde_json::json!({"passed":true,"kind":"desktop_saved_before_external_exit","state":state,"observation":observed,"actualUiBlocked":true}),
    )?;
    app.state::<Validation>().progress(
        "Файл подтверждён; ожидание отдельной authenticated Exit команды",
        None,
    );
    // Intentionally no normal quit. The original supervisor owns the next
    // Exit; its kernel handle and exclusive gate decide the native result.
    Ok(())
}
fn require_state(state: &winbridge_protocol::DesktopDraftState) -> Result<(), String> {
    if !state.drafts.iter().any(|d| d.arguments_json == ARGUMENTS)
        || !state
            .delivery_drafts
            .iter()
            .any(|d| d.project_id == "secondary")
        || !state
            .workflow_profiles
            .iter()
            .any(|p| p.name == NAME && p.parameters_json == PROFILE)
        || !state
            .workflow_profiles
            .iter()
            .any(|p| p.name.is_empty() && p.parameters_json == DRAFT)
        || state.notification_preferences.volume_percent != 37
        || state.notification_preferences.sound_enabled
    {
        return Err(
            "Actual command/delivery/workflow/preferences state differs from queued Unicode forms"
                .into(),
        );
    }
    Ok(())
}
