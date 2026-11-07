//! Frozen data validation and original worker correlation. Data is not a
//! callback permit; native peer/custody checks surround every exchange.
use super::*;
use winbridge_protocol::LoadedWorkerIdentity;

pub fn validate_bridge_action(
    handoff: &UpdaterBridgeHandoffReceipt,
    action: &UpdaterBridgeActionBinding,
) -> Result<()> {
    let ready = &handoff.ready;
    need(
        uuid::Uuid::parse_str(&action.action_id).is_ok_and(|id| id.to_string() == action.action_id)
            && action.handoff_request_id == handoff.binding.request_id
            && action.session_id == handoff.binding.session_id
            && action.launch_id == handoff.binding.launch_id
            && action.update_id == ready.update_id
            && action.owner_id == ready.owner_id
            && action.owner_epoch == ready.owner_epoch
            && action.root_revision == 0
            && action.family == UpdaterBridgeActionFamily::RuntimeBaseline
            && action.input_sha256 == updater_bridge_baseline_input_sha256(&ready.request)?,
        "Control action changed original Handoff/owner/root revision/family/input",
    )
}
pub fn validate_bridge_loaded_worker(
    handoff: &UpdaterBridgeHandoffReceipt,
    loaded: &LoadedWorkerIdentity,
) -> Result<()> {
    let worker = &handoff.ready.worker;
    let id = |s: &str| !s.is_empty() && s.len() <= 128 && !s.chars().any(char::is_control);
    need(
        loaded.schema_version == 1
            && loaded.kind == "loaded_worker_identity"
            && loaded.process == worker.process
            && loaded.descriptor.build == worker.build
            && loaded.descriptor.schema_version == 1
            && loaded.descriptor.kind == "winbridge_artifact"
            && loaded.descriptor.query_contract == 1
            && loaded.descriptor.role == ArtifactRole::Worker
            && loaded.descriptor.target_os == "windows"
            && id(&loaded.descriptor.target_arch)
            && id(&loaded.runtime_identity)
            && id(&loaded.set_id)
            && id(&loaded.image.file_identity)
            && !loaded.image.path.is_empty()
            && loaded.image.path.len() <= 32_768
            && !loaded.image.path.chars().any(char::is_control)
            && loaded.image.bytes > 0
            && loaded.image.bytes <= MAX
            && loaded.image.query_supported
            && hash(&loaded.manifest_sha256, 64)
            && hash(&loaded.image.sha256, 64),
        "Control approval does not describe the original loaded worker",
    )
}

#[derive(Default)]
#[cfg(any(windows, test))]
pub(super) struct ControlClient {
    proposal: Option<UpdaterBridgeActionBinding>,
    approval_request: Option<(UpdaterBridgeActionBinding, LoadedWorkerIdentity)>,
    approval: Option<UpdaterBridgeActionApproval>,
    capture_failure: Option<String>,
    baseline: Option<RuntimeBaselineView>,
}
#[cfg(any(windows, test))]
impl ControlClient {
    pub(super) fn observation(&self) -> Option<UpdaterBridgeControlResult> {
        if let Some(approval) = &self.approval {
            Some(match &self.baseline {
                Some(baseline) => UpdaterBridgeControlResult::BaselineCaptured {
                    approval: Box::new(approval.clone()),
                    baseline: baseline.clone(),
                },
                None if self.capture_failure.is_some() => {
                    UpdaterBridgeControlResult::BaselineUnconfirmed {
                        approval: Box::new(approval.clone()),
                        message: self.capture_failure.as_ref().unwrap().clone(),
                    }
                }
                None => UpdaterBridgeControlResult::Approved {
                    approval: Box::new(approval.clone()),
                },
            })
        } else {
            self.proposal
                .as_ref()
                .map(|action| UpdaterBridgeControlResult::Proposed {
                    action: Box::new(action.clone()),
                })
        }
    }
    pub(super) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"actionId":self.proposal.as_ref().map(|p|&p.action_id),
            "approvalIssued":self.approval_request.is_some(),"approvalKnown":self.approval.is_some(),
            "captureFailure":self.capture_failure,
            "baselineKnown":self.baseline.is_some(),"updaterJournalRead":false})
    }
    pub(super) fn prepare_approval(
        &mut self,
        handoff: &UpdaterBridgeHandoffReceipt,
        loaded: LoadedWorkerIdentity,
    ) -> Result<UpdaterBridgeControlCommand> {
        need(
            self.approval_request.is_none(),
            "Approval already issued; Observe without resending",
        )?;
        let proposal = self
            .proposal
            .as_ref()
            .ok_or("Original control proposal missing")?;
        validate_bridge_action(handoff, proposal)?;
        validate_bridge_loaded_worker(handoff, &loaded)?;
        // On self before the first caller await; cancellation cannot reopen it.
        self.approval_request = Some((proposal.clone(), loaded.clone()));
        Ok(UpdaterBridgeControlCommand::Approve {
            action: Box::new(proposal.clone()),
            loaded_worker: Box::new(loaded),
        })
    }
    pub(super) fn observe(&self) -> Result<UpdaterBridgeControlCommand> {
        Ok(UpdaterBridgeControlCommand::Observe {
            action: Box::new(
                self.proposal
                    .as_ref()
                    .ok_or("Original control proposal missing")?
                    .clone(),
            ),
        })
    }
    pub(super) fn accept(
        &mut self,
        handoff: &UpdaterBridgeHandoffReceipt,
        response: UpdaterBridgeControlResponse,
        at: u64,
    ) -> Result<()> {
        need(
            response.bridge_control_version == UPDATER_BRIDGE_CONTROL_CONTRACT
                && response.handoff_request_id == handoff.binding.request_id,
            "Control reply changed original Handoff/version",
        )?;
        match response.result {
            UpdaterBridgeControlResult::Proposed { action } => {
                validate_bridge_action(handoff, &action)?;
                need(
                    self.approval.is_none(),
                    "Control approval regressed to proposal",
                )?;
                need(
                    self.proposal
                        .as_ref()
                        .is_none_or(|first| first == action.as_ref()),
                    "Original control action changed",
                )?;
                self.proposal = Some(*action);
            }
            UpdaterBridgeControlResult::Approved { approval } => {
                need(
                    self.baseline.is_none() && self.capture_failure.is_none(),
                    "Observed baseline outcome regressed to approval",
                )?;
                self.accept_approval(handoff, *approval, at)?;
            }
            UpdaterBridgeControlResult::BaselineUnconfirmed { approval, message } => {
                need(
                    self.baseline.is_none()
                        && !message.trim().is_empty()
                        && message.chars().count() <= 1000
                        && message
                            .chars()
                            .all(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
                        && self
                            .capture_failure
                            .as_ref()
                            .is_none_or(|first| first == &message),
                    "Original baseline failure changed, regressed or is invalid",
                )?;
                self.accept_approval(handoff, *approval, at)?;
                self.capture_failure = Some(message);
            }
            UpdaterBridgeControlResult::BaselineCaptured { approval, baseline } => {
                // Validate both before changing retained correlation state.
                let RuntimeBaselineView::Verified {
                    intent_revision,
                    receipt_revision,
                    set_id,
                    worker_process,
                    worker_image_sha256,
                    observed_at_ms,
                } = &baseline
                else {
                    return Err("Completed baseline response is not verified".into());
                };
                need(
                    *intent_revision == 1
                        && *receipt_revision == 2
                        && set_id == &approval.loaded_worker.set_id
                        && worker_process == &approval.loaded_worker.process
                        && worker_image_sha256 == &approval.loaded_worker.image.sha256
                        && *observed_at_ms >= approval.approved_at_ms
                        && *observed_at_ms <= at,
                    "Completed baseline changed its approved worker/revisions/time",
                )?;
                need(
                    self.baseline
                        .as_ref()
                        .is_none_or(|first| first == &baseline),
                    "Original baseline completion changed",
                )?;
                self.accept_approval(handoff, *approval, at)?;
                self.baseline = Some(baseline);
            }
            UpdaterBridgeControlResult::Rejected { message } => {
                return Err(format!("Original control refused: {message}"))
            }
        }
        Ok(())
    }
    fn accept_approval(
        &mut self,
        handoff: &UpdaterBridgeHandoffReceipt,
        approval: UpdaterBridgeActionApproval,
        at: u64,
    ) -> Result<()> {
        let (action, loaded) = self
            .approval_request
            .as_ref()
            .ok_or("Unissued control approval cannot be adopted from a reply")?;
        validate_bridge_action(handoff, &approval.action)?;
        validate_bridge_loaded_worker(handoff, &approval.loaded_worker)?;
        need(
            approval.action == *action
                && approval.loaded_worker == *loaded
                && approval.approved_at_ms >= handoff.committed_at_ms
                && approval.approved_at_ms <= at
                && at <= MAX,
            "Control approval changed original action/loaded worker/time",
        )?;
        need(
            self.approval
                .as_ref()
                .is_none_or(|first| first == &approval),
            "Original control approval changed",
        )?;
        self.approval = Some(approval);
        Ok(())
    }
}
