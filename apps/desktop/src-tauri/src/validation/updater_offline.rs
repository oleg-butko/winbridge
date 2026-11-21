//! Explicit native presentation fixture. Does not claim runtime installation.
use super::*;
use std::io::{Read, Write};
use winbridge_protocol::update::{
    DesktopEarlyUpdateAttempt, DesktopUpdateState, DesktopUpdateStatus, UpdatePhase,
};

async fn require_ui(
    app: &tauri::AppHandle,
    expected: &DesktopUpdateStatus,
    invalid: bool,
) -> Result<(), String> {
    wait("offline updater companion snapshot", || {
        let status = app
            .state::<super::super::companion::Companion>()
            .snapshot()?;
        Ok(status.tray_ready
            && !status.worker_connected
            && status.error.is_some()
            && status.desktop_update_error == invalid
            && if invalid {
                status.desktop_update.is_none()
            } else {
                status.desktop_update.as_ref() == Some(expected)
            })
    })
    .await?;
    let expected_id =
        serde_json::to_string(&expected.update_id).map_err(|error| error.to_string())?;
    let expression = format!(
        r#"const status = document.querySelector('[data-testid="desktop-update-status"]');
           const error = document.querySelector('[data-testid="desktop-update-error"]');
           return {{status:!!status, error:!!error, matches:!!status && status.textContent.includes({expected_id}) && status.textContent.includes("Обновление остановлено до переключения runtime")}};"#
    );
    for _ in 0..40 {
        let view = js(app, "main", "offline-updater-dom", &expression).await?;
        if view["error"] == invalid && view["status"] == !invalid && view["matches"] == !invalid {
            return Ok(());
        }
        pause().await;
    }
    Err("Offline updater result was not rendered in the WebView".into())
}

async fn require_interrupted_attempt(
    app: &tauri::AppHandle,
    attempt: &DesktopEarlyUpdateAttempt,
) -> Result<(), String> {
    wait("offline interrupted update snapshot", || {
        let status = app
            .state::<super::super::companion::Companion>()
            .snapshot()?;
        Ok(!status.worker_connected
            && status.desktop_early_update_attempt.as_ref() == Some(attempt))
    })
    .await?;
    let update = attempt.update.as_ref().ok_or("Rooted attempt required")?;
    let command = serde_json::to_string(&format!(
        ".\\winbridge-update.exe journal status {}",
        update.update_id
    ))
    .map_err(|error| error.to_string())?;
    let key = serde_json::to_string(&attempt.key).map_err(|error| error.to_string())?;
    let expression = format!(
        r#"const warning = document.querySelector('[data-testid="desktop-early-update-attempt"]');
           const text = warning?.textContent ?? "";
           return {{command: text.includes({command}), key: text.includes({key}), workerCommand: text.includes("update-status")}};"#
    );
    for _ in 0..40 {
        let view = js(app, "main", "offline-interrupted-attempt-dom", &expression).await?;
        if view["command"] == true && view["key"] == true && view["workerCommand"] == false {
            return Ok(());
        }
        pause().await;
    }
    Err("Offline interrupted-update journal command was not rendered".into())
}

pub(super) async fn run(app: &tauri::AppHandle) -> Result<serde_json::Value, String> {
    if !cfg!(windows) {
        return Err("This presentation scenario requires actual Windows".into());
    }
    let runtime = std::env::current_exe()
        .map_err(|error| error.to_string())?
        .parent()
        .ok_or("Desktop runtime missing")?
        .to_path_buf();
    let marker = runtime.join("desktop-update-validation.json");
    winbridge_platform::require_safe_path(&marker).map_err(|error| error.to_string())?;
    let marker_file = std::fs::File::open(&marker).map_err(|error| error.to_string())?;
    winbridge_platform::require_single_link_handle(&marker_file)
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    marker_file
        .take(1025)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > 1024 {
        return Err("Oversized offline validation marker".into());
    }
    let marker: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let directory = runtime.join("update-state");
    let expected = winbridge_platform::desktop_update_status::read(&directory)
        .map_err(|error| error.to_string())?
        .ok_or("Offline status fixture missing")?;
    if marker["schemaVersion"] != 1
        || marker["kind"] != "desktop_update_presentation_fixture"
        || marker["updateId"] != expected.update_id
        || expected.state != DesktopUpdateState::FailedBeforeCutover
    {
        return Err("Explicit isolated presentation fixture required".into());
    }
    let pin = winbridge_platform::source_files::PinnedDirectory::acquire(&directory, None)
        .map_err(|error| error.to_string())?;
    let status_file = directory.join(DesktopUpdateStatus::FILE_NAME);
    app.state::<Validation>().progress(
        "Проверка сохранённого результата при выключенном тестовом worker",
        None,
    );
    require_ui(app, &expected, false).await?;

    app.state::<Validation>().progress(
        "Проверка ошибки чтения и удаления прежнего результата из UI",
        None,
    );
    pin.revalidate().map_err(|error| error.to_string())?;
    std::fs::write(&status_file, br#"{"schemaVersion":999}"#).map_err(|error| error.to_string())?;
    require_ui(app, &expected, true).await?;

    app.state::<Validation>()
        .progress("Восстановление сохранённого результата в UI", None);
    pin.revalidate().map_err(|error| error.to_string())?;
    std::fs::write(
        &status_file,
        serde_json::to_vec(&expected).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    require_ui(app, &expected, false).await?;

    app.state::<Validation>().progress(
        "Проверка команды чтения журнала после прерванного переключения",
        None,
    );
    let interrupted = DesktopUpdateStatus {
        update_id: uuid::Uuid::new_v4().to_string(),
        phase: UpdatePhase::Replacing,
        state: DesktopUpdateState::InProgress,
        ..expected.clone()
    };
    let attempt = DesktopEarlyUpdateAttempt {
        schema_version: 1,
        attempt_id: uuid::Uuid::new_v4().to_string(),
        key: "offline-interrupted-fixture".into(),
        target_source_commit: interrupted.target_source_commit.clone(),
        detail: "Сценарий тестирования прерванного переключения".into(),
        reported_at_ms: interrupted.updated_at_ms,
        update: Some(interrupted),
        previous_outcome: Some(expected.clone()),
    };
    pin.revalidate().map_err(|error| error.to_string())?;
    let attempt_file = directory.join(DesktopEarlyUpdateAttempt::FILE_NAME);
    let bytes = serde_json::to_vec(&attempt).map_err(|error| error.to_string())?;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(attempt_file)
        .and_then(|mut file| file.write_all(&bytes))
        .map_err(|error| error.to_string())?;
    require_interrupted_attempt(app, &attempt).await?;
    Ok(serde_json::json!({
        "kind":"desktop_update_presentation_fixture",
        "syntheticFixture":true,
        "updateId":expected.update_id,
        "workerOffline":true,
        "trayReady":true,
        "webviewResultVisible":true,
        "invalidProjectionClearsOldResult":true,
        "projectionRecoveryRendered":true,
        "interruptedAttemptJournalCommandRendered":true,
        "runtimeApplied":false
    }))
}
