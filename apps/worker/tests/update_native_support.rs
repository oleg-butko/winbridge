//! Metadata-only isolated-profile checks; no Windows execution/custody claim.
#[path = "support/native_support.rs"]
mod native_support;
use winbridge_protocol::{update::*, ArtifactRole};

fn fixture() -> (
    UpdaterRuntimeSupport,
    UpdaterCompatibilityAssessment,
    UpdateSourcePin,
) {
    let source = UpdateSourcePin {
        archive_name: "fixture.zip".into(),
        archive_sha256: "a".repeat(64),
        manifest_sha256: "b".repeat(64),
        source_commit: "c".repeat(40),
    };
    let mut descriptor = winbridge_build_identity::artifact_descriptor(ArtifactRole::Updater);
    descriptor.target_os = "windows".into();
    descriptor.target_arch = "x86_64".into();
    descriptor.build.source_dirty = false;
    descriptor.build.source_commit = Some(source.source_commit.clone());
    descriptor.build.source_manifest_sha256 = Some(source.manifest_sha256.clone());
    let report = UpdaterRuntimeSupport {
        schema_version: 1,
        kind: "winbridge_updater_runtime_support".into(),
        query_contract: 1,
        descriptor,
        process: SupervisorProcess {
            process_id: 1,
            birth: "1".into(),
            host_id: "d".repeat(64),
            session_id: 1,
        },
        updater_journal_schema: 25,
        build_flavor: UpdaterBuildFlavor::Validation,
        final_state_backup_contract: Some(15),
        runtime_preparation_contract: Some(16),
        runtime_replacement_contract: Some(17),
        activation_contract: None,
        controller_confirmation_contract: None,
        desktop_update_contract: None,
    };
    // Frozen isolated profiles describe the historical partial executor, not
    // whatever contracts a later installed-management image advertises.
    let mut drivers = UpdaterDriverContracts::implemented_windows();
    drivers.activation = None;
    drivers.controller_confirmation = None;
    drivers.desktop_update = None;
    drivers.build_flavor = UpdaterBuildFlavor::Validation;
    let assessment =
        winbridge_core::update::assess_updater_compatibility_with_drivers(&report, 25, &drivers);
    (report, assessment, source)
}
#[test]
fn isolated_report_keeps_all_production_blockers_without_a_permit() {
    let (report, assessment, source) = fixture();
    native_support::require_isolated_report(&report, &assessment, &source, 25).unwrap();
    assert_eq!(assessment.blockers.len(), 8);
    assert!(assessment
        .blockers
        .contains(&UpdaterCompatibilityBlocker::ValidationBuild {}));
    for contract in [
        UpdaterExecutionContract::Activation,
        UpdaterExecutionContract::ControllerConfirmation,
        UpdaterExecutionContract::DesktopUpdate,
    ] {
        assert!(assessment
            .blockers
            .contains(&UpdaterCompatibilityBlocker::MissingContract { contract }));
        assert!(assessment
            .blockers
            .contains(&UpdaterCompatibilityBlocker::DriverNotImplemented { contract }));
    }
}
#[test]
fn isolated_report_rejects_wrong_source_schema_flavor_and_fabricated_readiness() {
    for fault in 0..14 {
        let (mut report, mut assessment, mut source) = fixture();
        match fault {
            0 => report.descriptor.build.source_dirty = true,
            1 => source.source_commit = "e".repeat(40),
            2 => source.manifest_sha256 = "f".repeat(64),
            3 => report.updater_journal_schema = 24,
            4 => report.build_flavor = UpdaterBuildFlavor::Standard,
            5 => report.descriptor.target_os = "linux".into(),
            6 => report.process.birth = "01".into(),
            7 => report.activation_contract = Some(21),
            8 => report.final_state_backup_contract = None,
            9 => assessment.blockers.clear(),
            10 => {
                assessment.blockers.remove(0);
            }
            11 => assessment.expected_updater_journal_schema = 24,
            12 => report.descriptor.kind = "wrong-kind".into(),
            13 => report.descriptor.build.build_id.clear(),
            _ => unreachable!(),
        }
        assert!(
            native_support::require_isolated_report(&report, &assessment, &source, 25).is_err(),
            "fault {fault}"
        );
    }
}
