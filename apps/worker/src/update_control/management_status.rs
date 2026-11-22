use std::time::Duration;
use winbridge_protocol::update::{
    DesktopSupervisorCommand, DesktopSupervisorPhase, DesktopSupervisorReply, ManagedUpdatePhase,
    ManagedUpdateView, UpdateDesktopMode, UpdatePhase,
};

pub(super) fn enter_phase(view: &mut ManagedUpdateView, phase: ManagedUpdatePhase) {
    view.phase = phase;
    view.coordinator = None;
    view.error = None;
}

pub(super) fn record_failure(
    view: &mut ManagedUpdateView,
    mode: UpdateDesktopMode,
    reason: String,
) {
    let message = match (view.phase, mode) {
        (ManagedUpdatePhase::PreparingDesktop, UpdateDesktopMode::SaveAndExit) => {
            format!("Сохранение и выход Desktop. {reason}")
        }
        (ManagedUpdatePhase::PreparingDesktop, UpdateDesktopMode::Headless) => {
            format!("Проверка закрытого Desktop. {reason}")
        }
        _ => reason,
    };
    view.phase = ManagedUpdatePhase::Indeterminate;
    view.error = Some(message.chars().take(2000).collect());
}

pub(super) fn historical_error(
    phase: Option<UpdatePhase>,
    journal_reason: Option<String>,
    saved_error: Option<String>,
) -> Option<String> {
    if matches!(
        phase,
        Some(
            UpdatePhase::Committed
                | UpdatePhase::Deferred
                | UpdatePhase::FailedBeforeCutover
                | UpdatePhase::ManualIntervention
        )
    ) {
        journal_reason.or(saved_error)
    } else {
        saved_error.or(journal_reason)
    }
}

pub(super) trait DesktopExitObserver: Send {
    fn exchange(
        &mut self,
        command: DesktopSupervisorCommand,
    ) -> impl std::future::Future<Output = Result<DesktopSupervisorReply, String>> + Send;
}

fn desktop_exit_delivery(reply: &DesktopSupervisorReply) -> Option<&str> {
    reply
        .outbox
        .as_ref()?
        .get("delivery")?
        .get("state")?
        .as_str()
}

/// Abort cannot pass an issued Exit until the original supervisor observes it.
/// Only its retained handles can settle the fact. No GUI command is dispatched.
pub(super) async fn reconcile_desktop_exit_before_abort(
    client: &mut impl DesktopExitObserver,
    request_id: &str,
) -> Result<(), String> {
    let observe = DesktopSupervisorCommand::Observe {
        request_id: request_id.into(),
    };
    let view = client.exchange(observe.clone()).await?;
    if !matches!(
        desktop_exit_delivery(&view),
        Some("exit_issued" | "exit_uncertain")
    ) {
        return Ok(());
    }
    if view.driver_active {
        return Err("Original Desktop Exit observation is still active; retain custody".into());
    }
    // This time budget is for reading the outcome of the original Exit only.
    tokio::time::timeout(Duration::from_secs(10), async {
        let issued = client
            .exchange(DesktopSupervisorCommand::ObserveExit {
                request_id: request_id.into(),
            })
            .await;
        let mut view = match issued {
            Ok(reply) => reply,
            Err(_) => client.exchange(observe.clone()).await?,
        };
        while view.driver_active {
            tokio::time::sleep(Duration::from_millis(100)).await;
            view = client.exchange(observe.clone()).await?;
        }
        if (view.phase == DesktopSupervisorPhase::Exited
            && view.exit_custody_held
            && view.error.is_none())
            && desktop_exit_delivery(&view) == Some("exited")
        {
            Ok(())
        } else {
            Err(view.error.unwrap_or_else(|| {
                "Original Desktop Exit is still unconfirmed; preserve the pre-cutover attempt"
                    .into()
            }))
        }
    })
    .await
    .map_err(|_| "Original Desktop Exit observation timed out; preserve custody".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use winbridge_protocol::update::{CoordinatorPhase, CoordinatorStatus};

    struct ScriptedObserver {
        responses: VecDeque<Result<DesktopSupervisorReply, String>>,
        commands: Vec<DesktopSupervisorCommand>,
    }
    impl DesktopExitObserver for ScriptedObserver {
        async fn exchange(
            &mut self,
            command: DesktopSupervisorCommand,
        ) -> Result<DesktopSupervisorReply, String> {
            self.commands.push(command);
            self.responses.pop_front().expect("No unexpected command")
        }
    }
    #[tokio::test]
    async fn abort_reconciles_one_original_exit_and_requires_confirmed_custody() {
        use DesktopSupervisorCommand::{Observe, ObserveExit};
        let id = uuid::Uuid::new_v4().to_string();
        let pending = DesktopSupervisorReply {
            desktop_supervisor_version: 1,
            launch_id: uuid::Uuid::new_v4().to_string(),
            request_id: id.clone(),
            phase: DesktopSupervisorPhase::Indeterminate,
            driver_active: false,
            exit_custody_held: false,
            outbox: Some(serde_json::json!({"delivery":{"state":"exit_uncertain"}})),
            error: Some("Original Exit ACK was lost".into()),
        };
        for original_custody in [false, true] {
            let observed = DesktopSupervisorReply {
                phase: DesktopSupervisorPhase::Exited,
                outbox: Some(serde_json::json!({"delivery":{"state":"exited"}})),
                exit_custody_held: original_custody,
                error: None,
                ..pending.clone()
            };
            let mut observer = ScriptedObserver {
                responses: [
                    Ok(pending.clone()),
                    Err("Observation ACK was lost".into()),
                    Ok(observed),
                ]
                .into(),
                commands: Vec::new(),
            };
            let outcome = reconcile_desktop_exit_before_abort(&mut observer, &id).await;
            assert_eq!(outcome.is_ok(), original_custody);
            assert_eq!(
                observer.commands,
                [
                    Observe {
                        request_id: id.clone()
                    },
                    ObserveExit {
                        request_id: id.clone()
                    },
                    Observe {
                        request_id: id.clone()
                    },
                ]
            );
        }
        for driver_active in [false, true] {
            let mut observer = ScriptedObserver {
                responses: [Ok(DesktopSupervisorReply {
                    driver_active,
                    outbox: if driver_active {
                        pending.outbox.clone()
                    } else {
                        Some(serde_json::json!({"delivery":{"state":"saved"}}))
                    },
                    ..pending.clone()
                })]
                .into(),
                commands: Vec::new(),
            };
            assert_eq!(
                reconcile_desktop_exit_before_abort(&mut observer, &id)
                    .await
                    .is_ok(),
                !driver_active,
            );
            assert_eq!(
                observer.commands,
                [Observe {
                    request_id: id.clone()
                }]
            );
        }
    }

    #[test]
    fn desktop_handoff_drops_old_candidate_status_and_records_the_failed_step() {
        let mut view = ManagedUpdateView {
            key: "original-key".into(),
            phase: ManagedUpdatePhase::PreparingCandidate,
            update: None,
            coordinator: Some(CoordinatorStatus {
                phase: CoordinatorPhase::Prepared,
                stage: Some("checking-production-support".into()),
                error: None,
            }),
            elapsed_ms: 0,
            error: Some("Old progress error".into()),
        };
        enter_phase(&mut view, ManagedUpdatePhase::PreparingDesktop);
        assert_eq!(view.phase, ManagedUpdatePhase::PreparingDesktop);
        assert!(view.coordinator.is_none());
        assert!(view.error.is_none());

        record_failure(
            &mut view,
            UpdateDesktopMode::SaveAndExit,
            "Exit unconfirmed".into(),
        );
        assert_eq!(view.phase, ManagedUpdatePhase::Indeterminate);
        assert_eq!(
            view.error.as_deref(),
            Some("Сохранение и выход Desktop. Exit unconfirmed")
        );
        assert!(view.coordinator.is_none());

        enter_phase(&mut view, ManagedUpdatePhase::Aborted);
        assert!(view.error.is_none());
    }

    #[test]
    fn historical_desktop_failure_beats_progress_but_keeps_newer_terminal_outcomes() {
        let saved = Some("Exit unconfirmed".to_owned());
        let progress = Some("Candidate verified".to_owned());
        assert_eq!(
            historical_error(
                Some(UpdatePhase::CandidateVerified),
                progress.clone(),
                saved.clone()
            ),
            saved
        );
        assert_eq!(
            historical_error(Some(UpdatePhase::CandidateVerified), progress.clone(), None),
            progress
        );
        for terminal in [
            UpdatePhase::Deferred,
            UpdatePhase::FailedBeforeCutover,
            UpdatePhase::ManualIntervention,
        ] {
            let reason = Some("Final journal outcome".to_owned());
            assert_eq!(
                historical_error(Some(terminal), reason.clone(), saved.clone()),
                reason
            );
        }
        assert_eq!(historical_error(None, None, saved.clone()), saved);
    }
}
