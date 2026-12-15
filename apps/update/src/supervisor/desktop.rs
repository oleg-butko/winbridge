//! Separate original-parent control. The actor keeps the actual driver; replies
//! contain observations only. Legacy SupervisorRequest has no new actions.
use super::*;
use crate::{
    desktop_disposition::DesktopDisposition,
    desktop_driver::{DesktopDriver, DesktopDriverAdmission},
};
use winbridge_platform::infrastructure::PinnedProcess;

pub(super) struct Completion {
    driver: Option<Box<DesktopDriver>>,
    phase: DesktopSupervisorPhase,
    error: Option<String>,
}
pub(super) struct HeadlessCompletion {
    custody: Result<Box<crate::desktop_headless::HeadlessDesktop>>,
}
pub(super) struct CompatibleAdmission {
    driver: Option<Box<DesktopDriver>>,
    quiescence: Option<DesktopDisposition>,
    admission: Result<crate::compatible_drain::CompatibleDrainAdmission>,
}
pub(super) struct DrainCompletion {
    driver: Option<Box<DesktopDriver>>,
    quiescence: Option<DesktopDisposition>,
    result: Result<()>,
}
#[derive(Default)]
pub(super) struct Actor {
    spec: Option<(String, String)>,
    headless_spec: Option<(String, String)>,
    driver: Option<Box<DesktopDriver>>,
    quiescence: Option<DesktopDisposition>,
    phase: Option<DesktopSupervisorPhase>,
    error: Option<String>,
    active: bool,
    // Never treat a transferred/lost headless resource as the legacy None path.
    headless_selected: bool,
}
pub(super) fn authorize_parent(
    record: &SupervisorRecord,
    request: &DesktopSupervisorRequest,
    peer: &PinnedProcess,
) -> Result<()> {
    peer.require_live().map_err(error)?;
    if !request.valid()
        || request.launch_id != record.spec.launch_id
        || request.expected_revision != record.revision
        || sha256(request.token.as_bytes()) != record.spec.token_sha256
        || peer.identity() != &record.spec.parent
        || record.phase != SupervisorPhase::Active
        || record.spec.worker.is_none()
    {
        return Err(
            "Desktop mailbox requires the SAME original Active supervisor parent/nonce/revision"
                .into(),
        );
    }
    Ok(())
}
impl Actor {
    pub(super) fn has_gui_request(&self) -> bool {
        self.spec.is_some()
    }
    pub(super) fn has_headless_request(&self) -> bool {
        self.headless_spec.is_some()
    }
    pub(super) fn existing_headless_start(&self, id: &str, reason: &str) -> Result<bool> {
        if self.spec.is_some() {
            return Err("Original GUI attempt cannot switch to headless".into());
        }
        match &self.headless_spec {
            Some((old, old_reason)) if old == id && old_reason == reason => Ok(true),
            Some(_) => {
                Err("Original headless request already bound; no new payload/acquisition".into())
            }
            None if self.headless_selected => {
                Err("Headless custody already selected internally; no adoption".into())
            }
            None => Ok(false),
        }
    }
    pub(super) fn begin_headless(&mut self, id: String, reason: String) {
        self.headless_spec = Some((id, reason));
        self.headless_selected = true;
        self.phase = Some(DesktopSupervisorPhase::PreparingHeadless);
        self.active = true;
        self.error = None;
    }
    pub(super) fn complete_headless(&mut self, completion: HeadlessCompletion) -> Result<()> {
        self.active = false;
        match completion.custody {
            Ok(custody) => {
                self.quiescence = Some(DesktopDisposition::Headless(custody));
                self.phase = Some(DesktopSupervisorPhase::Headless);
                Ok(())
            }
            Err(reason) => {
                self.phase = Some(DesktopSupervisorPhase::Indeterminate);
                self.error = Some(reason.clone());
                Err(reason)
            }
        }
    }
    pub(super) fn require_quiescence_ready(&self) -> Result<()> {
        if self.active
            || self.driver.is_some()
            || (self.spec.is_some() && self.phase != Some(DesktopSupervisorPhase::Exited))
            || ((self.spec.is_some() || self.headless_selected) && self.quiescence.is_none())
        {
            return Err("Operation requires idle original Desktop quiescence; no historical/headless fallback".into());
        }
        Ok(())
    }
    pub(super) fn take_quiescence(&mut self) -> Result<Option<Box<DesktopDisposition>>> {
        self.require_quiescence_ready()?;
        let custody = self.quiescence.take().map(Box::new);
        if custody.is_some() {
            self.active = true;
        }
        Ok(custody)
    }
    pub(super) fn take_production_disposition(&mut self) -> Result<Box<DesktopDisposition>> {
        self.take_quiescence()?.ok_or_else(|| {
            "Production drain requires original GUI/headless custody; no legacy fallback".into()
        })
    }
    pub(super) fn complete_replacement(&mut self, custody: Option<Box<DesktopDisposition>>) {
        self.quiescence = custody.map(|custody| *custody);
        self.active = false;
    }
    pub(super) fn has_original_custody(&self) -> bool {
        self.driver.is_some() || self.quiescence.is_some() || self.active
    }
    pub(super) fn require_coordinator_ready(&self) -> Result<()> {
        if self.active {
            return Err("Original Desktop preparation is still active".into());
        }
        if self.spec.is_some()
            && self.phase == Some(DesktopSupervisorPhase::Exited)
            && self.driver.is_some()
            && self.quiescence.is_none()
        {
            return Ok(());
        }
        self.require_quiescence_ready()?;
        if self.quiescence.is_none() {
            return Err(
                "Continuation requires original GUI/headless custody; no legacy fallback".into(),
            );
        }
        Ok(())
    }

    pub(super) fn complete_compatible_admission(
        &mut self,
        completion: CompatibleAdmission,
    ) -> Result<crate::compatible_drain::CompatibleDrainAdmission> {
        self.driver = completion.driver;
        self.headless_selected |= completion
            .quiescence
            .as_ref()
            .is_some_and(DesktopDisposition::is_headless);
        self.quiescence = completion.quiescence;
        self.error = completion.admission.as_ref().err().cloned();
        self.active = false;
        completion.admission
    }
    pub(super) fn take_for_drain(&mut self) -> Result<Box<DesktopDriver>> {
        if self.active
            || self.phase != Some(DesktopSupervisorPhase::Exited)
            || self.quiescence.is_some()
        {
            return Err(
                "Drain requires idle original confirmed Desktop Exit; no early admission".into(),
            );
        }
        let driver = self
            .driver
            .take()
            .ok_or("Original Desktop Exit custody missing; no historical adoption")?;
        self.active = true;
        self.error = None;
        Ok(driver)
    }
    pub(super) fn complete_drain(&mut self, completion: DrainCompletion) -> Result<()> {
        self.driver = completion.driver;
        self.quiescence = completion.quiescence;
        self.error = completion.result.as_ref().err().cloned();
        self.active = false;
        completion.result
    }
    pub(super) fn request_id(&self) -> Option<&str> {
        self.spec
            .as_ref()
            .or(self.headless_spec.as_ref())
            .map(|(id, _)| id.as_str())
    }
    pub(super) fn existing_start(&self, id: &str, reason: &str) -> Result<bool> {
        if self.headless_selected {
            return Err(
                "Original headless disposition already selected; no GUI Save/Exit fallback".into(),
            );
        }
        match &self.spec {
            Some((old, old_reason)) if old == id && old_reason == reason => Ok(true),
            Some(_) => Err(
                "Original desktop request already bound; no payload/deadline replacement".into(),
            ),
            None => Ok(false),
        }
    }
    pub(super) fn begin(&mut self, id: String, reason: String) {
        self.spec = Some((id, reason));
        self.phase = Some(DesktopSupervisorPhase::PreparingSave);
        self.active = true;
        self.error = None;
    }
    pub(super) fn take_for_exit(&mut self, id: &str) -> Result<Box<DesktopDriver>> {
        if self.active
            || self.request_id() != Some(id)
            || self.phase != Some(DesktopSupervisorPhase::Saved)
        {
            return Err(
                "Original saved desktop driver unavailable/busy; observe same attempt".into(),
            );
        }
        let driver = self
            .driver
            .take()
            .ok_or("Original desktop custody missing; history cannot recreate it")?;
        if driver.window_remaining().is_zero() {
            self.driver = Some(driver);
            return Err("Original desktop Exit window expired; no renewed dispatch".into());
        }
        self.active = true;
        self.phase = Some(DesktopSupervisorPhase::RequestingExit);
        self.error = None;
        Ok(driver)
    }
    pub(super) fn take_for_observation(
        &mut self,
        id: &str,
        exit: bool,
    ) -> Result<Box<DesktopDriver>> {
        if self.active || self.request_id() != Some(id) {
            return Err("Original desktop observation unavailable/busy".into());
        }
        let driver = self
            .driver
            .take()
            .ok_or("No original desktop driver; history cannot recreate it")?;
        if (exit && !driver.exit_started())
            || (!exit && (!driver.save_started() || driver.exit_started()))
        {
            self.driver = Some(driver);
            return Err("No matching original issued command to observe".into());
        }
        self.active = true;
        self.phase = Some(if exit {
            DesktopSupervisorPhase::RequestingExit
        } else {
            DesktopSupervisorPhase::PreparingSave
        });
        self.error = None;
        Ok(driver)
    }
    pub(super) fn complete(&mut self, completion: Completion) {
        self.driver = completion.driver;
        self.phase = Some(completion.phase);
        self.error = completion.error;
        self.active = false;
    }
    pub(super) fn view(
        &self,
        directory: &Path,
        supervisor: &SupervisorRecord,
        request_id: &str,
        error_override: Option<String>,
    ) -> Result<DesktopSupervisorReply> {
        if self.request_id().is_some_and(|id| id != request_id) {
            return Err("Status request belongs to another original desktop attempt".into());
        }
        let record = UpdateJournal::inspect_desktop_exit(directory, &supervisor.spec.update_id)
            .map_err(error)?;
        if record
            .as_ref()
            .is_some_and(|r| r.intent.request_id != request_id)
        {
            return Err("Desktop history belongs to another request; no adoption".into());
        }
        Ok(DesktopSupervisorReply {
            desktop_supervisor_version: 1,
            launch_id: supervisor.spec.launch_id.clone(),
            request_id: request_id.into(),
            phase: self.phase.unwrap_or(DesktopSupervisorPhase::Historical),
            driver_active: self.active,
            exit_custody_held: (self.driver.is_some() || self.quiescence.is_some() || self.active)
                && self.phase == Some(DesktopSupervisorPhase::Exited),
            outbox: record
                .map(serde_json::to_value)
                .transpose()
                .map_err(error)?,
            error: error_override.or_else(|| self.error.clone()),
        })
    }
}
pub(super) fn prepare_headless(
    journal: &UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
) -> HeadlessCompletion {
    HeadlessCompletion {
        custody: crate::desktop_headless::HeadlessDesktop::admit(journal, owner, supervisor)
            .map(Box::new),
    }
}

pub(super) fn admit_prepared_compatible(
    custody: DesktopDisposition,
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
    io: tokio::runtime::Handle,
) -> CompatibleAdmission {
    let admission = (|| {
        custody.require_current(journal, owner)?;
        let result = crate::preparation::compatible_drain(journal, owner, supervisor, io);
        custody.require_current(journal, owner)?;
        result
    })();
    CompatibleAdmission {
        driver: None,
        quiescence: Some(custody),
        admission,
    }
}
/// The unsupported-candidate decision stays effect-free. A compatible candidate
/// must acquire and retain actual headless custody BEFORE fresh drain admission.
pub(super) fn admit_headless_compatible(
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
    io: tokio::runtime::Handle,
) -> CompatibleAdmission {
    let mut custody = None;
    let admission = (|| {
        let support = journal
            .candidate_support(&supervisor.spec.update_id)
            .map_err(error)?
            .ok_or("Candidate support must finish before headless admission")?;
        if crate::compatible_drain::blocked(&support)?.is_some() {
            return crate::preparation::compatible_drain(journal, owner, supervisor, io);
        }
        custody = Some(DesktopDisposition::Headless(Box::new(
            crate::desktop_headless::HeadlessDesktop::admit(journal, owner, supervisor)?,
        )));
        let original = custody
            .as_ref()
            .ok_or("Original headless custody missing")?;
        original.require_current(journal, owner)?;
        let result = crate::preparation::compatible_drain(journal, owner, supervisor, io);
        original.require_current(journal, owner)?;
        result
    })();
    CompatibleAdmission {
        driver: None,
        quiescence: custody,
        admission,
    }
}
/// Preserve the original GUI resources while production eligibility commits
/// its one fresh DrainPermit. No worker mutation precedes the normal admission.
pub(super) fn admit_compatible(
    driver: Box<DesktopDriver>,
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
    io: tokio::runtime::Handle,
) -> CompatibleAdmission {
    let custody = match driver.into_quiescence(journal, owner) {
        Ok(custody) => custody,
        Err(failure) => {
            return CompatibleAdmission {
                driver: Some(failure.driver),
                quiescence: None,
                admission: Err(failure.error),
            }
        }
    };
    let custody = DesktopDisposition::Exited(Box::new(custody));
    let admission = (|| {
        custody.require_current(journal, owner)?;
        let admitted = crate::preparation::compatible_drain(journal, owner, supervisor, io)?;
        custody.require_current(journal, owner)?;
        Ok(admitted)
    })();
    CompatibleAdmission {
        driver: None,
        quiescence: Some(custody),
        admission,
    }
}
/// Consume only the original fresh production permit after the admission ACK.
/// Lost ACK never recreates either a permit or the retired Save/Exit driver.
pub(super) fn drain_admitted(
    custody: DesktopDisposition,
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
    permit: crate::drain::DrainPermit,
    io: tokio::runtime::Handle,
    telemetry: crate::drain::Telemetry,
) -> DrainCompletion {
    let result = (|| {
        custody.require_current(journal, owner)?;
        let result = crate::preparation::drain_with_desktop(
            journal, owner, supervisor, permit, io, telemetry, &custody,
        );
        custody.require_current(journal, owner)?;
        result
    })();
    DrainCompletion {
        driver: None,
        quiescence: Some(custody),
        result,
    }
}
pub(super) fn drain(
    driver: Box<DesktopDriver>,
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
    io: tokio::runtime::Handle,
    telemetry: crate::drain::Telemetry,
) -> DrainCompletion {
    let custody = match driver.into_quiescence(journal, owner) {
        Ok(custody) => custody,
        Err(failure) => {
            return DrainCompletion {
                driver: Some(failure.driver),
                quiescence: None,
                result: Err(failure.error),
            }
        }
    };
    let custody = DesktopDisposition::Exited(Box::new(custody));
    drain_prepared(custody, journal, owner, supervisor, io, telemetry)
}
pub(super) fn drain_prepared(
    custody: DesktopDisposition,
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
    io: tokio::runtime::Handle,
    telemetry: crate::drain::Telemetry,
) -> DrainCompletion {
    let result = (|| {
        custody.require_current(journal, owner)?;
        let lease = io
            .block_on(forward_worker(
                supervisor,
                WorkerUpdateControlCommand::Observe,
            ))?
            .into_lease()?
            .ok_or("Drain source lease missing")?;
        custody.require_current(journal, owner)?;
        let crate::drain::DrainAdmission::Fresh(permit) = journal
            .admit_drain(owner, supervisor, &lease)
            .map_err(error)?
        else {
            return Err(
                "Existing drain is observation only; original Desktop custody retained".into(),
            );
        };
        let result = crate::preparation::drain_with_desktop(
            journal, owner, supervisor, *permit, io, telemetry, &custody,
        );
        custody.require_current(journal, owner)?;
        result
    })();
    DrainCompletion {
        driver: None,
        quiescence: Some(custody),
        result,
    }
}
pub(super) fn start_save(
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    supervisor: &SupervisorRecord,
    id: String,
    reason: String,
    io: tokio::runtime::Handle,
) -> Completion {
    let driver = DesktopDriver::admit(journal, owner, supervisor, id, reason, io.clone());
    let mut driver = match driver {
        Ok(DesktopDriverAdmission::Fresh(driver)) => driver,
        Ok(DesktopDriverAdmission::Observed(_)) => {
            return Completion {
                driver: None,
                phase: DesktopSupervisorPhase::Historical,
                error: Some("Desktop intent is historical; no live driver reconstructed".into()),
            }
        }
        Err(error) => {
            return Completion {
                driver: None,
                phase: DesktopSupervisorPhase::Indeterminate,
                error: Some(error),
            }
        }
    };
    // Exactly one Save send. Losing its ACK changes observation, never dispatch.
    let mut issued = driver.request_save(journal, owner, io.clone());
    if issued.is_err() && driver.reservation_unconfirmed() && !driver.window_remaining().is_zero() {
        // Reserve may have committed while its ACK was lost. Observe that exact
        // reservation once, under the original deadline and retained handles.
        // Save has NOT been issued here; a successful observation permits its
        // first send. Neither Reserve nor an already-issued Save is replayed.
        issued = driver
            .observe_reservation(journal, owner, io.clone())
            .map_err(|observation| match &issued {
                Err(first) => format!("{first}. Reservation observation: {observation}"),
                Ok(_) => observation,
            })
            .and_then(|()| driver.request_save(journal, owner, io.clone()));
    }
    eprintln!(
        "WinBridge desktop Save {}",
        serde_json::json!({
            "updateId": supervisor.spec.update_id,
            "remainingMs": driver.window_remaining().as_millis(),
            "phase": issued.as_ref().ok().map(|view| view.phase),
            "error": issued.as_ref().err()
        })
    );
    loop {
        if driver.window_remaining().is_zero() {
            return Completion {
                driver: Some(driver),
                phase: DesktopSupervisorPhase::Indeterminate,
                error: Some(match issued.as_ref().err() {
                    Some(error) => format!(
                        "Original Save deadline expired after: {error}; retain same context/handles"
                    ),
                    None => "Original Save deadline expired; retain same context/handles".into(),
                }),
            };
        }
        match driver.poll_saved(journal, owner, io.clone()) {
            Ok(view) if view.phase == DesktopGuiPhase::Saved => {
                return Completion {
                    driver: Some(driver),
                    phase: DesktopSupervisorPhase::Saved,
                    error: None,
                }
            }
            Ok(view)
                if matches!(
                    view.phase,
                    DesktopGuiPhase::WaitingFrontend | DesktopGuiPhase::Freezing
                ) =>
            {
                std::thread::sleep(Duration::from_millis(100))
            }
            Ok(view) => {
                return Completion {
                    driver: Some(driver),
                    phase: DesktopSupervisorPhase::Indeterminate,
                    error: view.error.or(Some(
                        "Original GUI preparation stopped; no Exit issue".into(),
                    )),
                }
            }
            Err(error) => {
                return Completion {
                    driver: Some(driver),
                    phase: DesktopSupervisorPhase::Indeterminate,
                    error: Some(issued.err().unwrap_or(error)),
                }
            }
        }
    }
}
pub(super) fn request_exit(
    mut driver: Box<DesktopDriver>,
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    io: tokio::runtime::Handle,
) -> Completion {
    let issued = driver.request_exit(journal, owner, io);
    eprintln!(
        "WinBridge desktop Exit {}",
        serde_json::json!({
            "updateId": driver.record().intent.binding.update_id,
            "remainingMs": driver.window_remaining().as_millis(),
            "phase": issued.as_ref().ok().map(|view| view.phase),
            "error": issued.as_ref().err()
        })
    );
    loop {
        match driver.observe_exited(journal, owner) {
            Ok(true) => {
                return Completion {
                    driver: Some(driver),
                    phase: DesktopSupervisorPhase::Exited,
                    error: None,
                }
            }
            Ok(false) if !driver.window_remaining().is_zero() => {
                std::thread::sleep(Duration::from_millis(100))
            }
            Ok(false) => return Completion {
                driver: Some(driver),
                phase: DesktopSupervisorPhase::Indeterminate,
                error: Some(match issued.as_ref().err() {
                    Some(error) => format!(
                        "Original GUI exit unconfirmed after: {error}; retain same context, no resend"
                    ),
                    None => "Original GUI exit unconfirmed; retain same context, no resend".into(),
                }),
            },
            Err(error) => {
                return Completion {
                    driver: Some(driver),
                    phase: DesktopSupervisorPhase::Indeterminate,
                    error: Some(issued.err().unwrap_or(error)),
                }
            }
        }
    }
}

pub(super) fn observe_owned(
    mut driver: Box<DesktopDriver>,
    journal: &mut UpdateJournal,
    owner: &UpdateAuthority,
    io: tokio::runtime::Handle,
    exit: bool,
) -> Completion {
    let result = if exit {
        driver.observe_exited(journal, owner).map(|exited| {
            if exited {
                DesktopSupervisorPhase::Exited
            } else {
                DesktopSupervisorPhase::Indeterminate
            }
        })
    } else {
        driver.observe_saved(journal, owner, io).map(|view| {
            if view.phase == DesktopGuiPhase::Saved {
                DesktopSupervisorPhase::Saved
            } else {
                DesktopSupervisorPhase::Indeterminate
            }
        })
    };
    match result {
        Ok(phase) => Completion {
            driver: Some(driver),
            phase,
            error: if phase == DesktopSupervisorPhase::Indeterminate {
                Some("Original operation remains unconfirmed; no command replay".into())
            } else {
                None
            },
        },
        Err(error) => Completion {
            driver: Some(driver),
            phase: DesktopSupervisorPhase::Indeterminate,
            error: Some(error),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn headless_prepare_duplicates_observe_the_original_request_even_after_failure() {
        let mut actor = Actor::default();
        assert!(!actor.existing_headless_start("request", "reason").unwrap());
        actor.begin_headless("request".into(), "reason".into());
        assert!(actor.existing_headless_start("request", "reason").unwrap());
        assert!(actor.existing_headless_start("another", "reason").is_err());
        assert!(actor.existing_headless_start("request", "changed").is_err());
        assert!(actor.existing_start("request", "reason").is_err());
        assert!(actor
            .complete_headless(HeadlessCompletion {
                custody: Err("Gate unavailable".into())
            })
            .is_err());
        assert!(actor.existing_headless_start("request", "reason").unwrap());
        assert_eq!(actor.phase, Some(DesktopSupervisorPhase::Indeterminate));
        assert!(actor.take_production_disposition().is_err());
    }
    #[test]
    fn gui_request_and_implicitly_selected_headless_custody_cannot_be_rebound() {
        let mut gui = Actor::default();
        gui.begin("gui".into(), "reason".into());
        assert!(gui.existing_headless_start("headless", "reason").is_err());
        let implicit = Actor {
            headless_selected: true,
            ..Actor::default()
        };
        assert!(implicit
            .existing_headless_start("headless", "reason")
            .is_err());
    }
    #[test]
    fn production_drain_never_uses_the_legacy_missing_disposition_path() {
        let mut actor = Actor::default();
        assert!(actor.take_production_disposition().is_err());
        assert!(!actor.has_original_custody());
        assert!(actor.take_quiescence().unwrap().is_none());
    }
    #[test]
    fn transferred_headless_custody_cannot_be_recreated_or_switched_to_gui() {
        // Models a resource already transferred to replacement, not an OS proof.
        let mut actor = Actor {
            headless_selected: true,
            ..Actor::default()
        };
        assert!(actor.take_quiescence().is_err());
        assert!(actor.take_production_disposition().is_err());
        assert!(actor
            .existing_start("another-request", "new payload")
            .is_err());
        actor.complete_replacement(None);
        assert!(actor.take_quiescence().is_err());
        assert!(actor
            .existing_start("another-request", "new payload")
            .is_err());
    }
    #[test]
    fn active_desktop_callback_without_gui_spec_is_not_an_idle_legacy_path() {
        let mut actor = Actor {
            active: true,
            ..Actor::default()
        };
        assert!(actor.take_quiescence().is_err());
        assert!(actor.has_original_custody());
    }
    #[test]
    fn exited_gui_history_without_original_custody_cannot_admit_replacement() {
        let mut actor = Actor {
            spec: Some(("original".into(), "reason".into())),
            phase: Some(DesktopSupervisorPhase::Exited),
            ..Actor::default()
        };
        assert!(actor.take_quiescence().is_err());
        assert!(actor.take_production_disposition().is_err());
    }
}
