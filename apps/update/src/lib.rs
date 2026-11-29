// Update preparation and its independent durable journal.
// Explicit installed management drives same-schema updates through trusted native drivers.
pub mod abort;
pub mod activation;
pub mod archive;
pub mod artifact;
pub mod bootstrap;
pub mod bootstrap_support;
pub mod build;
pub mod build_cache;
pub mod build_output;
pub mod build_report;
pub mod candidate;
pub mod candidate_artifacts;
pub mod candidate_support;
pub mod compatible_drain;
#[cfg(windows)]
mod desktop_disposition;
#[cfg(windows)]
pub mod desktop_driver;
pub mod desktop_exit;
#[cfg(windows)]
pub mod desktop_headless;
#[cfg(any(windows, test))]
pub mod desktop_session;
pub mod desktop_support;
#[cfg(windows)]
pub mod desktop_tray;
pub mod drain;
pub mod health;
pub mod installed_set;
pub mod journal;
mod preparation;
#[cfg(test)]
mod profile_validation;
pub mod runtime_baseline;
pub mod runtime_exchange;
pub mod runtime_preimages;
pub mod runtime_preparation;
pub mod runtime_replacement;
pub mod shutdown;
pub mod source;
pub mod source_diagnostics;
pub mod state_backup;
pub mod supervisor;
pub mod unstarted_recovery;
pub mod updater_support;
pub mod worker_compatibility;
pub mod worker_rehearsal;
pub mod worker_source;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};
use winbridge_core::update::*;
use winbridge_protocol::update::SourcePlan;
use winbridge_workspace_sync::source_tree::{inventory, read_manifest};
pub use winbridge_workspace_sync::source_tree::{verify_source, VerifiedSource};

type Result<T> = std::result::Result<T, String>;
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateConfig {
    pub schema_version: u16,
    pub source_directory: PathBuf,
    pub runtime_directory: PathBuf,
    pub worker_config_path: PathBuf,
    #[serde(default)]
    pub source_packages_directory: Option<PathBuf>,
    #[serde(default)]
    pub build: Option<PowerShellBuildPolicy>,
    /// Presence is the installation's explicit opt-in. Request JSON cannot set it.
    #[serde(default)]
    pub installation: Option<InstallationPolicy>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InstallationPolicy {
    pub schema_version: u16,
    pub cargo_executable: PathBuf,
    pub compiler_cache_directory: PathBuf,
    #[serde(default)]
    pub notify_desktop_in_tray: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PowerShellBuildPolicy {
    pub powershell_executable: PathBuf,
    pub timeout_ms: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanReport {
    pub schema_version: u16,
    pub kind: &'static str,
    pub read_only: bool,
    pub runtime_update_ready: bool,
    pub source_directory: PathBuf,
    pub runtime_directory: PathBuf,
    pub worker_config_path: PathBuf,
    pub worker_config_sha256: String,
    pub baseline_manifest_sha256: String,
    pub incoming: VerifiedSource,
    pub plan: SourcePlan,
}

fn read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    winbridge_platform::require_safe_path(path).map_err(error)?;
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !file.metadata().map_err(error)?.is_file() {
        return Err("Expected a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    if bytes.len() as u64 > limit {
        return Err(format!("{} exceeds byte limit", path.display()));
    }
    Ok(bytes)
}

fn local_directory(path: &Path) -> Result<PathBuf> {
    winbridge_platform::require_safe_path(path).map_err(error)?;
    winbridge_platform::require_local_disk(path).map_err(error)?;
    if !path.is_dir() {
        return Err(format!("Local directory unavailable: {}", path.display()));
    }
    path.canonicalize().map_err(error)
}

pub fn load_config(path: &Path) -> Result<UpdateConfig> {
    config_from_bytes(&read(path, 64 * 1024)?)
}
/// Internal pinned readers pass the bytes from their SAME held file; retain all
/// existing schema/path/filesystem validation without reopening the config path.
pub(crate) fn config_from_bytes(bytes: &[u8]) -> Result<UpdateConfig> {
    if bytes.len() > 64 * 1024 {
        return Err("Updater local configuration exceeds 64 KiB".into());
    }
    let config: UpdateConfig =
        serde_json::from_slice(bytes).map_err(|_| "Invalid updater local configuration/fields")?;
    if !matches!(
        (
            config.schema_version,
            config.source_packages_directory.is_some(),
            config.build.is_some(),
            config.installation.is_some()
        ),
        (1, false, false, false)
            | (2, true, false, false)
            | (3, true, true, false)
            | (4, true, true, true)
    ) {
        return Err("Unsupported updater config schema".into());
    }
    if let Some(policy) = &config.installation {
        if policy.schema_version != 1 {
            return Err("Unsupported explicit installation policy".into());
        }
        for path in [&policy.cargo_executable, &policy.compiler_cache_directory] {
            winbridge_platform::require_local_path_prefix(path).map_err(error)?;
            winbridge_platform::require_safe_path(path).map_err(error)?;
            winbridge_platform::require_local_disk(path).map_err(error)?;
        }
        if !policy.cargo_executable.is_file() {
            return Err("Installation policy requires an existing local Cargo executable".into());
        }
    }
    if let Some(build) = &config.build {
        if !build.powershell_executable.is_absolute() {
            return Err("PowerShell build executable must use an absolute local path".into());
        }
        if build.timeout_ms == 0 || build.timeout_ms > 3_600_000 {
            return Err("Build timeout must be 1..3600000 ms".into());
        }
        winbridge_platform::require_local_path_prefix(&build.powershell_executable)
            .map_err(error)?;
        winbridge_platform::require_safe_path(&build.powershell_executable).map_err(error)?;
        winbridge_platform::require_local_disk(&build.powershell_executable).map_err(error)?;
        if !build.powershell_executable.is_file() {
            return Err("PowerShell build executable must be an existing local file".into());
        }
    }
    if let Some(directory) = &config.source_packages_directory {
        // Delivery may be HGFS. It is read-only input, never journal/build storage.
        winbridge_platform::require_local_path_prefix(directory).map_err(error)?;
        winbridge_platform::require_safe_path(directory).map_err(error)?;
    }
    let source = local_directory(&config.source_directory)?;
    let runtime = local_directory(&config.runtime_directory)?;
    if source.starts_with(&runtime) || runtime.starts_with(&source) {
        return Err("Source and runtime directories must not overlap".into());
    }
    if let Some(policy) = &config.installation {
        let cache = local_directory(&policy.compiler_cache_directory)?;
        if cache.starts_with(&source)
            || source.starts_with(&cache)
            || cache.starts_with(&runtime)
            || runtime.starts_with(&cache)
        {
            return Err("Installation compiler cache must be separate from source/runtime".into());
        }
    }
    winbridge_platform::require_safe_path(&config.worker_config_path).map_err(error)?;
    let worker = config.worker_config_path.canonicalize().map_err(error)?;
    if !worker.starts_with(runtime) || !worker.is_file() {
        return Err("Worker config must be an existing regular file inside runtime".into());
    }
    Ok(config)
}

/// Stable path binding. Mutable worker config/source identities belong to request preconditions.
pub fn installation_scope(config: &UpdateConfig) -> Result<String> {
    let mut paths = Vec::new();
    for path in [
        &config.source_directory,
        &config.runtime_directory,
        &config.worker_config_path,
    ] {
        let canonical = path.canonicalize().map_err(error)?;
        let value = canonical
            .to_str()
            .ok_or("Installation paths must be UTF-8")?;
        #[cfg(windows)]
        let value = value.to_lowercase();
        paths.push(value.to_owned());
    }
    Ok(sha256(&serde_json::to_vec(&(1, paths)).map_err(error)?))
}

pub fn source_plan(
    config: &UpdateConfig,
    incoming: &Path,
    expected_sha256: &str,
) -> Result<PlanReport> {
    let verified = verify_source(incoming, expected_sha256)?;
    let source = local_directory(&config.source_directory)?;
    let (previous, baseline_hash) = read_manifest(&source)?;
    let (target, incoming_hash) = read_manifest(incoming)?;
    if incoming_hash != verified.manifest_sha256 {
        return Err("Incoming manifest changed during verification".into());
    }
    let current = inventory(
        &source,
        &previous,
        previous.includes_built_ui || target.includes_built_ui,
    )?;
    let plan = plan_source_update(&previous, &target, &current)?;
    let config_hash = sha256(&read(&config.worker_config_path, 64 * 1024)?);
    Ok(PlanReport {
        schema_version: 1,
        kind: "source_plan",
        read_only: true,
        runtime_update_ready: false,
        source_directory: config.source_directory.clone(),
        runtime_directory: config.runtime_directory.clone(),
        worker_config_path: config.worker_config_path.clone(),
        worker_config_sha256: config_hash,
        baseline_manifest_sha256: baseline_hash,
        incoming: verified,
        plan,
    })
}

/// Runtime identity is supplied by the owning executable. Unit harnesses bind
/// their own compiled test identity; production libraries contain no snapshot metadata.
pub fn build_identity() -> winbridge_protocol::BuildIdentity {
    #[cfg(test)]
    {
        winbridge_build_identity::build_identity()
    }
    #[cfg(not(test))]
    {
        winbridge_protocol::build_identity()
    }
}
pub fn artifact_descriptor(
    role: winbridge_protocol::ArtifactRole,
) -> winbridge_protocol::ArtifactDescriptor {
    build_identity();
    winbridge_protocol::artifact_descriptor(role)
}

#[cfg(test)]
mod installation_policy_tests {
    use super::*;
    #[test]
    fn explicit_installation_policy_needs_schema4_separate_local_cache_and_pinned_tools() {
        let root = tempfile::tempdir().unwrap();
        for name in ["source", "runtime", "cache"] {
            std::fs::create_dir(root.path().join(name)).unwrap();
        }
        let worker = root.path().join("runtime/worker.json");
        std::fs::write(&worker, b"{}").unwrap();
        let tool = root.path().join("tool.exe");
        std::fs::write(&tool, b"test data; never executed").unwrap();
        let base = serde_json::json!({"schemaVersion":4,"sourceDirectory":root.path().join("source"),
            "runtimeDirectory":root.path().join("runtime"),"workerConfigPath":worker,
            "sourcePackagesDirectory":root.path().join("packages"),
            "build":{"powershellExecutable":tool,"timeoutMs":900000},
            "installation":{"schemaVersion":1,"cargoExecutable":tool,"compilerCacheDirectory":root.path().join("cache")}});
        assert!(
            !config_from_bytes(&serde_json::to_vec(&base).unwrap())
                .unwrap()
                .installation
                .unwrap()
                .notify_desktop_in_tray
        );
        let mut notify = base.clone();
        notify["installation"]["notifyDesktopInTray"] = true.into();
        assert!(
            config_from_bytes(&serde_json::to_vec(&notify).unwrap())
                .unwrap()
                .installation
                .unwrap()
                .notify_desktop_in_tray
        );
        for mode in 0..6 {
            let mut bad = base.clone();
            match mode {
                0 => bad["schemaVersion"] = 3.into(),
                1 => bad["installation"]["schemaVersion"] = 2.into(),
                2 => {
                    bad["installation"]["compilerCacheDirectory"] =
                        serde_json::to_value(root.path().join("source")).unwrap()
                }
                3 => bad["installation"]["cargoExecutable"] = "relative.exe".into(),
                4 => bad["installation"]["force"] = true.into(),
                _ => bad["build"] = serde_json::Value::Null,
            }
            assert!(
                config_from_bytes(&serde_json::to_vec(&bad).unwrap()).is_err(),
                "mode {mode}"
            );
        }
        let mut legacy = base;
        legacy["schemaVersion"] = 3.into();
        legacy.as_object_mut().unwrap().remove("installation");
        assert!(config_from_bytes(&serde_json::to_vec(&legacy).unwrap())
            .unwrap()
            .installation
            .is_none());
        assert!(!root.path().join("runtime/update-state").exists());
    }
}
