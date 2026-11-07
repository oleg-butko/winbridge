//! One retained actor can service every bound channel after lost ACKs. No
//! listener moves to a background task. No SQLite transaction or worker Store
//! mutex crosses an IPC await; the original authority lease stays on self.
use super::super::dispatcher::{accept_next, Channel};
use super::*;

impl FreshBridgeAdmission {
    /// A channel is only routing. In particular, control acceptance before a
    /// known Handoff cannot construct an action or a callback capability.
    pub async fn serve_next(&mut self) -> Result<()> {
        if self.abort_pending() {
            return self.serve_abort_once().await;
        }
        let result = async {
            need(
                self.commit.is_some() && self.owner.is_some() && self.journal.is_some(),
                "Dispatch requires this process's known new admission COMMIT",
            )?;
            let budget = if self.handoff.is_some() {
                self.original.require_handoff_observation_scope(
                    self.original.bootstrap().worker.process.process_id,
                )?;
                ipc::TIMEOUT
            } else {
                match self.original.remaining_startup() {
                    Ok(budget) => budget,
                    Err(_) => return self.serve_abort_once().await,
                }
            };
            self.reason =
                Some("Original bridge IPC unconfirmed; retain same listeners/attempts".into());
            let ready = self
                .ready_listener
                .as_mut()
                .ok_or("Original Ready listener missing")?;
            let handoff = self
                .handoff_listener
                .as_mut()
                .ok_or("Original Handoff listener missing")?;
            let control = self
                .handoff
                .as_mut()
                .and_then(|h| h.control_listener_if_bound());
            let ordinary = tokio::time::timeout(budget, accept_next(ready, handoff, control));
            let (channel, stream, pid) = tokio::select! {
                ordinary = ordinary => {
                    let (channel, stream, pid) = ordinary
                        .map_err(|_| "Original bridge accept timeout; retain same listeners/attempts")?
                        .map_err(|e| e.to_string())?;
                    (Some(channel), stream, pid)
                },
                abort = self.abort.listener.as_mut().ok_or("Original abort listener missing")?.accept() => {
                    let (stream, pid) = abort.map_err(|e|e.to_string())?;
                    (None, stream, pid)
                },
            };
            let Some(channel) = channel else { return self.handle_abort_stream(stream, pid).await; };
            match channel {
                Channel::Ready => self.handle_ready_stream(stream, pid).await,
                Channel::Handoff => self.handle_handoff_stream(stream, pid).await,
                Channel::Control => self.handle_control_stream(stream, pid).await,
            }
        }
        .await;
        self.reason = result
            .as_ref()
            .err()
            .map(|e: &String| e.chars().take(1000).collect());
        result
    }
}
