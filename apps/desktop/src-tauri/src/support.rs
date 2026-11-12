//! Stateless query; does not read configuration/state or register a lifetime lease.
use winbridge_protocol::{
    update::{DesktopLifecycleSupport, DESKTOP_LIFECYCLE_SUPPORT_MARKER},
    ArtifactRole,
};

pub fn current() -> Result<DesktopLifecycleSupport, String> {
    std::hint::black_box(DESKTOP_LIFECYCLE_SUPPORT_MARKER);
    Ok(DesktopLifecycleSupport {
        schema_version: 1,
        kind: "winbridge_desktop_lifecycle_support".into(),
        query_contract: 1,
        descriptor: winbridge_build_identity::artifact_descriptor(ArtifactRole::Desktop),
        process: winbridge_platform::infrastructure::stamp(std::process::id())
            .map_err(|error| error.to_string())?,
        launch_lease_contract: cfg!(windows).then_some(1),
        // Normal frontend quit is not an authenticated external control contract.
        prepare_exit_contract: None,
    })
}
