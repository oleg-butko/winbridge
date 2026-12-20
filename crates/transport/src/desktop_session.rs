//! Same-user desktop session channel. A successful connection is not authority;
//! bind its OS peer to an original process BEFORE transmitting the handshake.
use crate::supervisor::{self, ClientStream};
use sha2::{Digest, Sha256};
use std::{io, path::Path};
use winbridge_protocol::update::{DesktopSessionHello, DesktopSessionReply};

/// Identity is from the caller's held runtime directory, never a path in a reply.
/// No filesystem access or cleanup is performed here.
pub fn endpoint(runtime: &Path, identity: &str) -> io::Result<String> {
    if identity.is_empty()
        || identity.len() > 128
        || !identity
            .bytes()
            .all(|b| b.is_ascii_graphic() && !b"/\\".contains(&b))
    {
        return Err(io::Error::other("Invalid desktop runtime identity"));
    }
    let hash = format!("{:x}", Sha256::digest(identity.as_bytes()));
    #[cfg(windows)]
    {
        let _ = runtime;
        Ok(format!(
            r"\\.\pipe\WinBridge-{}-desktop-{}",
            crate::windows::user_sid()?,
            &hash[..32]
        ))
    }
    #[cfg(unix)]
    {
        Ok(runtime
            .join("update-state")
            .join(format!("d-{}.sock", &hash[..24]))
            .to_string_lossy()
            .into_owned())
    }
}

/// Connect without trusting a payload PID. The caller must immediately capture
/// local_peer() and retain its original process handle, then use handshake().
/// Busy-pipe retries send no frame. No request/ACK is ever replayed.
pub async fn connect(address: &str) -> io::Result<ClientStream> {
    tokio::time::timeout(supervisor::TIMEOUT, async {
        #[cfg(windows)]
        loop {
            match tokio::net::windows::named_pipe::ClientOptions::new().open(address) {
                Ok(stream) => return Ok(stream),
                Err(e) if e.raw_os_error() == Some(231) => {
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
                Err(e) => return Err(e),
            }
        }
        #[cfg(unix)]
        {
            tokio::net::UnixStream::connect(address).await
        }
    })
    .await
    .map_err(|_| io::Error::other("Desktop session connection timeout; no handshake sent"))?
}

pub async fn handshake(
    stream: &mut ClientStream,
    hello: &DesktopSessionHello,
) -> io::Result<DesktopSessionReply> {
    if !hello.valid() {
        return Err(io::Error::other(
            "Invalid desktop session challenge; no frame sent",
        ));
    }
    tokio::time::timeout(supervisor::TIMEOUT, supervisor::exchange(stream, hello))
        .await
        .map_err(|_| io::Error::other("Desktop session handshake unconfirmed; no replay"))?
}

// The GUI pins the worker and inspects the reservation before acknowledging.
// Dispatch and active observation also share the original driver's deadline.
const GUI_REPLY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

/// One exchange on an ALREADY authenticated original GUI connection. The
/// coordinator commits its fresh issue before sending any command bytes.
/// Losing this ACK never retries a frame or creates a new connection.
pub async fn control_exchange(
    stream: &mut ClientStream,
    packet: &winbridge_protocol::update::DesktopGuiRequest,
) -> io::Result<winbridge_protocol::update::DesktopGuiReply> {
    if !packet.valid() {
        return Err(io::Error::other("Invalid GUI packet; no frame sent"));
    }
    tokio::time::timeout(GUI_REPLY_TIMEOUT, supervisor::exchange(stream, packet))
        .await
        .map_err(|_| {
            io::Error::other("GUI command ACK unknown; observe original attempt, no replay")
        })?
}

/// A distinct endpoint for this one randomly generated primary GUI session.
/// Readonly discovery still refuses every control field and command.
pub fn control_endpoint(
    runtime: &std::path::Path,
    identity: &str,
    session_id: &str,
) -> std::io::Result<String> {
    let hello = winbridge_protocol::update::DesktopSessionHello {
        contract_version: 1,
        challenge: session_id.into(),
    };
    if !hello.valid() {
        return Err(std::io::Error::other("Invalid primary GUI session ID"));
    }
    let _ = endpoint(runtime, identity)?;
    let payload = serde_json::to_vec(&("winbridge.desktop-control.v1", identity, session_id))?;
    endpoint(runtime, &format!("control:{:x}", Sha256::digest(payload)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gui_reply_allows_broker_inspection_without_consuming_the_full_window() {
        let inspection = crate::desktop_broker::INSPECTION_REPLY_TIMEOUT;
        assert!(inspection > supervisor::CONTROL_TIMEOUT);
        assert!(GUI_REPLY_TIMEOUT > inspection);
        assert!(
            GUI_REPLY_TIMEOUT.as_millis()
                < u128::from(winbridge_protocol::update::DESKTOP_PREPARATION_WINDOW_MS)
        );
    }

    #[test]
    fn control_endpoint_is_bound_to_original_session_and_cannot_alias_readonly_discovery() {
        let runtime = Path::new("/fixture");
        let first = "ab234567-89ab-4cde-8f01-23456789abcd";
        let second = "bb234567-89ab-4cde-8f01-23456789abcd";
        let a = control_endpoint(runtime, "original-file", first).unwrap();
        assert_ne!(a, endpoint(runtime, "original-file").unwrap());
        assert_eq!(
            a,
            control_endpoint(runtime, "original-file", first).unwrap()
        );
        assert_ne!(
            a,
            control_endpoint(runtime, "original-file", second).unwrap()
        );
        assert_ne!(a, control_endpoint(runtime, "another-file", first).unwrap());
        for bad in ["", "../foreign", "AB234567-89ab-4cde-8f01-23456789abcd"] {
            assert!(control_endpoint(runtime, "original-file", bad).is_err());
        }
        assert!(control_endpoint(runtime, "../foreign", first).is_err());
    }

    #[test]
    fn runtime_identity_selects_separate_bounded_endpoint_names() {
        let root = Path::new("/fixture");
        assert_eq!(
            endpoint(root, "device:1").unwrap(),
            endpoint(root, "device:1").unwrap()
        );
        assert_ne!(
            endpoint(root, "device:1").unwrap(),
            endpoint(root, "device:2").unwrap()
        );
        for invalid in ["", "../runtime", "dir\\runtime", "two words", "line\n"] {
            assert!(endpoint(root, invalid).is_err());
        }
        assert!(endpoint(root, &"a".repeat(129)).is_err());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn invalid_hello_sends_nothing_to_the_connected_session() {
        use tokio::io::AsyncReadExt;
        let (mut caller, mut accepted) = tokio::net::UnixStream::pair().unwrap();
        let bad = DesktopSessionHello {
            contract_version: 1,
            challenge: "bad".into(),
        };
        assert!(handshake(&mut caller, &bad).await.is_err());
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(50), accepted.read_u32_le())
                .await
                .is_err()
        );
    }
}
