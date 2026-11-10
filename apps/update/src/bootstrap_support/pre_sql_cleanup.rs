//! Separate versioned discovery; the frozen bootstrap V1 query is unchanged.
use super::*;
use winbridge_protocol::update::{
    UpdaterBridgePreSqlCleanupSupport, UPDATER_BRIDGE_PRE_SQL_CLEANUP_SUPPORT_MARKER,
};

pub fn current_pre_sql_cleanup() -> Result<UpdaterBridgePreSqlCleanupSupport> {
    std::hint::black_box(UPDATER_BRIDGE_PRE_SQL_CLEANUP_SUPPORT_MARKER);
    let old = current()?;
    Ok(UpdaterBridgePreSqlCleanupSupport {
        schema_version: 1,
        kind: "winbridge_updater_pre_sql_cleanup_support".into(),
        query_contract: 3,
        descriptor: old.descriptor,
        process: old.process,
        build_flavor: old.build_flavor,
        updater_journal_schema: old.updater_journal_schema,
        // Normal discovery stays unsupported until the full workflow is verified.
        pre_sql_cleanup_contract: None,
    })
}
fn require_pre_sql_binding(
    s: &UpdaterBridgePreSqlCleanupSupport,
    descriptor: &ArtifactDescriptor,
    process: &SupervisorProcess,
) -> Result<()> {
    if s.schema_version != 1
        || s.query_contract != 3
        || s.kind != "winbridge_updater_pre_sql_cleanup_support"
        || descriptor.role != ArtifactRole::Updater
        || &s.descriptor != descriptor
        || &s.process != process
        || !(1..=i32::MAX as u32).contains(&s.updater_journal_schema)
        || s.pre_sql_cleanup_contract.is_some_and(|v| {
            v != 2
                || s.build_flavor != UpdaterBuildFlavor::Validation
                || s.updater_journal_schema < 26
        })
    {
        return Err("Pre-SQL discovery image/process/version binding rejected".into());
    }
    Ok(())
}
/// None means the pinned image has no pre-SQL query marker. A valid report with
/// pre_sql_cleanup_contract=None is explicitly unsupported, never permission to launch.
pub fn inspect_pre_sql_cleanup(
    expected: &ImageEvidence,
    descriptor: &ArtifactDescriptor,
) -> Result<Option<UpdaterBridgePreSqlCleanupSupport>> {
    if descriptor.role != ArtifactRole::Updater {
        return Err("Pre-SQL discovery requires an updater image".into());
    }
    let pin = artifact::pin(Path::new(&expected.path))?;
    if pin.evidence != *expected {
        return Err("Pre-SQL query image changed".into());
    }
    if !crate::worker_rehearsal::supports(&pin, UPDATER_BRIDGE_PRE_SQL_CLEANUP_SUPPORT_MARKER)? {
        return Ok(None);
    }
    let identity = artifact::query_image(Path::new(&expected.path), ArtifactRole::Updater)?;
    if identity.image != *expected || identity.descriptor != *descriptor {
        return Err("Pre-SQL discovery descriptor changed".into());
    }
    let (stdout, stderr, process) =
        artifact::run_probe(&pin, &["--pre-sql-cleanup-support".into()], 10000)?;
    let support: UpdaterBridgePreSqlCleanupSupport =
        serde_json::from_slice(&stdout).map_err(|_| "Invalid pre-SQL support report/fields")?;
    require_pre_sql_binding(&support, descriptor, &process)?;
    if !stderr.is_empty() || artifact::inspect_image(Path::new(&expected.path))? != *expected {
        return Err("Pre-SQL image changed or probe emitted diagnostics".into());
    }
    Ok(Some(support))
}

#[cfg(test)]
mod tests {
    use super::*;
    use winbridge_protocol::update::{
        UpdaterBridgeReentrySupport, UPDATER_BRIDGE_REENTRY_SUPPORT_MARKER,
    };
    #[test]
    fn pre_sql_support_does_not_infer_from_reentry_or_enable_production() {
        let s = current_pre_sql_cleanup().unwrap();
        assert_eq!(s.pre_sql_cleanup_contract, None);
        require_pre_sql_binding(&s, &s.descriptor, &s.process).unwrap();
        assert!(serde_json::from_value::<UpdaterBridgeReentrySupport>(
            serde_json::to_value(&s).unwrap()
        )
        .is_err());
        // A new discovery client on an older SDK may truthfully report None.
        // Schema is a capability constraint, not permission inferred from query presence.
        for schema in [20, 25] {
            let mut old = s.clone();
            old.updater_journal_schema = schema;
            require_pre_sql_binding(&old, &s.descriptor, &s.process).unwrap();
        }
        for fault in 0..11 {
            let mut bad = s.clone();
            match fault {
                0 => bad.query_contract = 2,
                1 => bad.schema_version = 2,
                2 => bad.kind = "other".into(),
                3 => bad.process.birth = "999".into(),
                4 => bad.descriptor.build.build_id.push('1'),
                5 => bad.updater_journal_schema = 0,
                6 => bad.pre_sql_cleanup_contract = Some(1),
                7 => bad.pre_sql_cleanup_contract = Some(3),
                8 => {
                    bad.build_flavor = UpdaterBuildFlavor::Standard;
                    bad.pre_sql_cleanup_contract = Some(2)
                }
                9 => bad.process.process_id += 1,
                _ => {
                    bad.build_flavor = UpdaterBuildFlavor::Validation;
                    bad.pre_sql_cleanup_contract = Some(2);
                    bad.updater_journal_schema = 25
                }
            }
            assert!(
                require_pre_sql_binding(&bad, &s.descriptor, &s.process).is_err(),
                "fault {fault}"
            );
        }
        let mut fixture = s.clone();
        // Synthetic future-helper report; actual SDK25 current() remains None/schema25.
        fixture.updater_journal_schema = 26;
        fixture.build_flavor = UpdaterBuildFlavor::Validation;
        fixture.pre_sql_cleanup_contract = Some(2);
        require_pre_sql_binding(&fixture, &s.descriptor, &s.process).unwrap();
        let raw = serde_json::to_string(&s).unwrap();
        for extra in ["\"queryContract\":3,", "\"canLaunch\":true,"] {
            assert!(
                serde_json::from_str::<UpdaterBridgePreSqlCleanupSupport>(&raw.replacen(
                    '{',
                    &format!("{{{extra}"),
                    1
                ))
                .is_err()
            );
        }
    }
    #[test]
    fn pre_sql_marker_absence_does_not_execute_an_old_reentry_image() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("inert-old-image");
        let bytes = UPDATER_BRIDGE_REENTRY_SUPPORT_MARKER;
        std::fs::write(&path, bytes).unwrap();
        let image = artifact::inspect_image(&path).unwrap();
        let mut d = crate::artifact_descriptor(ArtifactRole::Updater);
        assert!(inspect_pre_sql_cleanup(&image, &d).unwrap().is_none());
        d.role = ArtifactRole::Worker;
        assert!(inspect_pre_sql_cleanup(&image, &d).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
