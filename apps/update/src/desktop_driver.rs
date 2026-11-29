//! Original same-process supervisor driver. No CLI/network route, launch,
//! cutover or capability advertising is enabled merely by exporting this API.
//! Call from the supervisor's owned blocking callback, with its original SQL
//! connection/authority. Every unknown command retains this SAME object.
use crate::{
    artifact::{self, Pinned},
    bootstrap::BootstrapConfigPins,
    desktop_exit::*,
    desktop_session::{self, ObservedDesktopSession},
    installed_set::{self, PinnedInstalledSet},
    journal::{UpdateAuthority, UpdateJournal},
};
use std::{
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use winbridge_platform::{
    desktop_launch_gate::DesktopLaunchGate,
    infrastructure::{self, PinnedProcess},
};
use winbridge_protocol::{update::*, DesktopDraftState};
use winbridge_transport::{desktop_broker as broker, desktop_session as gui, supervisor as ipc};
type Result<T> = std::result::Result<T, String>;
mod quiescence;
pub use quiescence::{DesktopQuiescence, TransferFailure};
mod replacement;
pub(crate) use replacement::DesktopReplacementCustody;
fn now() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis()
        .try_into()
        .map_err(|_| "Desktop clock overflow".into())
}

pub enum DesktopDriverAdmission {
    Fresh(Box<DesktopDriver>),
    /// Data only. Never rebind/recreate the original driver from this record.
    Observed(Box<DesktopExitRecord>),
}
#[must_use = "keep the original supervisor/GUI/file/permit custody across unknown outcomes"]
pub struct DesktopDriver {
    supervisor: SupervisorRecord,
    parent: PinnedProcess,
    own_process: PinnedProcess,
    session: ObservedDesktopSession,
    installed: PinnedInstalledSet,
    configurations: BootstrapConfigPins,
    normal_worker: String,
    permit: DesktopExitPermit,
    record: DesktopExitRecord,
    reserve_started: bool,
    reservation: Option<DesktopExitReservation>,
    save_started: bool,
    exit_started: bool,
    scope_valid: bool,
    dispatch_valid: bool,
    saved: Option<Pinned>,
    saved_receipt: Option<DesktopSavedReceipt>,
    launch: Option<DesktopLaunchGate>,
}
impl DesktopDriver {
    pub(crate) fn window_remaining(&self) -> Duration {
        let intent = self.permit.intent();
        let wall = now().unwrap_or(u64::MAX);
        if wall < intent.binding.admitted_at_ms {
            return Duration::ZERO;
        }
        self.permit
            .deadline
            .saturating_duration_since(std::time::Instant::now())
            .min(Duration::from_millis(
                intent.binding.deadline_at_ms.saturating_sub(wall),
            ))
    }
    pub(crate) fn exit_started(&self) -> bool {
        self.exit_started
    }
    pub(crate) fn save_started(&self) -> bool {
        self.save_started
    }
    pub(crate) fn reservation_unconfirmed(&self) -> bool {
        self.reserve_started && self.reservation.is_none() && !self.save_started
    }
    pub fn record(&self) -> &DesktopExitRecord {
        &self.record
    }
    /// Reconcile an uncertain journal return only. Flags/permits/dispatch
    /// counts remain unchanged; reading committed data never enables a send.
    pub fn observe_record(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<&DesktopExitRecord> {
        self.require_scope(journal, owner)?;
        let next = UpdateJournal::inspect_desktop_exit(
            &Path::new(&self.supervisor.spec.runtime_directory).join("update-state"),
            &self.permit.intent().binding.update_id,
        )
        .map_err(|e| e.to_string())?
        .ok_or("Original desktop outbox disappeared")?;
        if next.intent != *self.permit.intent() || next.revision < self.record.revision {
            return Err("Original desktop journal identity/revision changed".into());
        }
        self.require_scope(journal, owner)?;
        self.record = next;
        Ok(&self.record)
    }
    pub fn admit(
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
        supervisor: &SupervisorRecord,
        request_id: String,
        reason: String,
        io: tokio::runtime::Handle,
    ) -> Result<DesktopDriverAdmission> {
        journal
            .check_source_authority(owner)
            .map_err(|e| e.to_string())?;
        let own = infrastructure::stamp(std::process::id()).map_err(|e| e.to_string())?;
        if supervisor.phase != SupervisorPhase::Active
            || supervisor.process.as_ref() != Some(&own)
            || supervisor.owner_id.as_deref() != Some(owner.owner_id())
            || supervisor.owner_epoch != Some(owner.epoch())
            || journal
                .supervisor(&supervisor.spec.launch_id)
                .map_err(|e| e.to_string())?
                != *supervisor
        {
            return Err(
                "Desktop driver requires this original Active supervisor/owner process".into(),
            );
        }
        let root = journal
            .get(&supervisor.spec.update_id)
            .map_err(|e| e.to_string())?;
        if root.phase != UpdatePhase::CandidateVerified {
            return Err("Desktop driver requires CandidateVerified before drain".into());
        }
        let directory = Path::new(&supervisor.spec.runtime_directory).join("update-state");
        if let Some(old) = UpdateJournal::inspect_desktop_exit(&directory, &root.update_id)
            .map_err(|e| e.to_string())?
        {
            if old.intent.request_id != request_id || old.intent.reason != reason {
                return Err("Desktop request already has another immutable payload".into());
            }
            return Ok(DesktopDriverAdmission::Observed(Box::new(old)));
        }
        let worker = supervisor
            .spec
            .worker
            .as_ref()
            .ok_or("Original bound worker missing")?;
        let cfg = crate::preparation::configuration(supervisor)?;
        let configurations = BootstrapConfigPins::acquire(
            Path::new(&supervisor.spec.config_path),
            &supervisor.spec.config_sha256,
            &cfg.worker_config_path,
            &worker.config_sha256,
        )?;
        let installed = installed_set::pin_installed_set(
            &cfg.runtime_directory,
            &root.request.expected.installation_id,
            &root.request.expected.scope_sha256,
        )?;
        let baseline = UpdateJournal::inspect_runtime_baseline(&directory, &root.update_id)
            .map_err(|e| e.to_string())?
            .receipt
            .ok_or("Verified runtime baseline missing")?;
        if installed.observation() != &baseline.installed {
            return Err("Original desktop installed set differs from verified baseline".into());
        }
        let parent = PinnedProcess::live(&supervisor.spec.parent).map_err(|e| e.to_string())?;
        let own_process = PinnedProcess::live(&own).map_err(|e| e.to_string())?;
        // Discovery is readonly. No GUI save/window effect precedes SQL intent.
        let session = io.block_on(desktop_session::observe(&installed))?;
        // The discovery endpoint can be alive while setup of the command
        // endpoint failed. Authenticate a connection without sending a
        // frame before recording intent or starting the original deadline.
        io.block_on(ipc::connect(
            &Self::endpoint(&session)?,
            session.binding().process.process_id,
        ))
        .map_err(|error| format!("Original Desktop Save/Exit channel unavailable: {error}"))?;
        let config = winbridge_core::config::WorkerConfig::load(&cfg.worker_config_path)?;
        let normal_worker =
            winbridge_transport::endpoint(&config.state_directory, &config.instance_id)
                .map_err(|e| e.to_string())?;
        configurations.require_current()?;
        parent.require_live().map_err(|e| e.to_string())?;
        match journal
            .admit_desktop_exit(
                owner,
                supervisor,
                request_id,
                session.binding().clone(),
                reason,
            )
            .map_err(|e| e.to_string())?
        {
            DesktopExitAdmission::Observed(old) => Ok(DesktopDriverAdmission::Observed(old)),
            DesktopExitAdmission::Fresh(permit) => {
                let record = DesktopExitRecord::prepared(permit.intent().clone())?;
                Ok(DesktopDriverAdmission::Fresh(Box::new(Self {
                    supervisor: supervisor.clone(),
                    parent,
                    own_process,
                    session,
                    installed,
                    configurations,
                    normal_worker,
                    permit: *permit,
                    record,
                    reserve_started: false,
                    reservation: None,
                    save_started: false,
                    exit_started: false,
                    scope_valid: true,
                    dispatch_valid: true,
                    saved: None,
                    saved_receipt: None,
                    launch: None,
                })))
            }
        }
    }
    fn require_scope(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<()> {
        if !self.scope_valid {
            return Err("Original desktop driver scope permanently revoked".into());
        }
        let result = (|| {
            journal
                .check_source_authority(owner)
                .map_err(|e| e.to_string())?;
            let b = &self.permit.intent().binding;
            if b.owner_id != owner.owner_id()
                || b.owner_epoch != owner.epoch()
                || journal
                    .supervisor(&b.launch_id)
                    .map_err(|e| e.to_string())?
                    != self.supervisor
            {
                return Err("Original desktop driver owner/supervisor changed".into());
            }
            let root = journal.get(&b.update_id).map_err(|e| e.to_string())?;
            if root.phase != UpdatePhase::CandidateVerified || root.revision != b.root_revision {
                return Err("Original verified desktop root changed".into());
            }
            self.parent.require_live().map_err(|e| e.to_string())?;
            self.own_process.require_live().map_err(|e| e.to_string())?;
            self.configurations.require_current()?;
            // Admission hashed the entire set, and these same Windows handles
            // deny writes and deletes until the driver transfers custody.
            // Check the live names and file IDs without rereading all EXEs
            // on every Save poll and immediately after committing Exit.
            self.installed.revalidate_held_images()
        })();
        if result.is_err() {
            self.scope_valid = false;
        }
        result
    }
    fn require_dispatch(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<()> {
        self.require_scope(journal, owner)?;
        if !self.dispatch_valid {
            return Err("Original GUI dispatch permanently revoked".into());
        }
        let result = now()
            .and_then(|wall| self.permit.require_original_deadline(wall))
            .and_then(|()| self.session.require_current())
            .and_then(|()| now().and_then(|wall| self.permit.require_original_deadline(wall)));
        if result.is_err() {
            self.dispatch_valid = false;
        }
        result
    }
    fn reserve_spec(&self) -> Result<DesktopExitReserveSpec> {
        let s = &self.supervisor;
        let b = &self.permit.intent().binding;
        Ok(DesktopExitReserveSpec {
            request_id: self.permit.intent().request_id.clone(),
            deadline_at_ms: b.deadline_at_ms,
            origin: WorkerUpdateControlRequest {
                control_version: 1,
                binding: b.worker.clone(),
                update_id: b.update_id.clone(),
                launch_id: b.launch_id.clone(),
                supervisor: s
                    .process
                    .clone()
                    .ok_or("Original supervisor process missing")?,
                updater_owner_id: b.owner_id.clone(),
                updater_epoch: b.owner_epoch,
                command: WorkerUpdateControlCommand::Observe,
            },
        })
    }
    fn broker_reservation(&mut self, io: &tokio::runtime::Handle, observe: bool) -> Result<()> {
        let spec = Box::new(self.reserve_spec()?);
        let command = if observe {
            DesktopExitBrokerCommand::Observe { spec }
        } else {
            DesktopExitBrokerCommand::Reserve { spec }
        };
        let started = std::time::Instant::now();
        let remaining = self.window_remaining();
        let exchanged = io.block_on(async {
            tokio::time::timeout(
                remaining,
                broker::observe_configured(
                    &self.normal_worker,
                    &self.permit.intent().binding.worker,
                    &DesktopExitBrokerRequest {
                        contract_version: 1,
                        command,
                    },
                ),
            )
            .await
            .map_err(|_| "Original Desktop reservation deadline expired".to_string())?
            .map_err(|error| error.to_string())
        });
        // Best effort diagnostics cannot turn a known broker result into a panic.
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr().lock(),
            "WinBridge Desktop reservation {}",
            serde_json::json!({
                "updateId": self.permit.intent().binding.update_id,
                "observationOnly": observe,
                "elapsedMs": started.elapsed().as_millis(),
                "remainingMs": self.window_remaining().as_millis(),
                "error": exchanged.as_ref().err(),
            })
        );
        let reply = exchanged?;
        reply.require_worker_live().map_err(|e| e.to_string())?;
        let reservation = match &reply.reply().outcome {
            DesktopExitBrokerOutcome::Observation { reservation } => reservation,
            DesktopExitBrokerOutcome::Error { message } => {
                return Err(format!(
                    "Original worker refused desktop reservation: {message}"
                ));
            }
        };
        if reservation.request != self.reserve_spec()?
            || reservation.state != DesktopExitReservationState::Bound
            || reservation.desktop.as_ref() != Some(self.session.binding())
        {
            return Err("Broker reservation is not this original live GUI".into());
        }
        #[cfg(feature = "update-validation")]
        if !observe {
            // Explicit IPC-only GUI fixture; ordinary binaries contain no hook.
            // The real broker already handled Reserve. Discard its actual ACK
            // before storing a reservation, exactly once in this owned case.
            let runtime = Path::new(&self.supervisor.spec.runtime_directory);
            if let Some(root) = runtime
                .parent()
                .filter(|root| root.file_name().is_some_and(|name| name == "desktop-case"))
            {
                match std::fs::remove_file(root.join("desktop-drop-reserve-ack")) {
                    Ok(()) => {
                        return Err("Validation fixture discarded original Reserve ACK".into())
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(format!("Reservation ACK fixture: {error}")),
                }
            }
        }
        self.reservation = Some(reservation.as_ref().clone());
        Ok(())
    }
    /// Reconcile ONLY the original Reserve. This issues no GUI save or exit.
    pub fn observe_reservation(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
        io: tokio::runtime::Handle,
    ) -> Result<()> {
        self.require_dispatch(journal, owner)?;
        if !self.reserve_started {
            return Err("No original Reserve was issued".into());
        }
        self.broker_reservation(&io, true)
    }
    fn packet(&self, action: DesktopControlAction) -> Result<DesktopGuiRequest> {
        let intent = self.permit.intent();
        let reservation = self
            .reservation
            .as_ref()
            .ok_or("Original bound reservation missing")?;
        Ok(DesktopGuiRequest {
            contract_version: 1,
            worker: intent.binding.worker.clone(),
            inspection: DesktopControlInspection {
                contract_version: 2,
                request_id: intent.request_id.clone(),
                correlation: reservation.correlation.clone(),
                session_id: self.session.binding().session_id.clone(),
                intent_sha256: intent.intent_sha256.clone(),
                action,
            },
        })
    }
    fn endpoint(session: &ObservedDesktopSession) -> Result<String> {
        let s = session.binding();
        gui::control_endpoint(
            Path::new(&s.runtime_directory),
            &s.runtime_identity,
            &s.session_id,
        )
        .map_err(|e| e.to_string())
    }
    fn observation(&self, reply: DesktopGuiReply) -> Result<DesktopGuiObservation> {
        let observation = match reply {
            DesktopGuiReply::Observation { observation } => observation,
            DesktopGuiReply::Error { message } => {
                return Err(format!(
                    "Original GUI refused command/observation: {message}"
                ));
            }
        };
        let intent = self.permit.intent();
        if observation.contract_version != 1
            || observation.request_id != intent.request_id
            || observation.intent_sha256 != intent.intent_sha256
            || observation.session_id != intent.binding.desktop.session_id
            || observation.deadline_at_ms != intent.binding.deadline_at_ms
            || observation.reason != intent.reason
        {
            return Err("GUI reply differs from exact original intent/session".into());
        }
        Ok(*observation)
    }
    /// Effectful Save/Exit use the original mutation window. Read-only and
    /// recovery exchanges have their own budgets and may observe later.
    fn dispatch_gui(
        &mut self,
        action: DesktopControlAction,
        io: &tokio::runtime::Handle,
    ) -> Result<DesktopGuiObservation> {
        let packet = self.packet(action)?;
        let address = Self::endpoint(&self.session)?;
        let pid = self.session.binding().process.process_id;
        let remaining = self.window_remaining();
        if remaining.is_zero() {
            self.dispatch_valid = false;
            return Err("Original desktop deadline expired before command dispatch".into());
        }
        // The GUI starts a short frame-read timer as soon as it accepts a
        // connection. Open it only after all hashing and the durable issue;
        // holding an idle pipe across either can consume that timer.
        let mut connected = false;
        let reply = match io.block_on(async {
            tokio::time::timeout(remaining, async {
                let mut stream = loop {
                    match ipc::connect(&address, pid).await {
                        Ok(stream) => break stream,
                        Err(error)
                            if action == DesktopControlAction::PrepareSave
                                && matches!(error.raw_os_error(), Some(2 | 3)) =>
                        {
                            tokio::time::sleep(Duration::from_millis(20)).await;
                        }
                        Err(error) => return Err(error),
                    }
                };
                connected = true;
                if self
                    .session
                    .original_exited()
                    .map_err(std::io::Error::other)?
                {
                    return Err(std::io::Error::other(
                        "Original Desktop exited before dispatch",
                    ));
                }
                if let Err(error) =
                    now().and_then(|wall| self.permit.require_original_deadline(wall))
                {
                    self.dispatch_valid = false;
                    return Err(std::io::Error::other(error));
                }
                eprintln!(
                    "WinBridge Desktop dispatch {}",
                    serde_json::json!({
                        "updateId": self.permit.intent().binding.update_id,
                        "requestId": self.permit.intent().request_id,
                        "action": action,
                        "remainingMs": self.window_remaining().as_millis(),
                    })
                );
                gui::control_exchange(&mut stream, &packet).await
            })
            .await
        }) {
            Ok(reply) => reply.map_err(|error| error.to_string())?,
            Err(_) => {
                self.dispatch_valid = false;
                return Err(if connected {
                    "Original desktop deadline expired while waiting for the same command ACK"
                } else {
                    "Original desktop deadline expired before connecting to the same GUI"
                }
                .into());
            }
        };
        self.observation(reply)
    }
    fn mark_unknown(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
        message: &str,
    ) {
        if let Ok(record) = journal.mark_desktop_exit_uncertain(
            owner,
            &self.supervisor,
            &self.permit,
            message.into(),
        ) {
            self.record = record;
        }
    }
    pub fn request_save(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
        io: tokio::runtime::Handle,
    ) -> Result<DesktopGuiObservation> {
        let initial_remaining = self.window_remaining();
        self.require_dispatch(journal, owner)?;
        let checked_remaining = self.window_remaining();
        if self.save_started {
            return Err("Original Save already issued or unknown; observe, never replay".into());
        }
        if self.reservation.is_none() {
            if self.reserve_started {
                return Err("Reserve ACK unknown; observe the SAME reservation first".into());
            }
            self.reserve_started = true;
            self.broker_reservation(&io, false)?;
        }
        let reserved_remaining = self.window_remaining();
        self.require_dispatch(journal, owner)?;
        self.save_started = true; // Never clear, including a lost COMMIT return.
        let issue = match journal.issue_desktop_save(owner, &self.supervisor, &self.permit) {
            Ok(issue) => issue,
            Err(error) => {
                self.mark_unknown(
                    journal,
                    owner,
                    "Original Save issue COMMIT return unconfirmed; no dispatch recreated",
                );
                return Err(error.to_string());
            }
        };
        let DesktopSaveIssue::Fresh(issue) = issue else {
            return Err("Observed Save issue cannot recreate dispatch authority".into());
        };
        self.record = issue.record().clone();
        eprintln!(
            "WinBridge Desktop save preparation {}",
            serde_json::json!({
                "updateId": self.permit.intent().binding.update_id,
                "requestId": self.permit.intent().request_id,
                "remainingAtStartMs": initial_remaining.as_millis(),
                "remainingAfterInitialScopeMs": checked_remaining.as_millis(),
                "remainingAfterReservationMs": reserved_remaining.as_millis(),
                "remainingAfterIssueMs": self.window_remaining().as_millis(),
            })
        );
        let result = (|| {
            self.require_dispatch(journal, owner)?;
            self.dispatch_gui(DesktopControlAction::PrepareSave, &io)
        })();
        if result.is_err() {
            self.mark_unknown(
                journal,
                owner,
                "Original GUI save ACK unconfirmed; observe without replay",
            );
        }
        result
    }
    /// Read the SAME GUI attempt, then acknowledge only its exact actual pinned
    /// file. This sends no Save/Exit command and never creates a new permit.
    pub fn observe_saved(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
        io: tokio::runtime::Handle,
    ) -> Result<DesktopGuiObservation> {
        self.require_scope(journal, owner)?;
        if !self.save_started {
            return Err("Original Save not issued".into());
        }
        if self.exit_started {
            return Err("Exit already issued; observe original kernel process instead".into());
        }
        self.session.require_current()?;
        let mut stream = io
            .block_on(ipc::connect(
                &Self::endpoint(&self.session)?,
                self.session.binding().process.process_id,
            ))
            .map_err(|e| e.to_string())?;
        let view = self.observation(
            io.block_on(gui::control_exchange(
                &mut stream,
                &self.packet(DesktopControlAction::Observe)?,
            ))
            .map_err(|e| e.to_string())?,
        )?;
        if view.phase == DesktopGuiPhase::Saved {
            let receipt = view
                .saved
                .as_ref()
                .ok_or("Saved GUI reply has no receipt")?;
            self.permit.intent().validate_saved(receipt)?;
            if self
                .saved_receipt
                .as_ref()
                .is_some_and(|original| original != receipt)
            {
                return Err("Original Saved receipt changed; no replacement".into());
            }
            if self.saved.is_none() {
                let mut pin =
                    artifact::pin_limited(Path::new(&receipt.state_file.path), 1024 * 1024)?;
                if pin.evidence != receipt.state_file {
                    return Err("Actual saved file differs from original GUI receipt".into());
                }
                let state: DesktopDraftState =
                    serde_json::from_slice(&pin.read_verified_bytes(1024 * 1024)?)
                        .map_err(|e| e.to_string())?;
                if state.schema_version != 1 {
                    return Err("Original saved forms schema rejected".into());
                }
                // Retain BEFORE ACK COMMIT: a lost return never drops the
                // original file and recreates custody from journal metadata.
                self.saved = Some(pin);
                self.saved_receipt = Some(receipt.clone());
            }
            self.require_scope(journal, owner)?;
            self.session.require_current()?;
            self.record = journal
                .acknowledge_desktop_saved(owner, &self.supervisor, &self.permit, receipt.clone())
                .map_err(|e| e.to_string())?;
        }
        Ok(view)
    }
    pub fn request_exit(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
        io: tokio::runtime::Handle,
    ) -> Result<DesktopGuiObservation> {
        self.require_dispatch(journal, owner)?;
        if self.exit_started {
            return Err("Original Exit already issued or unknown; observe original process".into());
        }
        if !matches!(&self.record.delivery, DesktopExitDelivery::Saved { receipt, .. } if self.saved_receipt.as_ref() == Some(receipt.as_ref()))
        {
            return Err("Original Saved ACK not confirmed; no Exit issue".into());
        }
        let pin = self
            .saved
            .as_ref()
            .ok_or("Original actual saved-file pin missing")?;
        winbridge_platform::require_single_link_handle(&pin.file).map_err(|e| e.to_string())?;
        if artifact::inspect_image(Path::new(&pin.evidence.path))? != pin.evidence {
            return Err("Original saved state changed before Exit".into());
        }
        self.require_dispatch(journal, owner)?;
        self.exit_started = true;
        let issue = match journal.issue_desktop_exit(owner, &self.supervisor, &self.permit) {
            Ok(issue) => issue,
            Err(error) => {
                self.mark_unknown(
                    journal,
                    owner,
                    "Original Exit issue COMMIT return unconfirmed; no dispatch recreated",
                );
                return Err(error.to_string());
            }
        };
        let DesktopExitIssue::Fresh(issue) = issue else {
            return Err("Observed Exit cannot recreate dispatch authority".into());
        };
        self.record = issue.record().clone();
        let result = (|| {
            self.require_dispatch(journal, owner)?;
            self.dispatch_gui(DesktopControlAction::ExitSaved, &io)
        })();
        if result.is_err() {
            self.mark_unknown(
                journal,
                owner,
                "Original GUI exit ACK unconfirmed; observe same original kernel handle",
            );
        }
        result
    }
    pub fn original_process_exited(&self) -> Result<bool> {
        self.session.original_exited()
    }

    /// No dispatch and no deadline renewal. A late physical observation uses
    /// the SAME retained kernel object, file and exclusive launch lease.
    pub fn observe_exited(
        &mut self,
        journal: &mut UpdateJournal,
        owner: &UpdateAuthority,
    ) -> Result<bool> {
        self.require_scope(journal, owner)?;
        self.observe_record(journal, owner)?;
        if !self.exit_started
            || !matches!(
                self.record.delivery,
                DesktopExitDelivery::ExitIssued { .. }
                    | DesktopExitDelivery::ExitUncertain { .. }
                    | DesktopExitDelivery::Exited { .. }
            )
        {
            return Err(
                "No original committed Exit issue; process absence cannot settle it".into(),
            );
        }
        if !self.session.original_exited()? {
            return Ok(false);
        }
        if self.launch.is_none() {
            self.launch = Some(DesktopLaunchGate::try_acquire(&Path::new(&self.supervisor.spec.runtime_directory).join("update-state")).map_err(|e| format!("Original GUI exited, exclusive launch custody unconfirmed: {e}; retain same attempt"))?);
        }
        let custody = OriginalDesktopExitGuard {
            session: &self.session,
            launch: self.launch.as_ref().ok_or("Original launch gate missing")?,
            state: self.saved.as_ref().ok_or("Original saved file missing")?,
            receipt: self
                .saved_receipt
                .as_ref()
                .ok_or("Original saved receipt missing")?,
        };
        custody.require_current()?;
        self.record = journal
            .complete_desktop_exited(owner, &self.supervisor, &self.permit, &custody)
            .map_err(|e| e.to_string())?;
        Ok(true)
    }
}

/// Borrowed physical custody, constructible ONLY by the original driver. A
/// boolean, process stamp, saved row or fresh process lookup cannot create it.
pub(crate) struct OriginalDesktopExitGuard<'a> {
    session: &'a ObservedDesktopSession,
    launch: &'a DesktopLaunchGate,
    state: &'a Pinned,
    receipt: &'a DesktopSavedReceipt,
}
impl OriginalDesktopExitGuard<'_> {
    pub(crate) fn require_current(&self) -> Result<()> {
        self.session.require_exited()?;
        self.launch.revalidate().map_err(|e| e.to_string())?;
        winbridge_platform::require_single_link_handle(&self.state.file)
            .map_err(|e| e.to_string())?;
        if self.receipt.desktop != *self.session.binding()
            || self.state.evidence != self.receipt.state_file
            || artifact::inspect_image(Path::new(&self.state.evidence.path))? != self.state.evidence
        {
            return Err("Original physical GUI exit/state/lease custody differs".into());
        }
        self.launch.revalidate().map_err(|e| e.to_string())
    }
    pub(crate) fn receipt(&self) -> &DesktopSavedReceipt {
        self.receipt
    }
    pub(crate) fn evidence(&self, observed_at_ms: u64) -> Result<DesktopExitEvidence> {
        self.require_current()?;
        Ok(DesktopExitEvidence {
            process: self.session.binding().process.clone(),
            runtime_identity: self.session.binding().runtime_identity.clone(),
            observed_at_ms,
            exact_process_exited: true,
        })
    }
}
