//! Pure same-report memory only. Actual keeper IPC and original pins remain native.
use super::*;
#[cfg(any(windows, test))]
pub(super) struct ClosingClient {
    report: KeeperBridgeClosingReport,
    keeper: KeeperBinding,
    digest: String,
    issued: bool,
    acknowledged: bool,
}
#[cfg(any(windows, test))]
impl ClosingClient {
    pub(super) fn new(report: KeeperBridgeClosingReport, keeper: KeeperBinding) -> Result<Self> {
        let digest = keeper_bridge_closing_report_sha256(&report)?;
        Ok(Self {
            report,
            keeper,
            digest,
            issued: false,
            acknowledged: false,
        })
    }
    pub(super) fn report(&self) -> &KeeperBridgeClosingReport {
        &self.report
    }
    #[cfg(test)]
    pub(super) fn issued(&self) -> bool {
        self.issued
    }
    pub(super) fn acknowledged(&self) -> bool {
        self.acknowledged
    }
    pub(super) fn request(&mut self) -> KeeperBridgeClosingRequest {
        let command = if self.issued {
            KeeperBridgeClosingCommand::Observe {
                closing: self.report.binding(),
                report_sha256: Some(self.digest.clone()),
            }
        } else {
            self.issued = true; // BEFORE first await. The report/digest are already retained.
            KeeperBridgeClosingCommand::Report {
                report: Box::new(self.report.clone()),
            }
        };
        KeeperBridgeClosingRequest {
            keeper_bridge_closing_version: KEEPER_BRIDGE_CLOSING_CONTRACT,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: self.keeper.clone(),
            command,
        }
    }
    pub(super) fn accept(
        &mut self,
        q: &KeeperBridgeClosingRequest,
        response: KeeperBridgeClosingResponse,
    ) -> Result<()> {
        need(
            self.issued
                && q.binding == self.keeper
                && uuid(&q.request_id)
                && q.keeper_bridge_closing_version == KEEPER_BRIDGE_CLOSING_CONTRACT
                && response.keeper_bridge_closing_version == KEEPER_BRIDGE_CLOSING_CONTRACT
                && response.request_id.as_ref() == Some(&q.request_id),
            "Closing ACK changed version/original keeper/correlation",
        )?;
        let command = match &q.command {
            KeeperBridgeClosingCommand::Report { report } => report.as_ref() == &self.report,
            KeeperBridgeClosingCommand::Observe {
                closing,
                report_sha256,
            } => closing == &self.report.binding() && report_sha256.as_ref() == Some(&self.digest),
        };
        need(
            command,
            "Closing response is not for this SAME issued report",
        )?;
        let KeeperBridgeClosingResult::Status {
            observation: Some(observation),
        } = response.result
        else {
            return Err("Original keeper closing unconfirmed; retain SAME resources/report".into());
        };
        need(
            observation.report == self.report
                && observation.report_sha256 == self.digest
                && !observation.normal_exit_observed
                && observation.reason.is_none(),
            "Closing ACK changed report/receipts or claims this live process already exited",
        )?;
        self.acknowledged = true;
        Ok(())
    }
    pub(super) fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({"closingId":self.report.closing_id,"reportSha256":self.digest,
            "reportIssued":self.issued,"keeperAcknowledged":self.acknowledged})
    }
}
#[cfg(test)]
mod tests;

/// Data checks only. Native callers additionally retain the exact worker,
/// created-child and keeper process objects throughout the actual IPC.
pub fn validate_bridge_closing_observation(
    e: &UpdaterBridgeBootstrap,
    creation: &KeeperCreationEvidence,
    abort: &UpdaterBridgeAbortBinding,
    challenge: &UpdaterBridgeAbortCleanupChallenge,
    confirmation: &UpdaterBridgeAbortWorkerConfirmation,
    observation: &KeeperBridgeClosingObservation,
) -> Result<()> {
    super::abort_cleanup::validate_bridge_abort_cleanup_challenge(e, creation, abort, challenge)?;
    super::abort_cleanup::validate_bridge_abort_worker_confirmation(e, challenge, confirmation)?;
    let r = &observation.report;
    need(
        uuid(&r.closing_id)
            && r.closing_id != abort.request_id
            && r.closing_id != e.session_id
            && r.closing_id != e.launch_id
            && r.creation == *creation
            && r.abort == *abort
            && r.original_owner_id == e.keeper_owner_id
            && r.original_owner_epoch == e.keeper_owner_epoch
            && r.original_journal_schema == e.original_journal_schema
            && r.token_sha256 == e.token_sha256
            && observation.report_sha256 == keeper_bridge_closing_report_sha256(r)?
            && observation.reason.as_ref().is_none_or(|s| text(s, 4096))
            && (!observation.normal_exit_observed || observation.reason.is_none()),
        "Original closing observation changed creation/input/owner/schema/receipts",
    )?;
    match (&challenge.subject, &r.subject) {
        (
            UpdaterBridgeAbortCleanupSubject::NoSqlAttempt {},
            KeeperBridgeClosingSubject::NoSqlAttempt {
                worker_confirmation_sha256,
            },
        ) => need(
            worker_confirmation_sha256 == &updater_bridge_abort_cleanup_sha256(confirmation)?,
            "No-SQL closing changed the SAME original worker confirmation",
        ),
        (
            UpdaterBridgeAbortCleanupSubject::BeforeSource {
                update_id,
                owner_id,
                owner_epoch,
                updater_journal_schema,
                ..
            },
            KeeperBridgeClosingSubject::BeforeSourceAborted {
                update_id: u,
                owner_id: o,
                owner_epoch: ep,
                updater_journal_schema: s,
                abort_record_sha256,
                root_record_sha256,
                worker_confirmation_sha256,
            },
        ) => need(
            update_id == u
                && owner_id == o
                && owner_epoch == ep
                && updater_journal_schema == s
                && hash(abort_record_sha256, 64)
                && hash(root_record_sha256, 64)
                && worker_confirmation_sha256
                    == &updater_bridge_abort_cleanup_sha256(confirmation)?,
            "Original closing subject differs from worker's SAME challenge/confirmation",
        ),
        _ => Err(
            "No-SQL closing cannot invent a current DB owner or hide an issued SQL scope".into(),
        ),
    }
}

#[cfg(any(windows, test))]
#[derive(Default)]
pub(super) struct ClosingObserver {
    observation: Option<KeeperBridgeClosingObservation>,
}
#[cfg(any(windows, test))]
impl ClosingObserver {
    pub(super) fn observation(&self) -> Option<&KeeperBridgeClosingObservation> {
        self.observation.as_ref()
    }
    pub(super) fn remember(&mut self, next: Option<KeeperBridgeClosingObservation>) -> Result<()> {
        if let Some(old) = &self.observation {
            let next = next
                .as_ref()
                .ok_or("Known original closing observation regressed")?;
            need(
                next.report == old.report
                    && next.report_sha256 == old.report_sha256
                    && (!old.normal_exit_observed || next.normal_exit_observed)
                    && old
                        .reason
                        .as_ref()
                        .is_none_or(|reason| next.reason.as_ref() == Some(reason)),
                "Original closing report/exit/unknown outcome regressed or changed",
            )?;
        }
        self.observation = next;
        Ok(())
    }
}
