//! Original same-SDK updater admission for the desktop broker. This is NOT a
//! desktop grant: no receiver, save intent, receipt, exit or cutover is enabled.
//! The SQL-backed legacy authority is deliberately separate from the SDK25
//! original bootstrap/forward bridge and its startup authorization deadline.
use super::*;
use std::time::{Duration, Instant};

const MAX_LIFETIME: Duration = Duration::from_secs(30);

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
            return Err("Desktop origin deadline exceeds 30 seconds".into());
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
            let loaded = self.runtime.identity();
            if loaded.process != reg.binding.process
                || loaded.descriptor.build != reg.binding.build
                || loaded.manifest_sha256 != self.root.request.expected.baseline_manifest_sha256
            {
                return Err("Desktop origin loaded worker/baseline manifest differs".into());
            }
            self.runtime.revalidate()?;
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
        for (deadline, wall) in [(0, 0), (1, 1), (1, 2), (31001, 1000), (u64::MAX, 0)] {
            assert!(Deadline::capture(deadline, wall, now).is_err());
        }
        assert!(Deadline::capture(31000, 1000, now).is_ok());
        assert!(Deadline::capture(1001, 1000, now).is_ok());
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
