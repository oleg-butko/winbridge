//! Pure parsing/policy; no original session, SQL, Windows processes or grants.
#[path = "../src/bootstrap_validation/original_session/input.rs"]
mod input;
use input::Input;
use serde_json::{json, Value};

fn valid() -> Value {
    let request = json!({"contractVersion":1,"idempotencyKey":"first","source":{
        "archiveName":"winbridge-fixture.zip","archiveSha256":"a".repeat(64),
        "manifestSha256":"b".repeat(64),"sourceCommit":"c".repeat(40)},"expected":{
        "installationId":"fixture","scopeSha256":"d".repeat(64),"workerBuildId":"fixture",
        "workerConfigSha256":"e".repeat(64),"baselineManifestSha256":"f".repeat(64)}});
    let mut second = request.clone();
    second["idempotencyKey"] = json!("second");
    json!({"schemaVersion":1,"kind":"winbridge_original_session_validation",
        "projectId":"fixture","image":"managed/winbridge-bridge-fixture.exe",
        "worker":{"processId":42,"birth":"123","hostId":"fixture","sessionId":1},
        "generation":"fixture","firstRequest":request,"reentryRequest":second})
}

#[test]
fn fixture_refuses_changed_scope_source_and_reused_or_invalid_keys() {
    serde_json::from_value::<Input>(valid())
        .unwrap()
        .validate()
        .unwrap();
    for fault in 0..10 {
        let mut raw = valid();
        match fault {
            0 => raw["schemaVersion"] = json!(2),
            1 => raw["kind"] = json!("foreign"),
            2 => raw["projectId"] = json!(""),
            3 => raw["generation"] = json!(""),
            4 => raw["reentryRequest"]["idempotencyKey"] = json!("first"),
            5 => raw["reentryRequest"]["source"]["sourceCommit"] = json!("a".repeat(40)),
            6 => raw["reentryRequest"]["expected"]["workerBuildId"] = json!("changed"),
            7 => raw["firstRequest"]["idempotencyKey"] = json!(""),
            8 => raw["reentryRequest"]["contractVersion"] = json!(2),
            _ => raw["reentryRequest"]["source"]["archiveName"] = json!("../escaped.zip"),
        }
        assert!(
            serde_json::from_value::<Input>(raw)
                .unwrap()
                .validate()
                .is_err(),
            "fault {fault}"
        );
    }
}

#[test]
fn fixture_refuses_traversal_absolute_and_empty_images() {
    for image in ["", "../outside.exe", "a/../../outside.exe", "/outside.exe"] {
        let mut raw = valid();
        raw["image"] = json!(image);
        assert!(
            serde_json::from_value::<Input>(raw)
                .unwrap()
                .validate()
                .is_err(),
            "{image}"
        );
    }
}

#[test]
fn fixture_refuses_unknown_duplicate_and_mixed_contract_fields() {
    let raw = valid().to_string();
    for extra in [
        "\"schemaVersion\":1,",
        "\"grant\":true,",
        "\"secondTarget\":{},",
    ] {
        assert!(
            serde_json::from_str::<Input>(&raw.replacen('{', &format!("{{{extra}"), 1)).is_err()
        );
    }
    let decoded: Input = serde_json::from_str(&raw).unwrap();
    assert_eq!(decoded.worker.process_id, 42);
}

#[test]
fn fixture_refuses_partial_input_instead_of_defaulting_authority() {
    let template = valid();
    for key in template.as_object().unwrap().keys() {
        let mut partial = template.clone();
        partial.as_object_mut().unwrap().remove(key);
        assert!(
            serde_json::from_value::<Input>(partial).is_err(),
            "missing {key}"
        );
    }
}

#[test]
fn fixture_refuses_each_changed_reentry_binding() {
    for section in ["source", "expected"] {
        let template = valid();
        for key in template["reentryRequest"][section]
            .as_object()
            .unwrap()
            .keys()
        {
            let mut changed = template.clone();
            let old = changed["reentryRequest"][section][key].as_str().unwrap();
            changed["reentryRequest"][section][key] = json!(if key == "archiveName" {
                "other.zip".to_owned()
            } else {
                "1".repeat(old.len())
            });
            assert!(
                serde_json::from_value::<Input>(changed)
                    .unwrap()
                    .validate()
                    .is_err(),
                "changed {section}.{key}"
            );
        }
    }
}

#[test]
fn fixture_refuses_duplicate_and_unknown_nested_request_fields() {
    let raw = valid().to_string();
    for key in ["firstRequest", "reentryRequest"] {
        let prefix = format!("\"{key}\":{{");
        for extra in ["\"contractVersion\":1,", "\"grant\":true,"] {
            let changed = raw.replacen(&prefix, &format!("{prefix}{extra}"), 1);
            assert_ne!(changed, raw);
            assert!(
                serde_json::from_str::<Input>(&changed).is_err(),
                "{key}: {extra}"
            );
        }
    }
}

#[test]
fn fixture_requires_every_nested_request_pin() {
    for request in ["firstRequest", "reentryRequest"] {
        for section in ["source", "expected"] {
            let template = valid();
            for key in template[request][section].as_object().unwrap().keys() {
                let mut partial = template.clone();
                partial[request][section]
                    .as_object_mut()
                    .unwrap()
                    .remove(key);
                assert!(
                    serde_json::from_value::<Input>(partial).is_err(),
                    "missing {request}.{section}.{key}"
                );
            }
        }
    }
}

#[test]
fn explicit_first_modes_are_strict_and_legacy_input_keeps_no_sql_semantics() {
    use input::FirstMode;
    let legacy: Input = serde_json::from_value(valid()).unwrap();
    assert_eq!(legacy.first_mode, FirstMode::NoSqlAttempt);
    for (name, mode) in [
        ("no_sql_attempt", FirstMode::NoSqlAttempt),
        ("admitted_before_source", FirstMode::AdmittedBeforeSource),
    ] {
        let mut raw = valid();
        raw["firstMode"] = json!(name);
        let decoded: Input = serde_json::from_value(raw).unwrap();
        decoded.validate().unwrap();
        assert_eq!(decoded.first_mode, mode);
    }
    for mode in [
        json!(null),
        json!(true),
        json!(1),
        json!("admitted"),
        json!({"grant":true}),
    ] {
        let mut raw = valid();
        raw["firstMode"] = mode;
        assert!(serde_json::from_value::<Input>(raw).is_err());
    }
    let raw = valid().to_string();
    assert!(serde_json::from_str::<Input>(&raw.replacen(
        '{',
        "{\"firstMode\":\"no_sql_attempt\",\"firstMode\":\"admitted_before_source\",",
        1
    ))
    .is_err());
}

#[test]
fn pre_sql_reentry_requires_an_explicit_typed_selector() {
    use input::{FirstMode, ReentryMode};
    let legacy: Input = serde_json::from_value(valid()).unwrap();
    assert_eq!(legacy.reentry_mode, ReentryMode::OpeningConflict);
    let mut raw = valid();
    raw["firstMode"] = json!("admitted_before_source");
    raw["reentryMode"] = json!("pre_sql_abort");
    let selected: Input = serde_json::from_value(raw.clone()).unwrap();
    selected.validate().unwrap();
    assert_eq!(selected.reentry_mode, ReentryMode::PreSqlAbort);
    assert_eq!(selected.first_mode, FirstMode::AdmittedBeforeSource);
    for invalid in [
        json!(null),
        json!(true),
        json!("no_sql_attempt"),
        json!({"sqlAttempted":false}),
    ] {
        raw["reentryMode"] = invalid;
        assert!(serde_json::from_value::<Input>(raw.clone()).is_err());
    }
    assert!(serde_json::from_str::<Input>(&valid().to_string().replacen(
        '{',
        "{\"reentryMode\":\"opening_conflict\",\"reentryMode\":\"pre_sql_abort\",",
        1
    ))
    .is_err());
}

#[test]
fn first_closing_cannot_substitute_the_other_mode_or_original_owner() {
    use input::FirstMode;
    use winbridge_protocol::update::KeeperBridgeClosingSubject as Subject;
    let no_sql = Subject::NoSqlAttempt {
        worker_confirmation_sha256: "a".repeat(64),
    };
    let mut admitted = Subject::BeforeSourceAborted {
        update_id: "fixture".into(),
        owner_id: "new".into(),
        owner_epoch: 7,
        updater_journal_schema: 26,
        abort_record_sha256: "b".repeat(64),
        root_record_sha256: "c".repeat(64),
        worker_confirmation_sha256: "d".repeat(64),
    };
    assert!(FirstMode::NoSqlAttempt.matches_first_subject(&no_sql, "old"));
    assert!(!FirstMode::AdmittedBeforeSource.matches_first_subject(&no_sql, "old"));
    assert!(FirstMode::AdmittedBeforeSource.matches_first_subject(&admitted, "old"));
    assert!(!FirstMode::NoSqlAttempt.matches_first_subject(&admitted, "old"));
    assert!(!FirstMode::AdmittedBeforeSource.matches_first_subject(&admitted, "new"));
    if let Subject::BeforeSourceAborted { owner_epoch, .. } = &mut admitted {
        *owner_epoch = 6;
    }
    assert!(!FirstMode::AdmittedBeforeSource.matches_first_subject(&admitted, "old"));
    if let Subject::BeforeSourceAborted {
        owner_epoch,
        updater_journal_schema,
        ..
    } = &mut admitted
    {
        *owner_epoch = 7;
        *updater_journal_schema = 25;
    }
    assert!(!FirstMode::AdmittedBeforeSource.matches_first_subject(&admitted, "old"));
}

#[test]
fn reentry_owner_lineages_cannot_be_downgraded_or_substituted_by_migration_only() {
    use input::FirstMode;
    use winbridge_protocol::update::KeeperBridgeOpeningReceiptV2;
    let template = json!({"installationId":"fixture","scopeSha256":"a".repeat(64),
        "before":{"ownerId":"old","ownerEpoch":5,"journalSchema":25},
        "current":{"ownerId":"new","ownerEpoch":7,"journalSchema":26},"phase":"claimed",
        "beforeHistorySha256":"b".repeat(64),"currentHistorySha256":"c".repeat(64)});
    let first: KeeperBridgeOpeningReceiptV2 = serde_json::from_value(template.clone()).unwrap();
    assert!(FirstMode::NoSqlAttempt.matches_opening(&first));
    assert!(!FirstMode::AdmittedBeforeSource.matches_opening(&first));
    let mut second = template.clone();
    second["before"]["ownerEpoch"] = json!(7);
    second["before"]["journalSchema"] = json!(26);
    second["current"]["ownerEpoch"] = json!(8);
    let parsed: KeeperBridgeOpeningReceiptV2 = serde_json::from_value(second.clone()).unwrap();
    assert!(FirstMode::AdmittedBeforeSource.matches_opening(&parsed));
    assert!(!FirstMode::NoSqlAttempt.matches_opening(&parsed));
    for (path, value) in [
        ("/current/ownerEpoch", json!(7)),
        ("/current/journalSchema", json!(25)),
        ("/before/journalSchema", json!(25)),
        ("/current/ownerId", json!("old")),
        ("/phase", json!("migrated")),
    ] {
        let mut bad = second.clone();
        *bad.pointer_mut(path).unwrap() = value;
        let parsed: KeeperBridgeOpeningReceiptV2 = serde_json::from_value(bad).unwrap();
        assert!(
            !FirstMode::AdmittedBeforeSource.matches_opening(&parsed),
            "{path}"
        );
    }
}

#[test]
fn producer_keeps_legacy_wire_shape_and_never_overwrites_an_explicit_mode() {
    use input::FirstMode;
    let original = valid();
    let mut unchanged = original.clone();
    FirstMode::NoSqlAttempt
        .add_to_trigger(&mut unchanged)
        .unwrap();
    assert_eq!(unchanged, original);
    assert!(unchanged.get("firstMode").is_none());
    FirstMode::AdmittedBeforeSource
        .add_to_trigger(&mut unchanged)
        .unwrap();
    assert_eq!(unchanged["firstMode"], "admitted_before_source");
    let before = unchanged.clone();
    assert!(FirstMode::NoSqlAttempt
        .add_to_trigger(&mut unchanged)
        .is_err());
    assert_eq!(unchanged, before);
    assert!(FirstMode::AdmittedBeforeSource
        .add_to_trigger(&mut json!(null))
        .is_err());
}
