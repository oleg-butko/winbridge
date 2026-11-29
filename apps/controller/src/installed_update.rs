//! Installed updater commands are never routed through readonly extensions.
use crate::Controller;
use winbridge_protocol::{update::*, *};

impl Controller {
    pub async fn installed_update(
        &self,
        request: AgentUpdateRequest,
    ) -> Result<AgentUpdateReply, String> {
        if request.management_version != AGENT_UPDATE_VERSION
            || request.context.instance_id != self.config.instance_id
        {
            return Err("Installed-update version/instance differs; no command transmitted".into());
        }
        let sender = {
            let state = self.state.lock().map_err(|_| "Controller state poisoned")?;
            state
                .active
                .as_ref()
                .filter(|s| s.ready)
                .ok_or("Worker offline; installed-update command not transmitted")?
                .sender
                .clone()
        };
        let LocalResponse::Info { info } = sender.call(LocalRequest::Info).await? else {
            return Err("Missing installed-update provider Info; no command transmitted".into());
        };
        if !matches!(interpret_catalog(&info), CatalogObservation::Known(c) if c.supports(AGENT_UPDATE_CONTRACT, AGENT_UPDATE_VERSION))
        {
            return Err("Worker does not advertise installed-update management 1; no dispatch or shell fallback".into());
        }
        if !info
            .fenced_requests
            .as_ref()
            .is_some_and(|f| f.context == request.context)
        {
            return Err("Installed-update journal scope changed; no dispatch or rebind".into());
        }
        if !interpret_contract_schemas(&info).is_some_and(|schemas| {
            schemas.schemas.iter().any(|s| {
                s.contract == agent_update_contract() && s.sha256 == agent_update_schema_sha256()
            })
        }) {
            return Err("Installed-update schema differs; no command transmitted".into());
        }
        // Do not replace expected_worker_generation with the new Info value:
        // worker decides whether this is an exact prior request or a new Start.
        Ok(match sender.call_agent_update(request).await {
            Ok(reply) => reply,
            Err(error) => AgentUpdateReply::unconfirmed(error),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::Arc, time::Duration};

    fn setup(temp: &tempfile::TempDir) -> (Arc<Controller>, AgentUpdateRequest, WorkerInfo) {
        let controller = Controller::new(serde_json::from_value(serde_json::json!({
            "schemaVersion":1,"instanceId":"agent-update","nodeId":"controller",
            "stateDirectory":temp.path().join("controller"),
            "controller":{"listenAddress":"127.0.0.1:1143","workerNodeId":"worker"},"projects":[]
        })).unwrap()).unwrap();
        let request = AgentUpdateRequest {
            management_version: 1,
            context: RequestContext {
                instance_id: "agent-update".into(),
                journal_incarnation: "journal".into(),
            },
            expected_worker_generation: "original-worker".into(),
            command: AgentUpdateCommand::Observe {
                key: "original-key".into(),
            },
        };
        let mut info: WorkerInfo = serde_json::from_value(
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../../tests/fixtures/legacy-v1/worker-info.json"
            ))
            .unwrap()["info"]
                .clone(),
        )
        .unwrap();
        info.build = Some(crate::build_identity());
        info.generation = "successor-worker".into();
        info.fenced_requests = Some(FencedRequestInfo {
            request_contract_version: 2,
            context: request.context.clone(),
            legacy_mutations_allowed: false,
        });
        let mut catalog = ContractCatalog::implemented(crate::build_identity());
        catalog.supported.push(agent_update_contract());
        info.contract_catalog = Some(serde_json::to_value(catalog).unwrap());
        let mut schemas = implemented_contract_schemas(crate::build_identity());
        schemas.schemas.push(ContractSchemaFingerprint {
            contract: agent_update_contract(),
            sha256: agent_update_schema_sha256(),
        });
        info.contract_schemas = Some(serde_json::to_value(schemas).unwrap());
        (controller, request, info)
    }

    #[tokio::test]
    async fn unsupported_schema_or_scope_is_refused_before_command_dispatch() {
        for case in ["unsupported", "schema", "scope"] {
            let temp = tempfile::tempdir().unwrap();
            let (controller, request, mut info) = setup(&temp);
            match case {
                "unsupported" => info.contract_catalog = None,
                "schema" => info.contract_schemas = None,
                "scope" => {
                    info.fenced_requests
                        .as_mut()
                        .unwrap()
                        .context
                        .journal_incarnation = "other".into()
                }
                _ => unreachable!(),
            }
            let (sender, mut calls) = winbridge_transport::websocket::rpc_channel();
            controller.state.lock().unwrap().active = Some(crate::Session {
                sender,
                id: "ready".into(),
                ready: true,
            });
            let task = tokio::spawn(async move { controller.installed_update(request).await });
            let call = tokio::time::timeout(Duration::from_secs(5), calls.recv())
                .await
                .unwrap()
                .unwrap();
            assert!(matches!(
                call.request,
                WireRequest::Legacy(LocalRequest::Info)
            ));
            call.reply
                .send(Ok(WireResponse::Legacy(Box::new(LocalResponse::Info {
                    info: Box::new(info),
                }))))
                .unwrap();
            let error = tokio::time::timeout(Duration::from_secs(5), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap_err();
            assert!(
                error.contains("no dispatch") || error.contains("no command transmitted"),
                "{error}"
            );
            assert!(calls.try_recv().is_err());
        }
    }

    #[tokio::test]
    async fn negotiated_route_preserves_original_generation_and_reads_successor_reply() {
        use winbridge_transport::websocket as ws;
        let temp = tempfile::tempdir().unwrap();
        let (controller, request, info) = setup(&temp);
        let (a, b) = tokio::io::duplex(65536);
        let (client, server) = tokio::join!(
            ws::client_async_with_config("ws://localhost/", a, Some(ws::config())),
            ws::accept_async_with_config(b, Some(ws::config()))
        );
        let (socket, _) = client.unwrap();
        let mut worker = server.unwrap();
        let (sender, channels) = ws::rpc_channel();
        controller.state.lock().unwrap().active = Some(crate::Session {
            sender,
            id: "same-session".into(),
            ready: true,
        });
        let session = tokio::spawn(ws::controller_session(socket, channels, "test"));
        let task = tokio::spawn(async move {
            loop {
                match ws::receive_frame(&mut worker).await.unwrap().unwrap() {
                    SessionFrame::Legacy(SessionMessage::Ping { nonce }) => {
                        ws::send(&mut worker, &SessionMessage::Pong { nonce })
                            .await
                            .unwrap()
                    }
                    SessionFrame::Legacy(SessionMessage::Request {
                        id,
                        request: LocalRequest::Info,
                    }) => {
                        ws::send(
                            &mut worker,
                            &SessionMessage::Response {
                                id,
                                response: LocalResponse::Info {
                                    info: Box::new(info.clone()),
                                },
                            },
                        )
                        .await
                        .unwrap();
                    }
                    SessionFrame::AgentUpdate(AgentUpdateSessionMessage::AgentUpdateRequest {
                        id,
                        request,
                    }) => {
                        assert_eq!(request.expected_worker_generation, "original-worker");
                        assert!(
                            matches!(request.command, AgentUpdateCommand::Observe { key } if key == "original-key")
                        );
                        let response = AgentUpdateReply {
                            management_version: 1,
                            outcome: AgentUpdateOutcome::Responded,
                            context: Some(request.context),
                            worker_generation: Some("successor-worker".into()),
                            installation: None,
                            operation: None,
                            error: None,
                        };
                        ws::send_frame(
                            &mut worker,
                            &SessionFrame::AgentUpdate(
                                AgentUpdateSessionMessage::AgentUpdateResponse {
                                    id,
                                    response: Box::new(response),
                                },
                            ),
                        )
                        .await
                        .unwrap();
                        return;
                    }
                    other => panic!("Unexpected route: {other:?}"),
                }
            }
        });
        let reply =
            tokio::time::timeout(Duration::from_secs(5), controller.installed_update(request))
                .await
                .unwrap()
                .unwrap();
        assert_eq!(reply.outcome, AgentUpdateOutcome::Responded);
        assert_eq!(reply.worker_generation.as_deref(), Some("successor-worker"));
        task.await.unwrap();
        session.abort();
        let _ = session.await;
    }
}
