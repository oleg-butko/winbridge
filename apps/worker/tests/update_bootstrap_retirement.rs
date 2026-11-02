#[path = "support/bootstrap_retirement.rs"]
mod retirement;
use serde_json::json;

fn no_start() -> serde_json::Value {
    json!({"schemaVersion":1,"kind":"active_worker_bootstrap_validation",
        "passed":false,"startAttempted":false,"supervisor":null})
}

#[test]
fn failed_before_start_does_not_invent_a_second_activation_job() {
    assert!(retirement::supervisor(&no_start()).unwrap().is_none());
    let mut missing = no_start();
    missing.as_object_mut().unwrap().remove("supervisor");
    assert!(retirement::supervisor(&missing).unwrap().is_none());
}

#[test]
fn missing_supervisor_cannot_hide_a_started_or_unknown_creation() {
    for value in [json!(true), json!(null), json!(0), json!("false")] {
        let mut report = no_start();
        report["startAttempted"] = value;
        assert!(retirement::supervisor(&report).is_err());
    }
    let mut report = no_start();
    report["passed"] = json!(true);
    assert!(retirement::supervisor(&report).is_err());
}

#[test]
fn malformed_or_foreign_report_is_not_a_no_start_fact() {
    for (key, value) in [
        ("kind", json!("other")),
        ("schemaVersion", json!(true)),
        ("passed", json!(0)),
        ("supervisor", json!({"spec":{}})),
    ] {
        let mut report = no_start();
        report[key] = value;
        assert!(retirement::supervisor(&report).is_err());
    }
}
