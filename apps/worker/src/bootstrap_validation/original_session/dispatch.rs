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
