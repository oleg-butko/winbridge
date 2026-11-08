//! Creation authority remains in Actor's original child/slot. No SQLite reads.
use super::*;

pub(in crate::supervisor) fn rejected(
    q: Option<&KeeperCreationRequest>,
    message: impl Into<String>,
) -> KeeperCreationResponse {
    std::hint::black_box(KEEPER_CREATION_MARKER);
    KeeperCreationResponse {
        keeper_creation_version: KEEPER_CREATION_CONTRACT,
        request_id: q
            .filter(|q| uuid(&q.request_id))
            .map(|q| q.request_id.clone()),
        result: KeeperCreationResult::Rejected {
            message: message.into(),
        },
    }
}
#[cfg(any(windows, test))]
fn validate(q: &KeeperCreationRequest) -> Result<()> {
    if q.keeper_creation_version != KEEPER_CREATION_CONTRACT {
        return Err("Keeper creation contract unsupported".into());
    }
    super::super::keeper_probe::validate(&KeeperProbeRequest {
        keeper_probe_version: KEEPER_PROBE_CONTRACT,
        request_id: q.request_id.clone(),
        binding: q.binding.clone(),
    })
}
/// Data consistency only, before any physical callback. Child identity must be
/// supplied by the original Actor, never a request, PID lookup or saved row.
#[cfg(any(windows, test))]
pub(super) fn attestation(
    q: &KeeperCreationRequest,
    original: &KeeperBinding,
    pid: u32,
    t: &KeeperBridgeLaunchTicket,
    status: &KeeperLaunchStatus,
    child: &SupervisorProcess,
) -> Result<KeeperCreationEvidence> {
    validate(q)?;
    bridge::validate(t, original)?;
    let KeeperCreationCommand::Attest {
        session_id,
        launch_id,
        envelope_sha256,
        token_sha256,
    } = &q.command
    else {
        return Err("Created-child attestation expected".into());
    };
    if &q.binding != original
        || pid != child.process_id
        || child == &original.worker
        || child == &original.coordinator
        || !hash(&child.host_id)
        || child.host_id != original.worker.host_id
        || child.session_id != original.worker.session_id
        || !child
            .birth
            .parse::<u64>()
            .is_ok_and(|n| n > 0 && n.to_string() == child.birth)
        || session_id != &t.session_id
        || launch_id != &t.launch_id
        || envelope_sha256 != &t.envelope.sha256
        || token_sha256 != &sha256(t.token.as_bytes())
        || status.launch_id != t.launch_id
        || status.ticket_sha256 != bridge::ticket_sha(t)?
        || status.expires_at_ms != t.startup_deadline_at_ms
        || !matches!(
            status.phase,
            KeeperLaunchPhase::Created | KeeperLaunchPhase::ReadyConfirmed
        )
        || status.process.as_ref() != Some(child)
    {
        return Err("Creation attestation differs from the original retained Start/child".into());
    }
    Ok(KeeperCreationEvidence {
        session_id: t.session_id.clone(),
        launch_id: t.launch_id.clone(),
        ticket_sha256: status.ticket_sha256.clone(),
        envelope_sha256: t.envelope.sha256.clone(),
        process: child.clone(),
        expires_at_ms: t.startup_deadline_at_ms,
        image: t.image.clone(),
        config: t.config.clone(),
        excluded_job: t.excluded_job.clone(),
        predecessor: t.predecessor.clone(),
    })
}
#[cfg(windows)]
impl Actor {
    pub(in crate::supervisor) fn handle_creation(
        &self,
        c: &crate::activation::ActivationKeeperCustody,
        q: &KeeperCreationRequest,
        pid: u32,
    ) -> KeeperCreationResponse {
        std::hint::black_box(KEEPER_CREATION_MARKER);
        let result = (|| -> Result<KeeperCreationResult> {
            validate(q)?;
            match q.command {
                KeeperCreationCommand::Probe {} => {
                    c.require_bootstrap_peer(pid, &q.binding)?;
                    Ok(KeeperCreationResult::Available {})
                }
                KeeperCreationCommand::Attest { .. } => {
                    c.require_bootstrap_binding(&q.binding)?;
                    if self.machine.slot_contract
                        != Some(LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT))
                    {
                        return Err("No original bridge creation slot; no legacy fallback".into());
                    }
                    let child = self
                        .child
                        .as_ref()
                        .ok_or("Original created child missing")?;
                    let ticket = self
                        .bridge_ticket
                        .as_ref()
                        .ok_or("Original bridge ticket missing")?;
                    let status = self
                        .machine
                        .slot
                        .as_ref()
                        .ok_or("Original launch status missing")?;
                    let evidence = attestation(
                        q,
                        c.bootstrap_binding(),
                        pid,
                        ticket,
                        status,
                        &child.identity,
                    )?;
                    let pin =
                        infrastructure::PinnedProcess::live(&child.identity).map_err(error)?;
                    pin.require_outside_job(&q.binding.job_name)
                        .map_err(error)?;
                    pin.require_outside_job(&ticket.excluded_job)
                        .map_err(error)?;
                    Ok(KeeperCreationResult::Attested {
                        evidence: Box::new(evidence),
                    })
                }
            }
        })();
        match result {
            Ok(result) => KeeperCreationResponse {
                keeper_creation_version: KEEPER_CREATION_CONTRACT,
                request_id: Some(q.request_id.clone()),
                result,
            },
            Err(e) => rejected(Some(q), e),
        }
    }
}
#[cfg(test)]
mod tests;
