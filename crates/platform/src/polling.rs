//! Optional, per-installation polling overrides. No hot reload or periodic file IO.
use serde::{Deserialize, Serialize};
use std::{fs, io::Read, path::Path, sync::OnceLock, time::Duration};

const FILE: &str = "winbridge-polling.local.json";

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Polling {
    pub idle_scheduler_ms: u64,
    pub busy_scheduler_ms: u64,
    pub resource_scan_ms: u64,
    pub desktop_poll_ms: u64,
    pub active_watchdog_ms: u64,
}

impl Default for Polling {
    fn default() -> Self {
        Self {
            idle_scheduler_ms: 1000,
            busy_scheduler_ms: 25,
            resource_scan_ms: 1000,
            desktop_poll_ms: 2000,
            active_watchdog_ms: 250,
        }
    }
}

impl Polling {
    // Never extend the supervised startup or pending Release polling interval.
    pub fn watchdog(&self, active: bool) -> Duration {
        Duration::from_millis(if active { self.active_watchdog_ms } else { 250 })
    }

    fn read(path: &Path) -> Result<Option<Self>, String> {
        crate::require_safe_path(path).map_err(|e| e.to_string())?;
        let file = match fs::File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        let mut bytes = Vec::new();
        file.take(4097)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 4096 {
            return Err("file exceeds 4096 bytes".into());
        }
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
        let value: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        for (name, ms, min, max) in [
            ("idleSchedulerMs", value.idle_scheduler_ms, 1000, 60000),
            ("busySchedulerMs", value.busy_scheduler_ms, 25, 1000),
            ("resourceScanMs", value.resource_scan_ms, 1000, 60000),
            ("desktopPollMs", value.desktop_poll_ms, 2000, 60000),
            ("activeWatchdogMs", value.active_watchdog_ms, 250, 2000),
        ] {
            if !(min..=max).contains(&ms) {
                return Err(format!("{name} must be in {min}..={max} ms"));
            }
        }
        Ok(Some(value))
    }
}

pub fn current() -> &'static Polling {
    static SETTINGS: OnceLock<Polling> = OnceLock::new();
    SETTINGS.get_or_init(|| {
        let result = std::env::current_exe()
            .map_err(|e| e.to_string())
            .and_then(|exe| Polling::read(&exe.with_file_name(FILE)));
        match result {
            Ok(Some(value)) => {
                eprintln!("WinBridge {FILE} applied: {value:?}");
                value
            }
            Ok(None) => Polling::default(),
            Err(e) => {
                eprintln!("WinBridge {FILE} ignored, using defaults: {e}");
                Polling::default()
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_file_and_example_preserve_original_intervals() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        assert_eq!(Polling::read(&path).unwrap(), None);
        fs::write(
            &path,
            include_bytes!("../../../examples/polling.config.json"),
        )
        .unwrap();
        assert_eq!(Polling::read(&path).unwrap(), Some(Polling::default()));
    }
    #[test]
    fn partial_override_and_bom_do_not_extend_pending_release() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        fs::write(
            &path,
            "\u{feff}{\"activeWatchdogMs\":2000,\"idleSchedulerMs\":60000}",
        )
        .unwrap();
        let v = Polling::read(&path).unwrap().unwrap();
        assert_eq!(
            v,
            Polling {
                active_watchdog_ms: 2000,
                idle_scheduler_ms: 60000,
                ..Polling::default()
            }
        );
        assert_eq!(v.watchdog(false), Duration::from_millis(250));
        assert_eq!(v.watchdog(true), Duration::from_secs(2));
    }
    #[test]
    fn invalid_file_is_rejected_as_a_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        for input in [
            r#"{"idleSchedulerMs":10000,"busySchedulerMs":0}"#,
            r#"{"idleSchedulerMs":60001}"#,
            r#"{"activeWatchdogMs":2001}"#,
            r#"{"resourceScanMs":-1}"#,
            r#"{"desktopPollMs":1}"#,
            r#"{"typo":1000}"#,
            r#"{"busySchedulerMs":25,"busySchedulerMs":50}"#,
            &" ".repeat(4097),
        ] {
            fs::write(&path, input).unwrap();
            assert!(Polling::read(&path).is_err());
        }
    }
}
