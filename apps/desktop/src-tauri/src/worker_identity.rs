//! GUI-local physical identity. The expected worker is captured from configured
//! normal IPC, never from an updater payload. No executable is probed/launched.
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Arc,
};
use winbridge_platform::{infrastructure::PinnedProcess, source_files::PinnedDirectory};
use winbridge_protocol::{
    update::SupervisorWorkerBinding, ArtifactDescriptor, ArtifactRole, InstalledSetManifest,
};

struct Pin {
    file: File,
    path: PathBuf,
    identity: String,
    bytes: u64,
    sha256: String,
}
impl Pin {
    fn capture(path: &Path, limit: u64) -> Result<Self, String> {
        use std::os::windows::fs::OpenOptionsExt;
        winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
        let mut file = OpenOptions::new()
            .read(true)
            .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
            .custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(|e| e.to_string())?;
        winbridge_platform::require_single_link_handle(&file).map_err(|e| e.to_string())?;
        let bytes = file.metadata().map_err(|e| e.to_string())?.len();
        if !file.metadata().map_err(|e| e.to_string())?.is_file() || bytes == 0 || bytes > limit {
            return Err("Installed GUI/worker input size/type rejected".into());
        }
        let mut hash = Sha256::new();
        let mut count = 0;
        let mut buffer = [0; 65536];
        loop {
            let n = file.read(&mut buffer).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            count += n as u64;
            if count > bytes {
                return Err("Installed input grew".into());
            }
            hash.update(&buffer[..n]);
        }
        if count != bytes {
            return Err("Installed input changed while pinning".into());
        }
        let pin = Self {
            identity: winbridge_platform::file_identity(&file).map_err(|e| e.to_string())?,
            file,
            path: path.to_owned(),
            bytes,
            sha256: format!("{:x}", hash.finalize()),
        };
        pin.require_current()?;
        Ok(pin)
    }
    fn require_current(&self) -> Result<(), String> {
        winbridge_platform::require_safe_path(&self.path).map_err(|e| e.to_string())?;
        winbridge_platform::require_single_link_handle(&self.file).map_err(|e| e.to_string())?;
        let actual = File::open(&self.path).map_err(|e| e.to_string())?;
        if winbridge_platform::file_identity(&actual).map_err(|e| e.to_string())? != self.identity
            || winbridge_platform::file_identity(&self.file).map_err(|e| e.to_string())?
                != self.identity
            || self.file.metadata().map_err(|e| e.to_string())?.len() != self.bytes
        {
            return Err("Original installed input changed".into());
        }
        Ok(())
    }
    fn read_manifest(&mut self) -> Result<InstalledSetManifest, String> {
        self.file
            .seek(SeekFrom::Start(0))
            .map_err(|e| e.to_string())?;
        let mut bytes = vec![];
        (&mut self.file)
            .take(65537)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 != self.bytes
            || format!("{:x}", Sha256::digest(&bytes)) != self.sha256
        {
            return Err("Original manifest changed".into());
        }
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())
    }
}
pub struct WorkerFiles {
    manifest: Pin,
    worker: Pin,
    desktop: Pin,
    config_path: PathBuf,
    config_sha256: String,
    state_directory: PathBuf,
    instance_id: String,
    runtime: Arc<PinnedDirectory>,
    descriptor: ArtifactDescriptor,
}
impl WorkerFiles {
    pub fn capture(
        runtime: Arc<PinnedDirectory>,
        expected_desktop: &ArtifactDescriptor,
    ) -> Result<Self, String> {
        runtime.revalidate().map_err(|e| e.to_string())?;
        let mut manifest =
            Pin::capture(&runtime.path().join("winbridge-installed-set.json"), 65536)?;
        let value = manifest.read_manifest()?;
        let roles = [
            ("winbridge-worker.exe", ArtifactRole::Worker),
            ("winbridge-fixture.exe", ArtifactRole::Fixture),
            ("winbridge-desktop.exe", ArtifactRole::Desktop),
            ("winbridge-update.exe", ArtifactRole::Updater),
        ];
        if value.schema_version != 1
            || value.kind != "winbridge_installed_set"
            || value.artifacts.len() != roles.len()
            || ![&value.set_id, &value.installation_id].iter().all(|id| {
                winbridge_protocol::update::DesktopSessionHello {
                    contract_version: 1,
                    challenge: (*id).to_string(),
                }
                .valid()
            })
            || !winbridge_core::update::valid_hash(&value.scope_sha256, &[64])
        {
            return Err("Known installed-set manifest required; no automatic adoption".into());
        }
        for (artifact, (name, role)) in value.artifacts.iter().zip(roles) {
            let d = &artifact.descriptor;
            if artifact.name != name
                || d.role != role
                || d.schema_version != 1
                || d.query_contract != 1
                || d.kind != "winbridge_artifact"
                || d.target_os != std::env::consts::OS
                || d.target_arch != std::env::consts::ARCH
                || d.build.source_dirty
                || d.build.version != expected_desktop.build.version
                || d.build.source_commit != expected_desktop.build.source_commit
                || d.build.source_manifest_sha256 != expected_desktop.build.source_manifest_sha256
                || d.build
                    .source_commit
                    .as_ref()
                    .is_none_or(|commit| !winbridge_core::update::valid_hash(commit, &[40, 64]))
                || d.build
                    .source_manifest_sha256
                    .as_ref()
                    .is_none_or(|hash| !winbridge_core::update::valid_hash(hash, &[64]))
                || d.build.build_id.is_empty()
                || d.build.build_id.len() > 128
                || !winbridge_core::update::valid_hash(&artifact.sha256, &[64])
            {
                return Err(
                    "Installed source/role/descriptor differs from compiled primary GUI".into(),
                );
            }
        }
        if value.artifacts[2].descriptor != *expected_desktop || expected_desktop.build.source_dirty
        {
            return Err("Primary GUI differs from its known installed manifest".into());
        }
        let worker = Pin::capture(&runtime.path().join(roles[0].0), 256 * 1024 * 1024)?;
        let desktop = Pin::capture(&runtime.path().join(roles[2].0), 256 * 1024 * 1024)?;
        for (pin, a) in [
            (&worker, &value.artifacts[0]),
            (&desktop, &value.artifacts[2]),
        ] {
            if pin.bytes != a.bytes || pin.sha256 != a.sha256 {
                return Err("Installed original image differs from known manifest".into());
            }
        }
        if std::env::current_exe()
            .map_err(|e| e.to_string())?
            .canonicalize()
            .map_err(|e| e.to_string())?
            != desktop.path
        {
            return Err("Primary GUI process image path differs from its pinned runtime".into());
        }
        let config = Pin::capture(&runtime.path().join("winbridge-worker.local.json"), 65536)?;
        // Parse under this ORIGINAL deny-write/delete handle, not from a
        // caller's IPC path. The long-lived authority retains its digest only.
        let worker_config = winbridge_core::config::WorkerConfig::load(&config.path)?;
        let config_path = config.path.clone();
        let config_sha256 = config.sha256.clone();
        drop(config);
        let result = Self {
            manifest,
            worker,
            desktop,
            config_path,
            config_sha256,
            state_directory: worker_config.state_directory,
            instance_id: worker_config.instance_id,
            runtime,
            descriptor: value.artifacts[0].descriptor.clone(),
        };
        result.require_current()?;
        Ok(result)
    }
    pub fn require_current(&self) -> Result<(), String> {
        self.runtime.revalidate().map_err(|e| e.to_string())?;
        self.manifest.require_current()?;
        self.worker.require_current()?;
        self.desktop.require_current()?;
        if Pin::capture(&self.config_path, 65536)?.sha256 != self.config_sha256 {
            return Err("Original worker configuration changed".into());
        }
        self.runtime.revalidate().map_err(|e| e.to_string())
    }
    pub fn require_worker(
        &self,
        process: &PinnedProcess,
        binding: &SupervisorWorkerBinding,
    ) -> Result<(), String> {
        self.require_current()?;
        process.require_live().map_err(|e| e.to_string())?;
        if process.identity() != &binding.process
            || binding.build != self.descriptor.build
            || binding.config_sha256 != self.config_sha256
            || binding.context.instance_id != self.instance_id
            || binding.endpoint
                != winbridge_transport::supervisor::endpoint(
                    &self.state_directory,
                    &binding.generation,
                )
                .map_err(|e| e.to_string())?
            || process
                .image_path()
                .map_err(|e| e.to_string())?
                .canonicalize()
                .map_err(|e| e.to_string())?
                != self.worker.path
        {
            return Err(
                "Configured normal worker is not this original installed image/config/build".into(),
            );
        }
        self.require_current()
    }
    pub fn state_directory(&self) -> &Path {
        &self.state_directory
    }
    pub fn normal_endpoint(&self) -> Result<String, String> {
        winbridge_transport::endpoint(&self.state_directory, &self.instance_id)
            .map_err(|e| e.to_string())
    }
    pub fn config_sha256(&self) -> &str {
        &self.config_sha256
    }
}
