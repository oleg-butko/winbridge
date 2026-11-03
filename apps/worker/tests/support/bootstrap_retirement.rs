//! Readonly cleanup scope from the original fixture report, never custody.
use winbridge_protocol::update::{SupervisorPhase, SupervisorRecord};

pub fn supervisor(report: &serde_json::Value) -> Result<Option<SupervisorRecord>, String> {
    if report["schemaVersion"].as_u64() != Some(1)
        || report["kind"] != "active_worker_bootstrap_validation"
        || report["passed"].as_bool().is_none()
    {
        return Err("Original bootstrap validation report required for retirement scope".into());
    }
    match report.get("supervisor").filter(|value| !value.is_null()) {
        Some(value) => {
            let supervisor: SupervisorRecord =
                serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
            if supervisor.schema_version != 1
                || report["startAttempted"] != true
                || supervisor.phase != SupervisorPhase::Active
                || supervisor.process.is_none()
            {
                return Err(
                    "Bootstrap process/Start scope inconsistent; preserve test slot".into(),
                );
            }
            Ok(Some(supervisor))
        }
        None if report["passed"] == false && report["startAttempted"] == false => Ok(None),
        None => exited_before_ready(report).map(Some),
    }
}

// Data-only scope for the original fixture's subsequent readonly activation
// lookup. This cannot replace the caller's actual guardian/activation/sentinel
// Job-empty checks or reconstruct a supervisor/process owner from JSON.
fn exited_before_ready(report: &serde_json::Value) -> Result<SupervisorRecord, String> {
    let fail =
        || "Bootstrap exit/scope unconfirmed; preserve test slot and original evidence".to_owned();
    if report["passed"] != false
        || report["startAttempted"] != true
        || report["originalRetained"] != true
        || report["originalPhase"] != "original_session"
        || report["launchStatus"]["phase"] != "exited"
    {
        return Err(fail());
    }
    let phases = report["phases"].as_array().ok_or_else(fail)?;
    if phases
        .iter()
        .map(|p| p["name"].as_str())
        .collect::<Vec<_>>()
        != [
            "fresh_updater",
            "prepare",
            "admit",
            "start",
            "spawned",
            "release_owner",
        ]
        .map(Some)
    {
        return Err(fail());
    }
    let record: SupervisorRecord =
        serde_json::from_value(phases[4]["data"].clone()).map_err(|_| fail())?;
    let start = &phases[3]["data"];
    let status = &report["launchStatus"];
    let binding = record.spec.worker.as_ref().ok_or_else(fail)?;
    if record.schema_version != 1
        || record.phase != SupervisorPhase::Spawned
        || record.revision != 1
        || record.process.is_none()
        || record.owner_id.is_some()
        || record.owner_epoch.is_some()
        || serde_json::to_value(&record.process).unwrap() != status["process"]
        || start["process"] != status["process"]
        || start["phase"] != "created"
        || status["launchId"] != record.spec.launch_id
        || start["launchId"] != status["launchId"]
        || status["ticketSha256"].as_str().is_none()
        || start["ticketSha256"] != status["ticketSha256"]
        || status["expiresAtMs"].as_u64().is_none()
        || winbridge_core::update::keeper_launch_deadline(
            record.spec.accepted_at_ms,
            record.spec.startup_deadline_at_ms,
        )
        .ok()
            != status["expiresAtMs"].as_u64()
        || start["expiresAtMs"] != status["expiresAtMs"]
        || phases[2]["data"]["knownOriginalCommit"] != true
        || phases[5]["data"]["writerClosed"] != true
        || phases[5]["data"]["ownerReleased"] != true
        || serde_json::to_value(&record.spec.parent).unwrap() != report["worker"]
        || record.spec.parent != binding.process
        || binding.generation != report["generation"]
        || serde_json::to_value(&binding.context).unwrap() != report["context"]
        || serde_json::to_value(&binding.build).unwrap() != report["build"]
    {
        return Err(fail());
    }
    Ok(record)
}
