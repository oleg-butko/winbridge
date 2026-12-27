//! Plain, bounded WebSocket sessions. A transport failure never retries a command.
use futures_util::{SinkExt, StreamExt};
use std::{collections::HashMap, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{mpsc, oneshot, watch},
    time::Instant,
};
use tokio_tungstenite::tungstenite::{protocol::WebSocketConfig, Message};
use winbridge_protocol::{
    FencedRequest, FencedResponse, FencedSessionMessage, LocalRequest, LocalResponse, SessionFrame,
    SessionMessage, WireRequest, WireResponse,
};

pub use tokio_tungstenite::{
    accept_async_with_config, client_async_with_config, connect_async_with_config, MaybeTlsStream,
    WebSocketStream,
};
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
pub const RPC_TIMEOUT: Duration = Duration::from_secs(8);
/// Only the periodic, read-only projection may wait through a slow activation.
/// Heartbeats, foreground Info and command deadlines remain independent.
const PROJECTION_INFO_TIMEOUT: Duration = Duration::from_secs(30);
/// Admission/observation only; does not extend updater startup/lifetime grants.
pub const AGENT_UPDATE_RPC_TIMEOUT: Duration = Duration::from_secs(45);
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(2);
pub const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
pub const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(10);
pub const MAX_IN_FLIGHT: usize = 16;
pub type Result<T> = std::result::Result<T, String>;

pub fn config() -> WebSocketConfig {
    WebSocketConfig::default()
        .read_buffer_size(8192)
        .write_buffer_size(0)
        .max_write_buffer_size(2 * crate::MAX_FRAME_BYTES)
        .max_message_size(Some(crate::MAX_FRAME_BYTES))
        .max_frame_size(Some(crate::MAX_FRAME_BYTES))
}

pub async fn send<S: AsyncRead + AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
    message: &SessionMessage,
) -> Result<()> {
    send_encoded(socket, encode(message)?).await
}
pub async fn send_frame<S: AsyncRead + AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
    message: &SessionFrame,
) -> Result<()> {
    send_encoded(socket, encode(message)?).await
}
fn encode<T: serde::Serialize>(message: &T) -> Result<String> {
    let bytes = serde_json::to_string(message).map_err(|e| e.to_string())?;
    if bytes.len() > crate::MAX_FRAME_BYTES {
        return Err("WebSocket message exceeds 1 MiB".into());
    }
    Ok(bytes)
}
async fn send_encoded<S: AsyncRead + AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
    bytes: String,
) -> Result<()> {
    tokio::time::timeout(WRITE_TIMEOUT, socket.send(Message::Text(bytes.into())))
        .await
        .map_err(|_| "WebSocket write timeout".to_string())?
        .map_err(|e| e.to_string())
}

pub async fn receive<S: AsyncRead + AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
) -> Result<Option<SessionMessage>> {
    match receive_frame(socket).await? {
        None => Ok(None),
        Some(SessionFrame::Legacy(message)) => Ok(Some(message)),
        Some(
            SessionFrame::Fenced(_)
            | SessionFrame::Projection(_)
            | SessionFrame::Extension(_)
            | SessionFrame::AgentUpdate(_),
        ) => Err("Unexpected versioned frame before negotiation".into()),
    }
}
pub async fn receive_frame<S: AsyncRead + AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
) -> Result<Option<SessionFrame>> {
    match socket.next().await {
        Some(Ok(Message::Text(text))) => serde_json::from_str(&text)
            .map(Some)
            // Serde error text may echo an entire unknown field or enum value.
            .map_err(|e| {
                format!(
                    "Invalid WebSocket JSON ({:?}) at line {}, column {}",
                    e.classify(),
                    e.line(),
                    e.column()
                )
            }),
        Some(Ok(Message::Ping(_) | Message::Pong(_))) => {
            // Tungstenite queues the control pong. Bound its flush too.
            tokio::time::timeout(WRITE_TIMEOUT, socket.flush())
                .await
                .map_err(|_| "WebSocket control write timeout".to_string())?
                .map_err(|e| e.to_string())?;
            Ok(None)
        }
        Some(Ok(Message::Close(_))) | None => Err("WebSocket connection closed".into()),
        Some(Ok(_)) => Err("WebSocket requires JSON text messages".into()),
        Some(Err(error)) => Err(format!("WebSocket: {error}")),
    }
}

pub async fn first<S: AsyncRead + AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
) -> Result<SessionMessage> {
    loop {
        if let Some(message) = receive(socket).await? {
            return Ok(message);
        }
    }
}

pub struct RpcCall {
    timeout: Duration,
    pub request: WireRequest,
    pub reply: oneshot::Sender<Result<WireResponse>>,
}
#[derive(Clone)]
pub struct RpcSender(
    mpsc::Sender<RpcCall>,
    watch::Sender<Option<winbridge_protocol::ControllerReadinessProjection>>,
    mpsc::Sender<ExtensionCall>,
    mpsc::Sender<AgentUpdateCall>,
);
struct ExtensionCall {
    request: winbridge_protocol::ExtensionRequest,
    reply: oneshot::Sender<Result<winbridge_protocol::ExtensionResponse>>,
}
struct PendingExtension {
    sent: Instant,
    reply: oneshot::Sender<Result<winbridge_protocol::ExtensionResponse>>,
}
struct AgentUpdateCall {
    request: winbridge_protocol::update::AgentUpdateRequest,
    reply: oneshot::Sender<Result<winbridge_protocol::update::AgentUpdateReply>>,
}
struct PendingAgentUpdate {
    sent: Instant,
    reply: oneshot::Sender<Result<winbridge_protocol::update::AgentUpdateReply>>,
}
pub struct RpcChannels {
    calls: mpsc::Receiver<RpcCall>,
    projections: watch::Receiver<Option<winbridge_protocol::ControllerReadinessProjection>>,
    extensions: mpsc::Receiver<ExtensionCall>,
    agent_updates: mpsc::Receiver<AgentUpdateCall>,
}
impl RpcChannels {
    pub async fn recv(&mut self) -> Option<RpcCall> {
        self.calls.recv().await
    }
    pub fn try_recv(&mut self) -> std::result::Result<RpcCall, mpsc::error::TryRecvError> {
        self.calls.try_recv()
    }
}
enum ReplyContract {
    Legacy,
    Fenced,
}
struct PendingReply {
    deadline: Instant,
    contract: ReplyContract,
    reply: oneshot::Sender<Result<WireResponse>>,
}
pub fn rpc_channel() -> (RpcSender, RpcChannels) {
    let (sender, receiver) = mpsc::channel(32);
    let (projection_sender, projections) = watch::channel(None);
    let (extension_sender, extensions) = mpsc::channel(32);
    let (agent_sender, agent_updates) = mpsc::channel(32);
    (
        RpcSender(sender, projection_sender, extension_sender, agent_sender),
        RpcChannels {
            calls: receiver,
            projections,
            extensions,
            agent_updates,
        },
    )
}
impl RpcSender {
    /// Negotiate installed-update-management on this exact session first.
    /// Unknown outcomes are observation-only; this method never retries Start.
    pub async fn call_agent_update(
        &self,
        request: winbridge_protocol::update::AgentUpdateRequest,
    ) -> Result<winbridge_protocol::update::AgentUpdateReply> {
        let (reply, response) = oneshot::channel();
        self.3
            .try_send(AgentUpdateCall {
                request: request.clone(),
                reply,
            })
            .map_err(|_| "Installed-update channel unavailable/busy; not queued")?;
        let response = tokio::time::timeout(AGENT_UPDATE_RPC_TIMEOUT, response)
            .await
            .map_err(|_| {
                "Installed-update reply timeout; observe the same key, no automatic Start retry"
            })?
            .map_err(|_| {
                "Installed-update connection lost; observe the same key, no automatic Start retry"
            })??;
        response.validate_for(&request)?;
        Ok(response)
    }

    /// Caller must negotiate the exact extension/business contract on this session.
    pub async fn call_extension(
        &self,
        request: winbridge_protocol::ExtensionRequest,
    ) -> Result<winbridge_protocol::ExtensionResponse> {
        let (reply, response) = oneshot::channel();
        self.2
            .try_send(ExtensionCall {
                request: request.clone(),
                reply,
            })
            .map_err(|_| "Readonly extension channel unavailable/busy")?;
        let response = tokio::time::timeout(RPC_TIMEOUT, response)
            .await
            .map_err(|_| "Readonly extension query deadline; no fallback")?
            .map_err(|_| "Readonly extension connection lost")??;
        response.validate_for(&request)?;
        Ok(response)
    }
    /// Caller must first negotiate support on this exact worker session.
    /// Latest readonly projection replaces older pending metadata; no task ACKs are dropped.
    pub fn publish_projection(
        &self,
        projection: winbridge_protocol::ControllerReadinessProjection,
    ) -> Result<()> {
        self.1
            .send(Some(projection))
            .map_err(|_| "Projection session closed".into())
    }
    pub async fn call(&self, request: LocalRequest) -> Result<LocalResponse> {
        self.call_legacy(request, RPC_TIMEOUT).await
    }
    pub async fn projection_info(&self) -> Result<LocalResponse> {
        self.call_legacy(LocalRequest::Info, PROJECTION_INFO_TIMEOUT)
            .await
    }
    async fn call_legacy(&self, request: LocalRequest, timeout: Duration) -> Result<LocalResponse> {
        match self
            .call_wire(WireRequest::Legacy(request), timeout)
            .await?
        {
            WireResponse::Legacy(response) => Ok(*response),
            WireResponse::Fenced(_) => {
                Err("Wrong response contract; acceptance is unknown, no fallback".into())
            }
        }
    }
    pub async fn call_fenced(&self, request: FencedRequest) -> Result<FencedResponse> {
        let context = request.context.clone();
        match self
            .call_wire(WireRequest::Fenced(Box::new(request)), RPC_TIMEOUT)
            .await?
        {
            WireResponse::Fenced(response) => {
                response.validate_for(&context)?;
                Ok(*response)
            }
            WireResponse::Legacy(_) => {
                Err("Wrong response contract; acceptance is unknown, no fallback".into())
            }
        }
    }
    async fn call_wire(&self, request: WireRequest, timeout: Duration) -> Result<WireResponse> {
        let (reply, response) = oneshot::channel();
        self.0
            .try_send(RpcCall {
                request,
                reply,
                timeout,
            })
            .map_err(|e| format!("Worker session unavailable or busy: {e}"))?;
        tokio::time::timeout(timeout, response).await
            .map_err(|_| "Worker response timeout; acceptance is unknown. Reconcile using the same task ID/idempotency key; no automatic retry occurred".to_string())?
            .map_err(|_| "Worker connection lost; acceptance is unknown. Reconcile the same task ID/idempotency key; no automatic retry occurred".to_string())?
    }
}

pub async fn controller_session<S: AsyncRead + AsyncWrite + Unpin>(
    mut socket: WebSocketStream<S>,
    mut channels: RpcChannels,
    generation: &str,
) -> Result<()> {
    let mut pending: HashMap<String, PendingReply> = HashMap::new();
    let mut pending_extensions: HashMap<String, PendingExtension> = HashMap::new();
    let mut pending_agent_updates: HashMap<String, PendingAgentUpdate> = HashMap::new();
    let mut counter = 0_u64;
    let mut nonce = 0_u64;
    let mut ping: Option<(u64, Instant)> = None;
    let mut next_ping = Instant::now();
    let timer = tokio::time::sleep_until(next_ping);
    tokio::pin!(timer);
    let mut projection_open = true;
    loop {
        let heartbeat_at = ping.map_or(next_ping, |(_, sent)| sent + HEARTBEAT_TIMEOUT);
        let deadline = pending
            .values()
            .map(|reply| reply.deadline)
            .chain(
                pending_extensions
                    .values()
                    .map(|reply| reply.sent + RPC_TIMEOUT),
            )
            .chain(
                pending_agent_updates
                    .values()
                    .map(|reply| reply.sent + AGENT_UPDATE_RPC_TIMEOUT),
            )
            .fold(heartbeat_at, Instant::min);
        if timer.deadline() != deadline {
            timer.as_mut().reset(deadline);
        }
        tokio::select! {
            _ = &mut timer => {
                let now = Instant::now();
                if ping.is_some_and(|(_, sent)| now.duration_since(sent) >= HEARTBEAT_TIMEOUT) {
                    return Err("Worker heartbeat timeout; last task state is retained".into());
                }
                if pending.values().any(|reply| now >= reply.deadline) || pending_extensions.values().any(|reply|now.duration_since(reply.sent)>=RPC_TIMEOUT)
                    || pending_agent_updates.values().any(|reply| now.duration_since(reply.sent) >= AGENT_UPDATE_RPC_TIMEOUT) {
                    return Err("Worker response timeout; reconcile the same task/key without automatic retry".into());
                }
                if ping.is_none() && now >= next_ping {
                    nonce += 1;
                    send(&mut socket, &SessionMessage::Ping { nonce }).await?;
                    ping = Some((nonce, now));
                }
            }
            call = channels.agent_updates.recv() => {
                let Some(call) = call else { return Ok(()); };
                if call.reply.is_closed() { continue; }
                if pending.len() + pending_extensions.len() + pending_agent_updates.len() >= MAX_IN_FLIGHT {
                    let _ = call.reply.send(Err("Installed-update request not sent: session busy".into()));
                    continue;
                }
                counter += 1;
                let id = format!("{generation}-{counter}");
                let message = SessionFrame::AgentUpdate(winbridge_protocol::update::AgentUpdateSessionMessage::AgentUpdateRequest {
                    id: id.clone(), request: Box::new(call.request),
                });
                let bytes = match encode(&message) {
                    Ok(bytes) => bytes,
                    Err(error) => { let _ = call.reply.send(Err(format!("{error}; request not transmitted"))); continue; }
                };
                pending_agent_updates.insert(id, PendingAgentUpdate { sent: Instant::now(), reply: call.reply });
                send_encoded(&mut socket, bytes).await?;
            }
            call=channels.extensions.recv()=> {
                let Some(call)=call else {return Ok(());};
                if call.reply.is_closed() {continue;}
                if pending.len()+pending_extensions.len()+pending_agent_updates.len()>=MAX_IN_FLIGHT {let _=call.reply.send(Err("Readonly extension query rejected: session busy".into()));continue;}
                counter+=1;
                let id=format!("{generation}-{counter}");
                let message=SessionFrame::Extension(winbridge_protocol::ExtensionSessionMessage::ExtensionRequest {id:id.clone(),request:call.request});
                let bytes=match encode(&message) {Ok(bytes)=>bytes,Err(error)=>{let _=call.reply.send(Err(error));continue;}};
                pending_extensions.insert(id,PendingExtension {sent:Instant::now(),reply:call.reply});
                send_encoded(&mut socket,bytes).await?;
            }
            changed = channels.projections.changed(), if projection_open => {
                if changed.is_err() { projection_open = false; continue; }
                let projection = channels.projections.borrow_and_update().clone();
                if let Some(projection) = projection {
                    send_frame(&mut socket, &SessionFrame::Projection(winbridge_protocol::ProjectionSessionMessage::ControllerProjection { projection: Box::new(projection) })).await?;
                }
            }
            call = channels.calls.recv() => {
                let Some(call) = call else { return Ok(()); };
                if call.reply.is_closed() { continue; }
                if pending.len()+pending_extensions.len()+pending_agent_updates.len() >= MAX_IN_FLIGHT {
                    let _ = call.reply.send(Err("Worker has 16 pending requests; retry after reconciliation".into()));
                    continue;
                }
                counter += 1;
                let id = format!("{generation}-{counter}");
                let contract = if matches!(call.request, WireRequest::Fenced(_)) { ReplyContract::Fenced } else { ReplyContract::Legacy };
                let message = match call.request {
                    WireRequest::Legacy(request) => SessionFrame::Legacy(SessionMessage::Request { id: id.clone(), request }),
                    WireRequest::Fenced(request) => SessionFrame::Fenced(FencedSessionMessage::Request { id: id.clone(), request: *request }),
                };
                let bytes = match encode(&message) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        let _ = call.reply.send(Err(format!("{error}; request rejected before transmission")));
                        continue;
                    }
                };
                // Insert before writing: losing this write/ACK leaves acceptance unknown.
                pending.insert(id.clone(), PendingReply { deadline: Instant::now() + call.timeout, contract, reply: call.reply });
                send_encoded(&mut socket, bytes).await?;
            }
            message = receive_frame(&mut socket) => {
                match message? {
                    None => {},
                    Some(SessionFrame::Legacy(SessionMessage::Pong { nonce })) if ping.is_some_and(|(expected, _)| nonce == expected) => {
                        ping = None;
                        next_ping = Instant::now() + HEARTBEAT_INTERVAL;
                    }
                    Some(SessionFrame::Legacy(SessionMessage::Response { id, response })) => {
                        let Some(reply) = pending.remove(&id) else { return Err("Unknown WebSocket response correlation ID".into()); };
                        if !matches!(reply.contract, ReplyContract::Legacy) { return Err("Legacy response to a fenced request; acceptance is unknown".into()); }
                        let _ = reply.reply.send(Ok(WireResponse::Legacy(Box::new(response))));
                    }
                    Some(SessionFrame::Fenced(FencedSessionMessage::Response { id, response })) => {
                        let Some(reply) = pending.remove(&id) else { return Err("Unknown WebSocket response correlation ID".into()); };
                        if !matches!(reply.contract, ReplyContract::Fenced) { return Err("Fenced response to a legacy request; acceptance is unknown".into()); }
                        let _ = reply.reply.send(Ok(WireResponse::Fenced(Box::new(response))));
                    }
                    Some(SessionFrame::AgentUpdate(winbridge_protocol::update::AgentUpdateSessionMessage::AgentUpdateResponse { id, response })) => {
                        let Some(pending) = pending_agent_updates.remove(&id) else { return Err("Unknown installed-update correlation ID".into()); };
                        let _ = pending.reply.send(Ok(*response));
                    }
                    Some(SessionFrame::Extension(winbridge_protocol::ExtensionSessionMessage::ExtensionResponse {id,response}))=> {
                        let Some(pending)=pending_extensions.remove(&id) else {return Err("Unknown extension correlation ID".into());};
                        let _=pending.reply.send(Ok(response));
                    }
                    _ => return Err("Unexpected message in controller session".into()),
                }
            }
        }
    }
}

#[cfg(test)]
mod agent_update_tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    use tokio_tungstenite::tungstenite::protocol::Role;
    use winbridge_protocol::update::*;

    fn request() -> AgentUpdateRequest {
        serde_json::from_value(serde_json::json!({
            "managementVersion":1,"context":{"instanceId":"test","journalIncarnation":"original"},
            "expectedWorkerGeneration":"old-worker","command":{"kind":"start","update":{
                "request":{"contractVersion":1,"idempotencyKey":"same-key",
                    "source":{"archiveName":"source.zip","archiveSha256":"a".repeat(64),"manifestSha256":"b".repeat(64),"sourceCommit":"c".repeat(40)},
                    "expected":{"installationId":"test","scopeSha256":"d".repeat(64),"workerBuildId":"build","workerConfigSha256":"e".repeat(64),"baselineManifestSha256":"f".repeat(64)}},
                "desktop":"headless","reason":"transport test"
            }}
        })).unwrap()
    }

    async fn pair() -> (
        WebSocketStream<tokio::io::DuplexStream>,
        WebSocketStream<tokio::io::DuplexStream>,
    ) {
        let (a, b) = tokio::io::duplex(65536);
        tokio::join!(
            WebSocketStream::from_raw_socket(a, Role::Client, Some(config())),
            WebSocketStream::from_raw_socket(b, Role::Server, Some(config()))
        )
    }

    #[tokio::test]
    async fn slow_projection_info_outlives_regular_rpc_while_heartbeats_continue() {
        let (socket, mut worker) = pair().await;
        let (sender, channels) = rpc_channel();
        let session = tokio::spawn(controller_session(socket, channels, "controller"));
        let publisher = sender.clone();
        let projection = tokio::spawn(async move { publisher.projection_info().await });
        let mut info_id = None;
        let wait = tokio::time::sleep(RPC_TIMEOUT + Duration::from_secs(1));
        tokio::pin!(wait);
        loop {
            tokio::select! {
                _ = &mut wait => break,
                frame = receive_frame(&mut worker) => match frame.unwrap().unwrap() {
                    SessionFrame::Legacy(SessionMessage::Ping { nonce }) => {
                        send(&mut worker, &SessionMessage::Pong { nonce }).await.unwrap();
                    }
                    SessionFrame::Legacy(SessionMessage::Request { id, request: LocalRequest::Info }) => {
                        assert!(info_id.replace(id).is_none(), "Info must not be replayed");
                    }
                    other => panic!("Unexpected frame: {other:?}"),
                }
            }
        }
        send(
            &mut worker,
            &SessionMessage::Response {
                id: info_id.unwrap(),
                response: LocalResponse::Error {
                    message: "late reply".into(),
                },
            },
        )
        .await
        .unwrap();
        assert!(matches!(projection.await.unwrap().unwrap(),
            LocalResponse::Error { message } if message == "late reply"));
        session.abort();
        let _ = session.await;
    }

    #[tokio::test]
    async fn only_projection_info_uses_the_extended_timeout() {
        let (sender, mut channel) = rpc_channel();
        let (regular, background, ()) = tokio::join!(
            biased;
            sender.call(LocalRequest::Info),
            sender.projection_info(),
            async {
                for seconds in [8, 30] {
                    let call = channel.recv().await.unwrap();
                    assert!(matches!(call.request, WireRequest::Legacy(LocalRequest::Info)));
                    assert_eq!(call.timeout, Duration::from_secs(seconds));
                    call.reply.send(Err("fixture".into())).unwrap();
                }
            }
        );
        assert!(regular.is_err() && background.is_err());
    }

    #[tokio::test]
    async fn typed_management_roundtrip_keeps_scope_and_legacy_calls_separate() {
        let (socket, mut worker) = pair().await;
        let (sender, channels) = rpc_channel();
        let session = tokio::spawn(controller_session(socket, channels, "controller"));
        let task = tokio::spawn(async move {
            let mut starts = 0;
            loop {
                match receive_frame(&mut worker).await.unwrap().unwrap() {
                    SessionFrame::Legacy(SessionMessage::Ping { nonce }) => {
                        send(&mut worker, &SessionMessage::Pong { nonce })
                            .await
                            .unwrap()
                    }
                    SessionFrame::AgentUpdate(AgentUpdateSessionMessage::AgentUpdateRequest {
                        id,
                        request,
                    }) => {
                        starts += 1;
                        assert!(matches!(request.command, AgentUpdateCommand::Start { .. }));
                        let response = AgentUpdateReply {
                            management_version: 1,
                            outcome: AgentUpdateOutcome::Responded,
                            context: Some(request.context),
                            worker_generation: Some("old-worker".into()),
                            installation: None,
                            operation: None,
                            error: Some("Admission refused by fixture".into()),
                        };
                        send_frame(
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
                    }
                    SessionFrame::Legacy(SessionMessage::Request {
                        id,
                        request: LocalRequest::Info,
                    }) => {
                        assert_eq!(starts, 1);
                        send(
                            &mut worker,
                            &SessionMessage::Response {
                                id,
                                response: LocalResponse::Error {
                                    message: "legacy route".into(),
                                },
                            },
                        )
                        .await
                        .unwrap();
                        return;
                    }
                    other => panic!("Unexpected frame: {other:?}"),
                }
            }
        });
        let reply = sender.call_agent_update(request()).await.unwrap();
        assert_eq!(reply.outcome, AgentUpdateOutcome::Responded);
        assert_eq!(reply.error.as_deref(), Some("Admission refused by fixture"));
        assert!(
            matches!(sender.call(LocalRequest::Info).await.unwrap(), LocalResponse::Error { message } if message == "legacy route")
        );
        task.await.unwrap();
        session.abort();
        let _ = session.await;
    }

    #[tokio::test]
    async fn lost_start_reply_is_unknown_without_replay() {
        let (socket, mut worker) = pair().await;
        let (sender, channels) = rpc_channel();
        let session = tokio::spawn(controller_session(socket, channels, "controller"));
        let starts = Arc::new(AtomicUsize::new(0));
        let count = starts.clone();
        let task = tokio::spawn(async move {
            loop {
                match receive_frame(&mut worker).await.unwrap().unwrap() {
                    SessionFrame::Legacy(SessionMessage::Ping { nonce }) => {
                        send(&mut worker, &SessionMessage::Pong { nonce })
                            .await
                            .unwrap()
                    }
                    SessionFrame::AgentUpdate(AgentUpdateSessionMessage::AgentUpdateRequest {
                        request,
                        ..
                    }) => {
                        assert!(matches!(request.command, AgentUpdateCommand::Start { .. }));
                        count.fetch_add(1, Ordering::SeqCst);
                        return; // Lose ACK after receiving the original Start.
                    }
                    other => panic!("Unexpected frame: {other:?}"),
                }
            }
        });
        let error =
            tokio::time::timeout(Duration::from_secs(5), sender.call_agent_update(request()))
                .await
                .unwrap()
                .unwrap_err();
        assert!(error.contains("same key"), "{error}");
        task.await.unwrap();
        assert_eq!(starts.load(Ordering::SeqCst), 1);
        assert!(session.await.unwrap().is_err());
    }
}
