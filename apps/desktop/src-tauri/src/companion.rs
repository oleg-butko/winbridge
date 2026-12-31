use chrono::Timelike;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use winbridge_core::{desktop_state::DesktopDraftStore, notifications};
use winbridge_protocol::{
    CompanionStatus, LocalRequest, LocalResponse, NotificationCursor, NotificationPreferences,
};

pub struct Companion {
    pub status: Mutex<CompanionStatus>,
    tray_error: Mutex<Option<String>>,
}

impl Companion {
    pub fn new() -> Self {
        Self {
            status: Mutex::new(CompanionStatus::default()),
            tray_error: Mutex::new(None),
        }
    }
    pub fn snapshot(&self) -> Result<CompanionStatus, String> {
        self.status
            .lock()
            .map(|s| s.clone())
            .map_err(|_| "Companion lock poisoned".into())
    }
}

pub fn show_main(app: &tauri::AppHandle) -> Result<(), String> {
    super::diagnostics::event(app, "native.show.begin", serde_json::json!({}));
    let window = app
        .get_webview_window("main")
        .ok_or("Main window unavailable")?;
    window.show().map_err(|e| e.to_string())?;
    window.unminimize().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    super::diagnostics::event(app, "native.show.end", serde_json::json!({}));
    Ok(())
}

pub fn setup(
    app: &tauri::AppHandle,
    endpoint: Result<String, String>,
    update_directory: PathBuf,
    store: Result<Arc<DesktopDraftStore>, String>,
    background_started_at_ms: Option<u64>,
) -> Result<(), String> {
    let result = (|| -> tauri::Result<()> {
        let open =
            tauri::menu::MenuItem::with_id(app, "open", "Открыть журнал", true, None::<&str>)?;
        let quit = tauri::menu::MenuItem::with_id(
            app,
            "quit",
            "Завершить интерфейс…",
            true,
            None::<&str>,
        )?;
        let menu = tauri::menu::Menu::with_items(app, &[&open, &quit])?;
        TrayIconBuilder::with_id("companion")
            .icon(
                app.default_window_icon()
                    .ok_or(tauri::Error::InvalidIcon(std::io::Error::other(
                        "App icon unavailable",
                    )))?
                    .clone(),
            )
            .tooltip("WinBridge · ожидается worker")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| {
                super::diagnostics::event(
                    app,
                    "tray.menu",
                    serde_json::json!({"item":event.id.as_ref()}),
                );
                if event.id.as_ref() == "quit" {
                    if let Ok(mut s) = app.state::<Companion>().status.lock() {
                        s.quit_request_sequence += 1;
                    }
                }
                if let Err(e) = show_main(app) {
                    report_error(app, e);
                }
            })
            .on_tray_icon_event(|tray, event| {
                if matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                ) {
                    super::diagnostics::event(
                        tray.app_handle(),
                        "tray.click",
                        serde_json::json!({}),
                    );
                    if let Err(e) = show_main(tray.app_handle()) {
                        report_error(tray.app_handle(), e);
                    }
                }
            })
            .build(app)?;
        Ok(())
    })();
    match result {
        Ok(()) => {
            app.state::<Companion>().status.lock().unwrap().tray_ready = true;
            super::diagnostics::event(app, "tray.ready", serde_json::json!({}));
        }
        Err(e) => {
            let message = format!("Tray unavailable; window cannot be hidden: {e}");
            *app.state::<Companion>().tray_error.lock().unwrap() = Some(message.clone());
            report_error(app, message.clone());
            if background_started_at_ms.is_some() {
                return Err(message);
            }
        }
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let polling = winbridge_platform::polling::current();
        super::diagnostics::event(&app, "companion.polling", serde_json::json!(polling));
        let mut last_signal: Option<Instant> = None;
        let mut background_reported = false;
        let mut last_tray = None;
        loop {
            let update = winbridge_platform::desktop_update_status::read(&update_directory);
            let attempt =
                winbridge_platform::desktop_update_status::read_early_attempt(&update_directory);
            let newly_unavailable = if let Ok(mut status) = app.state::<Companion>().status.lock() {
                let failed = update.is_err() || attempt.is_err();
                let changed = failed && !status.desktop_update_error;
                status.desktop_update_error = failed;
                status.desktop_early_update_attempt = attempt.ok().flatten().filter(|value| {
                    update
                        .as_ref()
                        .is_ok_and(|previous| &value.previous_outcome == previous)
                });
                status.desktop_update = update.ok().flatten();
                changed
            } else {
                false
            };
            if newly_unavailable {
                super::diagnostics::event(
                    &app,
                    "updater.status.unavailable",
                    serde_json::json!({}),
                );
            }
            if let Err(e) = poll(
                &app,
                &endpoint,
                &store,
                &mut last_signal,
                background_started_at_ms,
            )
            .await
            {
                let state = app.state::<Companion>();
                if let Ok(mut s) = state.status.lock() {
                    s.worker_connected = false;
                    s.pending_count = None;
                    s.active_task_count = None;
                    s.error = Some(e);
                };
            }
            if let Err(e) = update_tray(&app, &mut last_tray) {
                *app.state::<Companion>().tray_error.lock().unwrap() = Some(e.clone());
                app.state::<Companion>().status.lock().unwrap().tray_ready = false;
                report_error(&app, e);
                // Interactive launches can recover by showing the main window.
                if background_started_at_ms.is_none() {
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.show();
                    }
                }
            } else if background_started_at_ms.is_some() && !background_reported {
                let snapshot = app
                    .state::<Companion>()
                    .snapshot()
                    .ok()
                    .filter(|status| status.tray_ready && status.worker_connected);
                if let Some(status) = snapshot.filter(|status| status.pending_count.is_some()) {
                    let visible = app
                        .get_webview_window("main")
                        .and_then(|w| w.is_visible().ok());
                    super::diagnostics::event(
                        &app,
                        "native.background.tray",
                        serde_json::json!({"pendingCount":status.pending_count,"mainVisible":visible,
                            "desktopUpdateId":status.desktop_update.as_ref().map(|update| &update.update_id),
                            "desktopEarlyAttemptId":status.desktop_early_update_attempt.as_ref().map(|attempt| &attempt.attempt_id),
                            "desktopUpdateState":status.desktop_update.as_ref().map(|update| update.state)}),
                    );
                    background_reported = true;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(polling.desktop_poll_ms)).await;
        }
    });
    Ok(())
}

fn report_error(app: &tauri::AppHandle, error: String) {
    super::diagnostics::event(app, "companion.error", serde_json::json!({}));
    if let Ok(mut s) = app.state::<Companion>().status.lock() {
        s.error = Some(error);
    }
}

async fn rpc(address: &str, request: LocalRequest) -> Result<LocalResponse, String> {
    let response = winbridge_transport::call(address, &request)
        .await
        .map_err(|e| format!("Worker IPC: {e}"))?;
    match response {
        LocalResponse::Error { message } => Err(message),
        response => Ok(response),
    }
}

async fn poll(
    app: &tauri::AppHandle,
    endpoint: &Result<String, String>,
    store: &Result<Arc<DesktopDraftStore>, String>,
    last_signal: &mut Option<Instant>,
    background_started_at_ms: Option<u64>,
) -> Result<(), String> {
    let address = endpoint.as_ref().map_err(Clone::clone)?;
    let info = match rpc(address, LocalRequest::Info).await? {
        LocalResponse::Info { info } => info,
        _ => return Err("Unexpected worker info response".into()),
    };
    {
        let state = app.state::<Companion>();
        let mut s = state.status.lock().map_err(|_| "Companion lock poisoned")?;
        s.worker_connected = true;
        s.last_confirmed_at_ms = Some(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_millis() as u64,
        );
        s.active_task_count = info.active_task_count;
        // Info freshness does not confirm the attention count if state loading fails.
        s.pending_count = None;
        s.error = state
            .tray_error
            .lock()
            .map_err(|_| "Tray lock poisoned")?
            .clone();
    }
    // Capability check prevents unknown RPCs against an older installed worker.
    if !info.attention_available {
        app.state::<Companion>()
            .status
            .lock()
            .map_err(|_| "Companion lock poisoned")?
            .pending_count = None;
        report_error(
            app,
            "This worker has no attention support; update worker and desktop together".into(),
        );
        return Ok(());
    }
    let store = match store.as_ref() {
        Ok(store) => store,
        Err(e) => {
            report_error(app, e.clone());
            return Ok(());
        }
    };
    let state = match store.load() {
        Ok(state) => state,
        Err(e) => {
            report_error(app, e);
            return Ok(());
        }
    };
    let after = state
        .notification_cursors
        .iter()
        .find(|c| c.worker_instance_id == info.instance_id && c.node_id == info.node_id)
        .map_or(0, |c| c.after_sequence);
    let mut scanned = after;
    let mut records = Vec::new();
    let mut count = 0;
    // Bounded batches prevent long histories from starving freshness checks.
    for _ in 0..4 {
        let request = if info.attention_targets_available {
            LocalRequest::ListAttentionEvents {
                after_sequence: scanned,
                pending_only: true,
            }
        } else {
            LocalRequest::ListAttention {
                after_sequence: scanned,
                pending_only: true,
            }
        };
        let page = match rpc(address, request).await? {
            LocalResponse::AttentionEvents { page } => page,
            LocalResponse::AttentionList { page } => winbridge_protocol::AttentionEventPage {
                records: page.records.into_iter().map(Into::into).collect(),
                next_sequence: page.next_sequence,
                has_more: page.has_more,
                pending_count: page.pending_count,
            },
            _ => return Err("Unexpected worker attention response".into()),
        };
        count = page.pending_count;
        scanned = page.next_sequence;
        records.extend(page.records);
        if !page.has_more {
            break;
        }
    }
    // Honor a preference save that completed while IPC pages were in flight.
    let prefs = match store.load() {
        Ok(state) => state.notification_preferences,
        Err(e) => {
            report_error(app, e);
            return Ok(());
        }
    };
    {
        let state = app.state::<Companion>();
        let mut s = state.status.lock().map_err(|_| "Companion lock poisoned")?;
        s.pending_count = Some(count);
        s.preferences = prefs.clone();
    }
    let local = chrono::Local::now();
    // Prior events remain pending and counted in the tray. Background restart
    // presents only events created after launch, including after worker reconnect.
    if let Some(started) = background_started_at_ms {
        records.retain(|record| record.created_at_ms > started);
    }
    let (cursor, signal) = notifications::plan(
        &prefs,
        (local.hour() * 60 + local.minute()) as u16,
        last_signal.map(|time| time.elapsed().as_secs()),
        after,
        scanned,
        &records,
    );
    if let Some(record) = signal {
        let attention_id = record.attention_id.clone();
        app.state::<Companion>()
            .status
            .lock()
            .map_err(|_| "Companion lock poisoned")?
            .latest_attention = Some(record);
        // Presentation failures remain visible and do not consume the durable cursor.
        super::diagnostics::event(app, "attention.presentation.begin", serde_json::json!({}));
        let presentation = (|| {
            if prefs.popup_enabled {
                show_popup(app)?;
            }
            if prefs.sound_enabled && prefs.volume_percent > 0 {
                play_sound(prefs.volume_percent)?;
            }
            Ok::<_, String>(())
        })();
        // Also throttle partial failures, e.g. popup succeeded but sound failed.
        *last_signal = Some(Instant::now());
        if let Err(e) = presentation {
            report_error(app, format!("Notification presentation failed: {e}"));
            return Ok(());
        }
        super::validation::presented(app, &attention_id);
    }
    if cursor > after {
        if let Err(e) = store.save_cursor(NotificationCursor {
            worker_instance_id: info.instance_id.clone(),
            node_id: info.node_id.clone(),
            after_sequence: cursor,
        }) {
            report_error(
                app,
                format!("Notification cursor not saved; event may be presented again: {e}"),
            );
        }
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct TrayAppearance {
    tooltip: String,
    badge: Option<[u8; 4]>,
}

fn tray_appearance(s: &CompanionStatus) -> TrayAppearance {
    let count = s
        .pending_count
        .map_or_else(|| "?".into(), |n| n.to_string());
    let tasks = s
        .active_task_count
        .map_or_else(|| "?".into(), |n| n.to_string());
    use winbridge_protocol::update::DesktopUpdateState as Update;
    let update = if s.desktop_early_update_attempt.is_some() {
        " · попытка обновления требует проверки"
    } else if s.desktop_update_error {
        " · отчёт обновления недоступен"
    } else {
        match s.desktop_update.as_ref().map(|status| status.state) {
            Some(Update::InProgress) => " · обновление выполнялось",
            Some(Update::AwaitingWorkerConfirmation) => " · ожидается итог обновления",
            Some(Update::ActivationUnknown) => " · итог обновления неизвестен",
            Some(Update::WorkerConfirmed) => " · запуск worker подтверждён",
            Some(Update::Deferred) => " · обновление отложено",
            Some(Update::FailedBeforeCutover) => " · обновление не выполнено",
            Some(Update::ManualIntervention) => " · требуется восстановление",
            None => "",
        }
    };
    let tooltip = format!(
        "WinBridge · {} · внимание {count} · задачи {tasks}{update}",
        if s.worker_connected {
            "worker подключён"
        } else {
            "worker недоступен"
        }
    );
    let update_state = s.desktop_update.as_ref().map(|status| status.state);
    let update_needs_attention = s.desktop_early_update_attempt.is_some()
        || matches!(
            update_state,
            Some(
                Update::FailedBeforeCutover
                    | Update::Deferred
                    | Update::ManualIntervention
                    | Update::ActivationUnknown
            )
        );
    let task_needs_attention = s.worker_connected && s.pending_count.is_some_and(|n| n > 0);
    let badge = if update_needs_attention || task_needs_attention {
        Some([255, 140, 40, 255])
    } else if !s.worker_connected {
        Some([140, 140, 140, 255])
    } else if update_state == Some(Update::WorkerConfirmed) {
        Some([34, 160, 95, 255])
    } else {
        None
    };
    TrayAppearance { tooltip, badge }
}

fn update_tray(app: &tauri::AppHandle, last: &mut Option<TrayAppearance>) -> Result<(), String> {
    let appearance = {
        let state = app.state::<Companion>();
        let status = state.status.lock().map_err(|_| "Companion lock poisoned")?;
        if !status.tray_ready {
            return Ok(());
        }
        tray_appearance(&status)
    };
    let tray = app.tray_by_id("companion").ok_or("Tray disappeared")?;
    if last.as_ref() == Some(&appearance) {
        return Ok(());
    }
    if last.as_ref().map(|s| &s.tooltip) != Some(&appearance.tooltip) {
        tray.set_tooltip(Some(&appearance.tooltip))
            .map_err(|e| e.to_string())?;
    }
    let badge_changed = last.as_ref().is_none_or(|s| s.badge != appearance.badge);
    if let Some(base) = app.default_window_icon().filter(|_| badge_changed) {
        let mut rgba = base.rgba().to_vec();
        if let Some(color) = appearance.badge {
            let (w, h) = (base.width() as usize, base.height() as usize);
            let radius = w.min(h) / 5;
            for y in h.saturating_sub(2 * radius)..h {
                for x in w.saturating_sub(2 * radius)..w {
                    let dx = x as isize - (w - radius) as isize;
                    let dy = y as isize - (h - radius) as isize;
                    if dx * dx + dy * dy <= (radius * radius) as isize {
                        rgba[4 * (y * w + x)..4 * (y * w + x) + 4].copy_from_slice(&color);
                    }
                }
            }
        }
        tray.set_icon(Some(tauri::image::Image::new_owned(
            rgba,
            base.width(),
            base.height(),
        )))
        .map_err(|e| e.to_string())?;
    }
    *last = Some(appearance);
    Ok(())
}

#[cfg(test)]
mod tray_tests {
    use super::*;

    #[test]
    fn presentation_changes_with_attention_and_connection_but_not_freshness() {
        let mut status = CompanionStatus {
            tray_ready: true,
            worker_connected: true,
            pending_count: Some(0),
            active_task_count: Some(0),
            ..CompanionStatus::default()
        };
        let idle = tray_appearance(&status);
        status.last_confirmed_at_ms = Some(123);
        assert_eq!(tray_appearance(&status), idle);

        status.active_task_count = Some(1);
        let busy = tray_appearance(&status);
        assert_ne!(busy.tooltip, idle.tooltip);
        assert_eq!(busy.badge, idle.badge);

        status.pending_count = Some(1);
        let pending = tray_appearance(&status);
        assert_ne!(pending.tooltip, busy.tooltip);
        assert_eq!(pending.badge, Some([255, 140, 40, 255]));

        status.worker_connected = false;
        status.pending_count = None;
        let offline = tray_appearance(&status);
        assert_ne!(offline.tooltip, pending.tooltip);
        assert_eq!(offline.badge, Some([140, 140, 140, 255]));
    }
}

pub(super) fn show_popup(app: &tauri::AppHandle) -> Result<(), String> {
    super::diagnostics::event(app, "popup.show.begin", serde_json::json!({}));
    let popup = if let Some(window) = app.get_webview_window("attention-popup") {
        window
    } else {
        WebviewWindowBuilder::new(
            app,
            "attention-popup",
            WebviewUrl::App("index.html?attention-popup".into()),
        )
        .title(if app.state::<super::validation::Validation>().enabled {
            "WinBridge · ТЕСТОВОЕ уведомление"
        } else {
            "WinBridge · требуется внимание"
        })
        .inner_size(
            440.0,
            if app.state::<super::validation::Validation>().enabled {
                370.0
            } else {
                270.0
            },
        )
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?
    };
    show_popup_without_focus(&popup)?;
    super::diagnostics::event(app, "popup.show.end", serde_json::json!({}));
    Ok(())
}

pub(super) fn show_popup_without_focus(popup: &tauri::WebviewWindow) -> Result<(), String> {
    if let Some(monitor) = popup.current_monitor().map_err(|e| e.to_string())? {
        let area = monitor.work_area();
        let size = popup.outer_size().map_err(|e| e.to_string())?;
        popup
            .set_position(tauri::PhysicalPosition::new(
                area.position.x + area.size.width.saturating_sub(size.width + 16) as i32,
                area.position.y + area.size.height.saturating_sub(size.height + 16) as i32,
            ))
            .map_err(|e| e.to_string())?;
    }
    // Win32's show operation can activate a window; use SW_SHOWNOACTIVATE explicitly.
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            IsWindowVisible, ShowWindow, SW_SHOWNOACTIVATE,
        };
        let hwnd = popup.hwnd().map_err(|e| e.to_string())?.0 as _;
        unsafe {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            if IsWindowVisible(hwnd) == 0 {
                return Err("Windows popup remained hidden after show".into());
            }
        }
    }
    #[cfg(not(windows))]
    popup.show().map_err(|e| e.to_string())?;
    Ok(())
}

pub(super) fn hide_popup(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() != "attention-popup" {
        return Err("Dismiss is available in the attention popup only".into());
    }
    super::diagnostics::event(
        window.app_handle(),
        "popup.dismiss.begin",
        serde_json::json!({}),
    );
    // Popup uses Win32 SW_SHOWNOACTIVATE. Tao's cached visibility stays false,
    // so its set_visible(false) skips the hide. Use the same native API for both
    // directions and check real visibility, rather than trusting a no-op ACK.
    #[cfg(windows)]
    let result = (|| {
        let hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as _;
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(
                hwnd,
                windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE,
            );
            if windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd) != 0 {
                return Err("Windows popup remained visible after hide".into());
            }
        }
        Ok(())
    })();
    #[cfg(not(windows))]
    let result = window.hide().map_err(|e| e.to_string());
    super::diagnostics::event(
        window.app_handle(),
        "popup.dismiss.end",
        serde_json::json!({"ok":result.is_ok()}),
    );
    result
}

pub fn play_sound(volume: u8) -> Result<(), String> {
    #[cfg(windows)]
    {
        let rate = 22050u32;
        let samples = rate / 6;
        let mut wav = Vec::with_capacity(44 + samples as usize * 2);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + samples * 2).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(samples * 2).to_le_bytes());
        for i in 0..samples {
            let phase = i as f64 / samples as f64;
            let envelope = (phase * std::f64::consts::PI).sin();
            let sample = ((i as f64 * 880.0 * std::f64::consts::TAU / rate as f64).sin()
                * envelope
                * 20000.0
                * f64::from(volume)
                / 100.0) as i16;
            wav.extend_from_slice(&sample.to_le_bytes());
        }
        // Synchronous playback on this background task retains the memory until completion.
        let ok = unsafe {
            windows_sys::Win32::Media::Audio::PlaySoundW(
                wav.as_ptr() as _,
                std::ptr::null_mut(),
                windows_sys::Win32::Media::Audio::SND_MEMORY
                    | windows_sys::Win32::Media::Audio::SND_NODEFAULT,
            )
        };
        if ok == 0 {
            return Err("Windows PlaySoundW failed".into());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = volume;
        Err("Built-in sound is available on Windows".into())
    }
}

#[tauri::command]
pub fn companion_status(state: tauri::State<'_, Companion>) -> Result<CompanionStatus, String> {
    state.snapshot()
}

#[tauri::command]
pub async fn companion_close(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    quit: bool,
    save_state: bool,
    deadline_ms: u64,
) -> Result<(), String> {
    super::main_only(&window)?;
    let deadline = super::launch::CloseDeadline::new(deadline_ms)?;
    super::diagnostics::event(&app, "native.close.begin", serde_json::json!({"quit":quit}));
    app.state::<super::validation::Validation>().guard_close()?;
    if quit {
        let saved = if save_state {
            let store = app
                .state::<super::DesktopState>()
                .0
                .as_ref()
                .map_err(Clone::clone)?
                .clone();
            let runtime = app
                .state::<super::saved_state::StateRuntime>()
                .0
                .as_ref()
                .map_err(Clone::clone)?
                .clone();
            Some(
                tauri::async_runtime::spawn_blocking(move || {
                    let freeze = store.freeze_for_exit()?;
                    super::saved_state::SavedDesktopState::capture(
                        runtime,
                        freeze,
                        &uuid::Uuid::new_v4().to_string(),
                    )
                })
                .await
                .map_err(|error| error.to_string())??,
            )
        } else {
            None // Explicit user recovery: close without a saved-forms claim.
        };
        deadline.check()?;
        super::diagnostics::event(&app, "native.exit.requested", serde_json::json!({}));
        let log = app
            .state::<super::diagnostics::Diagnostics>()
            .log
            .as_ref()
            .ok()
            .cloned();
        if let Some(log) = log {
            let _ = tauri::async_runtime::spawn_blocking(move || {
                log.flush(std::time::Duration::from_millis(500))
            })
            .await;
        }
        deadline.check()?;
        if let Some(saved) = saved {
            saved.require_current()?;
            // Log only fixed metadata, never form values or file contents.
            super::diagnostics::event(
                &app,
                "native.state.flushed",
                serde_json::json!({"bytes":saved.evidence().bytes}),
            );
            // A local handler variable would drop before the actual process exit.
            // Keep this original barrier for the remaining application lifetime.
            *app.state::<super::DesktopExitFreeze>()
                .0
                .lock()
                .map_err(|_| "Desktop exit freeze lock poisoned")? = Some(saved);
        }
        app.exit(0);
        return Ok(());
    }
    if !app.state::<Companion>().snapshot()?.tray_ready {
        return Err(
            "Tray unavailable: window stays open. Use ‘Завершить интерфейс’ to exit".into(),
        );
    }
    deadline.check()?;
    super::launch::hide(&window)?;
    super::diagnostics::event(&app, "native.hide.done", serde_json::json!({}));
    Ok(())
}

#[tauri::command]
pub async fn companion_open_task(app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<Companion>();
    {
        let mut s = state.status.lock().map_err(|_| "Companion lock poisoned")?;
        let target = s
            .latest_attention
            .as_ref()
            .ok_or("No attention event")?
            .target
            .clone();
        s.open_task_id = match &target {
            winbridge_protocol::AttentionTarget::Task { task_id } => Some(task_id.clone()),
            _ => None,
        };
        s.open_target = Some(target);
        s.open_task_sequence += 1;
    }
    show_main(&app)?;
    if let Some(popup) = app.get_webview_window("attention-popup") {
        companion_dismiss(popup).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn companion_dismiss(window: tauri::WebviewWindow) -> Result<(), String> {
    hide_popup(&window)
}

#[tauri::command]
pub async fn save_notification_preferences(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, super::DesktopState>,
    preferences: NotificationPreferences,
) -> Result<(), String> {
    super::main_only(&window)?;
    super::draft_operation(app, &state, "preferences", move |store| {
        store.save_preferences(preferences)
    })
    .await
}
