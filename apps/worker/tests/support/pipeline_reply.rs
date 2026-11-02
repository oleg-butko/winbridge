//! Data-only validation for the native second-workflow observer. Never accept
//! an effect action as an observation or infer a contract from returned data.
use winbridge_protocol::update::*;
pub fn validate(
    id: &str,
    request: &SupervisorRequest,
    response: SupervisorResponse,
) -> Result<Option<UpdatePreparationView>, String> {
    use SupervisorAction as A;
    let schema = match (request.contract_version, request.action) {
        (2, A::ObservePreparation) => 1,
        (7, A::ObserveRuntimeBaseline) => 2,
        (8, A::ObserveRuntimePreimages) => 3,
        (10, A::ObserveCandidateHealth) => 4,
        (13, A::ObserveCandidateDrain) => 5,
        (15, A::ObserveStateBackup) => 7,
        (18, A::ObserveCandidateSupport) => 10,
        (19, A::ObserveCompatibleDrain) => 11,
        _ => return Err("Unknown readonly pipeline contract/action; no fallback".into()),
    };
    if request.worker_command.is_some()
        || response.contract_version != request.contract_version
        || response.launch_id != request.launch_id
        || response.record.is_some()
        || response.worker_control.is_some()
    {
        return Err("Pipeline observer scope/shape changed".into());
    }
    if let Some(error) = response.error {
        return Err(format!(
            "Observe the same pipeline attempt, never resend: {error}"
        ));
    }
    if let Some(v) = &response.preparation {
        if v.schema_version != schema
            || v.update.update_id != id
            || schema >= 2 && v.runtime_baseline.is_none()
            || schema >= 3 && v.runtime_preimages.is_none()
            || schema >= 4 && v.candidate_health.is_none()
            || schema == 5 && v.candidate_drain.is_none()
            || schema == 7
                && (v.candidate_state_backup.is_none()
                    || v.candidate_shutdown.is_none()
                    || v.candidate_drain.is_none())
            || schema >= 10 && v.candidate_support.is_none()
            || schema == 11 && (v.compatible_drain.is_none() || v.candidate_drain.is_none())
        {
            return Err("Pipeline view schema/update/required block differs".into());
        }
    }
    Ok(response.preparation)
}
