use super::*;

#[test]
fn bootstrap_report_binds_exact_image_descriptor_process_and_nonzero_contracts() {
    let valid = current().unwrap();
    require_binding(&valid, &valid.descriptor, &valid.process).unwrap();
    assert_eq!(valid.future_schema_bridge_contract, None);
    for fault in 0..9 {
        let mut bad = valid.clone();
        match fault {
            0 => bad.schema_version = 2,
            1 => bad.query_contract = 2,
            2 => bad.kind = "another_report".into(),
            3 => bad.process.birth.push('1'),
            4 => bad.descriptor.build.build_id.push('1'),
            5 => bad.updater_journal_schema = 0,
            6 => bad.keeper_launch_contract = Some(0),
            7 => bad.same_schema_bootstrap_contract = Some(0),
            _ => bad.future_schema_bridge_contract = Some(0),
        }
        assert!(
            require_binding(&bad, &valid.descriptor, &valid.process).is_err(),
            "fault {fault}"
        );
    }
}

#[test]
fn future_bridge_claim_cannot_bypass_same_schema_or_required_contracts() {
    let mut valid = current().unwrap();
    valid.keeper_launch_contract = Some(KEEPER_LAUNCH_CONTRACT);
    valid.same_schema_bootstrap_contract = Some(1);
    require_same_schema(&valid, valid.updater_journal_schema).unwrap();
    for fault in 0..5 {
        let mut bad = valid.clone();
        match fault {
            0 => {
                bad.updater_journal_schema += 1;
                bad.future_schema_bridge_contract = Some(1);
            }
            1 => bad.keeper_launch_contract = None,
            2 => bad.keeper_launch_contract = Some(999),
            3 => bad.same_schema_bootstrap_contract = None,
            _ => bad.same_schema_bootstrap_contract = Some(2),
        }
        assert!(
            require_same_schema(&bad, valid.updater_journal_schema).is_err(),
            "fault {fault}"
        );
    }
    assert!(require_same_schema(&valid, 0).is_err());
}

#[test]
fn marker_absent_image_is_never_executed_and_wrong_role_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old-updater-no-executable");
    std::fs::write(&path, b"This inert old image has no bootstrap query marker").unwrap();
    let image = artifact::inspect_image(&path).unwrap();
    let descriptor = crate::artifact_descriptor(ArtifactRole::Updater);
    assert!(inspect(&image, &descriptor).unwrap().is_none());
    let mut wrong = descriptor;
    wrong.role = ArtifactRole::Worker;
    assert!(inspect(&image, &wrong)
        .unwrap_err()
        .contains("no process started"));
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"This inert old image has no bootstrap query marker"
    );
}

#[test]
fn support_json_rejects_unknown_duplicate_and_wrongly_typed_fields() {
    let report = current().unwrap();
    let raw = serde_json::to_string(&report).unwrap();
    assert_eq!(
        serde_json::from_str::<UpdaterBootstrapSupport>(&raw).unwrap(),
        report
    );
    for extra in ["\"queryContract\":1,", "\"canApply\":true,"] {
        let bad = raw.replacen('{', &format!("{{{extra}"), 1);
        assert!(serde_json::from_str::<UpdaterBootstrapSupport>(&bad).is_err());
    }
    let mut wrong = serde_json::to_value(report).unwrap();
    wrong["keeperLaunchContract"] = true.into();
    assert!(serde_json::from_value::<UpdaterBootstrapSupport>(wrong).is_err());
}
