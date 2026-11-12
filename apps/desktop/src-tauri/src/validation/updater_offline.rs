//! Explicit native presentation fixture. Does not claim runtime installation.
use super::*;
use std::io::Read;
use winbridge_protocol::update::{DesktopUpdateState, DesktopUpdateStatus};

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
    Ok(serde_json::json!({
        "kind":"desktop_update_presentation_fixture",
        "syntheticFixture":true,
        "updateId":expected.update_id,
        "workerOffline":true,
        "trayReady":true,
        "webviewResultVisible":true,
        "invalidProjectionClearsOldResult":true,
        "projectionRecoveryRendered":true,
        "runtimeApplied":false
    }))
}
