//! Installed-management IPC is derived from the configured worker, separate
//! from frozen LocalRequest and the supervisor's private nonce channel.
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
            r"\\.\pipe\WinBridge-{}-update-management-{}",
            crate::windows::user_sid()?,
            &hash[..32]
        ))
    }
    #[cfg(unix)]
    {
        Ok(std::path::Path::new(normal_worker)
            .parent()
            .ok_or_else(|| io::Error::other("Configured worker parent missing"))?
            .join(format!("m-{}.sock", &hash[..24]))
            .to_string_lossy()
            .into_owned())
    }
}

#[cfg(windows)]
pub async fn call(
    original: &crate::desktop_broker::ConfiguredWorkerObservation,
    normal_worker: &str,
    request: &winbridge_protocol::update::UpdateManagementRequest,
) -> io::Result<winbridge_protocol::update::UpdateManagementReply> {
    use winbridge_protocol::update::UpdateManagementCommand;
    original.process().require_live()?;
    if original.process().identity() != &request.worker.process {
        return Err(io::Error::other(
            "Management requires the same configured worker",
        ));
    }
    // Start can verify the installed set and scan retained history before
    // acknowledging the request. This only bounds the client's reply wait.
    let timeout = match &request.command {
        UpdateManagementCommand::Start { .. } => std::time::Duration::from_secs(120),
        _ => crate::supervisor::CONTROL_TIMEOUT,
    };
    let reply: winbridge_protocol::update::UpdateManagementReply =
        crate::supervisor::call_with_timeout(
            &endpoint(normal_worker)?,
            original.process().identity().process_id,
            request,
            timeout,
        )
        .await?;
    original.process().require_live()?;
    if reply.management_version != 1 || reply.worker != request.worker {
        return Err(io::Error::other(
            "Management reply changed worker/scope; no rebind",
        ));
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn management_does_not_share_the_normal_or_desktop_endpoint() {
        let normal = crate::endpoint(std::path::Path::new("/tmp"), "example").unwrap();
        let management = endpoint(&normal).unwrap();
        assert_ne!(management, normal);
        assert_ne!(
            management,
            crate::desktop_broker::endpoint(&normal).unwrap()
        );
        assert_eq!(endpoint(&normal).unwrap(), management);
        assert!(endpoint("").is_err());
        assert!(endpoint("worker\nother").is_err());
    }
}
