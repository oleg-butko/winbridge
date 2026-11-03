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

fn known_exit() -> serde_json::Value {
    let parent = json!({"processId":10,"birth":"100","hostId":"host","sessionId":1});
    let child = json!({"processId":12,"birth":"120","hostId":"host","sessionId":1});
    let context = json!({"instanceId":"fixture","journalIncarnation":"journal"});
    let build = json!({"version":"0.2.0","buildId":"build","sourceCommit":"a".repeat(40),
        "sourceManifestSha256":"b".repeat(64),"sourceDirty":false});
    let spec = json!({"launchId":"launch","updateId":"update","parent":parent,
        "parentOwnerId":"owner","parentEpoch":1,"tokenSha256":"c".repeat(64),
        "configPath":"config","configSha256":"d".repeat(64),"runtimeDirectory":"runtime",
        "imagePath":"image","imageSha256":"e".repeat(64),"imageIdentity":"image-id",
        "excludedDomain":"domain","endpoint":"pipe","acceptedAtMs":100,
        "worker":{"context":context,"generation":"generation","build":build,
            "process":parent,"configSha256":"f".repeat(64),"endpoint":"worker-pipe"}});
    let spawned = json!({"schemaVersion":1,"spec":spec,"phase":"spawned","revision":1,
        "process":child,"ownerId":null,"ownerEpoch":null,"updatedAtMs":200,"reason":"Spawned"});
    let start = json!({"phase":"created","process":child,"launchId":"launch",
        "expiresAtMs":10100,"ticketSha256":"a".repeat(64)});
    json!({"schemaVersion":1,"kind":"active_worker_bootstrap_validation","passed":false,
        "startAttempted":true,"supervisor":null,"originalRetained":true,"originalPhase":"original_session",
        "worker":parent,"generation":"generation","context":context,"build":build,
        "launchStatus":{"phase":"exited","process":child,"launchId":"launch",
            "expiresAtMs":10100,"ticketSha256":"a".repeat(64)},
        "phases":[{"name":"fresh_updater","data":{}},{"name":"prepare","data":{}},
            {"name":"admit","data":{"knownOriginalCommit":true}},
            {"name":"start","data":start},{"name":"spawned","data":spawned},
            {"name":"release_owner","data":{"writerClosed":true,"ownerReleased":true}}]})
}

#[test]
fn known_exit_before_ready_preserves_spawned_scope_without_inventing_active() {
    let record = retirement::supervisor(&known_exit()).unwrap().unwrap();
    assert_eq!(
        record.phase,
        winbridge_protocol::update::SupervisorPhase::Spawned
    );
    assert_eq!(record.spec.update_id, "update");
    assert_eq!(record.process.unwrap().process_id, 12);
    assert!(record.owner_id.is_none());
    let mut explicit = known_exit();
    explicit["phases"][4]["data"]["spec"]["startupDeadlineAtMs"] = json!(20100);
    explicit["phases"][3]["data"]["expiresAtMs"] = json!(20100);
    explicit["launchStatus"]["expiresAtMs"] = json!(20100);
    let record = retirement::supervisor(&explicit).unwrap().unwrap();
    assert_eq!(record.spec.startup_deadline_at_ms, Some(20100));
    explicit["phases"][3]["data"]["expiresAtMs"] = json!(20101);
    explicit["launchStatus"]["expiresAtMs"] = json!(20101);
    assert!(retirement::supervisor(&explicit).is_err());
    let mut changed_legacy = known_exit();
    changed_legacy["phases"][3]["data"]["expiresAtMs"] = json!(10101);
    changed_legacy["launchStatus"]["expiresAtMs"] = json!(10101);
    assert!(retirement::supervisor(&changed_legacy).is_err());
}

#[test]
fn foreign_or_unknown_exit_never_supplies_cleanup_scope() {
    for (pointer, value) in [
        ("/launchStatus/phase", json!("created")),
        ("/launchStatus/process/birth", json!("other")),
        ("/launchStatus/launchId", json!("other")),
        ("/launchStatus/ticketSha256", json!("other")),
        ("/launchStatus/expiresAtMs", json!(10101)),
        ("/phases/3/data/phase", json!("unknown")),
        ("/phases/4/data/schemaVersion", json!(2)),
        ("/phases/4/data/phase", json!("ready")),
        ("/phases/4/data/process/processId", json!(99)),
        ("/phases/4/data/spec/parent/processId", json!(99)),
        ("/phases/4/data/spec/worker/generation", json!("other")),
        ("/phases/4/data/ownerEpoch", json!(2)),
        ("/phases/5/data/ownerReleased", json!(false)),
        ("/originalRetained", json!(false)),
        ("/originalPhase", json!("original_launch")),
    ] {
        let mut report = known_exit();
        *report.pointer_mut(pointer).unwrap() = value;
        assert!(
            retirement::supervisor(&report).is_err(),
            "Accepted {pointer}"
        );
    }
    let mut report = known_exit();
    let phases = report["phases"].as_array_mut().unwrap();
    phases.push(phases[4].clone());
    assert!(retirement::supervisor(&report).is_err());
}
