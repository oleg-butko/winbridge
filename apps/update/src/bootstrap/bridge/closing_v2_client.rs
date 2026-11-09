//! Pure same-report memory only. Actual keeper IPC and original pins remain native.
use super::*;
#[cfg(any(windows, test))]
pub(super) struct ClosingV2Client {
    report: KeeperBridgeClosingV2Report,
    keeper: KeeperBinding,
    digest: String,
    issued: bool,
    acknowledged: bool,
}
#[cfg(any(windows, test))]
impl ClosingV2Client {
    pub(super) fn new(report: KeeperBridgeClosingV2Report, keeper: KeeperBinding) -> Result<Self> {
        let digest = keeper_bridge_closing_v2_report_sha256(&report)?;
        Ok(Self {
            report,
            keeper,
            digest,
            issued: false,
            acknowledged: false,
        })
    }
    pub(super) fn report(&self) -> &KeeperBridgeClosingV2Report {
        &self.report
    }
    #[cfg(test)]
    pub(super) fn issued(&self) -> bool {
        self.issued
    }
    pub(super) fn acknowledged(&self) -> bool {
        self.acknowledged
    }
    pub(super) fn request(&mut self) -> KeeperBridgeClosingV2Request {
        let command = if self.issued {
            KeeperBridgeClosingV2Command::Observe {
                closing: self.report.binding(),
                report_sha256: Some(self.digest.clone()),
            }
        } else {
            self.issued = true; // BEFORE first await. The report/digest are already retained.
            KeeperBridgeClosingV2Command::Report {
                report: Box::new(self.report.clone()),
            }
        };
        KeeperBridgeClosingV2Request {
            keeper_bridge_closing_v2_version: KEEPER_BRIDGE_CLOSING_V2_CONTRACT,
            request_id: uuid::Uuid::new_v4().to_string(),
            binding: self.keeper.clone(),
            command,
        }
    }
    pub(super) fn accept(
        &mut self,
        q: &KeeperBridgeClosingV2Request,
        response: KeeperBridgeClosingV2Response,
    ) -> Result<()> {
        need(
            self.issued
                && q.binding == self.keeper
                && uuid(&q.request_id)
                && q.keeper_bridge_closing_v2_version == KEEPER_BRIDGE_CLOSING_V2_CONTRACT
                && response.keeper_bridge_closing_v2_version == KEEPER_BRIDGE_CLOSING_V2_CONTRACT
                && response.request_id.as_ref() == Some(&q.request_id),
            "Closing ACK changed version/original keeper/correlation",
        )?;
        let command = match &q.command {
            KeeperBridgeClosingV2Command::Report { report } => report.as_ref() == &self.report,
            KeeperBridgeClosingV2Command::Observe {
                closing,
                report_sha256,
            } => closing == &self.report.binding() && report_sha256.as_ref() == Some(&self.digest),
        };
        need(
            command,
            "Closing response is not for this SAME issued report",
        )?;
        let KeeperBridgeClosingV2Result::Status {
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
