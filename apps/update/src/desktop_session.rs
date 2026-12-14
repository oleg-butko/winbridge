//! Connect to an already running desktop. Never spawn a query or infer exit
//! from a missing/busy endpoint. Original process and image handles are retained.
use winbridge_protocol::{
    update::{DesktopSessionHello, DesktopSessionReply, SupervisorProcess},
    ArtifactDescriptor, ArtifactRole,
};
type Result<T> = std::result::Result<T, String>;

/// The active Save loop shares one window across connection and reply.
/// Explicit reconciliation may still collect a late receipt, without granting Exit.
pub(crate) async fn observe_with_budget<T>(
    remaining: Option<std::time::Duration>,
    exchange: impl std::future::Future<Output = std::io::Result<T>>,
) -> Result<T> {
    let expired = "Original Desktop Save observation deadline expired";
    match remaining {
        Some(limit) if limit.is_zero() => return Err(expired.into()),
        Some(limit) => tokio::time::timeout(limit, exchange)
            .await
            .map_err(|_| expired)?,
        None => exchange.await,
    }
    .map_err(|error| error.to_string())
}

fn require_binding(
    reply: &DesktopSessionReply,
    hello: &DesktopSessionHello,
    process: &SupervisorProcess,
    descriptor: &ArtifactDescriptor,
    runtime: &str,
    identity: &str,
) -> Result<()> {
    let session = &reply.session;
    if !hello.valid()
        || reply.contract_version != 1
        || reply.challenge != hello.challenge
        || !session.valid_id()
        || session.process != *process
        || session.descriptor != *descriptor
        || descriptor.role != ArtifactRole::Desktop
        || session.runtime_directory != runtime
        || session.runtime_identity != identity
    {
        return Err(
            "Actual desktop session challenge/process/build/runtime binding differs".into(),
        );
    }
    Ok(())
}

#[cfg(windows)]
mod native {
    use super::*;
    use crate::{
        artifact::{self, Pinned},
        installed_set::PinnedInstalledSet,
    };
    use std::path::Path;
    use winbridge_platform::{
        infrastructure::{self, PinnedProcess},
        source_files::PinnedDirectory,
    };
    use winbridge_transport::{desktop_session as wire, local_peer::LocalPeerStream};

    /// Not Clone/Deserialize. These are the ORIGINAL live kernel/file handles,
    /// not a serialized process stamp or a stateless support-query child.
    #[must_use = "Retain the original process and runtime/image pins"]
    pub struct ObservedDesktopSession {
        binding: winbridge_protocol::update::DesktopSessionBinding,
        process: PinnedProcess,
        image: Pinned,
        runtime: PinnedDirectory,
    }
    pub(crate) struct ExitedDesktopSession {
        binding: winbridge_protocol::update::DesktopSessionBinding,
        process: PinnedProcess,
        runtime: PinnedDirectory,
    }
    impl ExitedDesktopSession {
        pub(crate) fn require_exited(&self) -> Result<()> {
            if self.process.identity() != &self.binding.process
                || !self.process.exited().map_err(|e| e.to_string())?
                || self.runtime.identity() != self.binding.runtime_identity
            {
                return Err("Transferred original GUI process/runtime differs".into());
            }
            self.runtime.revalidate().map_err(|e| e.to_string())
        }
    }
    impl ObservedDesktopSession {
        // Only the original verified owner calls this consuming split. The
        // image read pin joins the complete cohort; the process/directory stay.
        pub(crate) fn into_exit_parts(self) -> (ExitedDesktopSession, Pinned) {
            (
                ExitedDesktopSession {
                    binding: self.binding,
                    process: self.process,
                    runtime: self.runtime,
                },
                self.image,
            )
        }
        pub fn binding(&self) -> &winbridge_protocol::update::DesktopSessionBinding {
            &self.binding
        }
        pub fn original_exited(&self) -> Result<bool> {
            self.process.exited().map_err(|e| e.to_string())
        }
        pub(crate) fn require_exited(&self) -> Result<()> {
            if !self.original_exited()? {
                return Err("Original GUI process is still live/unconfirmed".into());
            }
            self.runtime.revalidate().map_err(|e| e.to_string())?;
            winbridge_platform::require_single_link_handle(&self.image.file)
                .map_err(|e| e.to_string())?;
            if artifact::inspect_image(Path::new(&self.image.evidence.path))? != self.image.evidence
            {
                return Err("Original exited GUI image changed".into());
            }
            Ok(())
        }
        pub fn require_current(&self) -> Result<()> {
            self.process.require_live().map_err(|e| e.to_string())?;
            self.runtime.revalidate().map_err(|e| e.to_string())?;
            // The authenticated handshake matched the hash and retained the
            // write/delete-denying pin. Revalidate its live name and identity.
            let name = self.process.image_path().map_err(|e| e.to_string())?;
            self.image.require_process_image_name(&name)?;
            self.runtime.revalidate().map_err(|e| e.to_string())?;
            self.process.require_live().map_err(|e| e.to_string())
        }
    }
    fn require_image_name(process: &PinnedProcess, image: &Pinned) -> Result<()> {
        let name = process.image_path().map_err(|e| e.to_string())?;
        let actual = artifact::inspect_image(&name)?;
        if !actual.path.eq_ignore_ascii_case(&image.evidence.path)
            || actual.file_identity != image.evidence.file_identity
            || actual.bytes != image.evidence.bytes
            || actual.sha256 != image.evidence.sha256
            || actual.query_supported != image.evidence.query_supported
        {
            return Err(
                "Original desktop process image name/file differs from installed desktop".into(),
            );
        }
        Ok(())
    }

    /// The caller's original installed-set guard stays held across this call.
    /// Any failure means session unconfirmed, NEVER proof of a closed desktop.
    pub async fn observe(installed: &PinnedInstalledSet) -> Result<ObservedDesktopSession> {
        installed.revalidate_held_images()?;
        let known = installed.observation();
        let index = known
            .manifest
            .artifacts
            .iter()
            .position(|a| a.descriptor.role == ArtifactRole::Desktop)
            .ok_or("Installed set has no desktop")?;
        let expected = &known.images[index];
        let descriptor = &known.manifest.artifacts[index].descriptor;
        let image = artifact::pin(Path::new(&expected.path))?;
        winbridge_platform::require_single_link_handle(&image.file).map_err(|e| e.to_string())?;
        if image.evidence != *expected {
            return Err("Installed desktop changed before session connection".into());
        }
        let runtime = PinnedDirectory::acquire(
            Path::new(&known.runtime_directory),
            Some(&known.runtime_identity),
        )
        .map_err(|e| e.to_string())?;
        let address = wire::endpoint(Path::new(&known.runtime_directory), &known.runtime_identity)
            .map_err(|e| e.to_string())?;
        let mut stream = wire::connect(&address).await.map_err(|e| {
            format!("Desktop session unavailable/unconfirmed: {e}; no exit inferred")
        })?;
        // Capture BEFORE a frame: a payload PID never selects this process.
        let peer = stream.local_peer().map_err(|e| e.to_string())?;
        let stamp = infrastructure::stamp(peer.process_id()).map_err(|e| e.to_string())?;
        let process = PinnedProcess::live(&stamp).map_err(|e| e.to_string())?;
        require_image_name(&process, &image)?;
        let hello = DesktopSessionHello {
            contract_version: 1,
            challenge: uuid::Uuid::new_v4().to_string(),
        };
        let reply = wire::handshake(&mut stream, &hello)
            .await
            .map_err(|e| e.to_string())?;
        require_binding(
            &reply,
            &hello,
            &stamp,
            descriptor,
            &known.runtime_directory,
            &known.runtime_identity,
        )?;
        if stream.local_peer().map_err(|e| e.to_string())?.process_id() != stamp.process_id {
            return Err("Desktop session OS server peer changed".into());
        }
        installed.revalidate_held_images()?;
        let session = ObservedDesktopSession {
            binding: reply.session,
            process,
            image,
            runtime,
        };
        session.require_current()?;
        Ok(session)
    }
}
#[cfg(windows)]
pub(crate) use native::ExitedDesktopSession;
#[cfg(windows)]
pub use native::{observe, ObservedDesktopSession};

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn active_save_observation_expires_during_connect_or_reply_without_replay() {
        use std::time::Duration;
        for stall_connect in [true, false] {
            let mut sends = 0;
            let exchange = async {
                if stall_connect {
                    std::future::pending::<()>().await;
                }
                sends += 1;
                std::future::pending::<std::io::Result<()>>().await
            };
            let error = observe_with_budget(Some(Duration::from_millis(10)), exchange)
                .await
                .unwrap_err();
            assert!(error.contains("deadline expired"));
            assert_eq!(sends, if stall_connect { 0 } else { 1 });
        }
        let mut opened = false;
        let expired = observe_with_budget(Some(Duration::ZERO), async {
            opened = true;
            Ok(())
        })
        .await;
        assert!(!opened);
        assert!(expired.is_err());
        assert_eq!(
            observe_with_budget(None, async { Ok(42) }).await.unwrap(),
            42
        );
    }
    #[test]
    fn desktop_session_requires_exact_challenge_original_process_image_and_runtime() {
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let hello = DesktopSessionHello {
            contract_version: 1,
            challenge: id.into(),
        };
        let process = winbridge_platform::infrastructure::stamp(std::process::id()).unwrap();
        let descriptor = crate::artifact_descriptor(ArtifactRole::Desktop);
        let good = DesktopSessionReply {
            contract_version: 1,
            challenge: id.into(),
            session: winbridge_protocol::update::DesktopSessionBinding {
                session_id: id.into(),
                process: process.clone(),
                descriptor: descriptor.clone(),
                runtime_directory: "original-runtime".into(),
                runtime_identity: "original-file-id".into(),
            },
        };
        let check = |reply: &DesktopSessionReply| {
            require_binding(
                reply,
                &hello,
                &process,
                &descriptor,
                "original-runtime",
                "original-file-id",
            )
        };
        assert!(check(&good).is_ok());
        for fault in 0..12 {
            let mut bad = good.clone();
            match fault {
                0 => bad.contract_version = 2,
                1 => bad.challenge = "00000000-0000-0000-0000-000000000000".into(),
                2 => bad.session.session_id = id.to_uppercase(),
                3 => bad.session.process.process_id = process.process_id + 1,
                4 => bad.session.process.birth.push('0'),
                5 => bad.session.process.session_id += 1,
                6 => bad.session.process.host_id.push('0'),
                7 => bad.session.descriptor.role = ArtifactRole::Updater,
                8 => bad.session.descriptor.build.build_id.push('0'),
                9 => bad.session.runtime_directory = "other-runtime".into(),
                10 => bad.session.runtime_identity = "other-file-id".into(),
                _ => bad.session.descriptor.query_contract = 2,
            }
            assert!(check(&bad).is_err(), "fault {fault}");
        }
    }
}
