//! Test-only metadata boundary for the explicitly isolated Main33 profile.
//! A successful check is NOT production admission or a physical process grant.
use winbridge_protocol::{update::*, ArtifactRole};

pub fn require_isolated_report(
    report: &UpdaterRuntimeSupport,
    assessment: &UpdaterCompatibilityAssessment,
    source: &UpdateSourcePin,
    schema: u32,
) -> Result<(), String> {
    let d = &report.descriptor;
    let birth = report.process.birth.parse::<u64>().ok();
    if schema == 0
        || report.schema_version != 1
        || report.query_contract != 1
        || report.kind != "winbridge_updater_runtime_support"
        || report.updater_journal_schema != schema
        // The isolated workspace build unifies worker/update-validation into
        // the candidate updater too. Never relabel that image as production.
        || report.build_flavor != UpdaterBuildFlavor::Validation
        || d.schema_version != 1
        || d.query_contract != 1
        || d.kind != "winbridge_artifact"
        || d.role != ArtifactRole::Updater
        || d.target_os != "windows"
        || d.target_arch != "x86_64"
        || d.build.source_dirty
        || d.build.build_id.is_empty()
        || d.build.source_commit.as_ref() != Some(&source.source_commit)
        || d.build.source_manifest_sha256.as_ref() != Some(&source.manifest_sha256)
        || report.process.process_id == 0
        || report.process.host_id.trim().is_empty()
        || report.process.host_id.len() > 128
        || !birth.is_some_and(|b| b > 0 && b.to_string() == report.process.birth)
        || [
            report.final_state_backup_contract,
            report.runtime_preparation_contract,
            report.runtime_replacement_contract,
            report.activation_contract,
            report.controller_confirmation_contract,
            report.desktop_update_contract,
        ] != [Some(15), Some(16), Some(17), None, None, None]
    {
        return Err("Isolated support must describe the exact clean C/current partial SDK; no production claim".into());
    }
    // Frozen isolated profiles describe the historical partial executor, not
    // whatever contracts a later installed-management image advertises.
    let mut drivers = UpdaterDriverContracts::implemented_windows();
    drivers.activation = None;
    drivers.controller_confirmation = None;
    drivers.desktop_update = None;
    drivers.build_flavor = UpdaterBuildFlavor::Validation;
    let expected =
        winbridge_core::update::assess_updater_compatibility_with_drivers(report, schema, &drivers);
    if assessment != &expected
        || !expected
            .blockers
            .contains(&UpdaterCompatibilityBlocker::ValidationExecutor {})
        || !expected
            .blockers
            .contains(&UpdaterCompatibilityBlocker::ValidationBuild {})
    {
        return Err("Preserve all frozen production blockers for the validation executor".into());
    }
    Ok(())
}
