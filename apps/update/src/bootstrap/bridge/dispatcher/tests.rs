//! Real local IPC routing/cancellation, not original-worker authorization.
use super::*;
use serde_json::{json, Value};
use std::time::Duration;

struct Fixture {
    ready: ipc::Listener,
    handoff: ipc::Listener,
    control: ipc::Listener,
    addresses: Vec<String>,
    // Listeners/streams/tasks must close before deleting the Unix socket paths.
    _directory: tempfile::TempDir,
}
impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let addresses: Vec<_> = (0..3)
            .map(|_| ipc::endpoint(directory.path(), &uuid::Uuid::new_v4().to_string()).unwrap())
            .collect();
        Self {
            ready: ipc::Listener::bind(&addresses[0]).unwrap(),
            handoff: ipc::Listener::bind(&addresses[1]).unwrap(),
            control: ipc::Listener::bind(&addresses[2]).unwrap(),
            addresses,
            _directory: directory,
        }
    }
    fn request(&self, index: usize, marker: &'static str) -> tokio::task::JoinHandle<Value> {
        let address = self.addresses[index].clone();
        tokio::spawn(async move {
            ipc::call(&address, std::process::id(), &json!({"marker":marker}))
                .await
                .unwrap()
        })
    }
    async fn next(&mut self, control_enabled: bool) -> (Channel, ipc::Stream, u32) {
        tokio::time::timeout(
            Duration::from_secs(2),
            accept_next(
                &mut self.ready,
                &mut self.handoff,
                control_enabled.then_some(&mut self.control),
            ),
        )
        .await
        .unwrap()
        .unwrap()
    }
}
async fn echo(mut stream: ipc::Stream, pid: u32) -> Value {
    assert_eq!(
        pid,
        std::process::id(),
        "Kernel-reported same-process test client"
    );
    let request: Value = ipc::read(&mut stream).await.unwrap();
    ipc::write(&mut stream, &request).await.unwrap();
    request
}

#[tokio::test]
async fn bridge_dispatcher_routes_each_real_endpoint_without_waiting_for_a_different_channel() {
    let mut f = Fixture::new();
    for (index, expected) in [
        (1, Channel::Handoff),
        (0, Channel::Ready),
        (2, Channel::Control),
    ] {
        let client = f.request(index, "same retained actor");
        let (channel, stream, pid) = f.next(true).await;
        assert_eq!(channel, expected);
        let request = echo(stream, pid).await;
        assert_eq!(client.await.unwrap(), request);
    }
}

#[tokio::test]
async fn bridge_dispatcher_cancelled_accept_keeps_original_listeners_and_competing_connections() {
    let mut f = Fixture::new();
    assert!(tokio::time::timeout(
        Duration::from_millis(20),
        accept_next(&mut f.ready, &mut f.handoff, Some(&mut f.control),)
    )
    .await
    .is_err());
    let first = f.request(1, "handoff observation after lost ACK");
    let second = f.request(2, "control observation after lost ACK");
    let mut selected = Vec::new();
    for _ in 0..2 {
        let (channel, stream, pid) = f.next(true).await;
        selected.push(channel);
        echo(stream, pid).await;
    }
    assert!(selected.contains(&Channel::Handoff));
    assert!(selected.contains(&Channel::Control));
    assert_eq!(
        first.await.unwrap()["marker"],
        "handoff observation after lost ACK"
    );
    assert_eq!(
        second.await.unwrap()["marker"],
        "control observation after lost ACK"
    );
}

#[tokio::test]
async fn bridge_dispatcher_disabled_control_never_falls_back_to_ready_or_handoff() {
    let mut f = Fixture::new();
    let control = f.request(2, "not a Ready request");
    // The pipe exists but is deliberately not an enabled dispatch source.
    assert!(tokio::time::timeout(
        Duration::from_millis(20),
        accept_next(&mut f.ready, &mut f.handoff, None,)
    )
    .await
    .is_err());
    let ready = f.request(0, "actual Ready request");
    let (channel, stream, pid) = f.next(false).await;
    assert_eq!(channel, Channel::Ready);
    echo(stream, pid).await;
    assert_eq!(ready.await.unwrap()["marker"], "actual Ready request");
    let (channel, stream, pid) = f.next(true).await;
    assert_eq!(channel, Channel::Control);
    echo(stream, pid).await;
    assert_eq!(control.await.unwrap()["marker"], "not a Ready request");
}
