//! Direct original-child V2 closing. No SQL open, owner acquisition or launch.
#[cfg(any(windows, test))]
use super::*;
#[cfg(any(windows, test))]
mod data;
#[cfg(any(windows, test))]
pub(super) struct Context {
    pub(super) creation: KeeperCreationEvidence,
    pub(super) origin: KeeperBridgeClosingOriginV2,
    pub(super) original: KeeperBridgeOwnerStampV2,
    pub(super) before: KeeperBridgeOwnerStampV2,
    pub(super) token_sha256: String,
    pub(super) keeper_update_id: String,
    pub(super) previous_update_id: Option<String>,
}
#[cfg(any(windows, test))]
#[derive(Clone)]
pub(super) struct ClosingMemory {
    observation: KeeperBridgeClosingV2Observation,
}
#[cfg(any(windows, test))]
impl ClosingMemory {
    pub(super) fn observe_exit(&mut self, code: Option<i32>) {
        match code {
            Some(0) if self.observation.reason.is_none() => {
                self.observation.normal_exit_observed = true
            }
            Some(code) => {
                self.observation.reason = Some(format!(
                    "Original V2 closing child exited with code {code}; no normal closure"
                ))
            }
            None => {
                self.observation.reason =
                    Some("Original V2 closing child exit unknown; retain same slot".into())
            }
        }
    }
}
#[cfg(any(windows, test))]
pub(in crate::supervisor) fn rejected(
    q: Option<&KeeperBridgeClosingV2Request>,
    message: impl Into<String>,
) -> KeeperBridgeClosingV2Response {
    std::hint::black_box(KEEPER_BRIDGE_CLOSING_V2_MARKER);
    KeeperBridgeClosingV2Response {
        keeper_bridge_closing_v2_version: KEEPER_BRIDGE_CLOSING_V2_CONTRACT,
        request_id: q
            .filter(|q| uuid(&q.request_id))
            .map(|q| q.request_id.clone()),
        result: KeeperBridgeClosingV2Result::Rejected {
            message: message.into(),
        },
    }
}
#[cfg(any(windows, test))]
fn validate_request(q: &KeeperBridgeClosingV2Request) -> Result<()> {
    if q.keeper_bridge_closing_v2_version != KEEPER_BRIDGE_CLOSING_V2_CONTRACT
        || !uuid(&q.request_id)
    {
        return Err("Invalid V2 closing contract/correlation; no V1 fallback".into());
    }
    super::super::keeper_probe::validate(&KeeperProbeRequest {
        keeper_probe_version: KEEPER_PROBE_CONTRACT,
        request_id: q.request_id.clone(),
        binding: q.binding.clone(),
    })
}
#[cfg(any(windows, test))]
impl Machine {
    fn record_closing_v2(
        &mut self,
        r: &KeeperBridgeClosingV2Report,
        ctx: &Context,
    ) -> Result<KeeperBridgeClosingV2Observation> {
        if !matches!(
            self.slot_contract,
            Some(
                LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT)
                    | LaunchProtocol::Reentry(KEEPER_BRIDGE_REENTRY_CONTRACT)
            )
        ) || self.closing.is_some()
        {
            return Err(
                "V2 closing requires original bridge/reentry slot and no conflicting V1 report"
                    .into(),
            );
        }
        let s = self
            .slot
            .as_ref()
            .ok_or("Original created child slot missing")?;
        if s.process.as_ref() != Some(&ctx.creation.process)
            || s.launch_id != ctx.creation.launch_id
            || s.ticket_sha256 != ctx.creation.ticket_sha256
        {
            return Err("V2 closing context changed original slot/created child".into());
        }
        data::validate(r, ctx)?;
        if let Some(first) = &self.closing_v2 {
            if first.observation.report != *r {
                return Err("V2 closing report changed; retain first report".into());
            }
            return Ok(first.observation.clone());
        }
        let observation = KeeperBridgeClosingV2Observation {
            report: r.clone(),
            report_sha256: keeper_bridge_closing_v2_report_sha256(r)?,
            normal_exit_observed: false,
            reason: None,
        };
        // BEFORE ACK. No writer, child, OS lease, Job or slot is retired here.
        self.closing_v2 = Some(ClosingMemory {
            observation: observation.clone(),
        });
        Ok(observation)
    }
    fn observe_closing_v2(
        &self,
        b: &KeeperBridgeClosingBinding,
        wanted: Option<&str>,
        ctx: &Context,
    ) -> Result<Option<KeeperBridgeClosingV2Observation>> {
        if b.session_id != ctx.creation.session_id
            || b.launch_id != ctx.creation.launch_id
            || b.ticket_sha256 != ctx.creation.ticket_sha256
            || b.envelope_sha256 != ctx.creation.envelope_sha256
            || !uuid(&b.abort_request_id)
            || wanted.is_some_and(|h| !hash(h))
        {
            return Err("V2 closing observation changed original launch/abort/digest".into());
        }
        let Some(first) = &self.closing_v2 else {
            return Ok(None);
        };
        if first.observation.report.binding() != *b
            || wanted.is_some_and(|h| h != first.observation.report_sha256)
        {
            return Err("V2 closing observation is not the same issued report".into());
        }
        Ok(Some(first.observation.clone()))
    }
}
#[cfg(test)]
mod tests;

#[cfg(any(windows, test))]
impl Machine {
    fn closing_v2_context(
        &self,
        b: &KeeperBinding,
        t: Option<&KeeperBridgeLaunchTicket>,
        child: &SupervisorProcess,
        original: (&str, u64, u32),
        nonce: &str,
    ) -> Result<Context> {
        if self.slot_contract == Some(LaunchProtocol::Reentry(KEEPER_BRIDGE_REENTRY_CONTRACT)) {
            return self.reentry_closing_v2_context(b, child, original, nonce);
        }
        if self.slot_contract != Some(LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT)) {
            return Err("V2 closing cannot adopt a legacy or missing slot".into());
        }
        let t = t.ok_or("Original bridge ticket missing")?;
        let creation = creation::attestation(
            &KeeperCreationRequest {
                keeper_creation_version: KEEPER_CREATION_CONTRACT,
                request_id: nonce.into(),
                binding: b.clone(),
                command: KeeperCreationCommand::Attest {
                    session_id: t.session_id.clone(),
                    launch_id: t.launch_id.clone(),
                    envelope_sha256: t.envelope.sha256.clone(),
                    token_sha256: sha256(t.token.as_bytes()),
                },
            },
            b,
            child.process_id,
            t,
            self.slot.as_ref().ok_or("Original slot missing")?,
            child,
        )?;
        let original = KeeperBridgeOwnerStampV2 {
            owner_id: original.0.into(),
            owner_epoch: original.1,
            journal_schema: original.2,
        };
        Ok(Context {
            creation,
            origin: KeeperBridgeClosingOriginV2::Initial {},
            before: original.clone(),
            original,
            token_sha256: sha256(t.token.as_bytes()),
            keeper_update_id: b.update_id.clone(),
            previous_update_id: None,
        })
    }
}
#[cfg(windows)]
impl Actor {
    pub(in crate::supervisor) fn handle_closing_v2(
        &mut self,
        r: &SupervisorRecord,
        c: &crate::activation::ActivationKeeperCustody,
        q: &KeeperBridgeClosingV2Request,
        pid: u32,
    ) -> KeeperBridgeClosingV2Response {
        std::hint::black_box(KEEPER_BRIDGE_CLOSING_V2_MARKER);
        let result = (|| -> Result<KeeperBridgeClosingV2Result> {
            validate_request(q)?;
            c.require_bootstrap_binding(&q.binding)?;
            let child = self
                .child
                .as_mut()
                .ok_or("Original created child missing")?;
            let ctx = self.machine.closing_v2_context(
                &q.binding,
                self.bridge_ticket.as_deref(),
                &child.identity,
                (
                    r.owner_id
                        .as_deref()
                        .ok_or("Historical keeper owner missing")?,
                    r.owner_epoch.ok_or("Historical keeper epoch missing")?,
                    crate::journal::UPDATE_SCHEMA_VERSION,
                ),
                &q.request_id,
            )?;
            let observation = match &q.command {
                KeeperBridgeClosingV2Command::Report { report } => {
                    if pid != child.identity.process_id || child.exited().map_err(error)? {
                        return Err(
                            "V2 Report requires SAME live created child; no original-worker relay"
                                .into(),
                        );
                    }
                    let pin =
                        infrastructure::PinnedProcess::live(&child.identity).map_err(error)?;
                    pin.require_outside_job(&q.binding.job_name)
                        .map_err(error)?;
                    pin.require_outside_job(&ctx.creation.excluded_job)
                        .map_err(error)?;
                    let result = self.machine.record_closing_v2(report, &ctx)?;
                    pin.require_live().map_err(error)?;
                    Some(result)
                }
                KeeperBridgeClosingV2Command::Observe {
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
                            return Err(
                                "V2 Observe requires original worker or SAME live child/digest"
                                    .into(),
                            );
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
                        .observe_closing_v2(closing, report_sha256.as_deref(), &ctx)?
                }
            };
            Ok(KeeperBridgeClosingV2Result::Status {
                observation: observation.map(Box::new),
            })
        })();
        match result {
            Ok(result) => KeeperBridgeClosingV2Response {
                keeper_bridge_closing_v2_version: KEEPER_BRIDGE_CLOSING_V2_CONTRACT,
                request_id: Some(q.request_id.clone()),
                result,
            },
            Err(message) => rejected(Some(q), message),
        }
    }
}

#[cfg(all(test, windows))]
mod native_tests;
