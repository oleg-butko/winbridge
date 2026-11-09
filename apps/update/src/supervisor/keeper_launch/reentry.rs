//! Original keeper owns lineage and retired correlations; never reads SQL.
#[cfg(any(windows, test))]
use super::*;
pub(super) mod creation;

#[cfg(any(windows, test))]
pub(in crate::supervisor) use self::creation::rejected as reject_creation;

#[cfg(any(windows, test))]
#[derive(Default)]
pub(super) struct Ledger {
    retired: Vec<Retired>,
    current: Option<Current>,
}
#[cfg(any(windows, test))]
struct Current {
    ticket: KeeperBridgeReentryTicket,
    owner: KeeperBridgeCurrentOwner,
}
#[cfg(any(windows, test))]
struct Retired {
    status: KeeperLaunchStatus,
    report: KeeperBridgeClosingReport,
    reentry: Option<Current>,
}
#[cfg(any(windows, test))]
fn validate_request(q: &KeeperBridgeReentryRequest) -> Result<()> {
    if q.keeper_bridge_reentry_version != KEEPER_BRIDGE_REENTRY_CONTRACT || !uuid(&q.request_id) {
        return Err("Invalid reentry version/correlation".into());
    }
    super::super::keeper_probe::validate(&KeeperProbeRequest {
        keeper_probe_version: KEEPER_PROBE_CONTRACT,
        request_id: q.request_id.clone(),
        binding: q.binding.clone(),
    })
}
#[cfg(any(windows, test))]
fn validate_ticket(t: &KeeperBridgeReentryTicket, b: &KeeperBinding) -> Result<()> {
    bridge::validate(&t.launch, b)?;
    if !hash(&t.previous_report_sha256)
        || !uuid(&t.previous.abort_request_id)
        || !uuid(&t.previous.session_id)
        || !uuid(&t.previous.launch_id)
        || !hash(&t.previous.ticket_sha256)
        || !hash(&t.previous.envelope_sha256)
        || t.launch.session_id == t.previous.session_id
        || t.launch.launch_id == t.previous.launch_id
    {
        return Err("Reentry ticket changed correlation or reuses the previous attempt".into());
    }
    Ok(())
}
#[cfg(any(windows, test))]
fn status(s: &KeeperLaunchStatus, c: &Current) -> KeeperBridgeReentryStatus {
    KeeperBridgeReentryStatus {
        launch: s.clone(),
        previous: c.ticket.previous.clone(),
        previous_report_sha256: c.ticket.previous_report_sha256.clone(),
        current_owner: c.owner.clone(),
    }
}
#[cfg(any(windows, test))]
impl Machine {
    fn reentry_replay(
        &self,
        t: &KeeperBridgeReentryTicket,
    ) -> Result<Option<KeeperBridgeReentryStatus>> {
        for old in &self.reentry.retired {
            if old.status.launch_id == t.launch.launch_id {
                return match &old.reentry {
                    Some(c) if c.ticket == *t => Ok(Some(status(&old.status, c))),
                    _ => Err("Retired launch correlation cannot create another child".into()),
                };
            }
        }
        if let Some(c) = &self.reentry.current {
            if c.ticket.launch.launch_id == t.launch.launch_id {
                if c.ticket != *t {
                    return Err("Original reentry ticket changed; observe SAME attempt".into());
                }
                return Ok(Some(status(
                    self.slot.as_ref().ok_or("Original reentry slot missing")?,
                    c,
                )));
            }
        }
        Ok(None)
    }
    fn reentry_owner(
        &self,
        t: &KeeperBridgeReentryTicket,
        original: (&str, u64, u32),
    ) -> Result<KeeperBridgeCurrentOwner> {
        let s = self
            .slot
            .as_ref()
            .ok_or("No original created slot to close")?;
        let o = self
            .closing
            .as_ref()
            .ok_or("No direct original closing report")?
            .observation();
        let r = &o.report;
        if !o.normal_exit_observed
            || o.reason.is_some()
            || r.binding() != t.previous
            || o.report_sha256 != t.previous_report_sha256
            || keeper_bridge_closing_report_sha256(r)? != o.report_sha256
            || s.launch_id != r.creation.launch_id
            || s.ticket_sha256 != r.creation.ticket_sha256
            || s.process.as_ref() != Some(&r.creation.process)
            || r.original_owner_id != original.0
            || r.original_owner_epoch != original.1
            || r.original_journal_schema != original.2
        {
            return Err(
                "Reentry requires exact original normal closure and historical parent".into(),
            );
        }
        let before = match &self.reentry.current {
            Some(c)
                if self.slot_contract
                    == Some(LaunchProtocol::Reentry(KEEPER_BRIDGE_REENTRY_CONTRACT)) =>
            {
                c.owner.clone()
            }
            None if self.slot_contract
                == Some(LaunchProtocol::Bridge(KEEPER_BRIDGE_LAUNCH_CONTRACT)) =>
            {
                KeeperBridgeCurrentOwner {
                    owner_id: original.0.into(),
                    owner_epoch: original.1,
                    journal_schema: original.2,
                    sql_closing: None,
                }
            }
            _ => return Err("Reentry cannot adopt a legacy or unknown slot".into()),
        };
        if !uuid(&before.owner_id)
            || !(1..=winbridge_core::update::MAX_UPDATE_COUNTER).contains(&before.owner_epoch)
            || !(25..=i32::MAX as u32).contains(&before.journal_schema)
        {
            return Err("Original current-owner lineage invalid".into());
        }
        match &r.subject {
            KeeperBridgeClosingSubject::NoSqlAttempt {
                worker_confirmation_sha256,
            } => {
                if !hash(worker_confirmation_sha256) {
                    return Err("No-SQL closing has no same worker confirmation".into());
                }
                // Preserve the last actually closed SQL owner, including its receipts.
                Ok(before)
            }
            KeeperBridgeClosingSubject::BeforeSourceAborted {
                update_id,
                owner_id,
                owner_epoch,
                updater_journal_schema,
                abort_record_sha256,
                root_record_sha256,
                worker_confirmation_sha256,
            } => {
                let next = before.owner_epoch.checked_add(
                    if *updater_journal_schema == before.journal_schema {
                        1
                    } else {
                        2
                    },
                );
                if !uuid(update_id)
                    || !uuid(owner_id)
                    || owner_id == &before.owner_id
                    || Some(*owner_epoch) != next
                    || *owner_epoch > winbridge_core::update::MAX_UPDATE_COUNTER
                    || !(before.journal_schema..=i32::MAX as u32).contains(updater_journal_schema)
                    || !hash(abort_record_sha256)
                    || !hash(root_record_sha256)
                    || !hash(worker_confirmation_sha256)
                {
                    return Err("Closing does not advance the actual current-owner lineage".into());
                }
                Ok(KeeperBridgeCurrentOwner {
                    owner_id: owner_id.clone(),
                    owner_epoch: *owner_epoch,
                    journal_schema: *updater_journal_schema,
                    sql_closing: Some(Box::new(r.clone())),
                })
            }
        }
    }
    fn start_reentry(
        &mut self,
        b: &KeeperBinding,
        t: &KeeperBridgeReentryTicket,
        original: (&str, u64, u32),
        at: u64,
        create: impl FnOnce() -> std::result::Result<SupervisorProcess, CreationFailure>,
    ) -> Result<KeeperBridgeReentryStatus> {
        validate_ticket(t, b)?;
        if let Some(s) = self.reentry_replay(t)? {
            return Ok(s);
        }
        if !(t.launch.prepared_at_ms..t.launch.startup_deadline_at_ms).contains(&at) {
            return Err("New reentry startup deadline expired; old closure retained".into());
        }
        let owner = self.reentry_owner(t, original)?;
        let prior = self.closing.as_ref().unwrap().observation().report.clone();
        let requested = [t.launch.session_id.as_str(), t.launch.launch_id.as_str()];
        let aliases = |r: &KeeperBridgeClosingReport| {
            [
                r.creation.session_id.as_str(),
                r.creation.launch_id.as_str(),
                r.abort.request_id.as_str(),
                r.closing_id.as_str(),
            ]
            .iter()
            .any(|id| requested.contains(id))
        };
        if aliases(&prior) || self.reentry.retired.iter().any(|v| aliases(&v.report)) {
            return Err("Reentry reuses a retired session/launch/abort/closing correlation".into());
        }
        let fingerprint = keeper_bridge_reentry_ticket_sha256(t)?;
        // Archive and reset BEFORE reserve/create. Even a failed/unknown creation
        // cannot resurrect old Ready or make a retired correlation available.
        let mut old_status = self.slot.take().unwrap();
        old_status.phase = KeeperLaunchPhase::Exited;
        old_status.reason = Some("Original bridge closed normally before versioned reentry".into());
        self.reentry.retired.push(Retired {
            status: old_status,
            report: prior,
            reentry: self.reentry.current.take(),
        });
        self.slot_contract = None;
        self.successor_confirmed = false;
        self.closing = None;
        self.reentry.current = Some(Current {
            ticket: t.clone(),
            owner,
        });
        let s = self.reserve(
            &t.launch.launch_id,
            fingerprint,
            LaunchProtocol::Reentry(KEEPER_BRIDGE_REENTRY_CONTRACT),
            t.launch.prepared_at_ms..t.launch.startup_deadline_at_ms,
            at,
            create,
        )?;
        Ok(status(&s, self.reentry.current.as_ref().unwrap()))
    }
    fn observe_reentry(&self, id: &str, sha: &str) -> Result<KeeperBridgeReentryStatus> {
        if !uuid(id) || !hash(sha) {
            return Err("Invalid reentry observation correlation".into());
        }
        if let Some(old) = self
            .reentry
            .retired
            .iter()
            .find(|v| v.status.launch_id == id)
        {
            if old.status.ticket_sha256 != sha {
                return Err("Retired reentry fingerprint changed".into());
            }
            return old
                .reentry
                .as_ref()
                .map(|c| status(&old.status, c))
                .ok_or("Original V1 slot is not a V2 reentry".into());
        }
        let c = self
            .reentry
            .current
            .as_ref()
            .ok_or("No original reentry attempt")?;
        if self.slot_contract != Some(LaunchProtocol::Reentry(KEEPER_BRIDGE_REENTRY_CONTRACT)) {
            return Err("Original reentry contract changed".into());
        }
        Ok(status(&self.observe(id, sha)?, c))
    }
}

#[cfg(any(windows, test))]
pub(in crate::supervisor) fn rejected(
    q: Option<&KeeperBridgeReentryRequest>,
    message: impl Into<String>,
) -> KeeperBridgeReentryResponse {
    std::hint::black_box(KEEPER_BRIDGE_REENTRY_MARKER);
    KeeperBridgeReentryResponse {
        keeper_bridge_reentry_version: KEEPER_BRIDGE_REENTRY_CONTRACT,
        request_id: q
            .filter(|q| uuid(&q.request_id))
            .map(|q| q.request_id.clone()),
        result: KeeperBridgeReentryResult::Rejected {
            message: message.into(),
        },
    }
}
#[cfg(windows)]
impl Actor {
    pub(in crate::supervisor) fn handle_reentry(
        &mut self,
        r: &SupervisorRecord,
        c: &crate::activation::ActivationKeeperCustody,
        q: &KeeperBridgeReentryRequest,
        pid: u32,
    ) -> KeeperBridgeReentryResponse {
        std::hint::black_box(KEEPER_BRIDGE_REENTRY_MARKER);
        let result = (|| -> Result<KeeperBridgeReentryStatus> {
            validate_request(q)?;
            c.require_bootstrap_peer(pid, &q.binding)?;
            match &q.command {
                KeeperBridgeReentryCommand::Observe {
                    launch_id,
                    ticket_sha256,
                } => self.machine.observe_reentry(launch_id, ticket_sha256),
                KeeperBridgeReentryCommand::Start { ticket } => {
                    validate_ticket(ticket, &q.binding)?;
                    if let Some(s) = self.machine.reentry_replay(ticket)? {
                        return Ok(s);
                    }
                    let child = self
                        .child
                        .as_mut()
                        .ok_or("Original created handle missing")?;
                    let closed = child
                        .try_wait()
                        .map_err(error)?
                        .ok_or("Original child exit is unknown")?;
                    if closed.code() != Some(0) {
                        return Err("Original child did not exit normally".into());
                    }
                    let o = self
                        .machine
                        .closing
                        .as_ref()
                        .ok_or("Original direct closing report missing")?
                        .observation();
                    if child.identity != o.report.creation.process {
                        return Err("Closing child is not the retained original handle".into());
                    }
                    self.machine.observe_closing_exit(closed.code());
                    let current_schema = self
                        .machine
                        .reentry_owner(
                            ticket,
                            (
                                r.owner_id.as_deref().ok_or("Historical owner missing")?,
                                r.owner_epoch.ok_or("Historical epoch missing")?,
                                crate::journal::UPDATE_SCHEMA_VERSION,
                            ),
                        )?
                        .journal_schema;
                    let child = &mut self.child;
                    let retired = &mut self.retired_children;
                    let bridge_ticket = &mut self.bridge_ticket;
                    let excluded = &mut self.excluded_job;
                    self.machine.start_reentry(
                        &q.binding,
                        ticket,
                        (
                            r.owner_id.as_deref().ok_or("Historical owner missing")?,
                            r.owner_epoch.ok_or("Historical epoch missing")?,
                            crate::journal::UPDATE_SCHEMA_VERSION,
                        ),
                        now()?,
                        || {
                            retired.push(child.take().expect("Checked original child"));
                            *bridge_ticket = None;
                            let made = bridge::create_reentry(
                                r,
                                c,
                                &q.binding,
                                &ticket.launch,
                                pid,
                                current_schema,
                            )?;
                            let p = made.identity.clone();
                            *child = Some(made);
                            *excluded = Some(ticket.launch.excluded_job.clone());
                            Ok(p)
                        },
                    )
                }
            }
        })();
        match result {
            Ok(status) => KeeperBridgeReentryResponse {
                keeper_bridge_reentry_version: KEEPER_BRIDGE_REENTRY_CONTRACT,
                request_id: Some(q.request_id.clone()),
                result: KeeperBridgeReentryResult::Status {
                    status: Box::new(status),
                },
            },
            Err(e) => rejected(Some(q), e),
        }
    }
}
#[cfg(test)]
pub(super) mod tests;
