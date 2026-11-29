//! Fresh observation of a specific route; receipt data never grants permission.
use crate::{readiness_store::ReceiptStore, Controller};
use winbridge_core::readiness::{evaluate_readiness, validate_identity, ContractDefinition};
use winbridge_protocol::*;

pub const PAIR_PROFILE: &str = "fenced-task-pair-v1";
pub fn definition() -> ContractDefinition {
    ContractDefinition {
        contract: ContractRef {
            id: WORKER_RPC_CONTRACT.into(),
            version: 2,
        },
        schema_sha256: fenced_rpc_schema_sha256(),
        test_profile: PAIR_PROFILE.into(),
        required_checks: [
            "info-schema-policy",
            "accepted-task",
            "duplicate-key",
            "output-exit",
            "stale-scope-refused",
            "same-route-after",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

impl Controller {
    pub async fn call_controller_api(
        self: &std::sync::Arc<Self>,
        request: ControllerApiRequest,
    ) -> ControllerApiResponse {
        let result = if request.controller_contract_version != CONTROLLER_API_CONTRACT {
            Err("Unsupported controller-local contract; no worker request transmitted".into())
        } else {
            match request.request {
                ControllerOperation::InstalledUpdate { request } => self
                    .installed_update(*request)
                    .await
                    .map(|reply| ControllerApiResult::InstalledUpdate {
                        reply: Box::new(reply),
                    }),
                ControllerOperation::OperationPage { request } => self
                    .operation_page(*request)
                    .await
                    .map(|page| ControllerApiResult::OperationPage {
                        page: Box::new(page),
                    }),
                ControllerOperation::ContractReadiness { query } => self
                    .observe_contract(&request.adapter, &request.adapter_kind, query)
                    .await
                    .map(|v| ControllerApiResult::ContractReadiness { view: Box::new(v) }),
                ControllerOperation::VerifyPair { request: verify } => self
                    .start_verification(request.adapter, request.adapter_kind, *verify)
                    .await
                    .map(|v| ControllerApiResult::Verification { view: Box::new(v) }),
                ControllerOperation::GetVerification { verification_key } => self
                    .get_verification(&verification_key)
                    .map(|v| ControllerApiResult::Verification { view: Box::new(v) }),
            }
        };
        ControllerApiResponse {
            controller_contract_version: CONTROLLER_API_CONTRACT,
            result: result.unwrap_or_else(|message| ControllerApiResult::Error { message }),
        }
    }

    pub async fn observe_contract(
        &self,
        adapter: &BuildIdentity,
        kind: &ControllerAdapter,
        query: ContractReadinessQuery,
    ) -> Result<ContractReadinessView, String> {
        self.observe_contract_using(adapter, kind, query, None)
            .await
    }

    /// Reuse only the fresh Info fetched for this publication, never across cycles.
    /// Ordinary API observations still fetch their own provider state.
    pub(crate) async fn observe_projected_contract(
        &self,
        adapter: &BuildIdentity,
        kind: &ControllerAdapter,
        query: ContractReadinessQuery,
        info: &WorkerInfo,
        session: &str,
    ) -> Result<ContractReadinessView, String> {
        self.observe_contract_using(adapter, kind, query, Some((info, session)))
            .await
    }

    async fn observe_contract_using(
        &self,
        adapter: &BuildIdentity,
        kind: &ControllerAdapter,
        query: ContractReadinessQuery,
        snapshot: Option<(&WorkerInfo, &str)>,
    ) -> Result<ContractReadinessView, String> {
        if !winbridge_core::config::valid_id(&query.project_id)
            || query.contract.id.is_empty()
            || query.contract.id.len() > 128
            || query.contract.version == 0
        {
            return Err("Invalid project/contract query".into());
        }
        let expected = definition();
        let mut view = ContractReadinessView {
            project_id: query.project_id.clone(),
            contract: query.contract.clone(),
            identity: None,
            readiness: evaluate_readiness(&expected, false, None, None, false, false)
                .projection()
                .clone(),
            receipt_id: query.receipt_id.clone(),
            test_profile: PAIR_PROFILE.into(),
            controller_generation: self.generation.clone(),
            session_id: None,
            detail: String::new(),
        };
        if query.contract != expected.contract {
            view.detail =
                "Unknown contract has no definition, tests or permission; no fallback".into();
            return Ok(view);
        }
        let (sender, session, peer) = {
            let state = self
                .state
                .lock()
                .map_err(|_| "controller session state poisoned")?;
            let Some(active) = state.active.as_ref().filter(|s| s.ready) else {
                view.detail =
                    "Windows worker is offline; historical evidence cannot enable execution".into();
                return Ok(view);
            };
            (
                active.sender.clone(),
                active.id.clone(),
                state
                    .last_peer
                    .as_ref()
                    .map(|(p, _)| p.clone())
                    .ok_or("Missing live peer identity")?,
            )
        };
        let live_info;
        let info = if let Some((info, original_session)) = snapshot {
            if original_session != session {
                view.detail = "Publication session changed; no readiness inferred".into();
                return Ok(view);
            }
            info
        } else {
            let LocalResponse::Info { info } = sender.call(LocalRequest::Info).await? else {
                return Err("Cannot observe provider identity".into());
            };
            live_info = info;
            &live_info
        };
        let fresh = self
            .state
            .lock()
            .map_err(|_| "controller session state poisoned")?
            .active
            .as_ref()
            .is_some_and(|s| s.ready && s.id == session);
        view.session_id = Some(session.clone());
        let supported = matches!(interpret_catalog(info), CatalogObservation::Known(c) if c.supports(&query.contract.id,query.contract.version));
        let identity = (|| {
            if info.instance_id != self.config.instance_id
                || info.node_id != peer.node_id
                || info.generation != peer.generation
            {
                return None;
            }
            let scope = info
                .fenced_requests
                .as_ref()
                .filter(|c| c.request_contract_version == 2)?
                .context
                .clone();
            if scope.instance_id != self.config.instance_id {
                return None;
            }
            let policies = interpret_project_policies(info)?;
            let policy = policies
                .projects
                .into_iter()
                .find(|p| p.project_id == query.project_id)?;
            let schemas = interpret_contract_schemas(info)?;
            let schema = schemas
                .schemas
                .into_iter()
                .find(|s| s.contract == query.contract)?
                .sha256;
            let provider = info.build.clone()?;
            let (name, transport) = match kind {
                ControllerAdapter::Mcp => ("winbridge-mcp", RouteTransport::McpIpcWebsocket),
                ControllerAdapter::Cli => ("winbridge-cli", RouteTransport::CliIpcWebsocket),
            };
            let identity = PairIdentity {
                schema_version: 1,
                contract: query.contract.clone(),
                contract_schema_sha256: schema,
                consumer: adapter.clone(),
                provider: provider.clone(),
                context: scope,
                route_transport: transport,
                route: vec![
                    RouteHop {
                        role: RouteRole::Adapter,
                        node_id: name.into(),
                        endpoint: "stdio".into(),
                        build: adapter.clone(),
                    },
                    RouteHop {
                        role: RouteRole::Controller,
                        node_id: self.config.node_id.clone(),
                        endpoint: crate::endpoint(&self.config),
                        build: crate::build_identity(),
                    },
                    RouteHop {
                        role: RouteRole::Worker,
                        node_id: peer.node_id.clone(),
                        endpoint: format!("ws://{}", self.config.controller.listen_address),
                        build: provider,
                    },
                ],
                project_policy: policy,
            };
            Some(identity)
        })();
        let policy = info.journal_inspection.is_none()
            && info.journal_recovery_required.is_none()
            && info.projects.iter().any(|p| p.id == query.project_id)
            && !info.resource_recovery.as_ref().is_some_and(|r| {
                r.truncated || r.resources.iter().any(|p| p.project_id == query.project_id)
            });
        let evidence = match query.receipt_id.as_deref() {
            Some(id) => ReceiptStore::open(&self.config.state_directory)?.get(id)?,
            None => None,
        };
        let fresh = fresh
            && self
                .state
                .lock()
                .map_err(|_| "controller session state poisoned")?
                .active
                .as_ref()
                .is_some_and(|s| s.ready && s.id == session);
        view.readiness = evaluate_readiness(
            &expected,
            supported,
            identity.as_ref(),
            evidence.as_ref(),
            fresh,
            policy,
        )
        .projection()
        .clone();
        view.detail = if identity
            .as_ref()
            .is_some_and(|id| validate_identity(id).is_ok())
        {
            "Readiness applies to the named test profile and exact observed tuple; existing A2 admission remains unchanged".into()
        } else {
            "Build, scope, schema, policy or a route hop is missing/invalid; no readiness inferred"
                .into()
        };
        view.identity = identity;
        Ok(view)
    }
}

/// Existing IPC calls retain 10s. Installed management permits an 8s Info
/// negotiation +45s manager exchange +7s connection/write margin. Updater
/// startup/confirmation grants are independent and unchanged.
pub fn request_timeout(request: &ControllerApiRequest) -> std::time::Duration {
    if matches!(request.request, ControllerOperation::InstalledUpdate { .. }) {
        std::time::Duration::from_secs(60)
    } else {
        winbridge_transport::IPC_TIMEOUT
    }
}

pub async fn call(
    address: &str,
    request: &ControllerApiRequest,
) -> Result<ControllerApiResponse, String> {
    let bytes = serde_json::to_vec(request).map_err(|e| e.to_string())?;
    let response = tokio::time::timeout(request_timeout(request), async {
        let mut stream = tokio::net::UnixStream::connect(address)
            .await
            .map_err(|e| e.to_string())?;
        winbridge_transport::write_frame(&mut stream, &bytes)
            .await
            .map_err(|e| e.to_string())?;
        let bytes = winbridge_transport::read_frame(&mut stream)
            .await
            .map_err(|e| e.to_string())?;
        let response: ControllerApiResponse = serde_json::from_slice(&bytes)
            .map_err(|_| "Unknown controller reply contract; no automatic fallback")?;
        if response.controller_contract_version != CONTROLLER_API_CONTRACT {
            return Err::<ControllerApiResponse, String>(
                "Unsupported controller response contract".into(),
            );
        }
        Ok(response)
    })
    .await
    .map_err(|_| "Controller readiness observation timeout")??;
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PeerIdentity, Session};
    use winbridge_protocol::{Component, WireResponse};

    #[tokio::test]
    async fn projection_snapshot_avoids_repeated_rpc_and_preserves_session_scope() {
        let temp = tempfile::tempdir().unwrap();
        let worker = winbridge_worker::Worker::open(
            serde_json::from_value(serde_json::json!({
                "schemaVersion":1,"instanceId":"snapshot-test","nodeId":"worker",
                "stateDirectory":temp.path().join("worker"),"worker":{"keepRunningOnUiExit":true},
                "projects":[{"id":"fixture","workspaceRoot":temp.path(),"allowDirectCommands":false,
                    "maxConcurrentMutations":1,"recipes":[]}]
            }))
            .unwrap(),
        )
        .unwrap();
        let LocalResponse::Info { info } = worker.handle(LocalRequest::Info) else {
            panic!("Info")
        };
        let owner = Controller::new(
            serde_json::from_value(serde_json::json!({
                "schemaVersion":1,"instanceId":"snapshot-test","nodeId":"controller",
                "stateDirectory":temp.path().join("controller"),"controller":{
                    "listenAddress":"127.0.0.1:1143","workerNodeId":"worker"},"projects":[]
            }))
            .unwrap(),
        )
        .unwrap();
        let (sender, mut calls) = winbridge_transport::websocket::rpc_channel();
        {
            let mut state = owner.state.lock().unwrap();
            state.active = Some(Session {
                sender,
                id: "original".into(),
                ready: true,
            });
            state.last_peer = Some((
                PeerIdentity {
                    protocol_version: 1,
                    application_version: "0.2.0".into(),
                    component: Component::Worker,
                    instance_id: info.instance_id.clone(),
                    node_id: info.node_id.clone(),
                    generation: info.generation.clone(),
                    capabilities: vec![],
                },
                "127.0.0.1:1234".parse().unwrap(),
            ));
        }
        let adapter = crate::build_identity();
        let query = || ContractReadinessQuery {
            project_id: "fixture".into(),
            contract: definition().contract,
            receipt_id: None,
        };
        let mut projected = None;
        for _ in 0..16 {
            let view = tokio::time::timeout(
                std::time::Duration::from_secs(1),
                owner.observe_projected_contract(
                    &adapter,
                    &ControllerAdapter::Mcp,
                    query(),
                    &info,
                    "original",
                ),
            )
            .await
            .expect("Projection must not issue another Info")
            .unwrap();
            assert!(view.identity.is_some());
            assert_eq!(view.session_id.as_deref(), Some("original"));
            assert!(
                !view.readiness.enabled,
                "Missing evidence never grants readiness"
            );
            projected = Some(view);
        }
        assert!(
            calls.try_recv().is_err(),
            "No per-receipt RPC in a publication"
        );
        let (fresh, ()) = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            tokio::join!(
                owner.observe_contract(&adapter, &ControllerAdapter::Mcp, query()),
                async {
                    let call = calls.recv().await.unwrap();
                    assert!(matches!(
                        call.request,
                        winbridge_protocol::WireRequest::Legacy(LocalRequest::Info)
                    ));
                    call.reply
                        .send(Ok(WireResponse::Legacy(Box::new(LocalResponse::Info {
                            info: info.clone(),
                        }))))
                        .unwrap();
                }
            )
        })
        .await
        .unwrap();
        assert_eq!(
            serde_json::to_value(fresh.unwrap()).unwrap(),
            serde_json::to_value(projected.unwrap()).unwrap()
        );
        owner.state.lock().unwrap().active.as_mut().unwrap().id = "replacement".into();
        let stale = owner
            .observe_projected_contract(
                &adapter,
                &ControllerAdapter::Mcp,
                query(),
                &info,
                "original",
            )
            .await
            .unwrap();
        assert!(!stale.readiness.enabled);
        assert!(stale.identity.is_none());
        let mut foreign = info.clone();
        foreign.generation = "foreign".into();
        let wrong = owner
            .observe_projected_contract(
                &adapter,
                &ControllerAdapter::Mcp,
                query(),
                &foreign,
                "replacement",
            )
            .await
            .unwrap();
        assert!(!wrong.readiness.enabled);
        assert!(wrong.identity.is_none());
        owner.state.lock().unwrap().active = None;
        let offline = owner
            .observe_projected_contract(
                &adapter,
                &ControllerAdapter::Mcp,
                query(),
                &info,
                "replacement",
            )
            .await
            .unwrap();
        assert!(!offline.readiness.enabled);
        assert!(offline.session_id.is_none());
        assert!(calls.try_recv().is_err());
    }
}
