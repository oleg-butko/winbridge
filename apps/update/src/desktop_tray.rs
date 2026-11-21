//! Use the original interactive session and the pinned installed Desktop.
use crate::{artifact::Pinned, installed_set::PinnedInstalledSet, Result};
use std::{
    path::Path,
    process::{Command, Stdio},
};
use winbridge_core::config::{DesktopConfig, DESKTOP_CONFIG_FILE};
use winbridge_platform::{desktop_launch_gate::DesktopPresenceLease, desktop_update_status};
use winbridge_protocol::update::{
    DesktopEarlyUpdateAttempt, DesktopUpdateState, DesktopUpdateStatus,
    DESKTOP_BACKGROUND_START_MARKER, DESKTOP_EARLY_ATTEMPT_MARKER, DESKTOP_ROOTED_ATTEMPT_MARKER,
};
use windows_sys::Win32::{
    System::StationsAndDesktops::{
        GetProcessWindowStation, GetUserObjectInformationW, UOI_FLAGS, USEROBJECTFLAGS,
    },
    UI::WindowsAndMessaging::WSF_VISIBLE,
};

pub(crate) mod interrupted;

fn require_visible_station() -> Result<()> {
    let mut flags = USEROBJECTFLAGS::default();
    let mut needed = 0;
    // Borrow the current station handle. Windows owns it for the process lifetime.
    let station = unsafe { GetProcessWindowStation() };
    if station.is_null()
        || unsafe {
            GetUserObjectInformationW(
                station,
                UOI_FLAGS,
                (&mut flags as *mut USEROBJECTFLAGS).cast(),
                std::mem::size_of::<USEROBJECTFLAGS>() as u32,
                &mut needed,
            )
        } == 0
    {
        return Err(format!(
            "Cannot inspect the window station: {}",
            std::io::Error::last_os_error()
        ));
    }
    if flags.dwFlags & WSF_VISIBLE as u32 == 0 {
        return Err("The window station is not visible in the user's session".into());
    }
    Ok(())
}

fn current_early_attempt(directory: &Path, expected: &DesktopEarlyUpdateAttempt) -> Result<bool> {
    Ok(desktop_update_status::read_early_attempt(directory)
        .map_err(crate::error)?
        .as_ref()
        == Some(expected)
        && desktop_update_status::read(directory).map_err(crate::error)?
            == expected.previous_outcome)
}

pub struct BackgroundTray<'a> {
    runtime: &'a Path,
    desktop: Pinned,
    _config: Pinned,
    presence: DesktopPresenceLease,
}

impl<'a> BackgroundTray<'a> {
    pub fn prepare(installed: &'a PinnedInstalledSet, worker_config: &Path) -> Result<Self> {
        require_visible_station()?;
        let runtime = Path::new(&installed.observation().runtime_directory);
        let config = crate::artifact::pin_limited(&runtime.join(DESKTOP_CONFIG_FILE), 1 << 20)?;
        let configured_worker = DesktopConfig::load(Path::new(&config.evidence.path))?;
        winbridge_platform::require_safe_path(&configured_worker).map_err(crate::error)?;
        if configured_worker.canonicalize().map_err(crate::error)?
            != worker_config.canonicalize().map_err(crate::error)?
        {
            return Err("Desktop configuration points to another worker".into());
        }
        let installed_desktop = installed.desktop_image();
        let desktop = crate::artifact::pin(Path::new(&installed_desktop.evidence.path))?;
        if desktop.evidence != installed_desktop.evidence
            || !crate::worker_rehearsal::supports(&desktop, DESKTOP_BACKGROUND_START_MARKER)?
        {
            return Err("Installed Desktop does not support a verified background launch".into());
        }
        let presence = DesktopPresenceLease::try_register(&runtime.join("update-state"))
            .map_err(crate::error)?;
        Ok(Self {
            runtime,
            desktop,
            _config: config,
            presence,
        })
    }

    pub fn status(&self) -> Result<DesktopUpdateStatus> {
        desktop_update_status::read(&self.runtime.join("update-state"))
            .map_err(crate::error)?
            .ok_or("Desktop update status is unavailable".into())
    }

    pub fn launch(self, expected: &DesktopUpdateStatus) -> Result<u32> {
        if !matches!(
            expected.state,
            DesktopUpdateState::WorkerConfirmed
                | DesktopUpdateState::FailedBeforeCutover
                | DesktopUpdateState::Deferred
        ) {
            return Err("Background tray requires a settled update result".into());
        }
        if self.status()? != *expected {
            return Err("Desktop status changed before the background launch".into());
        }
        self.spawn()
    }

    pub fn launch_early_attempt(self, expected: &DesktopEarlyUpdateAttempt) -> Result<u32> {
        let marker = if expected.update.is_some() {
            DESKTOP_ROOTED_ATTEMPT_MARKER
        } else {
            DESKTOP_EARLY_ATTEMPT_MARKER
        };
        if !crate::worker_rehearsal::supports(&self.desktop, marker)? {
            return Err("Installed Desktop cannot show this update attempt".into());
        }
        let directory = self.runtime.join("update-state");
        if !current_early_attempt(&directory, expected)? {
            return Err("Early update warning changed before the background launch".into());
        }
        self.spawn()
    }

    fn spawn(self) -> Result<u32> {
        self.presence.revalidate().map_err(crate::error)?;
        // Ordinary token/session and inherited Job. No shell or overrides.
        Ok(Command::new(&self.desktop.evidence.path)
            .arg("--background")
            .current_dir(self.runtime)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(crate::error)?
            .id())
    }
}
