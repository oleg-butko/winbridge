use std::ffi::OsStr;

/// Reveal an automation window without a full-size flash or focus activation.
/// It must have been created hidden; no normal show precedes this operation.
#[cfg(windows)]
pub fn show_minimized(window: &tauri::WebviewWindow) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, IsWindowVisible, ShowWindow, SW_SHOWMINNOACTIVE,
    };
    let hwnd = window.hwnd().map_err(|error| error.to_string())?.0 as _;
    unsafe {
        ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) == 0 {
            return Err("Test Desktop did not enter its minimized state".into());
        }
    }
    Ok(())
}

/// Synchronize Tao's visibility state, then confirm the real native window hid.
/// A hidden window revealed through SW_SHOWMINNOACTIVE can still be cached as
/// hidden by Tao, making its ordinary hide operation a no-op.
pub fn hide(window: &tauri::WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|error| error.to_string())?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindowVisible, ShowWindow, SW_HIDE};
        let hwnd = window.hwnd().map_err(|error| error.to_string())?.0 as _;
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
            if IsWindowVisible(hwnd) != 0 {
                return Err("Windows Desktop remained visible after hide".into());
            }
        }
    }
    Ok(())
}

/// Arguments exclude the executable, both locally and in forwarded launches.
pub fn background_requested(args: &[impl AsRef<OsStr>]) -> Result<bool, &'static str> {
    let flag = OsStr::new("--background");
    if matches!(args, [arg] if arg.as_ref() == flag) {
        Ok(true)
    } else if args.iter().any(|arg| arg.as_ref() == flag) {
        Err("Use --background without other desktop arguments")
    } else {
        Ok(false)
    }
}

/// Register before reading configuration/state, creating diagnostics or WebView,
/// and before single-instance forwarding. The caller retains this original
/// lease until the desktop process exits. Artifact-info queries bypass it.
pub fn register_runtime_presence(
    runtime: &std::path::Path,
) -> std::io::Result<winbridge_platform::desktop_launch_gate::DesktopPresenceLease> {
    let runtime_pin = winbridge_platform::source_files::PinnedDirectory::acquire(runtime, None)?;
    let state = runtime.join("update-state");
    match std::fs::create_dir(&state) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let presence =
        winbridge_platform::desktop_launch_gate::DesktopPresenceLease::try_register(&state)?;
    runtime_pin.revalidate()?;
    Ok(presence)
}

/// Frontend timeout alone cannot cancel an already executing native command.
/// Bound both the caller's absolute deadline and time spent inside this handler.
/// This is only a close timeout; it grants no updater authority.
pub struct CloseDeadline {
    wall: std::time::SystemTime,
    monotonic: std::time::Instant,
}
impl CloseDeadline {
    pub fn new(deadline_ms: u64) -> Result<Self, String> {
        let wall = std::time::UNIX_EPOCH
            .checked_add(std::time::Duration::from_millis(deadline_ms))
            .ok_or("Invalid interface close deadline")?;
        let remaining = wall
            .duration_since(std::time::SystemTime::now())
            .map_err(|_| "Interface close request expired; window stays open")?;
        if remaining.is_zero() || remaining > std::time::Duration::from_secs(10) {
            return Err("Interface close deadline must be within 10 seconds".into());
        }
        Ok(Self {
            wall,
            monotonic: std::time::Instant::now() + remaining,
        })
    }
    pub fn check(&self) -> Result<(), String> {
        if std::time::Instant::now() >= self.monotonic || std::time::SystemTime::now() >= self.wall
        {
            return Err("Interface close request expired; window stays open".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_registration_precedes_state_access_and_survives_until_drop() {
        use winbridge_platform::desktop_launch_gate::DesktopLaunchGate;
        let root = tempfile::tempdir().unwrap();
        let first = register_runtime_presence(root.path()).unwrap();
        let second = register_runtime_presence(root.path()).unwrap();
        let state = root.path().join("update-state");
        assert!(DesktopLaunchGate::try_acquire(&state).is_err());
        drop(first);
        assert!(DesktopLaunchGate::try_acquire(&state).is_err());
        drop(second);
        let gate = DesktopLaunchGate::try_acquire(&state).unwrap();
        let forms = root
            .path()
            .join(winbridge_core::desktop_state::DESKTOP_STATE_FILE);
        std::fs::write(&forms, b"existing forms must stay untouched").unwrap();
        assert!(register_runtime_presence(root.path()).is_err());
        assert_eq!(
            std::fs::read(&forms).unwrap(),
            b"existing forms must stay untouched"
        );
        assert!(!root.path().join("desktop-logs").exists());
        drop(gate);
        let _presence = register_runtime_presence(root.path()).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn runtime_registration_refuses_linked_state_without_writing_its_target() {
        let root = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(other.path(), root.path().join("update-state")).unwrap();
        assert!(register_runtime_presence(root.path()).is_err());
        assert_eq!(std::fs::read_dir(other.path()).unwrap().count(), 0);
    }

    #[test]
    fn close_deadline_rejects_stale_or_unbounded_requests() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        assert!(CloseDeadline::new(0).is_err());
        assert!(CloseDeadline::new(now - 1).is_err());
        assert!(CloseDeadline::new(now + 60_000).is_err());
        assert!(CloseDeadline::new(u64::MAX).is_err());
        let valid = CloseDeadline::new(now + 9_000).unwrap();
        valid.check().unwrap();
        let expired_monotonic = CloseDeadline {
            wall: valid.wall,
            monotonic: std::time::Instant::now(),
        };
        assert!(expired_monotonic.check().is_err());
        let expired_wall = CloseDeadline {
            wall: std::time::UNIX_EPOCH,
            monotonic: valid.monotonic,
        };
        assert!(expired_wall.check().is_err());
    }

    #[test]
    fn mixed_arguments_do_not_fall_back_to_a_visible_launch() {
        assert_eq!(background_requested(&["--background"]), Ok(true));
        let no_arguments: &[&str] = &[];
        assert_eq!(background_requested(no_arguments), Ok(false));
        assert_eq!(
            background_requested(&["--validate-companion", "report.json"]),
            Ok(false)
        );
        assert!(background_requested(&["--background", "--artifact-info"]).is_err());
        assert!(background_requested(&["--background", "--background"]).is_err());
    }
}
