use super::*;
use crate::artifact::{self, Pinned};

const LIMIT: u64 = 64 * 1024;

fn read(path: &Path) -> Result<(Pinned, Vec<u8>)> {
    let mut pin = artifact::pin_limited(path, LIMIT)?;
    let bytes = pin.read_verified_bytes(LIMIT)?;
    Ok((pin, bytes))
}

/// Read pins only; never a creator/worker, SQL, launch or callback permission.
pub(in crate::bootstrap) struct Input<E = UpdaterBridgeBootstrap> {
    pub(super) config: crate::UpdateConfig,
    pub(super) envelope: E,
    config_pin: Pinned,
    input_pin: Pinned,
}
/// The wire version selects a distinct native constructor. Nested V1 metadata
/// from a V2 wrapper must never be passed to the initial-child factory.
pub(in crate::bootstrap) enum Entry {
    Initial(Box<Input>),
    Reentry(Box<Input<UpdaterBridgeReentryBootstrap>>),
}
fn require_common(
    config: &crate::UpdateConfig,
    pin: &Pinned,
    envelope: &UpdaterBridgeBootstrap,
    session: &str,
    launch: &str,
    token: &str,
) -> Result<()> {
    need(
        envelope.session_id == session
            && envelope.launch_id == launch
            && envelope.token_sha256 == crate::sha256(token.as_bytes())
            && envelope.updater_journal_schema == crate::journal::UPDATE_SCHEMA_VERSION
            && envelope.request.expected.scope_sha256 == crate::installation_scope(config)?
            && envelope.updater_config.sha256 == pin.evidence.sha256
            && envelope.updater_config.bytes == pin.evidence.bytes
            && envelope.updater_config.file_identity == pin.evidence.file_identity,
        "Internal bridge input differs from original CLI/config/scope/SDK/token",
    )
}
impl Entry {
    pub(in crate::bootstrap) fn load(
        config_path: &Path,
        session: &str,
        launch: &str,
        token: &str,
    ) -> Result<Self> {
        arguments(session, launch, token)?;
        let (config_pin, config_bytes) = read(config_path)?;
        let config = crate::config_from_bytes(&config_bytes)?;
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
        // This header is only a routing hint. Parse the SAME original bytes
        // again as the complete strict DTO, so duplicate/unknown/mixed fields
        // cannot be hidden by serde_json::Value's map representation.
        let header: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|_| "Invalid original bridge bootstrap/fields")?;
        let header = header
            .as_object()
            .ok_or("Invalid original bridge bootstrap object")?;
        if header.contains_key("reentryVersion") {
            let envelope: UpdaterBridgeReentryBootstrap = serde_json::from_slice(&bytes)
                .map_err(|_| "Invalid original V2 reentry bootstrap/fields")?;
            super::super::bridge::validate_bridge_reentry_bootstrap(&envelope)?;
            let input = Input {
                config,
                envelope,
                config_pin,
                input_pin,
            };
            require_common(
                &input.config,
                &input.config_pin,
                &input.envelope.original,
                session,
                launch,
                token,
            )?;
            input.require_unchanged()?;
            Ok(Self::Reentry(Box::new(input)))
        } else {
            let envelope: UpdaterBridgeBootstrap = serde_json::from_slice(&bytes)
                .map_err(|_| "Invalid original bridge bootstrap/fields")?;
            super::super::bridge::validate_bridge_bootstrap(&envelope)?;
            let input = Input {
                config,
                envelope,
                config_pin,
                input_pin,
            };
            require_common(
                &input.config,
                &input.config_pin,
                &input.envelope,
                session,
                launch,
                token,
            )?;
            input.require_unchanged()?;
            Ok(Self::Initial(Box::new(input)))
        }
    }
}
#[cfg(test)]
impl Input {
    pub(in crate::bootstrap) fn load(
        config_path: &Path,
        session: &str,
        launch: &str,
        token: &str,
    ) -> Result<Self> {
        match Entry::load(config_path, session, launch, token)? {
            Entry::Initial(input) => Ok(*input),
            Entry::Reentry(_) => {
                Err("V2 wrapper requires its distinct original reentry constructor".into())
            }
        }
    }
}
impl<E> Input<E> {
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
    pub(in crate::bootstrap) fn envelope(&self) -> &E {
        &self.envelope
    }
    pub(in crate::bootstrap) fn input_sha256(&self) -> &str {
        &self.input_pin.evidence.sha256
    }
}
