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
            if report["startAttempted"] != true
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
        None => {
            Err("Bootstrap creation unconfirmed; preserve test slot and original evidence".into())
        }
    }
}
