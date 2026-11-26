#[cfg(any(windows, test))]
#[path = "test_launcher/package.rs"]
mod package;

// Same-user, local-only control of test installations and reviewed service packages.
#[cfg(any(windows, test))]
use serde::{Deserialize, Serialize};

#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Indeterminate,
    Started,
    Stopped,
    Recovered,
}

#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Run {
    id: u64,
    phase: Phase,
    pid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recovered_update_id: Option<uuid::Uuid>,
}

#[cfg(any(windows, test))]
fn new_start(previous: Option<Run>, id: u64) -> Result<Option<Run>, &'static str> {
    if id == 0 {
        return Err("Run number must be positive");
    }
    if let Some(run) = previous {
        if id < run.id {
            return Err("Run number is stale");
        }
        if id == run.id {
            return Ok(None);
        }
        if !matches!(run.phase, Phase::Stopped | Phase::Recovered) {
            return Err("Previous test run still owns the slot");
        }
    }
    Ok(Some(Run {
        id,
        phase: Phase::Indeterminate,
        pid: None,
        recovered_update_id: None,
    }))
}

#[cfg(any(windows, test))]
fn successor_phase_allowed(
    recovery: bool,
    root: winbridge_protocol::update::UpdatePhase,
    owner: winbridge_protocol::update::SupervisorPhase,
    active: Option<&str>,
    update: &str,
) -> bool {
    use winbridge_protocol::update::{SupervisorPhase as S, UpdatePhase as U};
    if recovery {
        matches!(root, U::VerifyingLocal | U::AwaitingController)
            && owner == S::Active
            && active == Some(update)
    } else {
        root == U::Committed && owner == S::Keeper && active.is_none()
    }
}

#[cfg(any(windows, test))]
fn recovery_phase_advertised(
    phases: &[winbridge_protocol::update::UpdatePhase],
    phase: winbridge_protocol::update::UpdatePhase,
) -> bool {
    // Legacy v2 launchers advertised no phase list and only supported this stage.
    if phases.is_empty() {
        phase == winbridge_protocol::update::UpdatePhase::AwaitingController
    } else {
        phases.contains(&phase)
    }
}

#[cfg(any(windows, test))]
fn missing_process_recovery_allowed(
    recovery: bool,
    job_empty: bool,
    process_missing: bool,
) -> bool {
    recovery && job_empty && process_missing
}

// A repeated observation of the newest link uses its original predecessor.
// Older links cannot grant authority over a newer generation. This list is
// backed by native process handles in the Windows launcher, never a receipt.
#[cfg(any(windows, test))]
fn successor_predecessor(
    tracked: &[uuid::Uuid],
    update: uuid::Uuid,
) -> Result<Option<usize>, &'static str> {
    match tracked.iter().position(|id| *id == update) {
        Some(index) if index + 1 == tracked.len() => Ok(index.checked_sub(1)),
        Some(_) => Err("Requested successor is older than the retained chain"),
        None if tracked.len() >= 64 => Err("Test successor chain reached its handle limit"),
        None => Ok(tracked.len().checked_sub(1)),
    }
}

#[cfg(windows)]
#[path = "test_launcher/windows.rs"]
mod windows;

fn main() {
    if std::env::args_os().skip(1).eq(["--version"]) {
        let identity = winbridge_build_identity::build_identity();
        println!(
            "WinBridge test launcher {} (source {}; build {})",
            env!("CARGO_PKG_VERSION"),
            identity.source_commit.as_deref().unwrap_or("unknown"),
            identity.build_id
        );
        return;
    }
    #[cfg(windows)]
    let result = std::thread::Builder::new()
        .name("winbridge-test-launcher".into())
        // Match the worker command stack when reading a committed Standard graph.
        .stack_size(8 * 1024 * 1024)
        .spawn(windows::main)
        .map_err(|error| error.to_string())
        .and_then(|thread| {
            thread
                .join()
                .map_err(|_| "Launcher stopped unexpectedly; inspect the saved run".to_owned())?
        });
    #[cfg(not(windows))]
    let result: Result<(), String> = Err("The test launcher requires Windows".into());
    if let Err(error) = result {
        eprintln!("WinBridge test launcher: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successor_chain_supports_many_updates_without_reordering_or_cold_adoption() {
        let ids: Vec<_> = (0..5).map(|_| uuid::Uuid::new_v4()).collect();
        assert_eq!(successor_predecessor(&[], ids[0]), Ok(None));
        assert_eq!(successor_predecessor(&ids[..1], ids[0]), Ok(None));
        for end in 1..ids.len() {
            assert_eq!(
                successor_predecessor(&ids[..end], ids[end]),
                Ok(Some(end - 1))
            );
            assert_eq!(
                successor_predecessor(&ids[..=end], ids[end]),
                Ok(Some(end - 1))
            );
            assert!(successor_predecessor(&ids[..=end], ids[0]).is_err());
        }
        let full: Vec<_> = (0..64).map(|_| uuid::Uuid::new_v4()).collect();
        assert!(successor_predecessor(&full, uuid::Uuid::new_v4()).is_err());
        assert_eq!(successor_predecessor(&full, full[63]), Ok(Some(62)));
    }

    #[test]
    fn only_a_new_run_after_confirmed_stop_reserves_the_slot() {
        assert!(new_start(None, 0).is_err());
        let reserved = new_start(None, 4).unwrap().unwrap();
        for phase in [
            Phase::Indeterminate,
            Phase::Started,
            Phase::Stopped,
            Phase::Recovered,
        ] {
            let old = Some(Run { phase, ..reserved });
            assert!(new_start(old, 3).is_err());
            assert!(new_start(old, 4).unwrap().is_none());
            assert_eq!(
                new_start(old, 5).is_ok(),
                matches!(phase, Phase::Stopped | Phase::Recovered)
            );
        }
    }

    #[test]
    fn persisted_pid_does_not_turn_an_unconfirmed_start_into_permission_to_relaunch() {
        let run = Run {
            id: 7,
            phase: Phase::Indeterminate,
            pid: Some(1234),
            recovered_update_id: None,
        };
        let restored: Run = serde_json::from_slice(&serde_json::to_vec(&run).unwrap()).unwrap();
        assert_eq!(restored.pid, Some(1234));
        assert_eq!(restored.phase, Phase::Indeterminate);
        assert!(new_start(Some(restored), 7).unwrap().is_none());
        assert!(new_start(Some(restored), 8).is_err());
    }

    #[test]
    fn receipt_preserves_unconfirmed_update_and_reads_legacy_runs() {
        let legacy: Run = serde_json::from_str(r#"{"id":8,"phase":"started","pid":1234}"#).unwrap();
        assert!(legacy.recovered_update_id.is_none());
        let recovered = Run {
            phase: Phase::Recovered,
            recovered_update_id: Some(uuid::Uuid::new_v4()),
            ..legacy
        };
        let decoded: Run =
            serde_json::from_slice(&serde_json::to_vec(&recovered).unwrap()).unwrap();
        assert_eq!(decoded.phase, Phase::Recovered);
        assert_eq!(decoded.recovered_update_id, recovered.recovered_update_id);
        assert_eq!(decoded.pid, legacy.pid);
        assert!(new_start(Some(decoded), 9).unwrap().is_some());
    }

    #[test]
    fn only_recovery_can_close_an_empty_job_after_a_confirmed_missing_successor() {
        for recovery in [false, true] {
            for empty in [false, true] {
                for missing in [false, true] {
                    assert_eq!(
                        missing_process_recovery_allowed(recovery, empty, missing),
                        recovery && empty && missing
                    );
                }
            }
        }
    }

    #[test]
    fn old_launcher_needs_upgrade_before_early_recovery_is_sent() {
        use winbridge_protocol::update::UpdatePhase as U;
        assert!(recovery_phase_advertised(&[], U::AwaitingController));
        assert!(!recovery_phase_advertised(&[], U::VerifyingLocal));
        let phases = [U::VerifyingLocal, U::AwaitingController];
        assert!(recovery_phase_advertised(&phases, U::VerifyingLocal));
        assert!(recovery_phase_advertised(&phases, U::AwaitingController));
        assert!(!recovery_phase_advertised(&phases, U::Replacing));
        assert!(!recovery_phase_advertised(&phases, U::Committed));
    }

    #[test]
    fn recovery_is_not_a_committed_stop_or_permission_to_interrupt_replacement() {
        use winbridge_protocol::update::{SupervisorPhase as S, UpdatePhase as U};
        for phase in [
            U::Requested,
            U::Replacing,
            U::VerifyingLocal,
            U::AwaitingController,
            U::Committed,
            U::ManualIntervention,
        ] {
            for owner in [S::Active, S::Keeper, S::Stopped] {
                for active in [None, Some("original"), Some("foreign")] {
                    assert_eq!(
                        successor_phase_allowed(true, phase, owner, active, "original"),
                        matches!(phase, U::VerifyingLocal | U::AwaitingController)
                            && owner == S::Active
                            && active == Some("original")
                    );
                    assert_eq!(
                        successor_phase_allowed(false, phase, owner, active, "original"),
                        phase == U::Committed && owner == S::Keeper && active.is_none()
                    );
                }
            }
        }
    }
}
