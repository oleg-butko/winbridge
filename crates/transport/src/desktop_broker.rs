//! Separate desktop broker derived ONLY from the configured normal worker IPC.
use sha2::{Digest, Sha256};
use std::io;

pub fn endpoint(normal_worker: &str) -> io::Result<String> {
    if normal_worker.is_empty()
        || normal_worker.len() > 1024
        || normal_worker.chars().any(char::is_control)
    {
        return Err(io::Error::other("Invalid configured worker endpoint"));
    }
    let hash = format!("{:x}", Sha256::digest(normal_worker.as_bytes()));
    #[cfg(windows)]
    {
        Ok(format!(
            r"\\.\pipe\WinBridge-{}-desktop-broker-{}",
            crate::windows::user_sid()?,
            &hash[..32]
        ))
    }
    #[cfg(unix)]
    {
        Ok(std::path::Path::new(normal_worker)
            .parent()
            .ok_or_else(|| io::Error::other("Worker endpoint parent missing"))?
            .join(format!("b-{}.sock", &hash[..24]))
            .to_string_lossy()
            .into_owned())
    }
}

#[cfg(any(windows, test))]
pub(crate) const INSPECTION_REPLY_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(120);

#[cfg(windows)]
mod native {
    use super::*;
    use crate::supervisor as ipc;
    use std::time::Duration;
    use winbridge_platform::infrastructure::PinnedProcess;
    use winbridge_protocol::{update::*, LocalRequest, LocalResponse};

    // Reservation revalidates the installed runtime and binds the original GUI.
    // The Desktop driver also caps this exchange at its original Save/Exit deadline.
    const RESERVATION_REPLY_TIMEOUT: Duration = Duration::from_secs(180);

    /// Capture the configured normal server independently of any command
    /// payload. The GUI separately checks this OS process against its original
    /// installed image/manifest pins before retaining the resulting binding.
    #[must_use = "retain the original configured process; do not rebind after exit"]
    pub struct ConfiguredWorkerObservation {
        process: PinnedProcess,
        info: winbridge_protocol::WorkerInfo,
    }
    impl ConfiguredWorkerObservation {
        pub fn process(&self) -> &PinnedProcess {
            &self.process
        }
        pub fn binding(
            &self,
            config_sha256: &str,
            worker_state_directory: &std::path::Path,
        ) -> io::Result<SupervisorWorkerBinding> {
            self.process.require_live()?;
            Ok(SupervisorWorkerBinding {
                process: self.process.identity().clone(),
                build: self
                    .info
                    .build
                    .clone()
                    .ok_or_else(|| io::Error::other("Configured worker build unavailable"))?,
                context: self
                    .info
                    .fenced_requests
                    .as_ref()
                    .ok_or_else(|| io::Error::other("Configured worker scope unavailable"))?
                    .context
                    .clone(),
                generation: self.info.generation.clone(),
                config_sha256: config_sha256.into(),
                endpoint: ipc::endpoint(worker_state_directory, &self.info.generation)?,
            })
        }
    }
    pub async fn capture_configured(
        normal_worker: &str,
    ) -> io::Result<ConfiguredWorkerObservation> {
        use crate::local_peer::LocalPeerStream;
        let mut stream = crate::desktop_session::connect(normal_worker).await?;
        let peer = stream.local_peer()?;
        let process = PinnedProcess::live(&winbridge_platform::infrastructure::stamp(
            peer.process_id(),
        )?)?;
        let response: LocalResponse = tokio::time::timeout(
            crate::IPC_TIMEOUT,
            crate::exchange(&mut stream, &LocalRequest::Info),
        )
        .await
        .map_err(|_| io::Error::other("Configured worker capture timeout; no command sent"))??;
        process.require_live()?;
        let LocalResponse::Info { info } = response else {
            return Err(io::Error::other("Configured normal worker Info rejected"));
        };
        if info.platform != "windows"
            || info.journal_recovery_required.is_some()
            || info.maintenance_error.is_some()
            || info.journal_inspection.is_some()
        {
            return Err(io::Error::other(
                "Configured normal worker unavailable/recovery; no GUI control",
            ));
        }
        Ok(ConfiguredWorkerObservation {
            process,
            info: *info,
        })
    }

    /// DTO access alone is never exit permission. The original configured
    /// worker handle is kept across both normal Info and broker exchanges.
    #[must_use = "Retain original configured-worker observation"]
    pub struct BrokerObservation {
        reply: DesktopExitBrokerReply,
        worker: PinnedProcess,
    }
    impl BrokerObservation {
        pub fn reply(&self) -> &DesktopExitBrokerReply {
            &self.reply
        }
        pub fn require_worker_live(&self) -> io::Result<()> {
            self.worker.require_live()
        }
    }

    async fn configured_worker(
        normal_worker: &str,
        expected: &SupervisorWorkerBinding,
    ) -> io::Result<PinnedProcess> {
        let original = PinnedProcess::live(&expected.process)?;
        let mut normal = ipc::connect(normal_worker, expected.process.process_id).await?;
        let info: LocalResponse = tokio::time::timeout(
            crate::IPC_TIMEOUT,
            crate::exchange(&mut normal, &LocalRequest::Info),
        )
        .await
        .map_err(|_| {
            io::Error::other("Configured worker Info timeout; no broker request sent")
        })??;
        let LocalResponse::Info { info } = info else {
            return Err(io::Error::other("Configured worker Info unavailable"));
        };
        if info.generation != expected.generation
            || info.build.as_ref() != Some(&expected.build)
            || info.fenced_requests.as_ref().map(|f| &f.context) != Some(&expected.context)
        {
            return Err(io::Error::other(
                "Configured worker generation/build/context differs; no broker request sent",
            ));
        }
        original.require_live()?;
        Ok(original)
    }

    #[must_use = "keep the authenticated original worker through the GUI action"]
    pub struct ControlInspectionObservation {
        reply: DesktopControlInspectionReply,
        worker: PinnedProcess,
    }
    impl ControlInspectionObservation {
        pub fn reply(&self) -> &DesktopControlInspectionReply {
            &self.reply
        }
        pub fn require_worker_live(&self) -> io::Result<()> {
            self.worker.require_live()
        }
    }
    /// Callback of the ORIGINAL GUI only. The broker independently authenticates
    /// the actual client process and reads its committed outbox. No retry.
    pub async fn inspect_configured(
        normal_worker: &str,
        expected: &SupervisorWorkerBinding,
        request: &DesktopControlInspection,
    ) -> io::Result<ControlInspectionObservation> {
        if !request.valid() {
            return Err(io::Error::other(
                "Invalid control inspection; no frame sent",
            ));
        }
        let worker = configured_worker(normal_worker, expected).await?;
        let reply: DesktopControlInspectionReply = ipc::call_with_timeout(
            &endpoint(normal_worker)?,
            expected.process.process_id,
            request,
            INSPECTION_REPLY_TIMEOUT,
        )
        .await?;
        worker.require_live()?;
        if reply.contract_version != 2 || reply.worker != *expected {
            return Err(io::Error::other(
                "Control inspection belongs to another original worker",
            ));
        }
        if let DesktopControlInspectionOutcome::Authorized { authorization } = &reply.outcome {
            if authorization.request != *request || authorization.worker != *expected {
                return Err(io::Error::other(
                    "Control inspection reply command/binding differs",
                ));
            }
        }
        Ok(ControlInspectionObservation { reply, worker })
    }

    /// Neither the caller nor an updater can nominate a replacement endpoint:
    /// normal_worker comes from desktop configuration (or trusted worker scope).
    /// First authenticate THAT normal server, then the broker of the SAME
    /// original process. No timeout/malformed reply triggers another request.
    pub async fn observe_configured(
        normal_worker: &str,
        expected: &SupervisorWorkerBinding,
        request: &DesktopExitBrokerRequest,
    ) -> io::Result<BrokerObservation> {
        if !request.valid() {
            return Err(io::Error::other(
                "Invalid desktop broker request; no frame sent",
            ));
        }
        let original = configured_worker(normal_worker, expected).await?;
        let reply_timeout = match &request.command {
            DesktopExitBrokerCommand::Reserve { .. } | DesktopExitBrokerCommand::Observe { .. } => {
                RESERVATION_REPLY_TIMEOUT
            }
            _ => INSPECTION_REPLY_TIMEOUT,
        };
        let reply: DesktopExitBrokerReply = ipc::call_with_timeout(
            &endpoint(normal_worker)?,
            expected.process.process_id,
            request,
            reply_timeout,
        )
        .await?;
        original.require_live()?;
        if reply.contract_version != 1 || reply.worker != *expected {
            return Err(io::Error::other(
                "Desktop broker belongs to another original worker",
            ));
        }
        Ok(BrokerObservation {
            reply,
            worker: original,
        })
    }
}
#[cfg(windows)]
pub use native::{
    capture_configured, inspect_configured, observe_configured, BrokerObservation,
    ConfiguredWorkerObservation, ControlInspectionObservation,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broker_name_is_bound_to_configured_worker_and_separate_from_session_channel() {
        let first = endpoint("/fixture/worker-a.sock").unwrap();
        assert_eq!(first, endpoint("/fixture/worker-a.sock").unwrap());
        assert_ne!(first, endpoint("/fixture/worker-b.sock").unwrap());
        assert_ne!(
            first,
            crate::desktop_session::endpoint(std::path::Path::new("/fixture"), "file:1").unwrap()
        );
        for bad in ["", "worker\naddress", "worker\0address"] {
            assert!(endpoint(bad).is_err());
        }
    }
}
