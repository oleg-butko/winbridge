//! Original same-SDK updater admission for the desktop broker. This is NOT a
//! desktop grant: no receiver, save intent, receipt, exit or cutover is enabled.
//! The SQL-backed legacy authority is deliberately separate from the SDK25
//! original bootstrap/forward bridge and its startup authorization deadline.
use super::*;
use std::time::{Duration, Instant};

const MAX_LIFETIME: Duration =
    Duration::from_millis(winbridge_protocol::update::DESKTOP_PREPARATION_WINDOW_MS);

// Serialize checks and latch the first failure. Restored readiness/config or a
// wall-clock rollback must never resurrect a lost original admission.
struct Validity(std::sync::Mutex<bool>);
impl Validity {
    fn new() -> Self {
        Self(std::sync::Mutex::new(true))
    }
    fn check(&self, check: impl FnOnce() -> Result<()>) -> Result<()> {
        let mut current = self
            .0
            .lock()
            .map_err(|_| "Desktop origin validity lock poisoned")?;
        if !*current {
            return Err("Desktop origin permanently revoked; observe original attempt".into());
        }
        let result = check();
        if result.is_err() {
            *current = false;
        }
        result
    }
}

struct Deadline {
    wall: u64,
    monotonic: Instant,
}
impl Deadline {
    fn capture(wall: u64, now: u64, monotonic: Instant) -> Result<Self> {
        let remaining = wall
            .checked_sub(now)
            .filter(|v| *v != 0)
            .ok_or("Desktop origin deadline has expired")?;
        let remaining = Duration::from_millis(remaining);
        if remaining > MAX_LIFETIME {
            return Err("Desktop origin deadline exceeds the shared preparation window".into());
        }
        Ok(Self {
            wall,
            monotonic: monotonic
                .checked_add(remaining)
                .ok_or("Desktop origin deadline overflow")?,
        })
    }
    fn require_current(&self, wall: u64, monotonic: Instant) -> Result<()> {
        if wall >= self.wall || monotonic >= self.monotonic {
            return Err("Desktop origin deadline expired; no renewal or replay".into());
        }
        Ok(())
    }
}

fn require_request(request: &WorkerUpdateControlRequest, request_id: &str) -> Result<()> {
    if uuid::Uuid::parse_str(request_id)
        .ok()
        .map(|id| id.to_string())
        .as_deref()
        != Some(request_id)
        || request.control_version != 1
        || request.command != WorkerUpdateControlCommand::Observe
    {
        return Err(
            "Desktop origin needs a canonical request UUID and exact Observe binding".into(),
        );
    }
    Ok(())
}

fn require_phase(phase: UpdatePhase) -> Result<()> {
    if !matches!(
        phase,
        UpdatePhase::CandidateVerified | UpdatePhase::Draining | UpdatePhase::Quiesced
    ) {
        return Err("Desktop origin requires a verified candidate before worker shutdown".into());
    }
    Ok(())
}

/// The journal reader validates transitions/receipt structure. This binds its
/// saved baseline to the original LIVE runtime guard, not to another hash domain
/// (request.expected.baseline_manifest_sha256 identifies SOURCE, not runtime).
fn require_baseline(
    root: &UpdateRecord,
    request: &WorkerUpdateControlRequest,
    config_sha256: &str,
    loaded: &winbridge_protocol::LoadedWorkerIdentity,
    installed: &winbridge_update::installed_set::InstalledSetObservation,
    baseline: &winbridge_update::runtime_baseline::RuntimeBaselineSnapshot,
) -> Result<()> {
    let intent = baseline
        .intent
        .as_ref()
        .ok_or("Desktop origin runtime baseline intent missing")?;
    let receipt = baseline
        .receipt
        .as_ref()
        .ok_or("Desktop origin verified runtime baseline missing")?;
    if root.update_id != request.update_id
        || intent.update_id != root.update_id
        || intent.launch_id != request.launch_id
        || intent.owner_id != request.updater_owner_id
        || intent.owner_epoch != request.updater_epoch
        || intent.worker != request.binding
        || intent.config_sha256 != config_sha256
        || intent.request_sha256
            != winbridge_update::sha256(
                &serde_json::to_vec(&root.request).map_err(|e| e.to_string())?,
            )
        || receipt.update_id != root.update_id
        || receipt.loaded_worker != *loaded
        || receipt.installed != *installed
        || loaded.process != request.binding.process
        || loaded.descriptor.build != request.binding.build
        || loaded.manifest_sha256 != installed.manifest_file.sha256
    {
        return Err(
            "Desktop origin original runtime differs from its verified baseline/owner/request"
                .into(),
        );
    }
    Ok(())
}

/// Select only the command already committed. An uncertain Save can be observed
/// but never dispatched as a fresh Save; an uncertain Exit is observation-only.
fn control_delivery(
    delivery: &winbridge_update::desktop_exit::DesktopExitDelivery,
    action: DesktopControlAction,
) -> Result<(
    Option<u64>,
    Option<winbridge_protocol::RuntimeImageEvidence>,
)> {
    use winbridge_update::desktop_exit::DesktopExitDelivery as D;
    use DesktopControlAction as A;
    match (action, delivery) {
        (A::PrepareSave, D::SaveIssued { at_ms }) => Ok((Some(*at_ms), None)),
        (A::ExitSaved, D::ExitIssued { at_ms, receipt }) => {
            Ok((Some(*at_ms), Some(receipt.state_file.clone())))
        }
        (A::Observe, D::SaveIssued { at_ms }) => Ok((Some(*at_ms), None)),
        (A::Observe, D::SaveUncertain { issued_at_ms, .. }) => Ok((Some(*issued_at_ms), None)),
        (
            A::Observe,
            D::Saved { receipt, .. }
            | D::ExitIssued { receipt, .. }
            | D::ExitUncertain { receipt, .. },
        ) => Ok((None, Some(receipt.state_file.clone()))),
        (
            A::ReleaseBeforeExit,
            D::Prepared
            | D::SaveIssued { .. }
            | D::SaveUncertain { .. }
            | D::Saved { .. }
            | D::Cancelled { .. }
            | D::Abandoned { .. },
        ) => Ok((None, None)),
        _ => Err("Desktop command has no matching committed delivery; no dispatch/replay".into()),
    }
}

#[cfg(windows)]
mod native {
    use super::*;
    use winbridge_transport::local_peer::LocalPeerStream;
    use winbridge_update::bootstrap::BootstrapConfigPins;

    /// Retained authenticated origin, constructed only from an actual local
    /// stream, live original process and this worker's loaded runtime pins.
    /// It cannot be reconstructed from JSON/history or renewed. Future broker
    /// code must separately bind the actual desktop and durable save command.
    #[must_use = "Retain the original admission; metadata cannot recreate it"]
    pub struct DesktopExitOrigin {
        worker: Arc<Worker>,
        registration: Arc<Registration>,
        runtime: Arc<crate::runtime_guard::RuntimeGuard>,
        configurations: BootstrapConfigPins,
        supervisor: infrastructure::PinnedProcess,
        request: WorkerUpdateControlRequest,
        request_id: String,
        root: UpdateRecord,
        deadline: Deadline,
        validity: Validity,
    }

    /// Original updater plus the exact running desktop. Binding alone grants
    /// no save/exit: the broker still needs its original reservation and ledger.
    #[must_use = "Keep original updater and desktop handles together"]
    pub struct DesktopExitSession {
        origin: DesktopExitOrigin,
        desktop: winbridge_update::desktop_session::ObservedDesktopSession,
    }
    impl DesktopExitSession {
        pub fn desktop(&self) -> &winbridge_protocol::update::DesktopSessionBinding {
            self.desktop.binding()
        }
        pub(in crate::update_control) fn original_desktop_exited(&self) -> Result<bool> {
            self.desktop.original_exited()
        }
        /// Read-only authorization of one committed command under THIS original
        /// runtime/root/GUI reservation. No cold row can recreate this object.
        pub fn inspect_control(
            &self,
            request: &DesktopControlInspection,
        ) -> Result<DesktopControlAuthorization> {
            self.require_current()?;
            let origin = &self.origin;
            let record = UpdateJournal::inspect_desktop_exit(
                &origin.registration.directory,
                &origin.root.update_id,
            )
            .map_err(|e| e.to_string())?
            .ok_or("Committed desktop intent missing")?;
            let intent = &record.intent;
            let b = &intent.binding;
            if !request.valid()
                || request.request_id != origin.request_id
                || request.request_id != intent.request_id
                || request.intent_sha256 != intent.intent_sha256
                || request.session_id != self.desktop().session_id
                || b.update_id != origin.root.update_id
                || b.launch_id != origin.request.launch_id
                || b.owner_id != origin.request.updater_owner_id
                || b.owner_epoch != origin.request.updater_epoch
                || b.root_revision != origin.root.revision
                || origin.root.phase != UpdatePhase::CandidateVerified
                || b.updater_config_sha256 != origin.registration.config_sha256
                || b.worker != origin.registration.binding
                || b.supervisor != origin.request.supervisor
                || b.desktop != *self.desktop()
                || b.deadline_at_ms != origin.deadline.wall
            {
                return Err(
                    "Committed desktop intent differs from original scope/session/command".into(),
                );
            }
            let (issued_at_ms, saved_state) = control_delivery(&record.delivery, request.action)?;
            // The original pinned files and desktop image were verified
            // around the scope check above. Reauthenticate the live owner
            // after reading SQL within the same deadline, without hashing
            // that unchanged set a second time in the same inspection.
            self.origin
                .validity
                .check(|| self.origin.require_current_authority())?;
            Ok(DesktopControlAuthorization {
                request: request.clone(),
                update_id: b.update_id.clone(),
                launch_id: b.launch_id.clone(),
                owner_id: b.owner_id.clone(),
                owner_epoch: b.owner_epoch,
                root_revision: b.root_revision,
                reason: intent.reason.clone(),
                admitted_at_ms: b.admitted_at_ms,
                deadline_at_ms: b.deadline_at_ms,
                issued_at_ms,
                worker: b.worker.clone(),
                supervisor: b.supervisor.clone(),
                desktop: b.desktop.clone(),
                saved_state,
            })
        }
        pub fn request_id(&self) -> &str {
            self.origin.request_id()
        }
        pub fn deadline_at_ms(&self) -> u64 {
            self.origin.deadline_at_ms()
        }
        pub fn require_current(&self) -> Result<()> {
            self.origin.validity.check(|| {
                self.origin.check_current()?;
                self.desktop.require_current()?;
                self.origin.check_current()
            })
        }
    }

    impl Worker {
        /// Trusted local broker entry only. This method performs NO desktop
        /// operation and issues no serialized permission. The stream must remain
        /// the one on which the updater's request was received.
        pub fn admit_desktop_exit_origin(
            self: &Arc<Self>,
            stream: &impl LocalPeerStream,
            request: &WorkerUpdateControlRequest,
            request_id: &str,
            deadline_at_ms: u64,
        ) -> Result<DesktopExitOrigin> {
            let deadline =
                Deadline::capture(deadline_at_ms, crate::store::now_ms(), Instant::now())?;
            require_request(request, request_id)?;
            let peer = stream.local_peer().map_err(|e| e.to_string())?;
            if peer.process_id() != request.supervisor.process_id {
                return Err("Desktop origin OS peer differs from supervisor".into());
            }
            let registration = self.control_registration()?;
            self.require_control_current(&registration)?;
            let root = self.control_authority(&registration, request, peer.process_id())?;
            require_phase(root.phase)?;
            let supervisor = infrastructure::PinnedProcess::live(&request.supervisor)
                .map_err(|e| e.to_string())?;
            let runtime = self
                .runtime_guard
                .lock()
                .map_err(|_| "Runtime guard lock poisoned")?
                .clone()
                .ok_or("Desktop origin requires the original loaded runtime guard")?;
            let worker_config = self
                .config_path
                .lock()
                .map_err(|_| "Config lock poisoned")?
                .clone()
                .ok_or("Desktop origin requires the original worker config")?;
            let configurations = BootstrapConfigPins::acquire(
                &registration.config_path,
                &registration.config_sha256,
                &worker_config,
                &registration.binding.config_sha256,
            )?;
            let value = DesktopExitOrigin {
                worker: self.clone(),
                registration,
                runtime,
                configurations,
                supervisor,
                request: request.clone(),
                request_id: request_id.into(),
                root,
                deadline,
                validity: Validity::new(),
            };
            value.require_current()?;
            Ok(value)
        }
    }

    impl DesktopExitOrigin {
        /// Connect only to this worker's actual installed desktop. No payload
        /// can nominate another directory, image, endpoint or process PID.
        pub async fn bind_desktop(self) -> Result<DesktopExitSession> {
            self.require_current()?;
            let desktop =
                winbridge_update::desktop_session::observe(self.runtime.installed_set()).await?;
            let session = DesktopExitSession {
                origin: self,
                desktop,
            };
            session.require_current()?;
            Ok(session)
        }
        pub fn request_id(&self) -> &str {
            &self.request_id
        }
        pub fn deadline_at_ms(&self) -> u64 {
            self.deadline.wall
        }
        /// Recheck the SAME held process, registration, physical runtime/config
        /// and root revision/epoch. This is not desktop save/exit authority.
        pub fn require_current(&self) -> Result<()> {
            self.validity.check(|| self.check_current())
        }
        fn check_current(&self) -> Result<()> {
            self.deadline
                .require_current(crate::store::now_ms(), Instant::now())?;
            self.supervisor.require_live().map_err(|e| e.to_string())?;
            let worker = &self.worker;
            let reg = &self.registration;
            if !worker
                .update_control
                .lock()
                .map_err(|_| "Update control lock poisoned")?
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, reg))
                || !reg.ready.load(Ordering::Acquire)
                || worker.activation_read_only()
                || worker.request_context()? != reg.binding.context
                || !worker
                    .runtime_guard
                    .lock()
                    .map_err(|_| "Runtime guard lock poisoned")?
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(current, &self.runtime))
            {
                return Err(
                    "Desktop origin lost its original active worker registration/runtime".into(),
                );
            }
            worker.require_control_current(reg)?;
            self.configurations.require_current()?;
            self.runtime
                .require_update_location(&reg.config_path, &reg.directory, &reg.scope)?;
            self.runtime
                .require_installation(&self.root.request.expected.installation_id, &reg.scope)?;
            // The original RuntimeGuard verified all image contents and still
            // holds write/delete-denying handles. Recheck names and identities
            // here so reservation and GUI authorization share the Save budget.
            self.runtime.installed_set().revalidate_held_images()?;
            let baseline =
                UpdateJournal::inspect_runtime_baseline(&reg.directory, &self.root.update_id)
                    .map_err(|e| e.to_string())?;
            require_baseline(
                &self.root,
                &self.request,
                &reg.config_sha256,
                self.runtime.identity(),
                self.runtime.installed_set().observation(),
                &baseline,
            )?;
            let current = worker.control_authority(
                reg,
                &self.request,
                self.supervisor.identity().process_id,
            )?;
            require_phase(current.phase)?;
            if current != self.root {
                return Err("Desktop origin root changed; no later revision rebind".into());
            }
            // All potentially blocking verification is INSIDE both deadlines.
            // Recheck freshness after it, not just before hashing/SQL reads.
            self.configurations.require_current()?;
            worker.require_control_current(reg)?;
            let (info, _, root, _) = UpdateJournal::supervisor_authority_snapshot(
                &reg.directory,
                &self.request.launch_id,
            )
            .map_err(|e| e.to_string())?;
            if info.active_update_id.as_deref() != Some(self.root.update_id.as_str())
                || root != self.root
            {
                return Err("Desktop origin lost its exact active root".into());
            }
            // Reauthenticate after the blocking physical/configuration checks.
            self.require_current_authority()
        }

        fn require_current_authority(&self) -> Result<()> {
            let worker = &self.worker;
            let reg = &self.registration;
            if worker.control_authority(
                reg,
                &self.request,
                self.supervisor.identity().process_id,
            )? != self.root
                || !reg.ready.load(Ordering::Acquire)
                || worker.activation_read_only()
            {
                return Err("Desktop origin authority changed during verification".into());
            }
            self.supervisor.require_live().map_err(|e| e.to_string())?;
            self.deadline
                .require_current(crate::store::now_ms(), Instant::now())
        }
    }
}
#[cfg(windows)]
pub use native::{DesktopExitOrigin, DesktopExitSession};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_dispatch_requires_exact_committed_command_and_never_replays_unknown_delivery() {
        use winbridge_update::desktop_exit::{DesktopExitDelivery as D, DesktopSavedReceipt};
        use DesktopControlAction as A;
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let receipt = Box::new(DesktopSavedReceipt {
            schema_version: 1,
            request_id: id.into(),
            intent_sha256: "a".repeat(64),
            desktop: DesktopSessionBinding {
                session_id: id.into(),
                process: infrastructure::stamp(std::process::id()).unwrap(),
                descriptor: crate::artifact_descriptor(winbridge_protocol::ArtifactRole::Desktop),
                runtime_directory: "fixture".into(),
                runtime_identity: "runtime".into(),
            },
            state_file: winbridge_protocol::RuntimeImageEvidence {
                path: "fixture/state".into(),
                bytes: 1,
                sha256: "b".repeat(64),
                file_identity: "original-file".into(),
                query_supported: false,
            },
            saved_at_ms: 3,
        });
        assert!(control_delivery(&D::Prepared, A::PrepareSave).is_err());
        assert!(control_delivery(&D::Prepared, A::ExitSaved).is_err());
        assert_eq!(
            control_delivery(&D::SaveIssued { at_ms: 1 }, A::PrepareSave).unwrap(),
            (Some(1), None)
        );
        let unknown_save = D::SaveUncertain {
            at_ms: 2,
            issued_at_ms: 1,
            reason: "lost ACK".into(),
        };
        assert!(control_delivery(&unknown_save, A::PrepareSave).is_err());
        assert_eq!(
            control_delivery(&unknown_save, A::Observe).unwrap(),
            (Some(1), None)
        );
        assert!(control_delivery(&unknown_save, A::ReleaseBeforeExit).is_ok());
        let saved = D::Saved {
            at_ms: 3,
            receipt: receipt.clone(),
        };
        assert!(control_delivery(&saved, A::PrepareSave).is_err());
        assert!(control_delivery(&saved, A::ExitSaved).is_err());
        let exit = D::ExitIssued {
            at_ms: 4,
            receipt: receipt.clone(),
        };
        assert_eq!(
            control_delivery(&exit, A::ExitSaved).unwrap(),
            (Some(4), Some(receipt.state_file.clone()))
        );
        assert!(control_delivery(&exit, A::ReleaseBeforeExit).is_err());
        let unknown_exit = D::ExitUncertain {
            at_ms: 5,
            receipt,
            reason: "lost ACK".into(),
        };
        assert!(control_delivery(&unknown_exit, A::ExitSaved).is_err());
        assert!(control_delivery(&unknown_exit, A::PrepareSave).is_err());
        assert!(control_delivery(&unknown_exit, A::ReleaseBeforeExit).is_err());
        assert!(control_delivery(&unknown_exit, A::Observe)
            .unwrap()
            .1
            .is_some());
    }

    #[test]
    fn desktop_runtime_uses_verified_baseline_while_source_manifest_hash_is_distinct() {
        // Binding-only metadata fixture. Production first uses the validating
        // journal reader and actual RuntimeGuard/files; this grants no authority.
        use winbridge_update::{installed_set::*, runtime_baseline::*};
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let process = infrastructure::stamp(std::process::id()).unwrap();
        let descriptor = crate::artifact_descriptor(winbridge_protocol::ArtifactRole::Worker);
        let image = winbridge_protocol::RuntimeImageEvidence {
            path: "runtime/winbridge-worker.exe".into(),
            bytes: 1,
            sha256: "a".repeat(64),
            file_identity: "worker-file".into(),
            query_supported: true,
        };
        let installed = InstalledSetObservation {
            schema_version: 1,
            kind: "installed_set_observation".into(),
            read_only: true,
            runtime_directory: "runtime".into(),
            runtime_identity: "runtime-file".into(),
            manifest_file: winbridge_protocol::RuntimeImageEvidence {
                path: "runtime/winbridge-installed-set.json".into(),
                bytes: 1,
                sha256: "b".repeat(64),
                file_identity: "manifest-file".into(),
                query_supported: false,
            },
            manifest: InstalledSetManifest {
                schema_version: 1,
                kind: "winbridge_installed_set".into(),
                set_id: id.into(),
                installation_id: id.into(),
                scope_sha256: "c".repeat(64),
                artifacts: vec![InstalledArtifact {
                    name: "winbridge-worker.exe".into(),
                    bytes: 1,
                    sha256: image.sha256.clone(),
                    descriptor: descriptor.clone(),
                }],
            },
            images: vec![image.clone()],
        };
        let loaded = winbridge_protocol::LoadedWorkerIdentity {
            schema_version: 1,
            kind: "loaded_worker_identity".into(),
            process: process.clone(),
            runtime_identity: installed.runtime_identity.clone(),
            set_id: id.into(),
            manifest_sha256: installed.manifest_file.sha256.clone(),
            descriptor: descriptor.clone(),
            image,
        };
        let request = WorkerUpdateControlRequest {
            control_version: 1,
            binding: SupervisorWorkerBinding {
                context: winbridge_protocol::RequestContext {
                    instance_id: "baseline-binding-fixture".into(),
                    journal_incarnation: id.into(),
                },
                generation: id.into(),
                build: descriptor.build.clone(),
                process: process.clone(),
                config_sha256: "d".repeat(64),
                endpoint: "fixture".into(),
            },
            update_id: id.into(),
            launch_id: id.into(),
            supervisor: process,
            updater_owner_id: id.into(),
            updater_epoch: 1,
            command: WorkerUpdateControlCommand::Observe,
        };
        let root = UpdateRecord {
            update_id: id.into(),
            revision: 10,
            phase: UpdatePhase::CandidateVerified,
            request: UpdateRequest {
                contract_version: 1,
                idempotency_key: "source-and-runtime".into(),
                source: UpdateSourcePin {
                    archive_name: "fixture.zip".into(),
                    archive_sha256: "e".repeat(64),
                    manifest_sha256: "f".repeat(64),
                    source_commit: "1".repeat(40),
                },
                expected: UpdateInstallationPin {
                    installation_id: id.into(),
                    scope_sha256: "c".repeat(64),
                    worker_build_id: descriptor.build.build_id.clone(),
                    worker_config_sha256: "d".repeat(64),
                    baseline_manifest_sha256: "2".repeat(64),
                },
            },
            accepted_at_ms: 1,
            updated_at_ms: 2,
            reason: None,
        };
        assert_ne!(
            root.request.expected.baseline_manifest_sha256,
            loaded.manifest_sha256
        );
        let intent = RuntimeBaselineIntent {
            schema_version: 1,
            update_id: id.into(),
            owner_id: id.into(),
            owner_epoch: 1,
            launch_id: id.into(),
            worker: request.binding.clone(),
            config_sha256: "3".repeat(64),
            request_sha256: winbridge_update::sha256(&serde_json::to_vec(&root.request).unwrap()),
            parent_revision: 2,
            admitted_at_ms: 1,
        };
        let receipt = RuntimeBaselineReceipt {
            schema_version: 1,
            update_id: id.into(),
            intent_sha256: winbridge_update::sha256(&serde_json::to_vec(&intent).unwrap()),
            parent_revision: 3,
            observed_at_ms: 2,
            installed: installed.clone(),
            loaded_worker: loaded.clone(),
        };
        let baseline = RuntimeBaselineSnapshot {
            intent: Some(intent),
            receipt: Some(receipt),
        };
        let check = |baseline: &RuntimeBaselineSnapshot| {
            require_baseline(
                &root,
                &request,
                &"3".repeat(64),
                &loaded,
                &installed,
                baseline,
            )
        };
        assert!(check(&baseline).is_ok());
        for fault in 0..8 {
            let mut bad = baseline.clone();
            match fault {
                0 => bad.receipt = None,
                1 => bad.intent.as_mut().unwrap().owner_epoch += 1,
                2 => bad.intent.as_mut().unwrap().request_sha256 = "0".repeat(64),
                3 => {
                    bad.receipt.as_mut().unwrap().loaded_worker.manifest_sha256 =
                        root.request.expected.baseline_manifest_sha256.clone()
                }
                4 => bad
                    .receipt
                    .as_mut()
                    .unwrap()
                    .installed
                    .runtime_identity
                    .push('0'),
                5 => bad.receipt.as_mut().unwrap().installed.images[0]
                    .file_identity
                    .push('0'),
                6 => bad
                    .receipt
                    .as_mut()
                    .unwrap()
                    .loaded_worker
                    .process
                    .birth
                    .push('0'),
                _ => {
                    bad.intent.as_mut().unwrap().launch_id =
                        "00000000-0000-0000-0000-000000000000".into()
                }
            }
            assert!(check(&bad).is_err(), "fault {fault}");
        }
    }

    #[test]
    fn desktop_origin_accepts_only_canonical_id_and_exact_observe_contract() {
        let process = infrastructure::stamp(std::process::id()).unwrap();
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let mut request = WorkerUpdateControlRequest {
            control_version: 1,
            binding: SupervisorWorkerBinding {
                context: winbridge_protocol::RequestContext {
                    instance_id: "desktop-origin-fixture".into(),
                    journal_incarnation: id.into(),
                },
                generation: id.into(),
                build: crate::build_identity(),
                process: process.clone(),
                config_sha256: "a".repeat(64),
                endpoint: "fixture-local".into(),
            },
            update_id: id.into(),
            launch_id: id.into(),
            supervisor: process,
            updater_owner_id: id.into(),
            updater_epoch: 1,
            command: WorkerUpdateControlCommand::Observe,
        };
        assert!(require_request(&request, id).is_ok());
        for invalid in [
            String::new(),
            id.to_uppercase(),
            id.replace('-', ""),
            "../request".into(),
        ] {
            assert!(require_request(&request, &invalid).is_err());
        }
        request.control_version = 2;
        assert!(require_request(&request, id).is_err());
        request.control_version = 1;
        request.command = WorkerUpdateControlCommand::BeginSource;
        assert!(require_request(&request, id).is_err());
        request.command = WorkerUpdateControlCommand::ObserveRuntime;
        assert!(require_request(&request, id).is_err());
    }

    #[test]
    fn desktop_origin_failed_continuity_cannot_be_restored_by_later_success() {
        let validity = Validity::new();
        assert!(validity.check(|| Ok(())).is_ok());
        assert!(validity
            .check(|| Err("lost original owner".into()))
            .is_err());
        assert!(validity
            .check(|| panic!("Revoked admission must not be checked again"))
            .is_err());
    }

    #[test]
    fn desktop_origin_concurrent_checks_cannot_pass_a_previous_failed_check() {
        let validity = Arc::new(Validity::new());
        let first = validity.clone();
        let (entered, wait) = std::sync::mpsc::channel();
        let (release, resume) = std::sync::mpsc::channel();
        let checker = std::thread::spawn(move || {
            first.check(|| {
                entered.send(()).unwrap();
                resume.recv_timeout(Duration::from_secs(5)).unwrap();
                Err("owner changed during verification".into())
            })
        });
        wait.recv_timeout(Duration::from_secs(5)).unwrap();
        let second = validity.clone();
        let waiter = std::thread::spawn(move || second.check(|| panic!("Revoked waiter ran")));
        release.send(()).unwrap();
        assert!(checker.join().unwrap().is_err());
        assert!(waiter.join().unwrap().is_err());
    }

    #[test]
    fn desktop_deadline_never_renews_on_wall_clock_rollback_or_late_verification() {
        let now = Instant::now();
        let deadline = Deadline::capture(2000, 1000, now).unwrap();
        assert!(deadline
            .require_current(1999, now + Duration::from_millis(999))
            .is_ok());
        assert!(deadline.require_current(2000, now).is_err());
        assert!(deadline
            .require_current(0, now + Duration::from_secs(1))
            .is_err());
        assert!(deadline
            .require_current(0, now + Duration::from_secs(31))
            .is_err());
    }

    #[test]
    fn desktop_deadline_requires_finite_positive_bounded_initial_budget() {
        let now = Instant::now();
        let max = winbridge_protocol::update::DESKTOP_PREPARATION_WINDOW_MS;
        for (deadline, wall) in [(0, 0), (1, 1), (1, 2), (1001 + max, 1000), (u64::MAX, 0)] {
            assert!(Deadline::capture(deadline, wall, now).is_err());
        }
        for budget in [1, 30_000, 60_000, max] {
            assert!(Deadline::capture(1000 + budget, 1000, now).is_ok());
        }
    }

    #[test]
    fn desktop_origin_rejects_every_preverification_terminal_and_shutdown_phase() {
        use UpdatePhase::*;
        for phase in [
            Requested,
            Preparing,
            SourceApplying,
            Building,
            ValidatingCandidate,
            Stopping,
            Replacing,
            VerifyingLocal,
            AwaitingController,
            Aborting,
            Committed,
            Deferred,
            FailedBeforeCutover,
            ManualIntervention,
        ] {
            assert!(require_phase(phase).is_err(), "{phase:?}");
        }
        for phase in [CandidateVerified, Draining, Quiesced] {
            assert!(require_phase(phase).is_ok());
        }
    }
}
