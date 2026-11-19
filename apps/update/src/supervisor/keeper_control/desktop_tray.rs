//! Local presentation after the original keeper closes the updater writer.
use crate::{activation::ActivationSource, installed_set::pin_installed_set, Result};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use winbridge_core::config::{DesktopConfig, DESKTOP_CONFIG_FILE};
use winbridge_platform::{
    desktop_launch_gate::DesktopPresenceLease, infrastructure::PinnedProcess,
};
use winbridge_protocol::update::{
    DesktopUpdateState, KeeperBinding, DESKTOP_BACKGROUND_START_MARKER,
};
use windows_sys::Win32::{
    System::StationsAndDesktops::{
        GetProcessWindowStation, GetUserObjectInformationW, UOI_FLAGS, USEROBJECTFLAGS,
    },
    UI::WindowsAndMessaging::WSF_VISIBLE,
};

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
        return Err("The keeper window station is not visible in the user's session".into());
    }
    Ok(())
}

pub(super) struct Launch {
    pub(super) source: ActivationSource,
    pub(super) config_path: PathBuf,
}

impl Launch {
    pub(super) fn report(self, binding: KeeperBinding) {
        let (pid, error) = match self.run(&binding) {
            Ok(pid) => (Some(pid), None),
            Err(error) => (None, Some(error)),
        };
        eprintln!(
            "WinBridge Desktop tray {}",
            serde_json::json!({"event":"post_update_desktop_launch", "updateId": self.source.update_id,
                "processCreated":pid.is_some(), "processId":pid, "error":error})
        );
    }

    fn run(&self, binding: &KeeperBinding) -> Result<u32> {
        let source = &self.source;
        if binding.update_id != source.update_id
            || binding.launch_id != source.launch_id
            || binding.coordinator.process_id != std::process::id()
            || binding.coordinator.session_id == 0
            || binding.coordinator.session_id != binding.worker.session_id
        {
            return Err("No original worker and keeper in the same interactive session".into());
        }
        require_visible_station()?;
        let runtime = Path::new(&source.runtime_directory);
        let config_bytes = crate::read(&self.config_path, 65536)?;
        if crate::sha256(&config_bytes) != source.updater_config_sha256 {
            return Err("Updater configuration changed after activation".into());
        }
        let config = crate::config_from_bytes(&config_bytes)?;
        if !config
            .installation
            .is_some_and(|v| v.notify_desktop_in_tray)
            || config
                .runtime_directory
                .canonicalize()
                .map_err(crate::error)?
                != runtime
        {
            return Err("Tray launch is disabled or belongs to another runtime".into());
        }
        let desktop_config = runtime.join(DESKTOP_CONFIG_FILE);
        winbridge_platform::require_safe_path(&desktop_config).map_err(crate::error)?;
        let worker_config = DesktopConfig::load(&desktop_config)?;
        winbridge_platform::require_safe_path(&worker_config).map_err(crate::error)?;
        if worker_config.canonicalize().map_err(crate::error)?
            != config
                .worker_config_path
                .canonicalize()
                .map_err(crate::error)?
        {
            return Err("Desktop configuration points to another worker".into());
        }

        // Keep the exact installed manifest and images pinned until CreateProcess.
        let installed = pin_installed_set(runtime, &source.installation_id, &source.scope_sha256)?;
        let observation = installed.observation();
        if observation.manifest.set_id != source.set_id
            || observation.runtime_identity != source.runtime_identity
            || observation.manifest_file != source.manifest
            || observation.images.first() != Some(&source.worker)
        {
            return Err("Installed set differs from the confirmed activation".into());
        }
        let desktop = crate::artifact::pin(&runtime.join("winbridge-desktop.exe"))?;
        if !crate::worker_rehearsal::supports(&desktop, DESKTOP_BACKGROUND_START_MARKER)? {
            return Err("Installed Desktop does not support a verified background launch".into());
        }

        let update_directory = runtime.join("update-state");
        let _presence =
            DesktopPresenceLease::try_register(&update_directory).map_err(crate::error)?;
        let status = winbridge_platform::desktop_update_status::read(&update_directory)
            .map_err(crate::error)?
            .ok_or("Confirmed desktop status is unavailable")?;
        if status.update_id != source.update_id
            || status.state != DesktopUpdateState::WorkerConfirmed
        {
            return Err("Desktop status changed before the background launch".into());
        }
        let worker = PinnedProcess::live(&binding.worker).map_err(crate::error)?;
        worker
            .require_job_membership(&binding.job_name)
            .map_err(crate::error)?;
        let coordinator = PinnedProcess::live(&binding.coordinator).map_err(crate::error)?;
        coordinator
            .require_outside_job(&binding.job_name)
            .map_err(crate::error)?;
        // The current keeper is already outside the worker's Job. Launch with
        // its ordinary user token and session, using no shell or Job override.
        let child = Command::new(&desktop.evidence.path)
            .arg("--background")
            .current_dir(runtime)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(crate::error)?;
        Ok(child.id())
    }
}
