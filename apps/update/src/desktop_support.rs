//! Readonly capability inspection. No journal, controller or desktop control.
use crate::artifact::{self, ImageEvidence};
use serde::Serialize;
use std::path::Path;
use winbridge_protocol::{
    update::{
        DesktopLifecycleSupport, SupervisorProcess, DESKTOP_BACKGROUND_START_MARKER,
        DESKTOP_LIFECYCLE_SUPPORT_MARKER,
    },
    ArtifactDescriptor, ArtifactRole,
};
type Result<T> = std::result::Result<T, String>;

pub fn supports_background_start(path: &Path) -> Result<bool> {
    let pin = artifact::pin(path)?;
    crate::worker_rehearsal::supports(&pin, DESKTOP_BACKGROUND_START_MARKER)
}

fn require_binding(
    support: &DesktopLifecycleSupport,
    descriptor: &ArtifactDescriptor,
    process: &SupervisorProcess,
) -> Result<()> {
    if support.schema_version != 1
        || support.query_contract != 1
        || support.kind != "winbridge_desktop_lifecycle_support"
        || descriptor.role != ArtifactRole::Desktop
        || support.descriptor != *descriptor
        || support.process != *process
        || [support.launch_lease_contract, support.prepare_exit_contract]
            .into_iter()
            .flatten()
            .any(|version| version == 0)
    {
        return Err("Desktop support image/process/contract binding rejected".into());
    }
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopSupportInspection {
    pub schema_version: u16,
    pub kind: &'static str,
    pub image: ImageEvidence,
    pub support: DesktopLifecycleSupport,
    /// Separate original owned query stamp, never a running GUI registration.
    pub probe_process: SupervisorProcess,
    pub read_only: bool,
    pub cleanup_verified: bool,
    pub journal_bound: bool,
}

/// Public readonly diagnostic entry. Scan the new marker before executing even
/// the descriptor query; absence is an observation, not an invitation to probe.
pub fn inspect_path(path: &Path) -> Result<Option<DesktopSupportInspection>> {
    let pin = artifact::pin(path)?;
    if !crate::worker_rehearsal::supports(&pin, DESKTOP_LIFECYCLE_SUPPORT_MARKER)? {
        return Ok(None);
    }
    let identity = artifact::query_image(path, ArtifactRole::Desktop)?;
    if identity.image != pin.evidence {
        return Err("Desktop image changed during descriptor discovery".into());
    }
    inspect(&pin.evidence, &identity.descriptor)
}

/// None means no query marker: never try an unknown flag on an older desktop.
/// Evidence comes from the caller's verified image, not from saved process JSON.
/// The returned process stamp is only for the original owned stateless probe;
/// it is not the running interactive desktop and cannot authorize its exit.
pub fn inspect(
    expected: &ImageEvidence,
    descriptor: &ArtifactDescriptor,
) -> Result<Option<DesktopSupportInspection>> {
    if descriptor.role != ArtifactRole::Desktop {
        return Err("Desktop support requires the pinned desktop role; no process started".into());
    }
    let pin = artifact::pin(Path::new(&expected.path))?;
    if pin.evidence != *expected {
        return Err("Desktop query image changed; no process started".into());
    }
    if !crate::worker_rehearsal::supports(&pin, DESKTOP_LIFECYCLE_SUPPORT_MARKER)? {
        return Ok(None);
    }
    let identity = artifact::query_image(Path::new(&expected.path), ArtifactRole::Desktop)?;
    if identity.image != *expected || identity.descriptor != *descriptor {
        return Err("Desktop descriptor/source changed; no support probe started".into());
    }
    let (stdout, stderr, process) =
        artifact::run_probe(&pin, &["--desktop-support".into()], 10000)?;
    let support: DesktopLifecycleSupport =
        serde_json::from_slice(&stdout).map_err(|_| "Invalid desktop support report/fields")?;
    require_binding(&support, descriptor, &process)?;
    if !stderr.is_empty() || artifact::inspect_image(Path::new(&expected.path))? != *expected {
        return Err("Desktop support image changed or probe emitted diagnostics".into());
    }
    Ok(Some(DesktopSupportInspection {
        schema_version: 1,
        kind: "desktop_lifecycle_support_inspection",
        image: pin.evidence,
        support,
        probe_process: process,
        read_only: true,
        cleanup_verified: true,
        journal_bound: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> DesktopLifecycleSupport {
        DesktopLifecycleSupport {
            schema_version: 1,
            kind: "winbridge_desktop_lifecycle_support".into(),
            query_contract: 1,
            descriptor: crate::artifact_descriptor(ArtifactRole::Desktop),
            process: winbridge_platform::infrastructure::stamp(std::process::id()).unwrap(),
            launch_lease_contract: Some(1),
            prepare_exit_contract: None,
        }
    }

    #[test]
    fn discovery_binds_exact_descriptor_and_original_probe_without_exit_authority() {
        let valid = report();
        require_binding(&valid, &valid.descriptor, &valid.process).unwrap();
        assert_eq!(valid.prepare_exit_contract, None);
        for fault in 0..9 {
            let mut bad = valid.clone();
            match fault {
                0 => bad.schema_version = 2,
                1 => bad.query_contract = 2,
                2 => bad.kind = "foreign".into(),
                3 => bad.process.birth.push('1'),
                4 => bad.process.process_id += 1,
                5 => bad.descriptor.build.build_id.push('1'),
                6 => bad.descriptor.role = ArtifactRole::Worker,
                7 => bad.launch_lease_contract = Some(0),
                _ => bad.prepare_exit_contract = Some(0),
            }
            assert!(
                require_binding(&bad, &valid.descriptor, &valid.process).is_err(),
                "fault {fault}"
            );
        }
    }

    #[test]
    fn old_desktop_is_not_executed_and_wrong_or_changed_image_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("inert-old-desktop");
        let bytes = b"Old image without any query or executable code";
        std::fs::write(&path, bytes).unwrap();
        let image = artifact::inspect_image(&path).unwrap();
        let descriptor = report().descriptor;
        assert!(inspect(&image, &descriptor).unwrap().is_none());
        let mut wrong = descriptor.clone();
        wrong.role = ArtifactRole::Worker;
        assert!(inspect(&image, &wrong)
            .unwrap_err()
            .contains("no process started"));
        std::fs::write(&path, b"replaced image").unwrap();
        assert!(inspect(&image, &descriptor)
            .unwrap_err()
            .contains("no process started"));
    }

    #[test]
    fn query_json_refuses_duplicate_unknown_and_wrong_types() {
        let valid = report();
        let raw = serde_json::to_string(&valid).unwrap();
        assert_eq!(
            serde_json::from_str::<DesktopLifecycleSupport>(&raw).unwrap(),
            valid
        );
        for extra in ["\"queryContract\":1,", "\"canCloseDesktop\":true,"] {
            let bad = raw.replacen('{', &format!("{{{extra}"), 1);
            assert!(serde_json::from_str::<DesktopLifecycleSupport>(&bad).is_err());
        }
        for field in [
            "queryContract",
            "launchLeaseContract",
            "prepareExitContract",
        ] {
            for value in [
                serde_json::json!(true),
                serde_json::json!(1.0),
                serde_json::json!("1"),
            ] {
                let mut bad = serde_json::to_value(&valid).unwrap();
                bad[field] = value;
                assert!(serde_json::from_value::<DesktopLifecycleSupport>(bad).is_err());
            }
        }
    }
}
