//! Fixture target selection only; this never grants a session or native action.
use serde::Deserialize;
use winbridge_protocol::update::SupervisorProcess;
#[derive(Deserialize)]
struct LegacyTarget {
    worker: SupervisorProcess,
    generation: String,
}
pub fn conflicts(
    worker: &SupervisorProcess,
    generation: &str,
    legacy: &[u8],
) -> Result<bool, String> {
    let target: LegacyTarget = serde_json::from_slice(legacy).map_err(|e| e.to_string())?;
    if target.generation.is_empty() {
        return Err("Legacy fixture generation missing".into());
    }
    Ok(target.worker == *worker && target.generation == generation)
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn worker() -> SupervisorProcess {
        serde_json::from_value(
            json!({"processId":42,"birth":"100","hostId":"fixture","sessionId":1}),
        )
        .unwrap()
    }
    #[test]
    fn same_worker_generation_conflicts_but_inherited_foreign_target_does_not() {
        let current = worker();
        let raw =
            serde_json::to_vec(&json!({"worker":current,"generation":"C","request":{}})).unwrap();
        assert!(conflicts(&current, "C", &raw).unwrap());
        assert!(!conflicts(&current, "B", &raw).unwrap());
        let mut other = current.clone();
        other.birth = "different".into();
        assert!(!conflicts(&other, "C", &raw).unwrap());
    }
    #[test]
    fn pid_reuse_and_duplicate_json_fields_cannot_select_the_current_driver() {
        let current = worker();
        for field in ["birth", "hostId", "sessionId"] {
            let mut target = serde_json::to_value(&current).unwrap();
            target[field] = if field == "sessionId" {
                json!(2)
            } else {
                json!("foreign")
            };
            let raw = serde_json::to_vec(&json!({"worker":target,"generation":"C"})).unwrap();
            assert!(!conflicts(&current, "C", &raw).unwrap(), "{field}");
        }
        let stamp = serde_json::to_string(&current).unwrap();
        for raw in [
            format!(r#"{{"worker":{stamp},"generation":"B","generation":"C"}}"#),
            format!(r#"{{"worker":{stamp},"worker":{stamp},"generation":"C"}}"#),
        ] {
            assert!(conflicts(&current, "C", raw.as_bytes()).is_err());
        }
    }
    #[test]
    fn ambiguous_or_incomplete_legacy_target_never_silently_dispatches() {
        for raw in [
            b"{}".as_slice(),
            b"null",
            b"{\"worker\":null,\"generation\":\"C\"}",
            b"{\"worker\":{}}",
        ] {
            assert!(conflicts(&worker(), "C", raw).is_err());
        }
        let raw = serde_json::to_vec(&json!({"worker":worker(),"generation":""})).unwrap();
        assert!(conflicts(&worker(), "C", &raw).is_err());
    }
}
