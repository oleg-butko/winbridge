use winbridge_protocol::update::{
    ManagedUpdatePhase, ManagedUpdateView, UpdateDesktopMode, UpdatePhase,
};

pub(super) fn enter_phase(view: &mut ManagedUpdateView, phase: ManagedUpdatePhase) {
    view.phase = phase;
    view.coordinator = None;
    view.error = None;
}

pub(super) fn record_failure(
    view: &mut ManagedUpdateView,
    mode: UpdateDesktopMode,
    reason: String,
) {
    let message = match (view.phase, mode) {
        (ManagedUpdatePhase::PreparingDesktop, UpdateDesktopMode::SaveAndExit) => {
            format!("Сохранение и выход Desktop. {reason}")
        }
        (ManagedUpdatePhase::PreparingDesktop, UpdateDesktopMode::Headless) => {
            format!("Проверка закрытого Desktop. {reason}")
        }
        _ => reason,
    };
    view.phase = ManagedUpdatePhase::Indeterminate;
    view.error = Some(message.chars().take(2000).collect());
}

pub(super) fn historical_error(
    phase: Option<UpdatePhase>,
    journal_reason: Option<String>,
    saved_error: Option<String>,
) -> Option<String> {
    if matches!(
        phase,
        Some(
            UpdatePhase::Committed
                | UpdatePhase::Deferred
                | UpdatePhase::FailedBeforeCutover
                | UpdatePhase::ManualIntervention
        )
    ) {
        journal_reason.or(saved_error)
    } else {
        saved_error.or(journal_reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winbridge_protocol::update::{CoordinatorPhase, CoordinatorStatus};

    #[test]
    fn desktop_handoff_drops_old_candidate_status_and_records_the_failed_step() {
        let mut view = ManagedUpdateView {
            key: "original-key".into(),
            phase: ManagedUpdatePhase::PreparingCandidate,
            update: None,
            coordinator: Some(CoordinatorStatus {
                phase: CoordinatorPhase::Prepared,
                stage: Some("checking-production-support".into()),
                error: None,
            }),
            elapsed_ms: 0,
            error: Some("Old progress error".into()),
        };
        enter_phase(&mut view, ManagedUpdatePhase::PreparingDesktop);
        assert_eq!(view.phase, ManagedUpdatePhase::PreparingDesktop);
        assert!(view.coordinator.is_none());
        assert!(view.error.is_none());

        record_failure(
            &mut view,
            UpdateDesktopMode::SaveAndExit,
            "Exit unconfirmed".into(),
        );
        assert_eq!(view.phase, ManagedUpdatePhase::Indeterminate);
        assert_eq!(
            view.error.as_deref(),
            Some("Сохранение и выход Desktop. Exit unconfirmed")
        );
        assert!(view.coordinator.is_none());

        enter_phase(&mut view, ManagedUpdatePhase::Aborted);
        assert!(view.error.is_none());
    }

    #[test]
    fn historical_desktop_failure_beats_progress_but_keeps_newer_terminal_outcomes() {
        let saved = Some("Exit unconfirmed".to_owned());
        let progress = Some("Candidate verified".to_owned());
        assert_eq!(
            historical_error(
                Some(UpdatePhase::CandidateVerified),
                progress.clone(),
                saved.clone()
            ),
            saved
        );
        assert_eq!(
            historical_error(Some(UpdatePhase::CandidateVerified), progress.clone(), None),
            progress
        );
        for terminal in [
            UpdatePhase::Deferred,
            UpdatePhase::FailedBeforeCutover,
            UpdatePhase::ManualIntervention,
        ] {
            let reason = Some("Final journal outcome".to_owned());
            assert_eq!(
                historical_error(Some(terminal), reason.clone(), saved.clone()),
                reason
            );
        }
        assert_eq!(historical_error(None, None, saved.clone()), saved);
    }
}
