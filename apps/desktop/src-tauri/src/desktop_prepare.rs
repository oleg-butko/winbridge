//! The live primary GUI owns every attempt and its original handles. History or
//! a repeated frame never recreates a save/exit dispatch. Capability advertising
//! remains disabled until the whole original-supervisor workflow is validated.
use super::{desktop_session::LiveSession, saved_state::SavedDesktopState};
use std::{
    collections::BTreeMap,
    io,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{Emitter, Manager};
use winbridge_platform::infrastructure::{self, PinnedProcess};
use winbridge_protocol::update::*;
use winbridge_transport::{
    desktop_broker as broker, desktop_session as wire, local_peer::LocalPeerStream,
    supervisor as ipc,
};

pub(super) const NOTICE_PREFIX: &str = "update-prepare-notice-";

fn notice_remaining(app: &tauri::AppHandle, request_id: &str) -> Option<Duration> {
    let state = app.try_state::<Preparation>()?;
    let observation = state.0.status(Some(request_id)).ok()??;
    if !matches!(
        observation.phase,
        DesktopGuiPhase::WaitingFrontend | DesktopGuiPhase::Freezing | DesktopGuiPhase::Saved
    ) {
        return None;
    }
    let remaining = observation.deadline_at_ms.checked_sub(now().ok()?)?;
    (remaining > 0).then(|| Duration::from_millis(remaining.min(6_000)))
}

fn preparation_title(app: &tauri::AppHandle) -> &'static str {
    let test_runtime = std::env::current_exe().is_ok_and(|path| {
        path.parent()
            .and_then(std::path::Path::file_name)
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.eq_ignore_ascii_case("runtime-test")
                    || name.to_ascii_lowercase().starts_with("runtime-test-")
            })
    });
    if test_runtime || app.state::<super::validation::Validation>().enabled {
        "WinBridge · ТЕСТОВОЕ обновление"
    } else {
        "WinBridge · обновление интерфейса"
    }
}

fn announce_preparation(
    app: tauri::AppHandle,
    request_id: String,
    update_id: String,
    deadline_at_ms: u64,
) {
    // Creating a webview can take time on Windows. Keep it outside the
    // broker response and the renderer's Save acknowledgement path.
    tauri::async_runtime::spawn(async move {
        if notice_remaining(&app, &request_id).is_none() {
            return;
        }
        let (loaded, ready) = tokio::sync::oneshot::channel();
        let loaded = Mutex::new(Some(loaded));
        let popup = tauri::WebviewWindowBuilder::new(
            &app,
            format!("{NOTICE_PREFIX}{request_id}"),
            tauri::WebviewUrl::App("update-prepare-notice.html".into()),
        )
        .title(preparation_title(&app))
        .inner_size(390.0, 150.0)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .on_page_load(move |_, event| {
            if event.event() == tauri::webview::PageLoadEvent::Finished {
                if let Some(loaded) = loaded.lock().ok().and_then(|mut sender| sender.take()) {
                    let _ = loaded.send(());
                }
            }
        })
        .build();
        let displayed = match popup.as_ref() {
            Ok(popup) => {
                let loaded = tokio::time::timeout(Duration::from_secs(3), ready).await;
                match notice_remaining(&app, &request_id) {
                    Some(duration) if matches!(loaded, Ok(Ok(()))) => {
                        super::companion::show_popup_without_focus(popup).map(|()| Some(duration))
                    }
                    Some(_) => Err("Preparation notice page did not finish loading".into()),
                    None => Ok(None),
                }
            }
            Err(error) => Err(error.to_string()),
        };
        let mut details = serde_json::json!({
            "requestId": request_id,
            "updateId": update_id,
            "deadlineAtMs": deadline_at_ms,
        });
        match displayed {
            Ok(Some(duration)) => {
                super::diagnostics::event(&app, "native.updater.notice.shown", details);
                let _ = tokio::time::timeout(duration, async {
                    while notice_remaining(&app, &request_id).is_some() {
                        tokio::time::sleep(Duration::from_millis(150)).await;
                    }
                })
                .await;
            }
            Err(error) => {
                details["error"] = error.into();
                super::diagnostics::event(&app, "native.updater.notice.unavailable", details);
            }
            Ok(None) => {}
        }
        if let Ok(popup) = popup {
            let _ = popup.destroy();
        }
    });
}

fn now() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis()
        .try_into()
        .map_err(|_| "Desktop clock overflow".into())
}
struct Attempt {
    request: DesktopGuiRequest,
    authorization: DesktopControlAuthorization,
    supervisor: PinnedProcess,
    worker: broker::ControlInspectionObservation,
    deadline: Instant,
    observation: DesktopGuiObservation,
    saved: Option<SavedDesktopState>,
}
impl Attempt {
    fn require_current(&self, session: &LiveSession) -> Result<(), String> {
        if now()? >= self.authorization.deadline_at_ms || Instant::now() >= self.deadline {
            return Err(
                "Исходный срок подготовки интерфейса истёк; автоматического повтора нет.".into(),
            );
        }
        self.supervisor.require_live().map_err(|e| e.to_string())?;
        self.worker
            .require_worker_live()
            .map_err(|e| e.to_string())?;
        session.require_current().map_err(|e| e.to_string())
    }
    fn fail(&mut self, error: String) {
        // Dropping the file pin unlocks the actual file before the store barrier.
        drop(self.saved.take());
        self.observation.phase = DesktopGuiPhase::Failed;
        self.observation.error = Some(error);
    }
}
#[derive(Default)]
struct Book {
    attempts: BTreeMap<String, Attempt>,
    active: Option<String>,
    last: Option<String>,
}
impl Book {
    fn existing(
        &self,
        request: &DesktopGuiRequest,
        peer: &PinnedProcess,
    ) -> Result<Option<&Attempt>, String> {
        let Some(attempt) = self.attempts.get(&request.inspection.request_id) else {
            return Ok(None);
        };
        if !attempt.request.same_attempt(request)
            || attempt.supervisor.identity() != peer.identity()
        {
            return Err(
                "Desktop request ID reused by another command binding/original peer".into(),
            );
        }
        attempt
            .supervisor
            .require_live()
            .map_err(|e| e.to_string())?;
        Ok(Some(attempt))
    }
    fn original(&mut self, request_id: &str, intent_sha256: &str) -> Result<&mut Attempt, String> {
        let a = self
            .attempts
            .get_mut(request_id)
            .ok_or("Original GUI preparation absent")?;
        if a.request.inspection.intent_sha256 != intent_sha256 {
            return Err("Original GUI preparation digest differs".into());
        }
        Ok(a)
    }
    fn fail(&mut self, id: &str, error: String) {
        if let Some(a) = self.attempts.get_mut(id) {
            if a.observation.phase == DesktopGuiPhase::ExitRequested {
                return;
            }
            a.fail(error);
            if self.active.as_deref() == Some(id) {
                self.active = None;
            }
        }
    }
}
struct PrepareState {
    session: Arc<LiveSession>,
    endpoint: String,
    files: super::worker_identity::WorkerFiles,
    store: Arc<winbridge_core::desktop_state::DesktopDraftStore>,
    book: Mutex<Book>,
    attempt_started: tokio::sync::Notify,
}
pub struct Preparation(Arc<PrepareState>);
impl PrepareState {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Book>, String> {
        self.book
            .lock()
            .map_err(|_| "GUI preparation lock poisoned".into())
    }
    fn status(&self, id: Option<&str>) -> Result<Option<DesktopGuiObservation>, String> {
        let book = self.lock()?;
        let id = id.or(book.last.as_deref());
        Ok(id
            .and_then(|id| book.attempts.get(id))
            .map(|a| a.observation.clone()))
    }
    async fn require_configured_worker(&self, packet: &DesktopGuiRequest) -> Result<(), String> {
        // A GUI may outlive an ordinary worker restart. Capture the configured
        // server independently for each exchange; never adopt the packet's PID.
        // Attempts below still retain their original request and process handles.
        let configured = broker::capture_configured(&self.endpoint)
            .await
            .map_err(|e| e.to_string())?;
        let binding = configured
            .binding(self.files.config_sha256(), self.files.state_directory())
            .map_err(|e| e.to_string())?;
        if packet.worker != binding {
            return Err(
                "Incoming worker binding differs from the independently captured configured server"
                    .into(),
            );
        }
        self.files.require_worker(configured.process(), &binding)
    }
    async fn inspect(
        &self,
        packet: &DesktopGuiRequest,
    ) -> io::Result<broker::ControlInspectionObservation> {
        self.require_configured_worker(packet)
            .await
            .map_err(io::Error::other)?;
        broker::inspect_configured(&self.endpoint, &packet.worker, &packet.inspection).await
    }
    async fn command(
        &self,
        app: &tauri::AppHandle,
        peer: PinnedProcess,
        packet: DesktopGuiRequest,
    ) -> Result<DesktopGuiObservation, String> {
        if !packet.valid() || packet.inspection.session_id != self.session.binding.session_id {
            return Err("Invalid control packet/original primary GUI session".into());
        }
        self.require_configured_worker(&packet).await?;
        let exit_binding = {
            let book = self.lock()?;
            if let Some(attempt) = book.existing(&packet, &peer)? {
                if matches!(
                    packet.inspection.action,
                    DesktopControlAction::PrepareSave | DesktopControlAction::Observe
                ) || attempt.observation.phase == DesktopGuiPhase::ExitRequested
                {
                    return Ok(attempt.observation.clone()); // Observation only, never redispatch.
                }
                if packet.inspection.action == DesktopControlAction::ExitSaved {
                    Some((
                        attempt.authorization.update_id.clone(),
                        attempt.observation.deadline_at_ms,
                    ))
                } else {
                    None
                }
            } else if packet.inspection.action != DesktopControlAction::PrepareSave {
                return Err(
                    "Original GUI attempt absent; observation/exit cannot create one".into(),
                );
            } else {
                None
            }
        };
        if let Some((update_id, deadline_at_ms)) = &exit_binding {
            // This is delivery to the matching GUI attempt. Authorization and
            // native shutdown are still separate stages.
            super::diagnostics::event(
                app,
                "native.updater.exit.received",
                serde_json::json!({"updateId": update_id, "requestId": packet.inspection.request_id,
                                  "deadlineAtMs": deadline_at_ms}),
            );
        }
        if packet.inspection.action == DesktopControlAction::PrepareSave {
            super::diagnostics::event(
                app,
                "native.updater.save.received",
                serde_json::json!({"requestId": packet.inspection.request_id}),
            );
        }
        let started = Instant::now();
        let inspection = self.inspect(&packet).await;
        if let Some((update_id, deadline_at_ms)) = exit_binding {
            // A worker reply is not yet proof of local custody or process exit.
            // Keep error strings, authorization and saved state out of the log.
            let result = match inspection.as_ref().map(|w| &w.reply().outcome) {
                Ok(DesktopControlInspectionOutcome::Authorized { .. }) => "worker_authorized",
                Ok(DesktopControlInspectionOutcome::Error { .. }) => "worker_refused",
                Err(e) if e.kind() == io::ErrorKind::TimedOut => "inspection_timeout",
                Err(_) => "inspection_failed",
            };
            super::diagnostics::event(
                app,
                "native.updater.exit.inspection",
                serde_json::json!({
                    "updateId": update_id,
                    "requestId": packet.inspection.request_id,
                    "deadlineAtMs": deadline_at_ms,
                    "elapsedMs": started.elapsed().as_millis(),
                    "result": result,
                }),
            );
        }
        let worker = inspection.map_err(|e| e.to_string())?;
        let authorization = match &worker.reply().outcome {
            DesktopControlInspectionOutcome::Authorized { authorization } => authorization,
            DesktopControlInspectionOutcome::Error { message } => {
                return Err(format!(
                    "Configured worker refused committed GUI command authority: {message}"
                ));
            }
        };
        if authorization.request != packet.inspection
            || authorization.desktop != self.session.binding
            || authorization.supervisor != *peer.identity()
            || authorization.worker != packet.worker
        {
            return Err("Actual GUI/supervisor/worker differs from committed authorization".into());
        }
        peer.require_live().map_err(|e| e.to_string())?;
        self.session.require_current().map_err(|e| e.to_string())?;
        let id = packet.inspection.request_id.clone();
        match packet.inspection.action {
            DesktopControlAction::PrepareSave => {
                let authorization = authorization.as_ref().clone();
                let wall = now()?;
                let remaining = authorization
                    .deadline_at_ms
                    .checked_sub(wall)
                    .filter(|r| *r > 0 && *r <= DESKTOP_PREPARATION_WINDOW_MS)
                    .ok_or("Original preparation deadline expired/unbounded")?;
                if authorization.admitted_at_ms > wall
                    || authorization
                        .issued_at_ms
                        .is_none_or(|issued| issued < authorization.admitted_at_ms || issued > wall)
                {
                    return Err("Original committed save issue time rejected".into());
                }
                let observation = DesktopGuiObservation {
                    contract_version: 1,
                    request_id: id.clone(),
                    intent_sha256: packet.inspection.intent_sha256.clone(),
                    session_id: packet.inspection.session_id.clone(),
                    phase: DesktopGuiPhase::WaitingFrontend,
                    reason: authorization.reason.clone(),
                    deadline_at_ms: authorization.deadline_at_ms,
                    saved: None,
                    error: None,
                };
                let update_id = authorization.update_id.clone();
                {
                    let mut book = self.lock()?;
                    if book.active.is_some() || book.attempts.len() >= 64 {
                        return Err("GUI preparation busy/history retained; no eviction".into());
                    }
                    book.attempts.insert(
                        id.clone(),
                        Attempt {
                            request: packet,
                            authorization,
                            supervisor: peer,
                            worker,
                            deadline: Instant::now() + Duration::from_millis(remaining),
                            observation: observation.clone(),
                            saved: None,
                        },
                    );
                    book.active = Some(id.clone());
                    book.last = Some(id.clone());
                }
                self.attempt_started.notify_one();
                super::diagnostics::event(
                    app,
                    "native.updater.save.authorized",
                    serde_json::json!({"updateId": update_id, "requestId": id,
                        "deadlineAtMs": observation.deadline_at_ms, "remainingMs": remaining}),
                );
                // Admission is recorded BEFORE the first renderer effect.
                if let Err(error) = app.emit_to("main", "desktop-prepare-save", &observation) {
                    self.lock()?.fail(
                        &id,
                        format!("Renderer preparation delivery unconfirmed: {error}"),
                    );
                } else {
                    announce_preparation(
                        app.clone(),
                        id.clone(),
                        update_id,
                        observation.deadline_at_ms,
                    );
                }
                self.status(Some(&id))?
                    .ok_or("Original preparation disappeared".into())
            }
            DesktopControlAction::ReleaseBeforeExit => {
                let mut book = self.lock()?;
                let a = book.original(&id, &packet.inspection.intent_sha256)?;
                a.require_current(&self.session)?;
                if matches!(
                    a.observation.phase,
                    DesktopGuiPhase::Freezing | DesktopGuiPhase::ExitRequested
                ) {
                    return Err("Original save/exit still executing; no early release".into());
                }
                drop(a.saved.take());
                a.observation.phase = DesktopGuiPhase::Released;
                let view = a.observation.clone();
                book.active = None;
                Ok(view)
            }
            DesktopControlAction::ExitSaved => {
                let view = {
                    let mut book = self.lock()?;
                    let a = book.original(&id, &packet.inspection.intent_sha256)?;
                    a.require_current(&self.session)?;
                    if a.observation.phase != DesktopGuiPhase::Saved {
                        return Err("GUI has no original retained saved state".into());
                    }
                    let saved = a
                        .saved
                        .as_ref()
                        .ok_or("Original GUI state/file custody missing")?;
                    saved.require_current()?;
                    if authorization.saved_state.as_ref() != Some(saved.evidence()) {
                        return Err(
                            "Committed exit receipt differs from original retained GUI file".into(),
                        );
                    }
                    a.require_current(&self.session)?;
                    a.observation.phase = DesktopGuiPhase::ExitRequested;
                    a.observation.clone()
                };
                // This requests GUI shutdown only. The coordinator must observe
                // the SAME original process handle; this reply is not OS proof.
                super::diagnostics::event(
                    app,
                    "native.updater.exit.requested",
                    serde_json::json!({"updateId": authorization.update_id, "requestId": id,
                                      "deadlineAtMs": view.deadline_at_ms}),
                );
                if !super::validation::defer_test_exit(app, &view)? {
                    app.exit(0);
                }
                Ok(view)
            }
            DesktopControlAction::Observe => Err("Observation never creates an attempt".into()),
        }
    }
    fn require_original(&self, id: &str, hash: &str) -> Result<DesktopGuiRequest, String> {
        let mut book = self.lock()?;
        let a = book.original(id, hash)?;
        a.require_current(&self.session)?;
        if a.observation.phase != DesktopGuiPhase::Freezing {
            return Err("Original preparation no longer saving".into());
        }
        let mut packet = a.request.clone();
        packet.inspection.action = DesktopControlAction::Observe;
        Ok(packet)
    }
    async fn complete_save(
        &self,
        app: &tauri::AppHandle,
        id: &str,
        hash: &str,
    ) -> Result<SavedDesktopState, String> {
        let started = Instant::now();
        let mut previous = started;
        let mut checkpoint = |stage: &str| {
            let now = Instant::now();
            super::diagnostics::event(
                app,
                "native.updater.save.checkpoint",
                serde_json::json!({
                    "requestId":id,"stage":stage,"elapsedMs":now.duration_since(started).as_millis(),
                    "stepMs":now.duration_since(previous).as_millis()
                }),
            );
            previous = now;
        };
        checkpoint("begin");
        let packet = self.require_original(id, hash)?;
        checkpoint("original-validated");
        let observation = self.inspect(&packet).await.map_err(|e| e.to_string())?;
        checkpoint("authority-before-save");
        if !matches!(
            observation.reply().outcome,
            DesktopControlInspectionOutcome::Authorized { .. }
        ) {
            return Err("Original save authority revoked before filesystem effect".into());
        }
        self.require_original(id, hash)?;
        let (original_wall, original_monotonic) = {
            let book = self.lock()?;
            let a = book
                .attempts
                .get(id)
                .ok_or("Original preparation disappeared")?;
            (a.authorization.deadline_at_ms, a.deadline)
        };
        let runtime = self.session.runtime.clone();
        let store = self.store.clone();
        let save_id = id.to_owned();
        let save_app = app.clone();
        checkpoint("before-freeze-and-write");
        let saved = tauri::async_runtime::spawn_blocking(move || {
            let check = || {
                if now()? >= original_wall || Instant::now() >= original_monotonic {
                    return Err(
                        "Original save deadline expired before filesystem effect".to_string()
                    );
                }
                Ok(())
            };
            check()?;
            let freeze_started = Instant::now();
            super::diagnostics::event(&save_app, "native.updater.save.checkpoint", serde_json::json!({
                "requestId":save_id,"stage":"freeze-started","elapsedMs":started.elapsed().as_millis()
            }));
            let freeze = store.freeze_for_exit()?;
            super::diagnostics::event(&save_app, "native.updater.save.checkpoint", serde_json::json!({
                "requestId":save_id,"stage":"queue-frozen","elapsedMs":started.elapsed().as_millis(),
                "freezeMs":freeze_started.elapsed().as_millis()
            }));
            check()?;
            let write_started = Instant::now();
            let result = SavedDesktopState::capture(runtime, freeze, &save_id);
            super::diagnostics::event(&save_app, "native.updater.save.checkpoint", serde_json::json!({
                "requestId":save_id,"stage":"state-file-write-finished","elapsedMs":started.elapsed().as_millis(),
                "writeMs":write_started.elapsed().as_millis(),"error":result.as_ref().err()
            }));
            result
        })
        .await
        .map_err(|e| e.to_string())??;
        checkpoint("state-written");
        self.require_original(id, hash)?;
        let after = self.inspect(&packet).await.map_err(|e| e.to_string())?;
        checkpoint("authority-after-save");
        match &after.reply().outcome {
            DesktopControlInspectionOutcome::Authorized { authorization }
                if authorization
                    .saved_state
                    .as_ref()
                    .is_none_or(|state| state == saved.evidence()) => {}
            _ => return Err("Original saved state authority/committed receipt changed".into()),
        }
        self.require_original(id, hash)?;
        saved.require_current()?;
        checkpoint("state-verified");
        Ok(saved)
    }
    async fn save(self: Arc<Self>, app: tauri::AppHandle, id: String, hash: String) {
        let started = Instant::now();
        let result = self.complete_save(&app, &id, &hash).await;
        super::diagnostics::event(
            &app,
            "native.updater.save.work_finished",
            serde_json::json!({
                "requestId":id,"elapsedMs":started.elapsed().as_millis(),
                "error":result.as_ref().err(),"savedReceiptPublished":false
            }),
        );
        let Ok(mut book) = self.lock() else {
            return;
        };
        match result {
            Ok(saved) => {
                let result = (|| {
                    let a = book.original(&id, &hash)?;
                    a.require_current(&self.session)?;
                    if a.observation.phase != DesktopGuiPhase::Freezing {
                        return Err("Original preparation changed during save".into());
                    }
                    let saved_at_ms = now()?;
                    if saved_at_ms >= a.authorization.deadline_at_ms {
                        return Err("Original save receipt deadline expired".into());
                    }
                    a.require_current(&self.session)?;
                    let receipt = DesktopSavedReceipt {
                        schema_version: 1,
                        request_id: id.clone(),
                        intent_sha256: hash,
                        desktop: self.session.binding.clone(),
                        state_file: saved.evidence().clone(),
                        saved_at_ms,
                    };
                    a.saved = Some(saved);
                    a.observation.saved = Some(receipt);
                    a.observation.phase = DesktopGuiPhase::Saved;
                    Ok::<_, String>(())
                })();
                if let Err(error) = result {
                    book.fail(&id, error);
                }
            }
            Err(error) => book.fail(&id, error),
        }
    }
}

#[tauri::command]
pub fn desktop_prepare_status(
    window: tauri::WebviewWindow,
    request_id: Option<String>,
) -> Result<Option<DesktopGuiObservation>, String> {
    super::main_only(&window)?;
    preparation_status(window.app_handle(), request_id.as_deref())
}
#[tauri::command]
pub fn desktop_prepare_ready(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Preparation>,
    request_id: String,
    intent_sha256: String,
) -> Result<(), String> {
    super::main_only(&window)?;
    {
        let mut book = state.0.lock()?;
        let a = book.original(&request_id, &intent_sha256)?;
        a.require_current(&state.0.session)?;
        if a.observation.phase != DesktopGuiPhase::WaitingFrontend {
            return Err("Original renderer save ACK already consumed; observe only".into());
        }
        a.observation.phase = DesktopGuiPhase::Freezing;
    }
    let preparation = state.0.clone();
    super::diagnostics::event(
        window.app_handle(),
        "native.updater.save.frontend_ready",
        serde_json::json!({"requestId": request_id}),
    );
    // Original task continues if the frontend loses this ACK. A second ready
    // does not create another backend write; observe this SAME attempt instead.
    tauri::async_runtime::spawn(preparation.save(
        window.app_handle().clone(),
        request_id,
        intent_sha256,
    ));
    Ok(())
}
#[tauri::command]
pub fn desktop_prepare_failed(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Preparation>,
    request_id: String,
    intent_sha256: String,
) -> Result<(), String> {
    super::main_only(&window)?;
    let mut book = state.0.lock()?;
    let a = book.original(&request_id, &intent_sha256)?;
    if a.observation.phase != DesktopGuiPhase::WaitingFrontend {
        return Err("Backend save/exit already started; observe original outcome".into());
    }
    book.fail(
        &request_id,
        "Формы или настройки не подтвердили сохранение. Обновление интерфейса остановлено.".into(),
    );
    Ok(())
}
struct Server {
    listener: tauri::async_runtime::JoinHandle<()>,
    monitor: tauri::async_runtime::JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.listener.abort();
        self.monitor.abort();
    }
}
pub(super) fn setup(app: &tauri::AppHandle, session: Arc<LiveSession>) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        setup_live(&app, session).await;
    });
}
async fn setup_live(app: &tauri::AppHandle, session: Arc<LiveSession>) {
    let result = async {
        let endpoint = app
            .state::<super::WorkerEndpoint>()
            .0
            .as_ref()
            .map_err(Clone::clone)?
            .clone();
        let store = app
            .state::<super::DesktopState>()
            .0
            .as_ref()
            .map_err(Clone::clone)?
            .clone();
        let address = wire::control_endpoint(
            session.runtime.path(),
            &session.binding.runtime_identity,
            &session.binding.session_id,
        )
        .map_err(|e| e.to_string())?;
        let runtime = session.runtime.clone();
        let descriptor = session.binding.descriptor.clone();
        let files = tauri::async_runtime::spawn_blocking(move || {
            super::worker_identity::WorkerFiles::capture(runtime, &descriptor)
        })
        .await
        .map_err(|e| e.to_string())??;
        if files.normal_endpoint()? != endpoint {
            return Err(
                "GUI configured endpoint differs from its original installed worker configuration"
                    .into(),
            );
        }
        let configured = broker::capture_configured(&endpoint)
            .await
            .map_err(|e| e.to_string())?;
        let binding = configured
            .binding(files.config_sha256(), files.state_directory())
            .map_err(|e| e.to_string())?;
        files.require_worker(configured.process(), &binding)?;
        let listener = ipc::Listener::bind(&address).map_err(|e| e.to_string())?;
        Ok::<_, String>((
            Arc::new(PrepareState {
                session,
                endpoint,
                files,
                store,
                book: Mutex::new(Book::default()),
                attempt_started: tokio::sync::Notify::new(),
            }),
            listener,
        ))
    }
    .await;
    let (state, mut listener) = match result {
        Ok(ready) => ready,
        Err(error) => {
            super::diagnostics::event(
                app,
                "desktop.prepare.unavailable",
                serde_json::json!({"error": error}),
            );
            return;
        }
    };
    // Publish the book before accepting any request. An absent Preparation
    // then proves this process has never accepted a Save/Exit attempt, even
    // if the installed manifest or the configured worker was unavailable.
    app.manage(Preparation(state.clone()));
    let incoming = state.clone();
    let handle = app.clone();
    let task = tauri::async_runtime::spawn(async move {
        loop {
            let (mut stream, _) = match listener.accept().await {
                Ok(peer) => peer,
                Err(e) if e.kind() == io::ErrorKind::ConnectionAborted => continue,
                Err(_) => break,
            };
            // Capture the actual accepted OS process BEFORE any payload read.
            let peer = match stream
                .local_peer()
                .and_then(|p| infrastructure::stamp(p.process_id()))
                .and_then(|s| PinnedProcess::live(&s))
            {
                Ok(peer) => peer,
                Err(_) => continue,
            };
            let packet: DesktopGuiRequest = match ipc::read(&mut stream).await {
                Ok(packet) => packet,
                Err(_) => continue,
            };
            let reply = match incoming.command(&handle, peer, packet).await {
                Ok(observation) => DesktopGuiReply::Observation {
                    observation: Box::new(observation),
                },
                Err(message) => DesktopGuiReply::Error { message },
            };
            let _ = ipc::write(&mut stream, &reply).await;
        }
    });
    let watched = state.clone();
    let monitor = tauri::async_runtime::spawn(async move {
        loop {
            // notify_one stores the wake even if admission finishes before
            // this monitor reaches the wait.
            watched.attempt_started.notified().await;
            loop {
                tokio::time::sleep(Duration::from_millis(100)).await;
                let Ok(mut book) = watched.lock() else {
                    return;
                };
                let Some(id) = book.active.clone() else {
                    break;
                };
                let Some(a) = book.attempts.get(&id) else {
                    return;
                };
                // Never release a still executing file operation or unknown Exit.
                if matches!(
                    a.observation.phase,
                    DesktopGuiPhase::WaitingFrontend | DesktopGuiPhase::Saved
                ) {
                    if let Err(error) = a.require_current(&watched.session) {
                        book.fail(&id, error);
                        break;
                    }
                }
            }
        }
    });
    app.manage(Server {
        listener: task,
        monitor,
    });
    super::diagnostics::event(app, "desktop.prepare.ready", serde_json::json!({}));
}

fn preparation_status(
    app: &tauri::AppHandle,
    request_id: Option<&str>,
) -> Result<Option<DesktopGuiObservation>, String> {
    app.try_state::<Preparation>()
        .map_or(Ok(None), |state| state.0.status(request_id))
}

/// The isolated in-process native scenario reads observations, never authority.
pub(super) fn validation_observation(
    app: &tauri::AppHandle,
) -> Result<Option<DesktopGuiObservation>, String> {
    preparation_status(app, None)
}
