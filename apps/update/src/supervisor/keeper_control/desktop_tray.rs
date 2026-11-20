//! Local presentation after the original keeper closes the updater writer.
use crate::{
    activation::ActivationSource, desktop_tray::BackgroundTray, installed_set::pin_installed_set,
    Result,
};
use std::path::{Path, PathBuf};
use winbridge_platform::infrastructure::PinnedProcess;
use winbridge_protocol::update::{DesktopUpdateState, KeeperBinding};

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
        let runtime = Path::new(&source.runtime_directory);
        let mut config_pin = crate::artifact::pin_limited(&self.config_path, 65536)?;
        let config_bytes = config_pin.read_verified_bytes(65536)?;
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
        let tray = BackgroundTray::prepare(&installed, &config.worker_config_path)?;
        let status = tray.status()?;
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
        tray.launch(&status)
    }
}
