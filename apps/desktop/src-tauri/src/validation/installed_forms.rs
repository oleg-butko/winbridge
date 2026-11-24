//! Fixed forms-only automation in the explicitly designated test installations.
//! No command submission, updater authorization or external script endpoint.
use super::*;
use std::path::Path;

const DRAFT: &str = "{\"installed-update\":\"Незаконченная форма ✓ 🚀\"";

fn slot(runtime: &Path) -> Option<&'static str> {
    match runtime.file_name().and_then(|name| name.to_str()) {
        Some("runtime-test") => Some("203"),
        Some("runtime-test-204") => Some("204"),
        Some("runtime-test-205") => Some("205"),
        _ => None,
    }
}

fn permitted_scope(
    runtime: &Path,
    root: &Path,
    report_parent: &Path,
    instance: &str,
    node: &str,
) -> bool {
    slot(runtime).is_some_and(|slot| {
        runtime.parent() == Some(root)
            && report_parent.starts_with(root.join(r".winbridge\updater\staging"))
            && instance == format!("installed-update-test-{slot}")
            && node == format!("win{slot}-updater-test")
    })
}

pub(super) fn matches(
    runtime: &Path,
    report: &Path,
    info: &winbridge_protocol::WorkerInfo,
) -> Result<bool, String> {
    if slot(runtime).is_none() {
        return Ok(false);
    }
    let root = Path::new(r"K:\_proj-26\winbridge")
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if runtime.parent() != Some(root.as_path()) {
        return Err("Installed forms require the designated test runtime root".into());
    }
    winbridge_platform::require_safe_path(report).map_err(|error| error.to_string())?;
    let parent = report
        .parent()
        .ok_or("Forms report parent missing")?
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if !permitted_scope(runtime, &root, &parent, &info.instance_id, &info.node_id)
        || !info.workflow_available
    {
        return Err("Installed forms scope/report/worker differs".into());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forms_refuse_production_runtime_foreign_reports_and_cross_slot_binding() {
        let root = Path::new(r"K:\_proj-26\winbridge");
        let report = root.join(r".winbridge\updater\staging\case");
        let runtime = root.join("runtime-test-204");
        assert!(permitted_scope(
            &runtime,
            root,
            &report,
            "installed-update-test-204",
            "win204-updater-test"
        ));
        assert!(!permitted_scope(
            &root.join("runtime"),
            root,
            &report,
            "installed-update-test-204",
            "win204-updater-test"
        ));
        assert!(!permitted_scope(
            &runtime,
            root,
            Path::new(r"K:\user-data"),
            "installed-update-test-204",
            "win204-updater-test"
        ));
        assert!(!permitted_scope(
            &runtime,
            root,
            &report,
            "installed-update-test-203",
            "win203-updater-test"
        ));
        assert!(!permitted_scope(
            &Path::new(r"K:\other").join("runtime-test-204"),
            root,
            &report,
            "installed-update-test-204",
            "win204-updater-test"
        ));
    }
}

pub(super) async fn run(
    app: &tauri::AppHandle,
    store: Arc<DesktopDraftStore>,
    report: &Path,
    restore: bool,
) -> Result<(), String> {
    let main = app
        .get_webview_window("main")
        .ok_or("Main window missing")?;
    if !app.state::<Validation>().enabled || !main.is_minimized().map_err(|e| e.to_string())? {
        return Err("Installed form automation requires its explicit minimized test window".into());
    }
    ui_value(app,"installed-forms-ready","const form=document.querySelector('[data-testid=prepare-workflow-json]'); const volume=document.querySelector('[data-testid=prepare-volume]'); return !!form && !form.disabled && !!volume && !volume.disabled;").await?;
    if !restore {
        set_text(app, "prepare-workflow-json", DRAFT).await?;
        set_text(app, "prepare-volume", "37").await?;
    }
    ui_value(app,"installed-form-restored",&format!("return document.querySelector('[data-testid=prepare-workflow-json]')?.value === {} && document.querySelector('[data-testid=prepare-volume]')?.value === '37';",serde_json::to_string(DRAFT).map_err(|e|e.to_string())?)).await?;
    wait("installed forms saved by their real producers", || {
        let state = store.load()?;
        Ok(state
            .workflow_profiles
            .iter()
            .any(|profile| profile.name.is_empty() && profile.parameters_json == DRAFT)
            && state.notification_preferences.volume_percent == 37
            && !state.notification_preferences.sound_enabled)
    })
    .await?;
    let blocked_settings = !restore
        && report.file_name().and_then(|name| name.to_str())
            == Some("installed-forms-blocked.json");
    if blocked_settings {
        let original = ui_value(app,"installed-settings-ready","const field=document.querySelector('[data-testid=settings-json]'); return field && !field.readOnly && field.value;").await?;
        let original = original
            .as_str()
            .ok_or("Settings producer did not expose its text")?
            .to_owned();
        set_text(app, "settings-json", &(original + "\n ")).await?;
        ui_value(app,"installed-settings-dirty","return document.querySelector('#native-settings')?.textContent.includes('Есть несохранённые изменения');").await?;
    }
    if restore {
        app.state::<Validation>()
            .allow_close
            .store(true, Ordering::SeqCst);
        click(app, "main", "companion-hide").await?;
        wait("restored Desktop hidden in tray", || {
            Ok(!main.is_visible().map_err(|e| e.to_string())?
                && app
                    .state::<super::super::companion::Companion>()
                    .snapshot()?
                    .tray_ready)
        })
        .await?;
    }
    desktop_prepare::publish(
        report,
        &serde_json::json!({
            "passed":true,"kind":if restore {"installed_forms_restored"} else {"installed_forms_seeded"},
            "actualDom":true,"minimizedAtStart":true,"soundEnabled":false,
        "settingsBlocked":blocked_settings,
            "hiddenInTray":restore,"state":store.load()?,
            "process":winbridge_platform::infrastructure::stamp(std::process::id()).map_err(|e|e.to_string())?
        }),
    )?;
    if restore {
        app.state::<Validation>()
            .allow_close
            .store(true, Ordering::SeqCst);
        click(app, "main", "companion-quit").await?;
    } else if blocked_settings {
        // The owning test releases this only after observing the SAME update's
        // refusal and abort. Discard a form-only whitespace edit, never save config.
        let release = report.with_extension("release");
        while !release.try_exists().map_err(|error| error.to_string())? {
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        }
        // textarea.value normalizes CRLF to LF. Replaying that DOM text would
        // leave a byte-sensitive config form dirty on Windows. Use the real
        // discard action, which restores settings.savedJson without writing it.
        click(app, "main", "settings-discard").await?;
        ui_value(app,"installed-settings-reverted","return document.querySelector('#native-settings')?.textContent.includes('Форма совпадает с сохранённым файлом');").await?;
        app.state::<Validation>()
            .allow_close
            .store(true, Ordering::SeqCst);
        click(app, "main", "companion-quit").await?;
    }
    // Seed mode keeps this same original GUI alive for ordinary updater Save/Exit.
    Ok(())
}
