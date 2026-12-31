//! Read a late fact from the original normal IPC server. No mutation/release.
use super::{finalization_observation as model, Result};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use winbridge_protocol::update::*;

#[allow(dead_code)] // Consumed by the forthcoming physical V8 factory.
pub(crate) async fn observe(
    query: &ActivationFinalizationQuery,
    shutdown: &crate::shutdown::ShutdownRecord,
    service: &WorkerServiceActivationCommand,
    deadline: Instant,
    checkpoint: impl FnMut() -> Result<()>,
) -> Result<(
    ActivationFinalizationQuery,
    ActivationFinalizationObservation,
)> {
    model::validate_query(query)?;
    let physical = &service.binding.writer_command.binding.physical;
    let expected = &query.command.binding.lifetime_command.binding.compatibility;
    if physical.context != expected.context
        || physical.generation != expected.generation
        || physical.process != expected.identity.process
    {
        return Err("Finalization normal endpoint differs from original child/service".into());
    }
    let endpoint = winbridge_transport::endpoint(
        Path::new(&physical.state.state_directory),
        &physical.context.instance_id,
    )
    .map_err(|e| e.to_string())?;
    let endpoint = &endpoint;
    let pid = physical.process.process_id;
    observe_until_active(
        query.clone(),
        shutdown,
        deadline,
        checkpoint,
        |q, wait| async move {
            winbridge_transport::call_pinned_with_timeout(endpoint, pid, &q, wait)
                .await
                .map_err(|e| e.to_string())
        },
    )
    .await
}

// Only the observation envelope can be sent here. Each Pending reply must
// match this exact request and command before a fresh read can be attempted.
async fn observe_until_active<
    F: std::future::Future<Output = Result<ActivationFinalizationObservation>>,
>(
    mut query: ActivationFinalizationQuery,
    shutdown: &crate::shutdown::ShutdownRecord,
    deadline: Instant,
    mut checkpoint: impl FnMut() -> Result<()>,
    mut read: impl FnMut(ActivationFinalizationQuery, Duration) -> F,
) -> Result<(
    ActivationFinalizationQuery,
    ActivationFinalizationObservation,
)> {
    let remaining = || {
        deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .map(|d| d.min(super::OBSERVATION_REPLY_TIMEOUT))
            .ok_or_else(|| {
                "Finalization readonly observation timed out; no startup grant renewed".to_string()
            })
    };
    loop {
        model::validate_query(&query)?;
        checkpoint()?;
        let observed = read(query.clone(), remaining()?).await?;
        let pending = matches!(&observed.result,
            ActivationFinalizationObservationResult::Pending {command_id, ..}
            if command_id == &query.command.command_id
                && observed.request_id.as_ref() == Some(&query.request_id)
                && observed.finalization_observation_version == ACTIVATION_FINALIZATION_OBSERVATION_CONTRACT);
        if !pending {
            model::validate_observation(&query, shutdown, &observed)?;
            checkpoint()?;
            remaining()?;
            return Ok((query, observed));
        }
        checkpoint()?;
        tokio::time::sleep(remaining()?.min(Duration::from_secs(1))).await;
        remaining()?;
        query.request_id = uuid::Uuid::new_v4().to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pending(q: &ActivationFinalizationQuery) -> ActivationFinalizationObservation {
        ActivationFinalizationObservation {
            finalization_observation_version: ACTIVATION_FINALIZATION_OBSERVATION_CONTRACT,
            request_id: Some(q.request_id.clone()),
            result: ActivationFinalizationObservationResult::Pending {
                command_id: q.command.command_id.clone(),
                message: "pending".into(),
            },
        }
    }

    #[tokio::test]
    async fn pending_then_active_uses_new_correlation_on_the_same_command() {
        let f = crate::activation::finalization::test_fixture();
        let first = ActivationFinalizationQuery {
            finalization_observation_version: 1,
            request_id: uuid::Uuid::new_v4().to_string(),
            command: f.command.clone(),
        };
        let mut calls = 0;
        let mut checks = 0;
        let (last, reply) = observe_until_active(
            first.clone(),
            &f.shutdown,
            Instant::now() + Duration::from_secs(10),
            || {
                checks += 1;
                Ok(())
            },
            |q, _| {
                calls += 1;
                assert_eq!(q.command, first.command);
                let mut response = pending(&q);
                if calls == 2 {
                    response.result = ActivationFinalizationObservationResult::Observed {
                        receipt: Box::new(f.receipt.clone()),
                        observed_at_ms: f.receipt.compatibility.observed_at_ms + 1,
                    };
                }
                std::future::ready(Ok(response))
            },
        )
        .await
        .unwrap();
        assert_eq!((calls, checks), (2, 4));
        assert_ne!(first.request_id, last.request_id);
        model::validate_observation(&last, &f.shutdown, &reply).unwrap();
        assert!(model::validate_observation(&first, &f.shutdown, &reply).is_err());
    }

    #[tokio::test]
    async fn pending_does_not_extend_deadline_or_retry_wrong_replies() {
        let f = crate::activation::finalization::test_fixture();
        for fault in 0..5 {
            let query = ActivationFinalizationQuery {
                finalization_observation_version: 1,
                request_id: uuid::Uuid::new_v4().to_string(),
                command: f.command.clone(),
            };
            let mut calls = 0;
            let error = observe_until_active(
                query,
                &f.shutdown,
                Instant::now() + Duration::from_millis(250),
                || Ok(()),
                |q, _| {
                    calls += 1;
                    let mut response = pending(&q);
                    match fault {
                        0 => {}
                        1 => response.request_id = None,
                        2 => response.finalization_observation_version = 0,
                        3 => {
                            if let ActivationFinalizationObservationResult::Pending {
                                command_id,
                                ..
                            } = &mut response.result
                            {
                                command_id.clear()
                            }
                        }
                        _ => {
                            response.result = ActivationFinalizationObservationResult::Rejected {
                                message: "stop".into(),
                            }
                        }
                    }
                    std::future::ready(Ok(response))
                },
            )
            .await
            .unwrap_err();
            assert_eq!(calls, 1);
            assert_eq!(error.contains("timed out"), fault == 0);
        }
    }

    #[tokio::test]
    async fn saved_active_data_never_substitutes_for_live_ipc_or_renews_a_budget() {
        let f = crate::activation::finalization::test_fixture();
        let query = ActivationFinalizationQuery {
            finalization_observation_version: 1,
            request_id: uuid::Uuid::new_v4().to_string(),
            command: f.command,
        };
        let service = &f.snapshot.controller.service.command;
        let mut checks = 0;
        assert!(observe(
            &query,
            &f.shutdown,
            service,
            Instant::now() + std::time::Duration::from_secs(1),
            || {
                checks += 1;
                Ok(())
            }
        )
        .await
        .is_err());
        assert_eq!(checks, 1);
        assert!(
            observe(&query, &f.shutdown, service, Instant::now(), || Ok(()))
                .await
                .unwrap_err()
                .contains("no startup grant renewed")
        );
        let mut wrong = service.clone();
        wrong
            .binding
            .writer_command
            .binding
            .physical
            .process
            .process_id += 1;
        assert!(observe(
            &query,
            &f.shutdown,
            &wrong,
            Instant::now() + std::time::Duration::from_secs(1),
            || panic!("foreign child must fail before IO")
        )
        .await
        .unwrap_err()
        .contains("original child/service"));
    }
}
