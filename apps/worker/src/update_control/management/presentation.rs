//! Publish one original attempt's result without taking update authority.
use super::*;
use winbridge_update::desktop_tray::BackgroundTray;

enum Failure {
    Update(DesktopUpdateStatus),
    Early(DesktopEarlyUpdateAttempt),
}

fn still_current(entries: &BTreeMap<String, Arc<Entry>>, entry: &Entry) -> Result<bool> {
    Ok(!entries.values().any(|other| other.started > entry.started)
        && entry.view.lock().map_err(|_| "Status lock poisoned")?.phase
            != ManagedUpdatePhase::Aborted)
}

impl State {
    pub(super) fn present_failure(&self, entry: &Entry, persisted_error: Option<String>) {
        let (pid, error) = match self.present(entry, persisted_error) {
            Ok(None) => return,
            Ok(Some(pid)) => (Some(pid), None),
            Err(error) => (None, Some(error)),
        };
        eprintln!(
            "WinBridge Desktop tray {}",
            serde_json::json!({"event":"failed_update_desktop_launch",
                "key":entry.input.request.idempotency_key,"processId":pid,"error":error})
        );
    }

    fn present(&self, entry: &Entry, persisted_error: Option<String>) -> Result<Option<u32>> {
        let request = &entry.input.request;
        let update =
            UpdateJournal::find_request(&self.reg.directory, request).map_err(|e| e.to_string())?;
        let settled = update.as_ref().filter(|record| {
            matches!(
                record.phase,
                UpdatePhase::FailedBeforeCutover | UpdatePhase::Deferred
            )
        });
        if settled.is_none() && persisted_error.as_ref().is_none_or(String::is_empty) {
            return Ok(None);
        }
        let worker = self
            .worker
            .upgrade()
            .ok_or("Original worker is no longer active")?;
        worker.require_control_config_current(&self.reg)?;
        if worker.activation_read_only() {
            return Err("Original worker is no longer active".into());
        }
        let worker_config = worker
            .config_path
            .lock()
            .map_err(|_| "Config lock poisoned")?
            .clone()
            .ok_or("Worker config missing")?;
        let pins = BootstrapConfigPins::acquire(
            &self.reg.config_path,
            &self.reg.config_sha256,
            &worker_config,
            &self.reg.binding.config_sha256,
        )?;
        let config = winbridge_update::load_config(&self.reg.config_path)?;
        let launch = entry.input.desktop == UpdateDesktopMode::Headless
            && config
                .installation
                .is_some_and(|policy| policy.notify_desktop_in_tray);
        let guard = worker
            .runtime_guard
            .lock()
            .map_err(|_| "Runtime guard poisoned")?
            .clone()
            .ok_or("Known installed set missing")?;
        guard.require_installation(&request.expected.installation_id, &self.reg.scope)?;
        guard.require_update_location(
            &self.reg.config_path,
            &self.reg.directory,
            &self.reg.scope,
        )?;

        // A newer accepted attempt may not have a journal root yet. Serialize
        // publication with admission, then release the mutex before GUI checks.
        let status = {
            let entries = self
                .entries
                .lock()
                .map_err(|_| "Management registry poisoned")?;
            if !still_current(&entries, entry)? {
                return Ok(None);
            }
            if let Some(update) = settled {
                UpdateJournal::publish_failed_desktop_status(
                    &self.reg.directory,
                    &self.reg.scope,
                    &update.update_id,
                )
                .map(|value| value.map(Failure::Update))
            } else {
                let detail: String = persisted_error
                    .unwrap_or_default()
                    .chars()
                    .take(512)
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect();
                UpdateJournal::publish_early_desktop_attempt(
                    &self.reg.directory,
                    &self.reg.scope,
                    request,
                    update.as_ref().map(|record| record.update_id.as_str()),
                    DesktopEarlyUpdateAttempt {
                        schema_version: 1,
                        attempt_id: entry.request_id.clone(),
                        key: request.idempotency_key.clone(),
                        target_source_commit: request.source.source_commit.clone(),
                        detail,
                        reported_at_ms: crate::store::now_ms(),
                        update: None,
                        previous_outcome: None,
                    },
                )
                .map(|value| value.map(Failure::Early))
            }
            .map_err(|e| e.to_string())?
        };
        let Some(status) = status.filter(|_| launch) else {
            return Ok(None);
        };
        let tray = BackgroundTray::prepare(guard.installed_set(), &worker_config)?;
        pins.require_current()?;
        worker.require_control_config_current(&self.reg)?;
        let entries = self
            .entries
            .lock()
            .map_err(|_| "Management registry poisoned")?;
        if !still_current(&entries, entry)? {
            return Ok(None);
        }
        match status {
            Failure::Update(status) => tray.launch(&status),
            Failure::Early(attempt) => {
                if let Some(expected) = &attempt.update {
                    let current = UpdateJournal::inspect_desktop_status(
                        &self.reg.directory,
                        &self.reg.scope,
                        &expected.update_id,
                    )
                    .map_err(|e| e.to_string())?;
                    if current != *expected {
                        return Ok(None);
                    }
                }
                tray.launch_early_attempt(&attempt)
            }
        }
        .map(Some)
    }

    pub(super) fn clear_early_attempt(&self, entry: &Entry) {
        let result = (|| -> Result<()> {
            let _entries = self
                .entries
                .lock()
                .map_err(|_| "Management registry poisoned")?;
            UpdateJournal::clear_early_desktop_attempt(&self.reg.directory, &entry.request_id)
                .map_err(|e| e.to_string())
        })();
        if let Err(error) = result {
            eprintln!("Could not clear the completed attempt's desktop warning: {error}");
        }
    }
}
