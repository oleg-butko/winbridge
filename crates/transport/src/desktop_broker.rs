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

#[cfg(windows)]
mod native {
    use super::*;
    use crate::supervisor as ipc;
    use winbridge_platform::infrastructure::PinnedProcess;
    use winbridge_protocol::{update::*, LocalRequest, LocalResponse};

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
        let reply: DesktopExitBrokerReply = ipc::call_with_timeout(
            &endpoint(normal_worker)?,
            expected.process.process_id,
            request,
            ipc::CONTROL_TIMEOUT,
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
pub use native::{observe_configured, BrokerObservation};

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
