//! A post-startup diagnostic permits only the fixture parent's abort barrier.
//! SQL cleanup permission still requires the real typed opening receipt later.
pub fn pre_sql_receivers_bound(value: &serde_json::Value) -> bool {
    let state = &value["state"];
    let authorization = &state["originalAuthorization"];
    value["schemaVersion"] == 2
        && value["kind"] == "winbridge_bridge_reentry_owner"
        && value["phase"] == "binding"
        && value.get("message") == Some(&serde_json::Value::Null)
        && value["originalResourcesRetained"] == true
        && state["sqlAttempted"] == false
        && state["ownerRetained"] == false
        && state["readySent"] == false
        && authorization["abortReceiverBound"] == true
        && authorization["preSqlCleanupReceiverBound"] == true
        && authorization["attempted"] == false
        && authorization["confirmedCurrent"] == false
        && authorization["abortPending"] == false
        && authorization.get("preparationError") == Some(&serde_json::Value::Null)
}

pub fn failed_sql_returned(value: &serde_json::Value) -> bool {
    value["kind"] == "winbridge_bridge_reentry_owner"
        && value["phase"] == "admission_unconfirmed"
        && value["state"]["sqlAttempted"] == true
        && value["state"]["ownerRetained"] == true
        && value["state"]["migration"].is_object()
        && value["state"]["newCommitObserved"] == false
        && value["state"]["existingObserved"] == false
        && value["state"]["attempt"]["issued"] == true
        && value["state"]["attempt"]["expectedRecordHeld"] == false
        && value["state"]["attempt"]["knownCommit"] == false
        && value["state"]["reason"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
}

// This is a known rejected startup path, not permission to send the expected
// abort barrier. Fail the test promptly while its original parent owns cleanup.
pub fn opening_failed_after_sql(value: &serde_json::Value) -> bool {
    value["kind"] == "winbridge_bridge_reentry_owner"
        && value["phase"] == "admission_unconfirmed"
        && value["state"]["sqlAttempted"] == true
        && value["state"]["ownerRetained"] == false
        && value["state"]["opening"].is_object()
        && value["state"]["newCommitObserved"] == false
        && value["state"]["existingObserved"] == false
}

// Observation releases only an abort barrier. The actual closing must still
// prove its original root/owner/worker receipt; diagnostics are not authority.
pub fn admitted_before_source(value: &serde_json::Value) -> bool {
    let state = &value["state"];
    value["kind"] == "winbridge_bridge_owner"
        && value["phase"] == "serving"
        && value["baselineDispatchAttempted"] == false
        && state["sqlAttempted"] == true
        && state["ownerRetained"] == true
        && state["migration"].is_object()
        && state["newCommitObserved"] == true
        && state["existingObserved"] == false
        && state["handoffSent"] == false
        && state.get("handoff") == Some(&serde_json::Value::Null)
        && state.get("action") == Some(&serde_json::Value::Null)
        && state["admissionAttempt"]["issued"] == true
        && state["admissionAttempt"]["expectedRecordHeld"] == true
        && state["admissionAttempt"]["knownCommit"] == true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn value() -> serde_json::Value {
        json!({"kind":"winbridge_bridge_reentry_owner","phase":"admission_unconfirmed",
            "state":{"sqlAttempted":true,"ownerRetained":true,"migration":{},
            "newCommitObserved":false,"existingObserved":false,"noAdmissionObservation":null,
            "attempt":{"issued":true,"expectedRecordHeld":false,"knownCommit":false},
            "reason":"Idempotency key conflicts with another payload"}})
    }
    #[test]
    fn completed_failure_does_not_wait_for_a_receipt_that_requires_abort() {
        assert!(failed_sql_returned(&value()));
    }
    #[test]
    fn pre_sql_barrier_requires_both_receivers_and_unissued_authorization() {
        let bound = json!({"schemaVersion":2,"kind":"winbridge_bridge_reentry_owner",
            "phase":"binding","message":null,"originalResourcesRetained":true,
            "state":{"sqlAttempted":false,"ownerRetained":false,"readySent":false,
            "originalAuthorization":{"abortReceiverBound":true,"preSqlCleanupReceiverBound":true,
            "attempted":false,"confirmedCurrent":false,"abortPending":false,"preparationError":null}}});
        assert!(pre_sql_receivers_bound(&bound));
        assert!(!pre_sql_receivers_bound(&value()));
        for (path, replacement) in [
            ("/message", json!("entry pins changed")),
            ("/state/sqlAttempted", json!(true)),
            (
                "/state/originalAuthorization/abortReceiverBound",
                json!(false),
            ),
            (
                "/state/originalAuthorization/preSqlCleanupReceiverBound",
                json!(false),
            ),
            ("/state/originalAuthorization/attempted", json!(true)),
            ("/state/originalAuthorization/confirmedCurrent", json!(true)),
            (
                "/state/originalAuthorization/preparationError",
                json!("pipe busy"),
            ),
        ] {
            let mut bad = bound.clone();
            *bad.pointer_mut(path).unwrap() = replacement;
            assert!(!pre_sql_receivers_bound(&bad), "{path}");
        }
    }
    #[test]
    fn genuine_v1_commit_observation_never_allows_handoff_or_unknown_commit() {
        let v = json!({"kind":"winbridge_bridge_owner","phase":"serving","baselineDispatchAttempted":false,
            "state":{"sqlAttempted":true,"ownerRetained":true,"migration":{},"newCommitObserved":true,
            "existingObserved":false,"handoffSent":false,"handoff":null,"action":null,
            "admissionAttempt":{"issued":true,"expectedRecordHeld":true,"knownCommit":true}}});
        assert!(admitted_before_source(&v));
        for (path, replacement) in [
            ("/phase", json!("admission_unconfirmed")),
            ("/baselineDispatchAttempted", json!(true)),
            ("/state/handoffSent", json!(true)),
            ("/state/handoff", json!({})),
            ("/state/action", json!({})),
            ("/state/ownerRetained", json!(false)),
            ("/state/admissionAttempt/knownCommit", json!(false)),
            ("/state/admissionAttempt/expectedRecordHeld", json!(false)),
            ("/state/newCommitObserved", json!(false)),
            ("/state/existingObserved", json!(true)),
        ] {
            let mut bad = v.clone();
            *bad.pointer_mut(path).unwrap() = replacement;
            assert!(!admitted_before_source(&bad), "{path}");
        }
        let mut absent = v.clone();
        absent["state"].as_object_mut().unwrap().remove("handoff");
        assert!(!admitted_before_source(&absent));
        assert!(!admitted_before_source(&value()));
    }
    #[test]
    fn retained_opening_failure_is_an_unexpected_result_not_an_abort_grant() {
        let mut failure = value();
        failure["state"]["ownerRetained"] = json!(false);
        failure["state"]["attempt"] = json!(null);
        failure["state"]["opening"] = json!({"writerRetained":true,"leaseRetained":true});
        assert!(opening_failed_after_sql(&failure));
        assert!(!failed_sql_returned(&failure));
        assert!(!opening_failed_after_sql(&value()));
        for (path, replacement) in [
            ("/state/sqlAttempted", json!(false)),
            ("/state/newCommitObserved", json!(true)),
            ("/state/existingObserved", json!(true)),
            ("/phase", json!("binding")),
            ("/state/opening", json!(null)),
        ] {
            let mut pending = failure.clone();
            *pending.pointer_mut(path).unwrap() = replacement;
            assert!(!opening_failed_after_sql(&pending), "{path}");
        }
    }
    #[test]
    fn missing_or_coerced_attempt_flags_never_release_abort_barrier() {
        for key in ["issued", "expectedRecordHeld", "knownCommit"] {
            let mut absent = value();
            absent["state"]["attempt"]
                .as_object_mut()
                .unwrap()
                .remove(key);
            assert!(!failed_sql_returned(&absent), "missing {key}");
            for replacement in [
                json!("false"),
                json!("true"),
                json!(0),
                json!(1),
                json!(null),
            ] {
                let mut bad = value();
                bad["state"]["attempt"][key] = replacement;
                assert!(!failed_sql_returned(&bad), "coerced {key}");
            }
        }
    }
    #[test]
    fn pending_or_committed_or_unbound_diagnostics_never_release_barrier() {
        for (path, replacement) in [
            ("/phase", json!("binding")),
            ("/kind", json!("foreign")),
            ("/state/sqlAttempted", json!(false)),
            ("/state/ownerRetained", json!(false)),
            ("/state/migration", json!(null)),
            ("/state/newCommitObserved", json!(true)),
            ("/state/existingObserved", json!(true)),
            ("/state/attempt/issued", json!(false)),
            ("/state/attempt/expectedRecordHeld", json!(true)),
            ("/state/attempt/knownCommit", json!(true)),
            ("/state/reason", json!(null)),
        ] {
            let mut bad = value();
            *bad.pointer_mut(path).unwrap() = replacement;
            assert!(!failed_sql_returned(&bad), "{path}");
        }
    }
}
