//! Transport routing only. The selected pipe never grants authority; original
//! typed handlers still validate peer, nonce, current owner and phase.
use winbridge_transport::supervisor as ipc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Channel {
    Ready,
    Handoff,
    Control,
}

pub(super) async fn accept_next(
    ready: &mut ipc::Listener,
    handoff: &mut ipc::Listener,
    control: Option<&mut ipc::Listener>,
) -> std::io::Result<(Channel, ipc::Stream, u32)> {
    let control = async {
        match control {
            Some(listener) => listener.accept().await,
            None => std::future::pending().await,
        }
    };
    let (channel, result) = tokio::select! {
        result = ready.accept() => (Channel::Ready, result),
        result = handoff.accept() => (Channel::Handoff, result),
        result = control => (Channel::Control, result),
    };
    result.map(|(stream, pid)| (channel, stream, pid))
}

#[cfg(test)]
mod tests;
