//! Direct original-child report memory. This module never opens updater SQLite.
#[cfg(any(windows, test))]
use super::*;

#[cfg(any(windows, test))]
pub(in crate::supervisor) fn rejected(
    q: Option<&KeeperBridgeClosingRequest>,
    message: impl Into<String>,
) -> KeeperBridgeClosingResponse {
    std::hint::black_box(KEEPER_BRIDGE_CLOSING_MARKER);
    KeeperBridgeClosingResponse {
        keeper_bridge_closing_version: KEEPER_BRIDGE_CLOSING_CONTRACT,
        request_id: q
            .filter(|q| uuid(&q.request_id))
            .map(|q| q.request_id.clone()),
        result: KeeperBridgeClosingResult::Rejected {
            message: message.into(),
        },
    }
}
#[cfg(any(windows, test))]
#[derive(Clone)]
pub(super) struct ClosingMemory {
    pub(super) observation: KeeperBridgeClosingObservation,
}
#[cfg(any(windows, test))]
impl ClosingMemory {
    pub(super) fn observation(&self) -> &KeeperBridgeClosingObservation {
        &self.observation
    }
}
#[cfg(any(windows, test))]
fn validate_query(q: &KeeperBridgeClosingRequest) -> Result<()> {
    if q.keeper_bridge_closing_version != KEEPER_BRIDGE_CLOSING_CONTRACT || !uuid(&q.request_id) {
        return Err("Invalid original keeper closing contract/correlation".into());
    }
    super::super::keeper_probe::validate(&KeeperProbeRequest {
        keeper_probe_version: KEEPER_PROBE_CONTRACT,
        request_id: q.request_id.clone(),
        binding: q.binding.clone(),
    })
}
#[cfg(any(windows, test))]
fn require_binding(b: &KeeperBridgeClosingBinding, t: &KeeperBridgeLaunchTicket) -> Result<()> {
    if b.session_id != t.session_id
        || b.launch_id != t.launch_id
        || b.ticket_sha256 != bridge::ticket_sha(t)?
        || b.envelope_sha256 != t.envelope.sha256
        || !uuid(&b.abort_request_id)
    {
        return Err("Closing observation changed the original launch/input/abort".into());
    }
    Ok(())
}
#[cfg(any(windows, test))]
fn validate_report(
    report: &KeeperBridgeClosingReport,
    b: &KeeperBinding,
    ticket: &KeeperBridgeLaunchTicket,
    status: &KeeperLaunchStatus,
    child: &SupervisorProcess,
    original: (&str, u64, u32),
) -> Result<()> {
    let creation = creation::attestation(
        &KeeperCreationRequest {
            keeper_creation_version: KEEPER_CREATION_CONTRACT,
            request_id: report.closing_id.clone(),
            binding: b.clone(),
            command: KeeperCreationCommand::Attest {
                session_id: report.creation.session_id.clone(),
                launch_id: report.creation.launch_id.clone(),
                envelope_sha256: report.creation.envelope_sha256.clone(),
                token_sha256: report.token_sha256.clone(),
            },
        },
        b,
        child.process_id,
        ticket,
        status,
        child,
    )?;
    require_binding(&report.binding(), ticket)?;
    if report.creation != creation
        || !uuid(&report.closing_id)
        || report.closing_id == report.abort.request_id
        || report.closing_id == ticket.launch_id
        || report.closing_id == ticket.session_id
        || !uuid(&report.original_owner_id)
        || report.original_owner_id != original.0
        || report.original_owner_epoch != original.1
        || original.1 == 0
        || original.1 > winbridge_core::update::MAX_UPDATE_COUNTER
        || report.original_journal_schema != original.2
        || original.2 < 25
    {
        return Err("Closing changed original creation/owner/schema/input".into());
    }
    if let KeeperBridgeClosingSubject::NoSqlAttempt {
        worker_confirmation_sha256,
    } = &report.subject
    {
        if !hash(worker_confirmation_sha256) {
            return Err("No-SQL closing confirmation digest invalid".into());
        }
    }
    if let KeeperBridgeClosingSubject::BeforeSourceAborted {
        update_id,
        owner_id,
        owner_epoch,
        updater_journal_schema,
        abort_record_sha256,
        root_record_sha256,
        worker_confirmation_sha256,
    } = &report.subject
    {
        let epoch = original
            .1
            .checked_add(if *updater_journal_schema == original.2 {
                1
            } else {
                2
            });
        if !uuid(update_id)
            || update_id == &b.update_id
            || !uuid(owner_id)
            || owner_id == original.0
            || *updater_journal_schema < original.2
            || epoch != Some(*owner_epoch)
            || *owner_epoch > winbridge_core::update::MAX_UPDATE_COUNTER
            || !hash(abort_record_sha256)
            || !hash(root_record_sha256)
            || !hash(worker_confirmation_sha256)
        {
            return Err("Closing changed its admitted owner/schema/abort receipts".into());
        }
    }
    Ok(())
}
#[cfg(any(windows, test))]
impl Machine {
    fn record_closing(
        &mut self,
        report: &KeeperBridgeClosingReport,
        b: &KeeperBinding,
        ticket: &KeeperBridgeLaunchTicket,
        child: &SupervisorProcess,
        original: (&str, u64, u32),
    ) -> Result<KeeperBridgeClosingObservation> {
        if self.slot_contract != Some(LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT)) {
            return Err("Closing requires the original bridge slot, no legacy adoption".into());
        }
        if self.closing_v2.is_some() {
            return Err("Original V2 closing already exists; no conflicting V1 report".into());
        }
        let status = self.slot.as_ref().ok_or("Original created child missing")?;
        validate_report(report, b, ticket, status, child, original)?;
        if let Some(memory) = &self.closing {
            if &memory.observation.report != report {
                return Err("Original closing report changed; retain first report".into());
            }
            return Ok(memory.observation.clone());
        }
        let observation = KeeperBridgeClosingObservation {
            report: report.clone(),
            report_sha256: keeper_bridge_closing_report_sha256(report)?,
            normal_exit_observed: false,
            reason: None,
        };
        // BEFORE the ACK. This does not retire any child, slot, Job or lease.
        self.closing = Some(ClosingMemory {
            observation: observation.clone(),
        });
        Ok(observation)
    }
    fn observe_closing(
        &self,
        closing: &KeeperBridgeClosingBinding,
        wanted: Option<&str>,
        ticket: &KeeperBridgeLaunchTicket,
    ) -> Result<Option<KeeperBridgeClosingObservation>> {
        require_binding(closing, ticket)?;
        if wanted.is_some_and(|h| !hash(h)) {
            return Err("Invalid closing digest".into());
        }
        let Some(memory) = &self.closing else {
            return Ok(None);
        };
        let value = &memory.observation;
        if &value.report.binding() != closing || wanted.is_some_and(|h| h != value.report_sha256) {
            return Err("Closing observation differs from the same issued report".into());
        }
        Ok(Some(value.clone()))
    }
    /// Only Actor's original Child::try_wait result is supplied in production.
    /// Failed/nonzero exit stays unknown; an Exited DTO or PID lookup cannot call this.
    pub(super) fn observe_closing_exit(&mut self, code: Option<i32>) {
        if let Some(memory) = self.closing_v2.as_mut() {
            memory.observe_exit(code);
        }

        let Some(memory) = self.closing.as_mut() else {
            return;
        };
        match code {
            Some(0) if memory.observation.reason.is_none() => {
                memory.observation.normal_exit_observed = true
            }
            Some(code) => {
                memory.observation.reason = Some(format!(
                    "Original bridge exited with code {code}; no normal closure"
                ))
            }
            None => {
                memory.observation.reason =
                    Some("Original bridge exit status unknown; retain closing slot".into())
            }
        }
    }
}
#[cfg(windows)]
impl Actor {
    pub(in crate::supervisor) fn handle_closing(
        &mut self,
        r: &SupervisorRecord,
        c: &crate::activation::ActivationKeeperCustody,
        q: &KeeperBridgeClosingRequest,
        pid: u32,
    ) -> KeeperBridgeClosingResponse {
        std::hint::black_box(KEEPER_BRIDGE_CLOSING_MARKER);
        let result = (|| -> Result<KeeperBridgeClosingResult> {
            validate_query(q)?;
            c.require_bootstrap_binding(&q.binding)?;
            let child = self
                .child
                .as_mut()
                .ok_or("Original created child missing")?;
            let ticket = self
                .bridge_ticket
                .as_ref()
                .ok_or("Original bridge ticket missing")?;
            let observation = match &q.command {
                KeeperBridgeClosingCommand::Report { report } => {
                    if pid != child.identity.process_id || child.exited().map_err(error)? {
                        return Err(
                            "Closing Report requires the SAME live created child; no worker relay"
                                .into(),
                        );
                    }
                    let pin =
                        infrastructure::PinnedProcess::live(&child.identity).map_err(error)?;
                    pin.require_outside_job(&q.binding.job_name)
                        .map_err(error)?;
                    pin.require_outside_job(&ticket.excluded_job)
                        .map_err(error)?;
                    Some(
                        self.machine.record_closing(
                            report,
                            &q.binding,
                            ticket,
                            &child.identity,
                            (
                                r.owner_id
                                    .as_deref()
                                    .ok_or("Original keeper owner missing")?,
                                r.owner_epoch.ok_or("Original keeper epoch missing")?,
                                crate::journal::UPDATE_SCHEMA_VERSION,
                            ),
                        )?,
                    )
                }
                KeeperBridgeClosingCommand::Observe {
                    closing,
                    report_sha256,
                } => {
                    if pid == q.binding.worker.process_id {
                        c.require_bootstrap_peer(pid, &q.binding)?;
                    } else {
                        if pid != child.identity.process_id
                            || report_sha256.is_none()
                            || child.exited().map_err(error)?
                        {
                            return Err("Closing Observe requires the actual original worker or same live child/digest".into());
                        }
                        infrastructure::PinnedProcess::live(&child.identity)
                            .map_err(error)?
                            .require_live()
                            .map_err(error)?;
                    }
                    if let Some(status) = child.try_wait().map_err(error)? {
                        self.machine.observe_closing_exit(status.code());
                    }
                    self.machine
                        .observe_closing(closing, report_sha256.as_deref(), ticket)?
                }
            };
            Ok(KeeperBridgeClosingResult::Status {
                observation: observation.map(Box::new),
            })
        })();
        match result {
            Ok(result) => KeeperBridgeClosingResponse {
                keeper_bridge_closing_version: KEEPER_BRIDGE_CLOSING_CONTRACT,
                request_id: Some(q.request_id.clone()),
                result,
            },
            Err(message) => rejected(Some(q), message),
        }
    }
}
#[cfg(test)]
pub(super) mod tests;
