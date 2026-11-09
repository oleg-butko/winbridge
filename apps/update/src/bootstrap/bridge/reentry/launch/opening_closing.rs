//! Original worker observes its original keeper, including after child exit.
use super::*;
impl ReentryLaunchAttempt {
    fn opening_closing_origin(
        &self,
        previous: &OriginalBridgeClosingWitness<'_>,
    ) -> Result<KeeperBridgeReentryCreationEvidence> {
        self.require_original(previous)?;
        let c = self
            .opening_cleanup
            .as_ref()
            .ok_or("Original opening client missing")?
            .creation();
        let held = self
            .process
            .as_ref()
            .ok_or("Original created process pin missing")?;
        let s = self
            .exchange
            .status
            .as_ref()
            .ok_or("Original Created status missing")?;
        need(
            self.exchange.attempted
                && s.launch.process.as_ref() == Some(held.identity())
                && c.creation.process == *held.identity()
                && s.launch.ticket_sha256 == c.creation.ticket_sha256
                && s.previous == self.exchange.input.previous
                && s.previous_report_sha256 == self.exchange.input.previous_report_sha256,
            "Opening closing lost its SAME created child/ticket/original lineage",
        )?;
        super::super::require_creation_data(
            &self.exchange.input,
            c,
            &self.exchange.ticket.launch.envelope.sha256,
            held.identity(),
        )?;
        Ok(c.clone())
    }
    pub async fn observe_opening_closing(
        &mut self,
        previous: &OriginalBridgeClosingWitness<'_>,
        confirmation: &UpdaterBridgeOpeningCleanupV2Confirmation,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            let c = self.opening_closing_origin(previous)?;
            let client = self.opening_cleanup.as_ref().unwrap();
            need(
                client.confirmation() == Some(confirmation),
                "Closing must carry SAME outside-issued worker confirmation",
            )?;
            let expected = super::super::opening_cleanup::report(
                &self.exchange.input,
                &c,
                client.challenge().ok_or("Original challenge missing")?,
                confirmation,
            )?;
            let digest = keeper_bridge_closing_v2_report_sha256(&expected)?;
            let q = KeeperBridgeClosingV2Request {
                keeper_bridge_closing_v2_version: KEEPER_BRIDGE_CLOSING_V2_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                binding: self.exchange.input.original.keeper.clone(),
                command: KeeperBridgeClosingV2Command::Observe {
                    closing: expected.binding(),
                    report_sha256: Some(digest.clone()),
                },
            };
            let response: KeeperBridgeClosingV2Response =
                ipc::call(&self.endpoint, q.binding.coordinator.process_id, &q)
                    .await
                    .map_err(|e| e.to_string())?;
            original()?;
            need(
                self.opening_closing_origin(previous)? == c,
                "Original closing creator changed across IPC",
            )?;
            need(
                response.keeper_bridge_closing_v2_version == KEEPER_BRIDGE_CLOSING_V2_CONTRACT
                    && response.request_id.as_ref() == Some(&q.request_id),
                "Opening closing reply changed version/correlation",
            )?;
            let KeeperBridgeClosingV2Result::Status { observation } = response.result else {
                return Err("Original keeper closing unconfirmed; retain SAME scope".into());
            };
            let Some(o) = observation else {
                need(
                    self.opening_closing.is_none(),
                    "Known original closing report disappeared",
                )?;
                return Ok(());
            };
            need(
                o.report == expected
                    && o.report_sha256 == digest
                    && o.reason.as_ref().is_none_or(|s| text(s, 4096))
                    && (!o.normal_exit_observed || o.reason.is_none()),
                "Opening closing changed original receipt/digest/exit",
            )?;
            need(
                self.opening_closing.as_ref().is_none_or(|first| {
                    first.report == o.report
                        && first.report_sha256 == o.report_sha256
                        && (!first.normal_exit_observed || o.normal_exit_observed)
                }),
                "Original closing observation changed or normal exit regressed",
            )?;
            if o.normal_exit_observed {
                need(
                    self.process
                        .as_ref()
                        .unwrap()
                        .exited()
                        .map_err(|e| e.to_string())?,
                    "Keeper reported normal exit before actual held child exited",
                )?;
            }
            self.opening_closing = Some(*o);
            Ok(())
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|s: &String| s.chars().take(1000).collect());
        result
    }
    pub fn opening_closing_observation(&self) -> Option<&KeeperBridgeClosingV2Observation> {
        self.opening_closing.as_ref()
    }
}
