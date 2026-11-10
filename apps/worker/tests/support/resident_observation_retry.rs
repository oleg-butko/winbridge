//! Read-only fixture reconciliation. This cannot authorize a lifecycle command.
use winbridge_protocol::update::{
    ActivationResidentPhase, ActivationResidentView, SupervisorProcess,
};
pub const MAX_RETRIES: usize = 2;
pub const READ_TIMEOUT: &str = "Resident readonly observation timed out; no startup grant renewed";
pub fn may_retry(
    view: &ActivationResidentView,
    command: &str,
    process: &SupervisorProcess,
    retried: usize,
) -> bool {
    retried < MAX_RETRIES
        && view.phase == ActivationResidentPhase::Unconfirmed
        && view.lifetime_command_id.as_deref() == Some(command)
        && view.resident_process.as_ref() == Some(process)
        && view.process_alive == Some(true)
        && view.original_custody_held == Some(true)
        && view.observation.is_none()
        && view.reason.as_deref() == Some(READ_TIMEOUT)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn value() -> ActivationResidentView {
        ActivationResidentView {
            phase: ActivationResidentPhase::Unconfirmed,
            lifetime_command_id: Some("same-command".into()),
            resident_process: Some(SupervisorProcess {
                process_id: 42,
                birth: "123".into(),
                host_id: "fixture".into(),
                session_id: 1,
            }),
            process_alive: Some(true),
            original_custody_held: Some(true),
            observation: None,
            reason: Some(READ_TIMEOUT.into()),
        }
    }
    #[test]
    fn only_two_scoped_timeout_reads_may_be_repeated_without_a_new_startup_grant() {
        let v = value();
        let process = v.resident_process.as_ref().unwrap();
        assert!(may_retry(&v, "same-command", process, 0));
        assert!(may_retry(&v, "same-command", process, 1));
        assert!(!may_retry(&v, "same-command", process, 2));
        assert!(!may_retry(&v, "foreign-command", process, 0));
        let mut foreign = process.clone();
        foreign.birth = "reused-pid".into();
        assert!(!may_retry(&v, "same-command", &foreign, 0));
    }
    #[test]
    fn changed_custody_identity_or_non_timeout_failure_never_gets_a_retry() {
        let v = value();
        let process = v.resident_process.as_ref().unwrap();
        let mut changes = vec![];
        let mut bad = v.clone();
        bad.process_alive = Some(false);
        changes.push(bad);
        let mut bad = v.clone();
        bad.original_custody_held = None;
        changes.push(bad);
        let mut bad = v.clone();
        bad.phase = ActivationResidentPhase::NotResident;
        changes.push(bad);
        let mut bad = v.clone();
        bad.reason = Some("Foreign input changed".into());
        changes.push(bad);
        let mut bad = v.clone();
        bad.resident_process = None;
        changes.push(bad);
        let mut bad = v.clone();
        bad.lifetime_command_id = None;
        changes.push(bad);
        let mut bad = v.clone();
        bad.observation = Some(winbridge_protocol::update::ActivationResidentObservation {
            resident_observation_version: 7,
            request_id: None,
            result: winbridge_protocol::update::ActivationResidentObservationResult::Rejected {
                message: "foreign".into(),
            },
        });
        changes.push(bad);
        for bad in changes {
            assert!(!may_retry(&bad, "same-command", process, 0));
        }
    }
}
