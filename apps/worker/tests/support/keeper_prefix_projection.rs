//! Read-only fixture report projection. Never reconstructs process custody.
use serde::Deserialize;
use winbridge_protocol::update::KeeperBinding;

#[derive(Deserialize)]
struct Prefix {
    first: First,
}
#[derive(Deserialize)]
struct First {
    binding: KeeperBinding,
}

pub fn binding(prefix: &serde_json::Value) -> Result<KeeperBinding, serde_json::Error> {
    serde_json::from_value::<Prefix>(prefix.clone()).map(|p| p.first.binding)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn value() -> serde_json::Value {
        let process = json!({"processId":42,"birth":"100","hostId":"fixture","sessionId":1});
        json!({"first":{"binding":{"updateId":"update","launchId":"launch",
          "coordinator":process,"worker":process,"jobName":"fixture-job","generation":"fixture",
          "context":{"instanceId":"fixture","journalIncarnation":"incarnation"},
          "finalizationCommandId":"command","finalizationCommandSha256":"a".repeat(64),
          "selectionSha256":"b".repeat(64)}},"role":{"phase":"keeper"}})
    }
    #[test]
    fn reads_first_status_binding_instead_of_supervisor_spec() {
        let mut prefix = value();
        prefix["spec"] = json!({"binding":null});
        assert_eq!(binding(&prefix).unwrap().worker.process_id, 42);
    }
    #[test]
    fn missing_null_or_wrongly_nested_binding_never_defaults() {
        let prefix = value();
        for bad in [
            json!({"spec":{"binding":prefix["first"]["binding"]}}),
            json!({"first":{"binding":null}}),
            json!({"first":{"binding":{}}}),
        ] {
            assert!(binding(&bad).is_err());
        }
    }
    #[test]
    #[ignore = "Explicit readonly recorded native proof path and SHA; no processes or native custody"]
    fn reads_recorded_native_keeper_prefix() {
        let path = std::env::var_os("WINBRIDGE_KEEPER_PREFIX_SAMPLE").unwrap();
        let expected = std::env::var("WINBRIDGE_KEEPER_PREFIX_SAMPLE_SHA256").unwrap();
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(winbridge_update::sha256(&bytes), expected);
        let proof: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(proof["passed"], true);
        let original = &proof["cases"][0]["activationKeeper"];
        let current = binding(original).unwrap();
        assert_eq!(
            serde_json::to_value(current).unwrap(),
            original["first"]["binding"]
        );
    }
}
