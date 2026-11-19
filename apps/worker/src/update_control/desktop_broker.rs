//! One actor owns all original admissions. Serialized observations never recreate
//! their handles. This reservation-only contract dispatches NO GUI command.
use super::*;
use std::collections::BTreeMap;

const MAX_ATTEMPTS: usize = 64;
struct Entry<C> {
    view: DesktopExitReservation,
    capability: C,
}
struct Book<C> {
    entries: BTreeMap<String, Entry<C>>,
    active: Option<String>,
}
impl<C> Book<C> {
    fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            active: None,
        }
    }
    fn existing(&self, spec: &DesktopExitReserveSpec) -> Result<Option<&Entry<C>>> {
        let entry = self.entries.get(&spec.request_id);
        if entry.is_some_and(|e| e.view.request != *spec) {
            return Err("Desktop request ID reused with another origin/deadline; no rebind".into());
        }
        Ok(entry)
    }
    fn require_room(&self) -> Result<()> {
        if self.active.is_some() {
            return Err("Desktop reservation busy; observe or retire the original attempt".into());
        }
        if self.entries.len() >= MAX_ATTEMPTS {
            return Err(
                "Desktop reservation observation limit reached; no history eviction".into(),
            );
        }
        Ok(())
    }
    fn insert(
        &mut self,
        spec: DesktopExitReserveSpec,
        correlation: String,
        capability: C,
    ) -> Result<()> {
        if self.existing(&spec)?.is_some() {
            return Err("Original desktop attempt already exists".into());
        }
        self.require_room()?;
        self.active = Some(spec.request_id.clone());
        self.entries.insert(
            spec.request_id.clone(),
            Entry {
                view: DesktopExitReservation {
                    request: spec,
                    correlation,
                    state: DesktopExitReservationState::Binding,
                    desktop: None,
                    error: None,
                },
                capability,
            },
        );
        Ok(())
    }
    fn retire(
        &mut self,
        id: &str,
        cleanup: impl FnOnce(&mut C) -> Result<()>,
    ) -> Result<DesktopExitReservation> {
        let entry = self
            .entries
            .get_mut(id)
            .ok_or("Original desktop reservation not found")?;
        if entry.view.state != DesktopExitReservationState::Retired {
            cleanup(&mut entry.capability)?;
            entry.view.state = DesktopExitReservationState::Retired;
            self.active = None;
        }
        Ok(entry.view.clone())
    }
}

#[cfg(windows)]
mod native {
    use super::*;
    use winbridge_transport::{
        desktop_broker as wire,
        local_peer::{LocalPeer, LocalPeerStream},
    };

    /// A live admission also owns one flight, until its Worker/runtime/config
    /// references have gone. Field/drop ordering is part of the close boundary.
    struct Flight(Arc<Registration>);
    impl Flight {
        fn new(reg: Arc<Registration>) -> Self {
            reg.in_flight.fetch_add(1, Ordering::AcqRel);
            Self(reg)
        }
    }
    impl Drop for Flight {
        fn drop(&mut self) {
            self.0.in_flight.fetch_sub(1, Ordering::AcqRel);
        }
    }
    struct Callback {
        worker: Arc<Worker>,
        _flight: Flight,
    }
    fn callback_ready(registration: &Registration) -> Result<()> {
        #[cfg(not(test))]
        let _ = registration;
        #[cfg(test)]
        {
            let gate = registration.test_gate.lock().unwrap().take();
            if let Some(gate) = gate {
                if let Some(entered) = gate.entered.lock().unwrap().take() {
                    let _ = entered.send(());
                }
                gate.release
                    .lock()
                    .unwrap()
                    .recv_timeout(std::time::Duration::from_secs(10))
                    .map_err(|e| format!("Broker close fixture released: {e}"))?;
            }
        }
        Ok(())
    }
    struct Capability {
        scope: Option<DesktopExitSession>,
        scope_flight: Option<Flight>,
        requester: infrastructure::PinnedProcess,
    }
    impl Capability {
        fn require_requester(&self, peer: &LocalPeer) -> Result<()> {
            if peer.process_id() != self.requester.identity().process_id {
                return Err(
                    "Only original updater pipe peer may observe/retire its reservation".into(),
                );
            }
            self.requester.require_live().map_err(|e| e.to_string())
        }
        fn retire(&mut self) -> Result<()> {
            // No PrepareExit was dispatched by this contract. Future save/exit
            // states must refuse this path until their durable outcome settles.
            drop(self.scope.take());
            drop(self.scope_flight.take());
            Ok(())
        }
    }
    struct State {
        book: Book<Capability>,
    }
    impl State {
        fn new() -> Self {
            Self { book: Book::new() }
        }
        fn retire_completed_abort(&mut self, registration: &Registration) -> Result<()> {
            let Some(id) = self.book.active.clone() else {
                return Ok(());
            };
            let entry = self
                .book
                .entries
                .get(&id)
                .ok_or("Original reservation missing")?;
            if !entry
                .capability
                .requester
                .exited()
                .map_err(|error| error.to_string())?
            {
                return Ok(());
            }
            let origin = &entry.view.request.origin;
            let aborted =
                match UpdateJournal::inspect_abort(&registration.directory, &origin.update_id) {
                    Ok(record) => record,
                    Err(error) if error.code == JournalErrorCode::NotFound => return Ok(()),
                    Err(error) => return Err(error.to_string()),
                };
            if aborted.phase != winbridge_update::abort::AbortPhase::Completed
                || !aborted.cleanup_verified
                || aborted.spec.owner_id != origin.updater_owner_id
                || aborted.spec.owner_epoch != origin.updater_epoch
            {
                return Ok(());
            }
            let supervisor =
                UpdateJournal::inspect_supervisor(&registration.directory, &origin.launch_id)
                    .map_err(|error| error.to_string())?;
            if supervisor.phase != SupervisorPhase::Stopped
                || supervisor.spec.update_id != origin.update_id
                || supervisor.spec.launch_id != origin.launch_id
                || supervisor.spec.worker.as_ref() != Some(&origin.binding)
                || supervisor.process.as_ref() != Some(&origin.supervisor)
                || supervisor.owner_id.as_deref() != Some(origin.updater_owner_id.as_str())
                || supervisor.owner_epoch != Some(origin.updater_epoch)
            {
                return Err(
                    "Completed abort does not match the original stopped supervisor".into(),
                );
            }
            if let Some(scope) = &entry.capability.scope {
                if !scope.original_desktop_exited()? {
                    return Ok(());
                }
            }
            // All effects of this reservation came from its original live
            // peers. Keep its history and release only the now-settled slot.
            self.book.retire(&id, Capability::retire)?;
            Ok(())
        }
        fn observe_original(
            &mut self,
            peer: &LocalPeer,
            spec: &DesktopExitReserveSpec,
        ) -> Result<Option<DesktopExitReservation>> {
            let Some(entry) = self.book.existing(spec)? else {
                return Ok(None);
            };
            entry.capability.require_requester(peer)?;
            let entry = self.book.entries.get_mut(&spec.request_id).unwrap();
            if entry.view.state == DesktopExitReservationState::Bound {
                if let Err(error) = entry
                    .capability
                    .scope
                    .as_ref()
                    .ok_or("Original desktop scope missing")?
                    .require_current()
                {
                    entry.view.state = DesktopExitReservationState::Failed;
                    entry.view.error = Some(error);
                }
            }
            Ok(Some(entry.view.clone()))
        }
        fn inspect_control(
            &self,
            peer: &LocalPeer,
            request: &DesktopControlInspection,
        ) -> Result<DesktopControlAuthorization> {
            if !request.valid() {
                return Err("Invalid desktop control inspection".into());
            }
            let entry = self
                .book
                .entries
                .get(&request.request_id)
                .ok_or("Original desktop control reservation not found")?;
            if entry.view.state != DesktopExitReservationState::Bound
                || entry.view.correlation != request.correlation
                || entry.view.desktop.as_ref().map(|d| d.session_id.as_str())
                    != Some(request.session_id.as_str())
            {
                return Err(
                    "Desktop control inspection differs from original bound reservation".into(),
                );
            }
            let scope = entry
                .capability
                .scope
                .as_ref()
                .ok_or("Original desktop scope missing")?;
            if peer.process_id() != scope.desktop().process.process_id {
                return Err("Desktop control OS peer differs from original GUI".into());
            }
            scope.inspect_control(request)
        }
        async fn command(
            &mut self,
            worker: &Arc<Worker>,
            reg: &Arc<Registration>,
            stream: &ipc::Stream,
            peer: &LocalPeer,
            command: DesktopExitBrokerCommand,
        ) -> Result<DesktopExitReservation> {
            match command {
                DesktopExitBrokerCommand::Reserve { spec } => {
                    if let Some(view) = self.observe_original(peer, &spec)? {
                        return Ok(view);
                    }
                    let origin = worker.admit_desktop_exit_origin(
                        stream,
                        &spec.origin,
                        &spec.request_id,
                        spec.deadline_at_ms,
                    )?;
                    self.retire_completed_abort(reg)?;
                    self.book.require_room()?;
                    let requester = infrastructure::PinnedProcess::live(&spec.origin.supervisor)
                        .map_err(|e| e.to_string())?;
                    let id = spec.request_id.clone();
                    self.book.insert(
                        *spec,
                        uuid::Uuid::new_v4().to_string(),
                        Capability {
                            scope: None,
                            scope_flight: Some(Flight::new(reg.clone())),
                            requester,
                        },
                    )?;
                    // Reserve BEFORE external desktop handshake. Failed binding
                    // and lost ACK leave this exact request/deadline recorded.
                    let result = origin.bind_desktop().await;
                    let entry = self.book.entries.get_mut(&id).unwrap();
                    match result {
                        Ok(scope) => {
                            entry.view.desktop = Some(scope.desktop().clone());
                            entry.capability.scope = Some(scope);
                            entry.view.state = DesktopExitReservationState::Bound;
                        }
                        Err(error) => {
                            entry.view.state = DesktopExitReservationState::Failed;
                            entry.view.error = Some(error);
                            drop(entry.capability.scope_flight.take());
                        }
                    }
                    Ok(entry.view.clone())
                }
                DesktopExitBrokerCommand::Observe { spec } => {
                    self.observe_original(peer, &spec)?.ok_or_else(|| {
                        "Original desktop reservation absent; observation never creates one".into()
                    })
                }
                DesktopExitBrokerCommand::Inspect {
                    request_id,
                    correlation,
                    session_id,
                } => {
                    let entry = self
                        .book
                        .entries
                        .get_mut(&request_id)
                        .ok_or("Original desktop reservation not found")?;
                    if entry.view.correlation != correlation
                        || entry.view.desktop.as_ref().map(|s| s.session_id.as_str())
                            != Some(session_id.as_str())
                    {
                        return Err(
                            "Desktop callback belongs to another original reservation/session"
                                .into(),
                        );
                    }
                    let scope = entry
                        .capability
                        .scope
                        .as_ref()
                        .ok_or("No original bound desktop capability")?;
                    // OS-derived peer, plus the original held desktop process;
                    // a PID/session/nonce from JSON is never a substitute.
                    if peer.process_id() != scope.desktop().process.process_id {
                        return Err("Desktop callback OS peer differs from original desktop".into());
                    }
                    if let Err(error) = scope.require_current() {
                        entry.view.state = DesktopExitReservationState::Failed;
                        entry.view.error = Some(error);
                    }
                    Ok(entry.view.clone())
                }
                DesktopExitBrokerCommand::Retire {
                    request_id,
                    correlation,
                } => {
                    let entry = self
                        .book
                        .entries
                        .get(&request_id)
                        .ok_or("Original desktop reservation not found")?;
                    if entry.view.correlation != correlation {
                        return Err("Retirement correlation differs".into());
                    }
                    entry.capability.require_requester(peer)?;
                    self.book.retire(&request_id, Capability::retire)
                }
            }
        }
    }

    #[cfg(test)]
    mod tests;

    #[derive(serde::Serialize)]
    #[serde(untagged)]
    enum Reply {
        Observation(DesktopExitBrokerReply),
        Control(DesktopControlInspectionReply),
    }
    pub(in crate::update_control) struct Server {
        task: tokio::task::JoinHandle<()>,
    }
    impl Server {
        pub(in crate::update_control) fn start(
            worker: Arc<Worker>,
            reg: Arc<Registration>,
        ) -> Result<Self> {
            let normal = winbridge_transport::endpoint(
                &worker.config.state_directory,
                &worker.config.instance_id,
            )
            .map_err(|e| e.to_string())?;
            let address = wire::endpoint(&normal).map_err(|e| e.to_string())?;
            let mut listener = ipc::Listener::bind(&address).map_err(|e| e.to_string())?;
            let task = tokio::spawn(async move {
                let mut state = State::new();
                loop {
                    let (mut stream, _) = match listener.accept().await {
                        Ok(peer) => peer,
                        Err(e) if e.kind() == std::io::ErrorKind::ConnectionAborted => continue,
                        Err(error) => {
                            eprintln!("Desktop broker listener stopped: {error}");
                            break;
                        }
                    };
                    let peer = match stream.local_peer() {
                        Ok(peer) => peer,
                        Err(_) => continue,
                    };
                    let bytes = match ipc::read_bytes(&mut stream).await {
                        Ok(bytes) => bytes,
                        Err(_) => continue,
                    };
                    let request = match parse_desktop_broker_frame(&bytes) {
                        Ok(request) => request,
                        Err(_) => continue,
                    };
                    let callback = Callback {
                        worker: worker.clone(),
                        _flight: Flight::new(reg.clone()),
                    };
                    let registration = reg.clone();
                    let runtime = tokio::runtime::Handle::current();
                    // Preserve state/stream on the blocking callback's result.
                    // If the async observer is cancelled, dropping that result
                    // retires its original capabilities before flight reaches0.
                    let result = tokio::task::spawn_blocking(move || {
                        let reply = match request {
                            DesktopBrokerFrame::Observation(request) => {
                                let result = callback_ready(&registration).and_then(|()| {
                                    if !request.valid() {
                                        return Err(
                                            "Invalid desktop broker contract/request".into()
                                        );
                                    }
                                    runtime.block_on(state.command(
                                        &callback.worker,
                                        &registration,
                                        &stream,
                                        &peer,
                                        request.command,
                                    ))
                                });
                                let outcome = match result {
                                    Ok(reservation) => DesktopExitBrokerOutcome::Observation {
                                        reservation: Box::new(reservation),
                                    },
                                    Err(message) => DesktopExitBrokerOutcome::Error { message },
                                };
                                Reply::Observation(DesktopExitBrokerReply {
                                    contract_version: 1,
                                    worker: registration.binding.clone(),
                                    outcome,
                                })
                            }
                            DesktopBrokerFrame::Control(request) => {
                                let result = callback_ready(&registration)
                                    .and_then(|()| state.inspect_control(&peer, &request));
                                let outcome = match result {
                                    Ok(authorization) => {
                                        DesktopControlInspectionOutcome::Authorized {
                                            authorization: Box::new(authorization),
                                        }
                                    }
                                    Err(message) => {
                                        DesktopControlInspectionOutcome::Error { message }
                                    }
                                };
                                Reply::Control(DesktopControlInspectionReply {
                                    contract_version: 2,
                                    worker: registration.binding.clone(),
                                    outcome,
                                })
                            }
                        };
                        drop(callback);
                        (state, stream, reply)
                    })
                    .await;
                    let (next, mut connection, reply) = match result {
                        Ok(result) => result,
                        Err(error) => {
                            eprintln!("Desktop broker outcome unconfirmed; original channel disabled: {error}");
                            break;
                        }
                    };
                    state = next;
                    // Failed delivery keeps the SAME original attempt in book.
                    let _ = ipc::write(&mut connection, &reply).await;
                }
            });
            Ok(Self { task })
        }
        pub(in crate::update_control) fn abort(&self) {
            self.task.abort();
        }
        pub(in crate::update_control) async fn close(mut self) {
            self.task.abort();
            let _ = (&mut self.task).await;
        }
    }
    impl Drop for Server {
        fn drop(&mut self) {
            self.task.abort();
        }
    }
}
#[cfg(windows)]
pub(super) use native::Server;

#[cfg(test)]
mod tests {
    use super::*;
    fn spec() -> DesktopExitReserveSpec {
        let id = "ab234567-89ab-4cde-8f01-23456789abcd";
        let process = infrastructure::stamp(std::process::id()).unwrap();
        DesktopExitReserveSpec {
            request_id: id.into(),
            deadline_at_ms: 1000,
            origin: WorkerUpdateControlRequest {
                control_version: 1,
                binding: SupervisorWorkerBinding {
                    context: winbridge_protocol::RequestContext {
                        instance_id: "book-fixture".into(),
                        journal_incarnation: id.into(),
                    },
                    generation: id.into(),
                    build: crate::build_identity(),
                    process: process.clone(),
                    config_sha256: "a".repeat(64),
                    endpoint: "fixture".into(),
                },
                update_id: id.into(),
                launch_id: id.into(),
                supervisor: process,
                updater_owner_id: id.into(),
                updater_epoch: 1,
                command: WorkerUpdateControlCommand::Observe,
            },
        }
    }
    #[test]
    fn lost_reply_reuses_exact_reservation_without_renewal_or_new_capability() {
        let mut book = Book::new();
        let original = spec();
        book.insert(original.clone(), "correlation".into(), ())
            .unwrap();
        assert_eq!(
            book.existing(&original).unwrap().unwrap().view.state,
            DesktopExitReservationState::Binding
        );
        assert!(book.insert(original.clone(), "another".into(), ()).is_err());
        let mut changed = original.clone();
        changed.deadline_at_ms += 1;
        assert!(book.existing(&changed).is_err());
        changed = original.clone();
        changed.origin.updater_epoch += 1;
        assert!(book.existing(&changed).is_err());
        assert_eq!(book.entries.len(), 1);
    }
    #[test]
    fn failed_binding_occupies_slot_until_explicit_retirement_and_same_id_stays_retired() {
        let mut book = Book::new();
        let original = spec();
        book.insert(original.clone(), "correlation".into(), Some(7))
            .unwrap();
        book.entries
            .get_mut(&original.request_id)
            .unwrap()
            .view
            .state = DesktopExitReservationState::Failed;
        assert!(book.require_room().is_err());
        assert!(book
            .retire(
                &original.request_id,
                |_| Err("cleanup not confirmed".into())
            )
            .is_err());
        assert!(book.require_room().is_err());
        let retired = book
            .retire(&original.request_id, |cap| {
                assert_eq!(cap.take(), Some(7));
                Ok(())
            })
            .unwrap();
        assert_eq!(retired.state, DesktopExitReservationState::Retired);
        assert!(book.require_room().is_ok());
        assert_eq!(
            book.retire(&original.request_id, |_| panic!(
                "Retirement replayed cleanup"
            ))
            .unwrap(),
            retired
        );
        assert_eq!(
            book.existing(&original).unwrap().unwrap().view.state,
            DesktopExitReservationState::Retired
        );
        assert!(book.insert(original, "new".into(), Some(8)).is_err());
    }
    #[test]
    fn original_book_has_bounded_observations_and_never_evicts_old_attempts() {
        let mut book = Book::new();
        for _ in 0..MAX_ATTEMPTS {
            let mut request = spec();
            request.request_id = uuid::Uuid::new_v4().to_string();
            let id = request.request_id.clone();
            book.insert(request, "correlation".into(), ()).unwrap();
            book.retire(&id, |_| Ok(())).unwrap();
        }
        assert!(book.require_room().is_err());
        assert_eq!(book.entries.len(), MAX_ATTEMPTS);
    }
}
