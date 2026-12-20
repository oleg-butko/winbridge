#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod companion;
#[cfg(windows)]
mod desktop_prepare;
#[cfg(windows)]
mod desktop_session;
mod diagnostics;
mod launch;
mod saved_state;
mod support;
mod validation;
#[cfg(windows)]
mod worker_identity;
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tauri::Manager;

use winbridge_core::config::{DesktopConfig, WorkerConfig, DESKTOP_CONFIG_FILE};
use winbridge_core::desktop_state::{DesktopDraftStore, DESKTOP_STATE_FILE};
use winbridge_protocol::{
    CommandDraft, DeliveryDraft, DesktopDraftState, LocalRequest, LocalResponse, WorkflowProfile,
};

struct WorkerEndpoint(Result<String, String>);
struct DesktopState(Result<Arc<DesktopDraftStore>, String>);
#[derive(Default)]
struct DesktopExitFreeze(std::sync::Mutex<Option<saved_state::SavedDesktopState>>);
struct DiagnosticDirectory(Result<std::path::PathBuf, String>);

#[tauri::command]
fn diagnostic_directory(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, DiagnosticDirectory>,
) -> Result<String, String> {
    main_only(&window)?;
    Ok(state
        .0
        .as_ref()
        .map_err(Clone::clone)?
        .to_string_lossy()
        .into())
}
#[tauri::command]
async fn save_diagnostic(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, DiagnosticDirectory>,
    request_id: String,
    json: String,
) -> Result<winbridge_protocol::SavedDiagnostic, String> {
    main_only(&window)?;
    if request_id.len() != 36
        || !request_id
            .bytes()
            .all(|c| c.is_ascii_hexdigit() || c == b'-')
        || json.len() > 512 * 1024
    {
        return Err("Invalid diagnostic save ID or preview exceeds 512 KiB".into());
    }
    let value: serde_json::Value =
        serde_json::from_str(&json).map_err(|e| format!("Preview is not valid JSON: {e}"))?;
    if value["kind"] != "winbridge_task_diagnostic"
        || value["schemaVersion"] != 1
        || !value["task"]["taskId"].is_string()
    {
        return Err("Preview must retain diagnostic kind/schemaVersion/taskId".into());
    }
    let directory = state.0.as_ref().map_err(Clone::clone)?.clone();
    tauri::async_runtime::spawn_blocking(move || {
        winbridge_platform::reports::publish(
            &directory,
            &format!("diagnostic-{request_id}.json"),
            json.as_bytes(),
        )
        .map_err(|e| {
            format!(
                "Diagnostic save not confirmed: {e}; files retained, retry uses the same save ID"
            )
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn main_only(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() == "main" {
        Ok(())
    } else {
        Err("This command is available in the main window only".into())
    }
}

#[tauri::command]
fn desktop_build() -> winbridge_protocol::BuildIdentity {
    winbridge_build_identity::build_identity()
}

async fn draft_operation<T: Send + 'static>(
    app: tauri::AppHandle,
    state: &DesktopState,
    operation: &'static str,
    action: impl FnOnce(Arc<DesktopDraftStore>) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let store = state.0.as_ref().map_err(Clone::clone)?.clone();
    let started = std::time::Instant::now();
    diagnostics::event(
        &app,
        "state.begin",
        serde_json::json!({"operation":operation}),
    );
    let result = tauri::async_runtime::spawn_blocking(move || action(store))
        .await
        .map_err(|e| e.to_string())
        .and_then(|value| value);
    diagnostics::event(
        &app,
        "state.end",
        serde_json::json!({"operation":operation,"ok":result.is_ok(),"elapsedMs":started.elapsed().as_millis()}),
    );
    result
}

#[tauri::command]
async fn load_command_drafts(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, DesktopState>,
) -> Result<DesktopDraftState, String> {
    main_only(&window)?;
    draft_operation(app, &state, "load", |store| store.load()).await
}

#[tauri::command]
async fn save_command_draft(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, DesktopState>,
    draft: CommandDraft,
) -> Result<(), String> {
    main_only(&window)?;
    let result = draft_operation(app.clone(), &state, "command", move |store| {
        store.save(draft)
    })
    .await;
    if result.is_ok() {
        app.state::<validation::Validation>().hold_save_ack().await;
    }
    result
}

#[tauri::command]
async fn save_delivery_draft(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, DesktopState>,
    draft: DeliveryDraft,
) -> Result<(), String> {
    main_only(&window)?;
    draft_operation(app, &state, "delivery", move |store| {
        store.save_delivery(draft)
    })
    .await
}

#[tauri::command]
async fn save_workflow_profile(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, DesktopState>,
    profile: WorkflowProfile,
) -> Result<(), String> {
    main_only(&window)?;
    draft_operation(app, &state, "workflow", move |store| {
        store.save_workflow(profile)
    })
    .await
}

#[tauri::command]
async fn worker_rpc(
    window: tauri::WebviewWindow,
    endpoint: tauri::State<'_, WorkerEndpoint>,
    request: LocalRequest,
) -> Result<LocalResponse, String> {
    main_only(&window)?;
    let address = endpoint.0.as_ref().map_err(Clone::clone)?;
    winbridge_transport::call(address, &request).await.map_err(|e| format!("Windows worker is unavailable: {e}. Start worker with the same config; accepted tasks continue independently of this window"))
}
#[tauri::command]
async fn operation_page(
    window: tauri::WebviewWindow,
    endpoint: tauri::State<'_, WorkerEndpoint>,
    request: winbridge_protocol::OperationPageRequest,
) -> Result<winbridge_protocol::OperationPage, String> {
    main_only(&window)?;
    winbridge_transport::operation_page(endpoint.0.as_ref().map_err(Clone::clone)?, &request).await
}

#[tauri::command]
async fn worker_rpc_fenced(
    window: tauri::WebviewWindow,
    endpoint: tauri::State<'_, WorkerEndpoint>,
    request: winbridge_protocol::FencedRequest,
) -> Result<winbridge_protocol::FencedResponse, String> {
    main_only(&window)?;
    let address = endpoint.0.as_ref().map_err(Clone::clone)?;
    winbridge_transport::call_fenced(address, &request).await.map_err(|e|format!("Ответ worker не подтверждён: {e}. Сохраните исходную incarnation и key; автоматического повтора нет"))
}

#[tauri::command]
async fn controller_connections(
    window: tauri::WebviewWindow,
    endpoint: tauri::State<'_, WorkerEndpoint>,
    request: winbridge_protocol::ControllerConnectionsRequest,
) -> Result<winbridge_protocol::ControllerConnections, String> {
    main_only(&window)?;
    winbridge_transport::controller_connections(
        endpoint.0.as_ref().map_err(Clone::clone)?,
        &request,
    )
    .await
}
#[tauri::command]
async fn operation_attribution(
    window: tauri::WebviewWindow,
    endpoint: tauri::State<'_, WorkerEndpoint>,
    request: winbridge_protocol::OperationAttributionRequest,
) -> Result<winbridge_protocol::OperationAttribution, String> {
    main_only(&window)?;
    winbridge_transport::operation_attribution(endpoint.0.as_ref().map_err(Clone::clone)?, &request)
        .await
}
#[tauri::command]
async fn operation_cancellation(
    window: tauri::WebviewWindow,
    endpoint: tauri::State<'_, WorkerEndpoint>,
    request: winbridge_protocol::OperationAttributionRequest,
) -> Result<winbridge_protocol::OperationCancellation, String> {
    main_only(&window)?;
    winbridge_transport::operation_cancellation(
        endpoint.0.as_ref().map_err(Clone::clone)?,
        &request,
    )
    .await
}

#[tauri::command]
async fn queue_control(
    window: tauri::WebviewWindow,
    endpoint: tauri::State<'_, WorkerEndpoint>,
    request: winbridge_protocol::QueueControlRequest,
) -> Result<winbridge_protocol::QueueControlResponse, String> {
    main_only(&window)?;
    winbridge_transport::queue_control(endpoint.0.as_ref().map_err(Clone::clone)?, &request).await
}

fn configured_endpoint() -> Result<String, String> {
    let executable =
        std::env::current_exe().map_err(|e| format!("desktop executable path: {e}"))?;
    let directory = executable
        .parent()
        .ok_or("desktop executable has no directory")?;
    let desktop_config = directory.join(DESKTOP_CONFIG_FILE);
    let worker_config = DesktopConfig::load(&desktop_config).map_err(|e| {
        format!(
            "{e}. Set workerConfigPath in {} and restart desktop",
            desktop_config.display()
        )
    })?;
    let config = WorkerConfig::load(&worker_config)?;
    winbridge_transport::endpoint(&config.state_directory, &config.instance_id)
        .map_err(|e| e.to_string())
}

fn main() {
    std::hint::black_box(winbridge_protocol::update::DESKTOP_BACKGROUND_START_MARKER);
    std::hint::black_box(winbridge_protocol::update::DESKTOP_SAVE_300_MARKER);
    std::hint::black_box(winbridge_protocol::update::DESKTOP_SAVE_600_MARKER);
    std::hint::black_box(winbridge_protocol::update::DESKTOP_EARLY_ATTEMPT_MARKER);
    std::hint::black_box(winbridge_protocol::update::DESKTOP_ROOTED_ATTEMPT_MARKER);
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let background = match launch::background_requested(&arguments) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let background_started_at_ms =
        background.then(|| chrono::Utc::now().timestamp_millis().max(0) as u64);
    if arguments
        .first()
        .is_some_and(|arg| arg == "--artifact-info")
    {
        if arguments.len() != 1 {
            eprintln!("Unsupported artifact query arguments; desktop UI was not started");
            std::process::exit(1);
        }
        match serde_json::to_string(&winbridge_build_identity::artifact_descriptor(
            winbridge_protocol::ArtifactRole::Desktop,
        )) {
            Ok(json) => println!("{json}"),
            Err(e) => {
                eprintln!("Artifact descriptor: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if arguments
        .first()
        .is_some_and(|arg| arg == "--desktop-support")
    {
        if arguments.len() != 1 {
            eprintln!(
                "Unsupported desktop support arguments; no configuration, state or UI opened"
            );
            std::process::exit(2);
        }
        match support::current()
            .and_then(|report| serde_json::to_string(&report).map_err(|error| error.to_string()))
        {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("Desktop support query: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let runtime_directory = std::env::current_exe()
        .expect("Executable path")
        .parent()
        .expect("Executable directory")
        .to_path_buf();
    // This must precede every state/config/diagnostics read and UI/plugin setup.
    // Keep the original registration alive across the entire Tauri event loop.
    let _desktop_presence = match launch::register_runtime_presence(&runtime_directory) {
        Ok(presence) => presence,
        Err(error) => {
            eprintln!("WinBridge interface could not register its runtime: {error}. An update may be preparing replacement; this interface launch was stopped before opening state or UI.");
            std::process::exit(3);
        }
    };
    let report_directory = std::env::current_exe()
        .map_err(|e| e.to_string())
        .and_then(|exe| {
            DesktopConfig::load_report_directory(
                &exe.parent()
                    .ok_or("Runtime directory")?
                    .join(DESKTOP_CONFIG_FILE),
            )
        });
    // Keep the window available so configuration errors are visible in the UI.
    let endpoint = configured_endpoint();
    let drafts = std::env::current_exe()
        .map_err(|e| format!("desktop executable path: {e}"))
        .and_then(|path| {
            let directory = path.parent().ok_or("desktop executable has no directory")?;
            Ok(Arc::new(DesktopDraftStore::new(
                directory.join(DESKTOP_STATE_FILE),
            )))
        });
    let mut context = tauri::generate_context!();
    if background {
        let main = &mut context.config_mut().app.windows[0];
        main.visible = false;
        main.focus = false;
    }
    let directory = runtime_directory.canonicalize().expect("Runtime directory");
    let identity = format!(
        "{:x}",
        Sha256::digest(directory.to_string_lossy().as_bytes())
    );
    context.config_mut().identifier = format!("local.winbridge.desktop.{}", &identity[..16]);
    let diagnostics = diagnostics::Diagnostics::new(&directory);
    diagnostics.record("native.start",serde_json::json!({"build":winbridge_build_identity::build_identity(),"endpointReady":endpoint.is_ok(),"stateReady":drafts.is_ok(),"background":background}));
    if let Ok(log) = &diagnostics.log {
        let log = log.clone();
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            log.record("native.panic",serde_json::json!({"file":panic.location().map(|location|location.file()),"line":panic.location().map(|location|location.line())}));
            previous(panic);
        }));
    }
    let background_endpoint = endpoint.clone();
    let background_drafts = drafts.clone();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let validation_report = match args.as_slice() {
        [mode, report] => validation::Scenario::from_argument(mode)
            .map(|scenario| (std::path::PathBuf::from(report), scenario)),
        _ => None,
    };
    let minimized_validation = validation_report
        .as_ref()
        .is_some_and(|(_, scenario)| scenario.starts_minimized());
    if minimized_validation {
        let main = &mut context.config_mut().app.windows[0];
        main.visible = false;
        main.focus = false;
    }
    if validation_report.is_some() {
        context.config_mut().app.windows[0].title =
            "WinBridge — АВТОМАТИЧЕСКАЯ ПРОВЕРКА (отдельный runtime)".into();
    }
    let validation = validation::Validation::new(
        validation_report.as_ref().map(|(path, _)| path),
        validation_report
            .as_ref()
            .is_some_and(|(_, scenario)| scenario.restart()),
    );
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _| {
            match launch::background_requested(argv.get(1..).unwrap_or_default()) {
                Ok(false) => {}
                Ok(true) => {
                    diagnostics::event(app, "native.background.duplicate", serde_json::json!({}));
                    return;
                }
                Err(_) => return,
            }
            if let Err(e) = companion::show_main(app) {
                diagnostics::event(app,"native.reopen.failed",serde_json::json!({}));
                eprintln!("{e}");
            }
        }))
        .manage(WorkerEndpoint(endpoint))
        .manage(diagnostics)
        .manage(DesktopState(drafts))
        .manage(DesktopExitFreeze::default())
        .manage(saved_state::StateRuntime::new(&directory))
        .manage(DiagnosticDirectory(report_directory))
        .manage(companion::Companion::new())
        .manage(validation)
        .on_page_load(|webview, payload| {
            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                webview
                    .app_handle()
                    .state::<validation::Validation>()
                    .loaded_windows
                    .lock()
                    .unwrap()
                    .insert(webview.label().into());
            }
        })
        .setup(move |app| {
            diagnostics::event(app.handle(),"native.setup",serde_json::json!({}));
            diagnostics::watchdog(app.handle().clone());
            companion::setup(
                app.handle(),
                background_endpoint.clone(),
                directory.join("update-state"),
                background_drafts.clone(),
                background_started_at_ms,
            ).map_err(std::io::Error::other)?;
            #[cfg(windows)]
            desktop_session::setup(app.handle(), &directory);
            #[cfg(windows)]
            if minimized_validation {
                let window = app.get_webview_window("main")
                    .ok_or_else(|| std::io::Error::other("Test main window missing"))?;
                launch::show_minimized(&window).map_err(std::io::Error::other)?;
                diagnostics::event(app.handle(), "native.validation.minimized", serde_json::json!({}));
            }
            if let Some((report, scenario)) = validation_report {
                validation::start(
                    app.handle().clone(),
                    background_endpoint,
                    background_drafts,
                    report,
                    scenario,
                );
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            match event {
                tauri::WindowEvent::Focused(focused)=>diagnostics::event(window.app_handle(),"window.focused",serde_json::json!({"window":window.label(),"focused":focused})),
                tauri::WindowEvent::Resized(size)=>diagnostics::event(window.app_handle(),"window.resized",serde_json::json!({"window":window.label(),"width":size.width,"height":size.height})),
                tauri::WindowEvent::Destroyed=>diagnostics::event(window.app_handle(),"window.destroyed",serde_json::json!({"window":window.label()})),
                _=>{}
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                diagnostics::event(window.app_handle(),"window.close_requested",serde_json::json!({"window":window.label()}));
                #[cfg(windows)]
                if window.label().starts_with(desktop_prepare::NOTICE_PREFIX) {
                    return;
                }
                api.prevent_close();
                let state = window.app_handle().state::<validation::Validation>();
                if state.enabled {
                    eprintln!(
                        "Native validation window close requested: {}",
                        window.label()
                    );
                }
                if window.label() == "attention-popup" {
                    if let Some(popup) = window.app_handle().get_webview_window("attention-popup") {
                        let _ = companion::hide_popup(&popup);
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            desktop_build,
            #[cfg(windows)]
            desktop_prepare::desktop_prepare_status,
            #[cfg(windows)]
            desktop_prepare::desktop_prepare_ready,
            #[cfg(windows)]
            desktop_prepare::desktop_prepare_failed,
            diagnostics::desktop_log_status,
            diagnostics::desktop_display_visible,
            diagnostics::desktop_ui_event,
            diagnostic_directory,
            save_diagnostic,
            worker_rpc,
            operation_page,
            controller_connections,
            operation_attribution,
            operation_cancellation,
            queue_control,
            worker_rpc_fenced,
            load_command_drafts,
            save_command_draft,
            save_delivery_draft,
            save_workflow_profile,
            companion::companion_status,
            companion::companion_close,
            companion::companion_open_task,
            companion::companion_dismiss,
            companion::save_notification_preferences,
            validation::companion_probe,
            validation::desktop_validation_status,
            validation::abort_desktop_validation
        ])
        .run(context)
        .expect("WinBridge desktop runtime");
}
