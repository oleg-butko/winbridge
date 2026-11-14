//! Live primary desktop registration. Stateless support/artifact queries return
//! before Tauri setup, so they never create this session or its endpoint.
use std::{io, path::Path, sync::Arc};
use tauri::Manager;
use winbridge_platform::{infrastructure, source_files::PinnedDirectory};
use winbridge_protocol::{
    update::{DesktopSessionBinding, DesktopSessionHello, DesktopSessionReply},
    ArtifactRole,
};
use winbridge_transport::{desktop_session as wire, supervisor as ipc};

pub(super) struct LiveSession {
    pub(super) binding: DesktopSessionBinding,
    pub(super) runtime: Arc<PinnedDirectory>,
}
impl LiveSession {
    fn capture(runtime: &Path) -> io::Result<Self> {
        let pin = PinnedDirectory::acquire(runtime, None)?;
        let runtime = runtime.canonicalize()?;
        let binding = DesktopSessionBinding {
            session_id: uuid::Uuid::new_v4().to_string(),
            process: infrastructure::stamp(std::process::id())?,
            descriptor: winbridge_build_identity::artifact_descriptor(ArtifactRole::Desktop),
            runtime_directory: runtime
                .to_str()
                .ok_or_else(|| io::Error::other("Desktop runtime must be UTF-8"))?
                .into(),
            runtime_identity: pin.identity().into(),
        };
        Ok(Self {
            binding,
            runtime: Arc::new(pin),
        })
    }
    pub(super) fn require_current(&self) -> io::Result<()> {
        self.runtime.revalidate()?;
        if !infrastructure::matches(&self.binding.process)? {
            return Err(io::Error::other("Original desktop session process changed"));
        }
        Ok(())
    }
    fn reply(&self, hello: &DesktopSessionHello) -> io::Result<DesktopSessionReply> {
        if !hello.valid() {
            return Err(io::Error::other(
                "Desktop session contract/challenge rejected",
            ));
        }
        self.runtime.revalidate()?;
        if !infrastructure::matches(&self.binding.process)? {
            return Err(io::Error::other("Original desktop session process changed"));
        }
        Ok(DesktopSessionReply {
            contract_version: 1,
            challenge: hello.challenge.clone(),
            session: self.binding.clone(),
        })
    }
}

struct SessionServer {
    task: tauri::async_runtime::JoinHandle<()>,
    session: Arc<LiveSession>,
}
impl Drop for SessionServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl SessionServer {
    #[cfg(test)]
    async fn close(mut self) {
        self.task.abort();
        let _ = (&mut self.task).await;
    }
    async fn start(runtime: &Path) -> io::Result<Self> {
        let session = Arc::new(LiveSession::capture(runtime)?);
        let address = wire::endpoint(runtime, &session.binding.runtime_identity)?;
        let mut listener = ipc::Listener::bind(&address)?;
        let state = session.clone();
        let task = tauri::async_runtime::spawn(async move {
            loop {
                if state.runtime.revalidate().is_err() {
                    break;
                }
                let (mut stream, _) = match listener.accept().await {
                    Ok(peer) => peer,
                    Err(error) if error.kind() == io::ErrorKind::ConnectionAborted => continue,
                    Err(error) => {
                        eprintln!("Desktop session listener stopped: {error}");
                        break;
                    }
                };
                // One bounded readonly exchange. Unknown commands/fields never
                // fall back to an exit route and never touch drafts or UI.
                let hello: DesktopSessionHello = match ipc::read(&mut stream).await {
                    Ok(hello) => hello,
                    Err(_) => continue,
                };
                let reply = match state.reply(&hello) {
                    Ok(reply) => reply,
                    Err(_) => continue,
                };
                let _ = ipc::write(&mut stream, &reply).await;
            }
        });
        Ok(Self { task, session })
    }
}

pub fn setup(app: &tauri::AppHandle, runtime: &Path) {
    match tauri::async_runtime::block_on(SessionServer::start(runtime)) {
        Ok(server) => {
            super::desktop_prepare::setup(app, server.session.clone());
            super::diagnostics::event(
                app,
                "desktop.session.ready",
                serde_json::json!({
                    "sessionId":server.session.binding.session_id,
                    "process":server.session.binding.process,
                    "runtimeIdentity":server.session.binding.runtime_identity,
                    "prepareExitContract":null,
                }),
            );
            app.manage(server);
        }
        Err(error) => {
            super::diagnostics::event(
                app,
                "desktop.session.unavailable",
                serde_json::json!({"error":error.to_string()}),
            );
            eprintln!("Desktop update session unavailable; interface remains open: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winbridge_transport::local_peer::LocalPeerStream;

    #[tokio::test]
    async fn live_primary_session_binds_real_pipe_server_and_keeps_same_session_across_observations(
    ) {
        let root = tempfile::tempdir().unwrap();
        let runtime = root.path().canonicalize().unwrap();
        let server = SessionServer::start(&runtime).await.unwrap();
        let address = wire::endpoint(&runtime, &server.session.binding.runtime_identity).unwrap();
        let id = server.session.binding.session_id.clone();
        for _ in 0..2 {
            let mut stream = wire::connect(&address).await.unwrap();
            let peer = stream.local_peer().unwrap();
            assert_eq!(peer.process_id(), std::process::id());
            let hello = DesktopSessionHello {
                contract_version: 1,
                challenge: uuid::Uuid::new_v4().to_string(),
            };
            let reply = wire::handshake(&mut stream, &hello).await.unwrap();
            assert_eq!(reply.contract_version, 1);
            assert_eq!(reply.challenge, hello.challenge);
            assert_eq!(reply.session, server.session.binding);
            assert_eq!(reply.session.session_id, id);
        }
        assert!(!runtime
            .join(winbridge_core::desktop_state::DESKTOP_STATE_FILE)
            .exists());
        assert!(!runtime.join("logs").exists());
        assert!(!runtime.join("update-state").exists());
        server.close().await;
    }

    #[tokio::test]
    async fn live_session_refuses_control_fields_and_exclusive_duplicate_listener() {
        let root = tempfile::tempdir().unwrap();
        let runtime = root.path().canonicalize().unwrap();
        let server = SessionServer::start(&runtime).await.unwrap();
        assert!(SessionServer::start(&runtime).await.is_err());
        let address = wire::endpoint(&runtime, &server.session.binding.runtime_identity).unwrap();
        let mut stream = wire::connect(&address).await.unwrap();
        winbridge_transport::write_frame(&mut stream, br#"{"contractVersion":1,"challenge":"ab234567-89ab-4cde-8f01-23456789abcd","command":"prepare_exit"}"#).await.unwrap();
        assert!(
            tokio::time::timeout(ipc::TIMEOUT, winbridge_transport::read_frame(&mut stream))
                .await
                .unwrap()
                .is_err()
        );
        assert_eq!(std::fs::read_dir(&runtime).unwrap().count(), 0);
        server.close().await;
    }
}
