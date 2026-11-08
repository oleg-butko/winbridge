//! The old worker queries its actual original keeper; it never opens future SQL.
use super::*;

/// Live same-session evidence; a deserialized observation cannot construct it.
/// No V1 Start replay or SQL/callback authority is granted by this view.
pub struct OriginalBridgeClosingWitness<'a> {
    original: &'a BridgeLaunchAttempt,
    observation: &'a KeeperBridgeClosingObservation,
}
impl OriginalBridgeClosingWitness<'_> {
    pub fn observation(&self) -> &KeeperBridgeClosingObservation {
        self.observation
    }
    pub fn input(&self) -> &UpdaterBridgeBootstrap {
        self.original
            .files
            .input
            .as_ref()
            .expect("Held original input")
    }
    pub fn require_current(&self) -> Result<()> {
        self.original.closing_origin()?;
        let held = self
            .original
            .process
            .as_ref()
            .ok_or("Original created process pin missing")?;
        need(
            self.observation.normal_exit_observed
                && self.observation.reason.is_none()
                && &self.observation.report.creation.process == held.identity()
                && held.exited().map_err(|e| e.to_string())?,
            "Original child/keeper normal exit unconfirmed; no closing witness",
        )
    }
}
impl BridgeLaunchAttempt {
    fn closing_origin(&self) -> Result<KeeperCreationEvidence> {
        self.capture.require_original_processes()?;
        self.files.require_current()?;
        let e = self
            .files
            .input
            .as_ref()
            .ok_or("Original closing input missing")?;
        need(
            winbridge_platform::infrastructure::stamp(std::process::id())
                .map_err(|e| e.to_string())?
                == e.worker.process,
            "Closing observation requires the actual original worker",
        )?;
        let exchange = self
            .exchange
            .as_ref()
            .ok_or("Original closing exchange missing")?;
        let s = exchange
            .status
            .as_ref()
            .ok_or("Original created status missing")?;
        let held = self
            .process
            .as_ref()
            .ok_or("Original created child handle missing")?;
        let t = &exchange.ticket;
        need(
            exchange.start_attempted
                && self.files.ticket.as_ref() == Some(t)
                && s.process.as_ref() == Some(held.identity())
                && s.launch_id == e.launch_id
                && s.ticket_sha256 == crate::supervisor::keeper_launch::bridge_ticket_sha(t)?,
            "Closing cannot reconstruct an unknown original created child",
        )?;
        Ok(KeeperCreationEvidence {
            session_id: t.session_id.clone(),
            launch_id: t.launch_id.clone(),
            ticket_sha256: s.ticket_sha256.clone(),
            envelope_sha256: t.envelope.sha256.clone(),
            process: held.identity().clone(),
            expires_at_ms: t.startup_deadline_at_ms,
            image: t.image.clone(),
            config: t.config.clone(),
            excluded_job: t.excluded_job.clone(),
            predecessor: t.predecessor.clone(),
        })
    }
    pub fn closing_observation(&self) -> Option<&KeeperBridgeClosingObservation> {
        self.closing.observation()
    }
    pub fn original_closing_witness(&self) -> Result<OriginalBridgeClosingWitness<'_>> {
        let observation = self
            .closing
            .observation()
            .ok_or("No original keeper closing observation")?;
        let witness = OriginalBridgeClosingWitness {
            original: self,
            observation,
        };
        witness.require_current()?;
        Ok(witness)
    }
    pub async fn observe_abort_closing(
        &mut self,
        mut original: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let result = async {
            original()?;
            let creation = self.closing_origin()?;
            let e = self.files.input.as_ref().unwrap().clone();
            let abort = self
                .abort
                .binding()
                .cloned()
                .ok_or("Original abort was never issued")?;
            let challenge = self
                .cleanup
                .challenge()
                .cloned()
                .ok_or("Original cleanup challenge missing")?;
            let confirmation = self
                .cleanup
                .sent_worker_confirmation()
                .cloned()
                .ok_or("Original worker confirmation never issued")?;
            let q = KeeperBridgeClosingRequest {
                keeper_bridge_closing_version: KEEPER_BRIDGE_CLOSING_CONTRACT,
                request_id: uuid::Uuid::new_v4().to_string(),
                binding: e.keeper.clone(),
                command: KeeperBridgeClosingCommand::Observe {
                    closing: KeeperBridgeClosingBinding {
                        session_id: e.session_id.clone(),
                        launch_id: e.launch_id.clone(),
                        ticket_sha256: creation.ticket_sha256.clone(),
                        envelope_sha256: creation.envelope_sha256.clone(),
                        abort_request_id: abort.request_id.clone(),
                    },
                    report_sha256: self.closing.observation().map(|o| o.report_sha256.clone()),
                },
            };
            let response: KeeperBridgeClosingResponse =
                ipc::call(&self.endpoint, e.keeper.coordinator.process_id, &q)
                    .await
                    .map_err(|e| e.to_string())?;
            original()?;
            self.closing_origin()?;
            need(
                response.keeper_bridge_closing_version == KEEPER_BRIDGE_CLOSING_CONTRACT
                    && response.request_id.as_ref() == Some(&q.request_id),
                "Keeper closing changed response/correlation",
            )?;
            let KeeperBridgeClosingResult::Status { observation } = response.result else {
                return Err("Original keeper closing unavailable; retain attempt".into());
            };
            if let Some(o) = &observation {
                super::super::closing::validate_bridge_closing_observation(
                    &e,
                    &creation,
                    &abort,
                    &challenge,
                    &confirmation,
                    o,
                )?;
                if o.normal_exit_observed {
                    need(
                        self.process
                            .as_ref()
                            .unwrap()
                            .exited()
                            .map_err(|e| e.to_string())?,
                        "Keeper closing report preceded actual original child exit",
                    )?;
                }
            }
            self.closing.remember(observation.map(|o| *o))
        }
        .await;
        self.retain(result)
    }
}
