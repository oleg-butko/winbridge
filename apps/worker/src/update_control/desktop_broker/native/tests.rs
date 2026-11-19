use super::*;
use crate::update_control::tests::Fixture;
use std::time::{Duration, Instant};

fn failed_reservation(spec: DesktopExitReserveSpec) -> State {
    let requester = infrastructure::PinnedProcess::live(&spec.origin.supervisor).unwrap();
    let id = spec.request_id.clone();
    let mut state = State::new();
    state
        .book
        .insert(
            spec,
            uuid::Uuid::new_v4().to_string(),
            Capability {
                scope: None,
                scope_flight: None,
                requester,
            },
        )
        .unwrap();
    let entry = state.book.entries.get_mut(&id).unwrap();
    entry.view.state = DesktopExitReservationState::Failed;
    entry.view.error = Some("Fixture did not bind a Desktop".into());
    state
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn retire_failed_binding_requires_original_process_exit_and_exact_completed_abort() {
    let mut fixture = Fixture::new(None).await;
    fixture.launch().await;
    let registration = fixture.worker.control_registration().unwrap();
    let supervisor = fixture.supervisor.as_mut().unwrap();
    let spec = DesktopExitReserveSpec {
        request_id: uuid::Uuid::new_v4().to_string(),
        deadline_at_ms: crate::store::now_ms() + 30_000,
        origin: WorkerUpdateControlRequest {
            control_version: 1,
            binding: registration.binding.clone(),
            update_id: supervisor.record.spec.update_id.clone(),
            launch_id: supervisor.record.spec.launch_id.clone(),
            supervisor: supervisor.record.process.clone().unwrap(),
            updater_owner_id: supervisor.record.owner_id.clone().unwrap(),
            updater_epoch: supervisor.record.owner_epoch.unwrap(),
            command: WorkerUpdateControlCommand::Observe,
        },
    };

    // Seed the broker immediately after failed GUI binding. The fixture starts
    // a real supervisor and records an abort through its normal IPC command.
    let mut original = failed_reservation(spec.clone());
    let mut absent = spec.clone();
    absent.origin.update_id = uuid::Uuid::new_v4().to_string();
    let mut absent = failed_reservation(absent);
    let mut foreign = spec.clone();
    foreign.origin.updater_owner_id = uuid::Uuid::new_v4().to_string();
    let mut foreign = failed_reservation(foreign);
    let mut wrong_launch = spec.clone();
    // The journal can look a supervisor up by update ID as well as launch ID.
    assert_ne!(wrong_launch.origin.launch_id, wrong_launch.origin.update_id);
    wrong_launch.origin.launch_id = wrong_launch.origin.update_id.clone();
    let mut wrong_launch = failed_reservation(wrong_launch);

    original.retire_completed_abort(&registration).unwrap();
    assert!(original.book.require_room().is_err());
    let abort = supervisor.abort_before_cutover().await.unwrap();
    assert!(abort.cleanup_verified);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !supervisor.original_process_exited().unwrap() {
        assert!(
            Instant::now() < deadline,
            "Original supervisor did not exit"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    for state in [&mut absent, &mut foreign] {
        state.retire_completed_abort(&registration).unwrap();
        assert!(state.book.require_room().is_err());
    }
    assert!(wrong_launch.retire_completed_abort(&registration).is_err());
    assert!(wrong_launch.book.require_room().is_err());

    let before = original.book.existing(&spec).unwrap().unwrap().view.clone();
    original.retire_completed_abort(&registration).unwrap();
    assert!(original.book.require_room().is_ok());
    let retired = original.book.existing(&spec).unwrap().unwrap().view.clone();
    assert_eq!(retired.state, DesktopExitReservationState::Retired);
    assert_eq!(retired.request, before.request);
    assert_eq!(retired.correlation, before.correlation);
    assert_eq!(retired.error, before.error);
    assert_eq!(
        UpdateJournal::inspect_abort(&registration.directory, &spec.origin.update_id).unwrap(),
        abort
    );
    fixture.stop().await;
}
