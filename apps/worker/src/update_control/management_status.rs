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

/// Bound the worker's wait for a disposition. The supervisor owns the original
/// operation and its deadline even if management stops observing it.
pub(super) async fn wait_for_desktop_disposition(
    budget: Duration,
    observation: impl std::future::Future<Output = Result<(), String>>,
) -> Result<(), String> {
    tokio::time::timeout(budget, observation)
        .await
        .map_err(|_| "Нет подтверждения состояния Desktop от исходного supervisor. Проверьте статус этого обновления.".to_string())?
}

#[cfg(windows)]
pub(super) fn has_pending_desktop_exit(
    directory: &std::path::Path,
    update_id: &str,
) -> Result<bool, String> {
    use winbridge_update::{desktop_exit::DesktopExitDelivery, journal::UpdateJournal};

    Ok(UpdateJournal::inspect_desktop_exit(directory, update_id)
        .map_err(|error| error.to_string())?
        .is_some_and(|record| {
            matches!(
                record.delivery,
                DesktopExitDelivery::ExitIssued { .. } | DesktopExitDelivery::ExitUncertain { .. }
            )
        }))
}

fn desktop_exit_delivery(reply: &DesktopSupervisorReply) -> Option<&str> {
    reply
        .outbox
        .as_ref()?
        .get("delivery")?
        .get("state")?
        .as_str()
}

pub(super) fn exit_confirmed(reply: &DesktopSupervisorReply) -> bool {
    reply.phase == DesktopSupervisorPhase::Exited
        && reply.exit_custody_held
        && !reply.driver_active
        && reply.error.is_none()
        && desktop_exit_delivery(reply) == Some("exited")
}

fn unconfirmed_exit(reply: DesktopSupervisorReply) -> String {
    reply.error.unwrap_or_else(|| {
        "Original Desktop Exit is still unconfirmed; preserve the pre-cutover attempt".into()
    })
}

/// Abort cannot pass an issued Exit until the original supervisor observes it.
/// The caller has already read an issued or uncertain Exit in the journal.
/// Only its retained handles can settle the fact. No GUI command is dispatched.
pub(super) async fn reconcile_desktop_exit_before_abort(
    client: &mut impl DesktopExitObserver,
    request_id: &str,
) -> Result<(), String> {
    let observe = DesktopSupervisorCommand::Observe {
        request_id: request_id.into(),
    };
    let view = client.exchange(observe.clone()).await?;
    if exit_confirmed(&view) {
        return Ok(());
    }
    if !matches!(
        desktop_exit_delivery(&view),
        Some("exit_issued" | "exit_uncertain")
    ) {
        return Err(unconfirmed_exit(view));
    }
    if view.driver_active {
        return Err("Original Desktop Exit observation is still active; retain custody".into());
    }
    // This time budget is for reading the outcome of the original Exit only.
    // Allow a full ObserveExit exchange, a status read after a lost ACK,
    // and a final poll. This never extends the original Save/Exit deadline.
    let budget = winbridge_transport::supervisor::CONTROL_TIMEOUT * 3;
    tokio::time::timeout(budget, async {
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
        if exit_confirmed(&view) {
            Ok(())
        } else {
            Err(unconfirmed_exit(view))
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

    #[tokio::test]
    async fn desktop_disposition_preserves_a_reported_failure_and_bounds_a_stalled_observation() {
        let failure = "Original Desktop command rejected".to_string();
        assert_eq!(
            wait_for_desktop_disposition(Duration::from_secs(1), async { Err(failure.clone()) })
                .await,
            Err(failure)
        );
        let stalled =
            wait_for_desktop_disposition(Duration::from_millis(1), std::future::pending())
                .await
                .unwrap_err();
        let mut view = ManagedUpdateView {
            key: "original-key".into(),
            phase: ManagedUpdatePhase::PreparingDesktop,
            update: None,
            coordinator: None,
            elapsed_ms: 0,
            error: None,
        };
        record_failure(&mut view, UpdateDesktopMode::SaveAndExit, stalled);
        assert_eq!(view.phase, ManagedUpdatePhase::Indeterminate);
        assert_eq!(view.key, "original-key");
        assert!(view
            .error
            .unwrap()
            .contains("Нет подтверждения состояния Desktop"));
    }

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
    async fn slow_exit_observation_keeps_the_original_request() {
        struct SlowObserver(ScriptedObserver);
        impl DesktopExitObserver for SlowObserver {
            async fn exchange(
                &mut self,
                command: DesktopSupervisorCommand,
            ) -> Result<DesktopSupervisorReply, String> {
                if matches!(command, DesktopSupervisorCommand::ObserveExit { .. }) {
                    tokio::time::sleep(Duration::from_secs(11)).await;
                }
                self.0.exchange(command).await
            }
        }
        let id = uuid::Uuid::new_v4().to_string();
        let pending = DesktopSupervisorReply {
            desktop_supervisor_version: 1,
            launch_id: uuid::Uuid::new_v4().to_string(),
            request_id: id.clone(),
            phase: DesktopSupervisorPhase::Indeterminate,
            driver_active: false,
            exit_custody_held: false,
            outbox: Some(serde_json::json!({"delivery":{"state":"exit_uncertain"}})),
            error: None,
        };
        let exited = DesktopSupervisorReply {
            phase: DesktopSupervisorPhase::Exited,
            exit_custody_held: true,
            outbox: Some(serde_json::json!({"delivery":{"state":"exited"}})),
            ..pending.clone()
        };
        let mut observer = SlowObserver(ScriptedObserver {
            responses: [Ok(pending), Ok(exited)].into(),
            commands: vec![],
        });
        reconcile_desktop_exit_before_abort(&mut observer, &id)
            .await
            .unwrap();
        assert_eq!(
            observer.0.commands,
            [
                DesktopSupervisorCommand::Observe {
                    request_id: id.clone()
                },
                DesktopSupervisorCommand::ObserveExit { request_id: id },
            ]
        );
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
        let mut observer = ScriptedObserver {
            responses: [Ok(DesktopSupervisorReply {
                driver_active: true,
                ..pending
            })]
            .into(),
            commands: Vec::new(),
        };
        assert!(reconcile_desktop_exit_before_abort(&mut observer, &id)
            .await
            .is_err());
        assert_eq!(observer.commands, [Observe { request_id: id }]);
    }

    #[tokio::test]
    async fn durable_exit_cannot_be_cleared_by_an_incomplete_supervisor_view() {
        let id = uuid::Uuid::new_v4().to_string();
        let exited = DesktopSupervisorReply {
            desktop_supervisor_version: 1,
            launch_id: uuid::Uuid::new_v4().to_string(),
            request_id: id.clone(),
            phase: DesktopSupervisorPhase::Exited,
            driver_active: false,
            exit_custody_held: true,
            outbox: Some(serde_json::json!({"delivery":{"state":"exited"}})),
            error: None,
        };
        for reply in [
            DesktopSupervisorReply {
                outbox: None,
                error: Some("Supervisor observation failed".into()),
                ..exited.clone()
            },
            DesktopSupervisorReply {
                outbox: Some(serde_json::json!({"delivery":{"state":"saved"}})),
                ..exited.clone()
            },
            DesktopSupervisorReply {
                exit_custody_held: false,
                ..exited.clone()
            },
            DesktopSupervisorReply {
                driver_active: true,
                ..exited.clone()
            },
            DesktopSupervisorReply {
                error: Some("Could not verify original custody".into()),
                ..exited.clone()
            },
        ] {
            let mut observer = ScriptedObserver {
                responses: [Ok(reply), Ok(exited.clone())].into(),
                commands: Vec::new(),
            };
            assert!(reconcile_desktop_exit_before_abort(&mut observer, &id)
                .await
                .is_err());
            // A later attempt may use the same request after the original
            // supervisor has a complete observation. No GUI command is sent.
            reconcile_desktop_exit_before_abort(&mut observer, &id)
                .await
                .unwrap();
            let observe = DesktopSupervisorCommand::Observe {
                request_id: id.clone(),
            };
            assert_eq!(observer.commands, [observe.clone(), observe]);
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
