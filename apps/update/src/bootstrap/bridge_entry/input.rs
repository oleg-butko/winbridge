use super::*;
use crate::artifact::{self, Pinned};
use std::io::{Read, Seek, SeekFrom};

const LIMIT: u64 = 64 * 1024;

fn read(path: &Path) -> Result<(Pinned, Vec<u8>)> {
    let mut pin = artifact::pin_limited(path, LIMIT)?;
    winbridge_platform::require_single_link_handle(&pin.file).map_err(|e| e.to_string())?;
    pin.file
        .seek(SeekFrom::Start(0))
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    (&mut pin.file)
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    need(
        bytes.len() as u64 == pin.evidence.bytes && crate::sha256(&bytes) == pin.evidence.sha256,
        "Internal bridge input changed during pinned read",
    )?;
    Ok((pin, bytes))
}

/// Read pins only; never a creator/worker, SQL, launch or callback permission.
pub(in crate::bootstrap) struct Input {
    pub(super) config: crate::UpdateConfig,
    pub(super) envelope: UpdaterBridgeBootstrap,
    config_pin: Pinned,
    input_pin: Pinned,
}
impl Input {
    pub(in crate::bootstrap) fn load(
        config_path: &Path,
        session: &str,
        launch: &str,
        token: &str,
    ) -> Result<Self> {
        arguments(session, launch, token)?;
        let (config_pin, _) = read(config_path)?;
        let config = crate::load_config(Path::new(&config_pin.evidence.path))?;
        let runtime = super::super::files::local(&config.runtime_directory)?;
        need(
            Path::new(&config_pin.evidence.path) == runtime.join("winbridge-update.local.json"),
            "Internal bridge requires the fixed intrinsic updater config",
        )?;
        let (input_pin, bytes) = read(
            &runtime
                .join("update-bridge")
                .join(session)
                .join("supervisor/bootstrap.json"),
        )?;
        let envelope: UpdaterBridgeBootstrap = serde_json::from_slice(&bytes)
            .map_err(|_| "Invalid original bridge bootstrap/fields")?;
        super::super::bridge::validate_bridge_bootstrap(&envelope)?;
        let value = Self {
            config,
            envelope,
            config_pin,
            input_pin,
        };
        need(
            value.envelope.session_id == session
                && value.envelope.launch_id == launch
                && value.envelope.token_sha256 == crate::sha256(token.as_bytes())
                && value.envelope.updater_journal_schema == crate::journal::UPDATE_SCHEMA_VERSION
                && value.envelope.request.expected.scope_sha256
                    == crate::installation_scope(&value.config)?
                && value.envelope.updater_config.sha256 == value.config_pin.evidence.sha256
                && value.envelope.updater_config.bytes == value.config_pin.evidence.bytes
                && value.envelope.updater_config.file_identity
                    == value.config_pin.evidence.file_identity,
            "Internal bridge input differs from original CLI/config/scope/SDK/token",
        )?;
        value.require_unchanged()?;
        Ok(value)
    }
    pub(in crate::bootstrap) fn require_unchanged(&self) -> Result<()> {
        for pin in [&self.config_pin, &self.input_pin] {
            winbridge_platform::require_single_link_handle(&pin.file).map_err(|e| e.to_string())?;
            need(
                artifact::pin_limited(Path::new(&pin.evidence.path), LIMIT)?.evidence
                    == pin.evidence,
                "Original bridge entry input/config changed",
            )?;
        }
        Ok(())
    }
    pub(in crate::bootstrap) fn envelope(&self) -> &UpdaterBridgeBootstrap {
        &self.envelope
    }
    pub(in crate::bootstrap) fn input_sha256(&self) -> &str {
        &self.input_pin.evidence.sha256
    }
}
