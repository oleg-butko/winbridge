//! Separate versioned discovery; the frozen bootstrap V1 query is unchanged.
use super::*;
use winbridge_protocol::update::{
    UpdaterBridgeReentrySupport, UPDATER_BRIDGE_REENTRY_SUPPORT_MARKER,
};

pub fn current_reentry() -> Result<UpdaterBridgeReentrySupport> {
    std::hint::black_box(UPDATER_BRIDGE_REENTRY_SUPPORT_MARKER);
    let old = current()?;
    Ok(UpdaterBridgeReentrySupport {
        schema_version: 1,
        kind: "winbridge_updater_bridge_reentry_support".into(),
        query_contract: 2,
        descriptor: old.descriptor,
        process: old.process,
        build_flavor: old.build_flavor,
        updater_journal_schema: old.updater_journal_schema,
        // Original V2 entry/authorization/SQL/Ready/Handoff are not complete.
        reentry_contract: None,
    })
}
fn require_reentry_binding(
    s: &UpdaterBridgeReentrySupport,
    descriptor: &ArtifactDescriptor,
    process: &SupervisorProcess,
) -> Result<()> {
    if s.schema_version != 1
        || s.query_contract != 2
        || s.kind != "winbridge_updater_bridge_reentry_support"
        || descriptor.role != ArtifactRole::Updater
        || &s.descriptor != descriptor
        || &s.process != process
        || !(25..=i32::MAX as u32).contains(&s.updater_journal_schema)
        || s.reentry_contract.is_some_and(|v| v != 2)
    {
        return Err("Reentry discovery image/process/version binding rejected".into());
    }
    Ok(())
}
/// None means the pinned image has no V2 query marker. A valid report with
/// reentry_contract=None is explicitly unsupported, never permission to launch.
pub fn inspect_reentry(
    expected: &ImageEvidence,
    descriptor: &ArtifactDescriptor,
) -> Result<Option<UpdaterBridgeReentrySupport>> {
    if descriptor.role != ArtifactRole::Updater {
        return Err("Reentry discovery requires an updater image".into());
    }
    let pin = artifact::pin(Path::new(&expected.path))?;
    if pin.evidence != *expected {
        return Err("Reentry query image changed".into());
    }
    if !crate::worker_rehearsal::supports(&pin, UPDATER_BRIDGE_REENTRY_SUPPORT_MARKER)? {
        return Ok(None);
    }
    let identity = artifact::query_image(Path::new(&expected.path), ArtifactRole::Updater)?;
    if identity.image != *expected || identity.descriptor != *descriptor {
        return Err("Reentry discovery descriptor changed".into());
    }
    let (stdout, stderr, process) =
        artifact::run_probe(&pin, &["--bridge-reentry-support".into()], 10000)?;
    let support: UpdaterBridgeReentrySupport =
        serde_json::from_slice(&stdout).map_err(|_| "Invalid reentry support report/fields")?;
    require_reentry_binding(&support, descriptor, &process)?;
    if !stderr.is_empty() || artifact::inspect_image(Path::new(&expected.path))? != *expected {
        return Err("Reentry image changed or probe emitted diagnostics".into());
    }
    Ok(Some(support))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reentry_support_is_separate_and_cannot_advertise_unimplemented_entry_or_change_image_binding(
    ) {
        let s = current_reentry().unwrap();
        assert_eq!(s.reentry_contract, None);
        require_reentry_binding(&s, &s.descriptor, &s.process).unwrap();
        assert!(serde_json::from_value::<UpdaterBootstrapSupport>(
            serde_json::to_value(&s).unwrap()
        )
        .is_err());
        for fault in 0..8 {
            let mut bad = s.clone();
            match fault {
                0 => bad.schema_version = 2,
                1 => bad.query_contract = 1,
                2 => bad.kind = "other".into(),
                3 => bad.process.process_id += 1,
                4 => bad.descriptor.build.build_id.push('1'),
                5 => bad.updater_journal_schema = 0,
                6 => bad.reentry_contract = Some(1),
                _ => bad.reentry_contract = Some(3),
            }
            assert!(
                require_reentry_binding(&bad, &s.descriptor, &s.process).is_err(),
                "fault {fault}"
            );
        }
        let raw = serde_json::to_string(&s).unwrap();
        for extra in ["\"queryContract\":2,", "\"canLaunch\":true,"] {
            assert!(
                serde_json::from_str::<UpdaterBridgeReentrySupport>(&raw.replacen(
                    '{',
                    &format!("{{{extra}"),
                    1
                ))
                .is_err()
            );
        }
    }
    #[test]
    fn reentry_marker_absence_does_not_guess_a_flag_or_execute_an_old_image() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("not-an-executable");
        std::fs::write(&path, b"Inert old image; never execute").unwrap();
        let image = artifact::inspect_image(&path).unwrap();
        let mut d = crate::artifact_descriptor(ArtifactRole::Updater);
        assert!(inspect_reentry(&image, &d).unwrap().is_none());
        d.role = ArtifactRole::Worker;
        assert!(inspect_reentry(&image, &d).is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
