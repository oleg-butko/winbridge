//! Normal worker IPC with the same authenticated server-process binding used
//! by activation. History/output use the normal frame bound, not supervisor's.
use serde::{de::DeserializeOwned, Serialize};
use std::{io, time::Duration};

pub async fn call_pinned<Q: Serialize, R: DeserializeOwned>(
    address: &str,
    expected_pid: u32,
    request: &Q,
) -> io::Result<R> {
    call_pinned_with_timeout(address, expected_pid, request, super::IPC_TIMEOUT).await
}

pub async fn call_pinned_with_timeout<Q: Serialize, R: DeserializeOwned>(
    address: &str,
    expected_pid: u32,
    request: &Q,
    deadline: Duration,
) -> io::Result<R> {
    tokio::time::timeout(deadline, async {
        let stream =
            super::supervisor::connect_with_timeout(address, expected_pid, deadline).await?;
        super::exchange(stream, request).await
    })
    .await
    .map_err(|_| {
        io::Error::other("Pinned worker IPC timeout; no request was automatically retried")
    })?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;
    use winbridge_protocol::{LocalRequest, LocalResponse, OutputChunk, OutputStream};
    static NEXT_PIPE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    fn address(root: &std::path::Path) -> String {
        // Unique local IPC only; this does not create a network listener.
        let id = format!(
            "{:08x}-89ab-4cde-8f01-{:012x}",
            std::process::id(),
            NEXT_PIPE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        super::super::supervisor::endpoint(root, &id).unwrap()
    }

    fn listener(root: &std::path::Path) -> (String, super::super::supervisor::Listener) {
        let address = address(root);
        let listener = super::super::supervisor::Listener::bind(&address).unwrap();
        (address, listener)
    }

    #[tokio::test]
    async fn real_saved_output_larger_than_supervisor_bound_is_not_truncated() {
        let root = tempfile::tempdir().unwrap();
        let (address, mut listener) = listener(root.path());
        let request = LocalRequest::ReadOutput {
            task_id: "task".into(),
            after_sequence: 0,
        };
        let server = tokio::spawn(async move {
            for attempt in 0..2 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let raw = super::super::read_frame(&mut stream).await.unwrap();
                assert!(matches!(
                    serde_json::from_slice::<LocalRequest>(&raw).unwrap(),
                    LocalRequest::ReadOutput { .. }
                ));
                let response = LocalResponse::Output {
                    chunks: (0..24)
                        .map(|index| OutputChunk {
                            sequence: index + 1,
                            stream: OutputStream::Stdout,
                            offset: index * 8192,
                            bytes: vec![b'x'; 8192],
                        })
                        .collect(),
                };
                let bytes = serde_json::to_vec(&response).unwrap();
                assert!(bytes.len() > 64 * 1024 && bytes.len() < super::super::MAX_FRAME_BYTES);
                let sent = super::super::write_frame(&mut stream, &bytes).await;
                // The old client rejects the header and may close mid-payload.
                if attempt == 1 {
                    sent.unwrap();
                }
            }
        });
        let old: io::Result<LocalResponse> =
            super::super::supervisor::call(&address, std::process::id(), &request).await;
        assert!(old.unwrap_err().to_string().contains("limit 65536"));
        let response: LocalResponse = call_pinned(&address, std::process::id(), &request)
            .await
            .unwrap();
        let LocalResponse::Output { chunks } = response else {
            panic!("Saved output missing")
        };
        assert_eq!(
            chunks
                .into_iter()
                .flat_map(|chunk| chunk.bytes)
                .collect::<Vec<_>>(),
            vec![b'x'; 192 * 1024]
        );
        server.await.unwrap();
    }

    #[tokio::test]
    async fn normal_reply_can_outlive_the_private_supervisor_timeout() {
        let root = tempfile::tempdir().unwrap();
        let (address, mut listener) = listener(root.path());
        let server = tokio::spawn(async move {
            for attempt in 0..2 {
                let (mut stream, _) = listener.accept().await.unwrap();
                super::super::read_frame(&mut stream).await.unwrap();
                // A small reply can still require real journal/scope checks.
                // The old supervisor client expires after 3 seconds.
                tokio::time::sleep(Duration::from_secs(4)).await;
                let bytes = serde_json::to_vec(&LocalResponse::Tasks { tasks: vec![] }).unwrap();
                let sent = super::super::write_frame(&mut stream, &bytes).await;
                if attempt == 1 {
                    sent.unwrap();
                }
            }
        });
        let request = LocalRequest::ListTasks;
        let old: io::Result<LocalResponse> =
            super::super::supervisor::call(&address, std::process::id(), &request).await;
        assert!(old.unwrap_err().to_string().contains("timeout"));
        let new: LocalResponse = call_pinned(&address, std::process::id(), &request)
            .await
            .unwrap();
        assert!(matches!(new, LocalResponse::Tasks { tasks } if tasks.is_empty()));
        server.await.unwrap();
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn busy_normal_pipe_uses_the_callers_connection_budget() {
        use tokio::net::windows::named_pipe::ServerOptions;
        let root = tempfile::tempdir().unwrap();
        let address = address(root.path());
        let pipe = ServerOptions::new()
            .first_pipe_instance(true)
            .max_instances(1)
            .reject_remote_clients(true)
            .create(&address)
            .unwrap();
        let first_address = address.clone();
        let blocker = tokio::spawn(async move {
            super::super::supervisor::connect(&first_address, std::process::id())
                .await
                .unwrap()
        });
        pipe.connect().await.unwrap();
        let blocker = blocker.await.unwrap();
        let server_address = address.clone();
        let server = tokio::spawn(async move {
            // Before the fix the inherited 3s private connect timer expired,
            // although the normal caller had granted 6s for this whole call.
            tokio::time::sleep(Duration::from_secs(4)).await;
            // Recreate the only server instance rather than reusing Tokio's
            // connected readiness registration after DisconnectNamedPipe.
            drop(blocker);
            drop(pipe);
            let mut pipe = ServerOptions::new()
                .first_pipe_instance(true)
                .max_instances(1)
                .reject_remote_clients(true)
                .create(&server_address)
                .unwrap();
            pipe.connect().await.unwrap();
            super::super::read_frame(&mut pipe).await.unwrap();
            let response = serde_json::to_vec(&LocalResponse::Tasks { tasks: vec![] }).unwrap();
            super::super::write_frame(&mut pipe, &response)
                .await
                .unwrap();
        });
        let response: LocalResponse = call_pinned_with_timeout(
            &address,
            std::process::id(),
            &LocalRequest::ListTasks,
            Duration::from_secs(6),
        )
        .await
        .unwrap();
        assert!(matches!(response, LocalResponse::Tasks { tasks } if tasks.is_empty()));
        server.await.unwrap();
    }

    #[tokio::test]
    async fn different_server_pid_is_rejected_before_sending_request() {
        let root = tempfile::tempdir().unwrap();
        let (address, mut listener) = listener(root.path());
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            assert!(super::super::read_frame(&mut stream).await.is_err());
        });
        let result: io::Result<LocalResponse> =
            call_pinned(&address, std::process::id() + 1, &LocalRequest::Info).await;
        assert!(result.is_err());
        server.await.unwrap();
    }

    #[tokio::test]
    async fn oversized_normal_reply_is_rejected_without_a_second_connection() {
        let root = tempfile::tempdir().unwrap();
        let (address, mut listener) = listener(root.path());
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            super::super::read_frame(&mut stream).await.unwrap();
            stream
                .write_u32_le((super::super::MAX_FRAME_BYTES + 1) as u32)
                .await
                .unwrap();
            assert!(
                tokio::time::timeout(Duration::from_millis(50), listener.accept())
                    .await
                    .is_err()
            );
        });
        let result: io::Result<LocalResponse> =
            call_pinned(&address, std::process::id(), &LocalRequest::Info).await;
        assert!(result.unwrap_err().to_string().contains("1048576"));
        server.await.unwrap();
    }
}
