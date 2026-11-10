//! Stateless bootstrap query; never opens a journal or constructs OS custody.
use crate::artifact::{self, ImageEvidence};
use serde::Serialize;
use std::path::Path;
use winbridge_protocol::{
    update::{
        SupervisorProcess, UpdaterBootstrapSupport, UpdaterBuildFlavor, KEEPER_LAUNCH_CONTRACT,
        UPDATER_BOOTSTRAP_SUPPORT_MARKER,
    },
    ArtifactDescriptor, ArtifactRole,
};

type Result<T> = std::result::Result<T, String>;

pub fn current() -> Result<UpdaterBootstrapSupport> {
    std::hint::black_box(UPDATER_BOOTSTRAP_SUPPORT_MARKER);
    Ok(UpdaterBootstrapSupport {
        schema_version: 1,
        kind: "winbridge_updater_bootstrap_support".into(),
        query_contract: 1,
        descriptor: crate::artifact_descriptor(ArtifactRole::Updater),
        process: winbridge_platform::infrastructure::stamp(std::process::id())
            .map_err(|e| e.to_string())?,
        build_flavor: if cfg!(feature = "update-validation") {
            UpdaterBuildFlavor::Validation
        } else {
            UpdaterBuildFlavor::Standard
        },
        updater_journal_schema: crate::journal::UPDATE_SCHEMA_VERSION,
        keeper_launch_contract: cfg!(windows).then_some(KEEPER_LAUNCH_CONTRACT),
        same_schema_bootstrap_contract: cfg!(windows).then_some(1),
        // Discovery alone is not future-schema admission or control authority.
        future_schema_bridge_contract: None,
    })
}

fn require_binding(
    support: &UpdaterBootstrapSupport,
    descriptor: &ArtifactDescriptor,
    process: &SupervisorProcess,
) -> Result<()> {
    if support.schema_version != 1
        || support.query_contract != 1
        || support.kind != "winbridge_updater_bootstrap_support"
        || descriptor.role != ArtifactRole::Updater
        || support.descriptor != *descriptor
        || support.process != *process
        || support.updater_journal_schema == 0
        || [
            support.keeper_launch_contract,
            support.same_schema_bootstrap_contract,
            support.future_schema_bridge_contract,
        ]
        .into_iter()
        .flatten()
        .any(|v| v == 0)
    {
        return Err("Bootstrap support image/process/contract binding rejected".into());
    }
    Ok(())
}

/// Same-SDK preparation only. A future bridge claim does not relax this exact
/// schema check. Production policy separately rejects validation executors.
#[cfg(any(windows, test))]
pub(crate) fn require_same_schema(support: &UpdaterBootstrapSupport, schema: u32) -> Result<()> {
    if schema == 0
        || support.updater_journal_schema != schema
        || support.keeper_launch_contract != Some(KEEPER_LAUNCH_CONTRACT)
        || support.same_schema_bootstrap_contract != Some(1)
    {
        return Err("Fresh updater does not support the exact same-schema bootstrap; future-schema bridge unavailable".into());
    }
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapSupportInspection {
    pub schema_version: u16,
    pub kind: &'static str,
    pub image: ImageEvidence,
    pub support: UpdaterBootstrapSupport,
    pub read_only: bool,
    pub cleanup_verified: bool,
    pub journal_bound: bool,
}

/// None means the pinned image lacks this query. Do not execute a new flag on
/// an older executable; callers must refuse rather than guessing compatibility.
pub fn inspect(
    expected: &ImageEvidence,
    descriptor: &ArtifactDescriptor,
) -> Result<Option<BootstrapSupportInspection>> {
    if descriptor.role != ArtifactRole::Updater {
        return Err(
            "Bootstrap discovery requires the pinned updater role; no process started".into(),
        );
    }
    let pin = artifact::pin(Path::new(&expected.path))?;
    if pin.evidence != *expected {
        return Err("Bootstrap query image changed; no process started".into());
    }
    if !crate::worker_rehearsal::supports(&pin, UPDATER_BOOTSTRAP_SUPPORT_MARKER)? {
        return Ok(None);
    }
    let identity = artifact::query_image(Path::new(&expected.path), ArtifactRole::Updater)?;
    if identity.image != *expected || identity.descriptor != *descriptor {
        return Err(
            "Bootstrap discovery descriptor/source changed; no support probe started".into(),
        );
    }
    let (stdout, stderr, process) =
        artifact::run_probe(&pin, &["--bootstrap-support".into()], 10000)?;
    let support: UpdaterBootstrapSupport =
        serde_json::from_slice(&stdout).map_err(|_| "Invalid bootstrap support report/fields")?;
    require_binding(&support, descriptor, &process)?;
    if !stderr.is_empty() || artifact::inspect_image(Path::new(&expected.path))? != *expected {
        return Err("Bootstrap support image changed or probe emitted diagnostics".into());
    }
    Ok(Some(BootstrapSupportInspection {
        schema_version: 1,
        kind: "updater_bootstrap_support_inspection",
        image: pin.evidence,
        support,
        read_only: true,
        cleanup_verified: true,
        journal_bound: false,
    }))
}

#[cfg(test)]
mod tests;

mod reentry;
pub use reentry::{current_reentry, inspect_reentry};
mod pre_sql_cleanup;
pub use pre_sql_cleanup::{current_pre_sql_cleanup, inspect_pre_sql_cleanup};
