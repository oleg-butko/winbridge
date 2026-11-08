//! Only Actor's actual retained V2 child can obtain this metadata. No SQL read.
#[cfg(any(windows, test))]
use super::*;
#[cfg(any(windows, test))]
fn validate(q: &KeeperBridgeReentryCreationRequest) -> Result<()> {
    if q.keeper_bridge_reentry_creation_version != KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT {
        return Err("Unsupported V2 reentry creation contract".into());
    }
    super::super::super::keeper_probe::validate(&KeeperProbeRequest {
        keeper_probe_version: KEEPER_PROBE_CONTRACT,
        request_id: q.request_id.clone(),
        binding: q.binding.clone(),
    })
}
#[cfg(any(windows, test))]
pub(in crate::supervisor) fn rejected(
    q: Option<&KeeperBridgeReentryCreationRequest>,
    message: impl Into<String>,
) -> KeeperBridgeReentryCreationResponse {
    std::hint::black_box(KEEPER_BRIDGE_REENTRY_CREATION_MARKER);
    KeeperBridgeReentryCreationResponse {
        keeper_bridge_reentry_creation_version: KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT,
        request_id: q
            .filter(|q| uuid(&q.request_id))
            .map(|q| q.request_id.clone()),
        result: KeeperBridgeReentryCreationResult::Rejected {
            message: message.into(),
        },
    }
}
#[cfg(any(windows, test))]
fn attest(
    q: &KeeperBridgeReentryCreationRequest,
    b: &KeeperBinding,
    t: &KeeperBridgeReentryTicket,
    status: &KeeperBridgeReentryStatus,
    previous: &KeeperBridgeClosingReport,
    child: &SupervisorProcess,
    pid: u32,
) -> Result<KeeperBridgeReentryCreationEvidence> {
    validate(q)?;
    super::validate_ticket(t, b)?;
    let KeeperBridgeReentryCreationCommand::Attest {
        session_id,
        launch_id,
        envelope_sha256,
        token_sha256,
    } = &q.command
    else {
        return Err("Actual reentry child attestation expected".into());
    };
    let s = &status.launch;
    let launch = &t.launch;
    if &q.binding != b
        || pid != child.process_id
        || child == &b.worker
        || child == &b.coordinator
        || child.host_id != b.worker.host_id
        || !hash(&child.host_id)
        || child.session_id != b.worker.session_id
        || !child
            .birth
            .parse::<u64>()
            .is_ok_and(|n| n > 0 && n.to_string() == child.birth)
        || session_id != &launch.session_id
        || launch_id != &launch.launch_id
        || envelope_sha256 != &launch.envelope.sha256
        || token_sha256 != &sha256(launch.token.as_bytes())
        || s.launch_id != launch.launch_id
        || s.ticket_sha256 != keeper_bridge_reentry_ticket_sha256(t)?
        || s.expires_at_ms != launch.startup_deadline_at_ms
        || s.process.as_ref() != Some(child)
        || !matches!(
            s.phase,
            KeeperLaunchPhase::Created | KeeperLaunchPhase::ReadyConfirmed
        )
        || status.previous != t.previous
        || status.previous_report_sha256 != t.previous_report_sha256
        || previous.binding() != t.previous
        || keeper_bridge_closing_report_sha256(previous)? != t.previous_report_sha256
    {
        return Err(
            "Reentry creation differs from original slot/ticket/child/closing lineage".into(),
        );
    }
    Ok(KeeperBridgeReentryCreationEvidence {
        original_owner_id: previous.original_owner_id.clone(),
        original_owner_epoch: previous.original_owner_epoch,
        original_journal_schema: previous.original_journal_schema,
        reentry: status.clone(),
        creation: KeeperCreationEvidence {
            session_id: launch.session_id.clone(),
            launch_id: launch.launch_id.clone(),
            ticket_sha256: s.ticket_sha256.clone(),
            envelope_sha256: launch.envelope.sha256.clone(),
            process: child.clone(),
            expires_at_ms: launch.startup_deadline_at_ms,
            image: launch.image.clone(),
            config: launch.config.clone(),
            excluded_job: launch.excluded_job.clone(),
            predecessor: launch.predecessor.clone(),
        },
    })
}
#[cfg(windows)]
impl Actor {
    pub(in crate::supervisor) fn handle_reentry_creation(
        &self,
        r: &SupervisorRecord,
        c: &crate::activation::ActivationKeeperCustody,
        q: &KeeperBridgeReentryCreationRequest,
        pid: u32,
    ) -> KeeperBridgeReentryCreationResponse {
        std::hint::black_box(KEEPER_BRIDGE_REENTRY_CREATION_MARKER);
        let result = (|| -> Result<KeeperBridgeReentryCreationResult> {
            validate(q)?;
            if matches!(q.command, KeeperBridgeReentryCreationCommand::Probe {}) {
                c.require_bootstrap_peer(pid, &q.binding)?;
                return Ok(KeeperBridgeReentryCreationResult::Available {});
            }
            c.require_bootstrap_binding(&q.binding)?;
            if self.machine.slot_contract
                != Some(LaunchProtocol::Reentry(KEEPER_BRIDGE_REENTRY_CONTRACT))
            {
                return Err("No original V2 reentry slot; no V1 fallback".into());
            }
            let current = self
                .machine
                .reentry
                .current
                .as_ref()
                .ok_or("Original V2 ticket missing")?;
            let previous = &self
                .machine
                .reentry
                .retired
                .last()
                .ok_or("Original retired closure missing")?
                .report;
            if r.owner_id.as_ref() != Some(&previous.original_owner_id)
                || r.owner_epoch != Some(previous.original_owner_epoch)
                || crate::journal::UPDATE_SCHEMA_VERSION != previous.original_journal_schema
            {
                return Err("Original historical keeper owner/schema changed".into());
            }
            let child = self
                .child
                .as_ref()
                .ok_or("Original V2 created child missing")?;
            let status = self.machine.observe_reentry(
                &current.ticket.launch.launch_id,
                &keeper_bridge_reentry_ticket_sha256(&current.ticket)?,
            )?;
            let evidence = attest(
                q,
                c.bootstrap_binding(),
                &current.ticket,
                &status,
                previous,
                &child.identity,
                pid,
            )?;
            let pin = infrastructure::PinnedProcess::live(&child.identity).map_err(error)?;
            pin.require_outside_job(&q.binding.job_name)
                .map_err(error)?;
            pin.require_outside_job(&current.ticket.launch.excluded_job)
                .map_err(error)?;
            Ok(KeeperBridgeReentryCreationResult::Attested {
                evidence: Box::new(evidence),
            })
        })();
        match result {
            Ok(result) => KeeperBridgeReentryCreationResponse {
                keeper_bridge_reentry_creation_version: KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT,
                request_id: Some(q.request_id.clone()),
                result,
            },
            Err(e) => rejected(Some(q), e),
        }
    }
}
#[cfg(test)]
mod tests;

#[cfg(any(windows, test))]
impl Machine {
    pub(in crate::supervisor::keeper_launch) fn reentry_closing_v2_context(
        &self,
        b: &KeeperBinding,
        child: &SupervisorProcess,
        original: (&str, u64, u32),
        nonce: &str,
    ) -> Result<super::super::closing_v2::Context> {
        if self.slot_contract != Some(LaunchProtocol::Reentry(KEEPER_BRIDGE_REENTRY_CONTRACT)) {
            return Err("Original V2 slot missing".into());
        }
        let current = self
            .reentry
            .current
            .as_ref()
            .ok_or("Original V2 ticket missing")?;
        let previous = &self
            .reentry
            .retired
            .last()
            .ok_or("Original retired closure missing")?
            .report;
        if previous.original_owner_id != original.0
            || previous.original_owner_epoch != original.1
            || previous.original_journal_schema != original.2
        {
            return Err("Historical keeper owner/schema changed before V2 closing".into());
        }
        let t = &current.ticket;
        let launch = &t.launch;
        let q = KeeperBridgeReentryCreationRequest {
            keeper_bridge_reentry_creation_version: KEEPER_BRIDGE_REENTRY_CREATION_CONTRACT,
            request_id: nonce.into(),
            binding: b.clone(),
            command: KeeperBridgeReentryCreationCommand::Attest {
                session_id: launch.session_id.clone(),
                launch_id: launch.launch_id.clone(),
                envelope_sha256: launch.envelope.sha256.clone(),
                token_sha256: sha256(launch.token.as_bytes()),
            },
        };
        let status =
            self.observe_reentry(&launch.launch_id, &keeper_bridge_reentry_ticket_sha256(t)?)?;
        let evidence = attest(&q, b, t, &status, previous, child, child.process_id)?;
        let previous_update_id =
            current
                .owner
                .sql_closing
                .as_ref()
                .and_then(|r| match &r.subject {
                    KeeperBridgeClosingSubject::BeforeSourceAborted { update_id, .. } => {
                        Some(update_id.clone())
                    }
                    KeeperBridgeClosingSubject::NoSqlAttempt { .. } => None,
                });
        Ok(super::super::closing_v2::Context {
            creation: evidence.creation.clone(),
            origin: KeeperBridgeClosingOriginV2::Reentry {
                creation_sha256: keeper_bridge_reentry_creation_sha256(&evidence)?,
                previous: t.previous.clone(),
                previous_report_sha256: t.previous_report_sha256.clone(),
            },
            original: KeeperBridgeOwnerStampV2 {
                owner_id: original.0.into(),
                owner_epoch: original.1,
                journal_schema: original.2,
            },
            before: KeeperBridgeOwnerStampV2 {
                owner_id: current.owner.owner_id.clone(),
                owner_epoch: current.owner.owner_epoch,
                journal_schema: current.owner.journal_schema,
            },
            token_sha256: sha256(launch.token.as_bytes()),
            keeper_update_id: b.update_id.clone(),
            previous_update_id,
        })
    }
}
