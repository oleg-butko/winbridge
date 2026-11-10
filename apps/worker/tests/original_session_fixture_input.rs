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
