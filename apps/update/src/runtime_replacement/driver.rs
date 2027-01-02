//! One blocking owner. Regular failure returns retained kernel custody to actor.
use super::*;
use crate::{
    journal::{UpdateAuthority, UpdateJournal},
    shutdown::Custody,
};
use winbridge_protocol::update::SupervisorRecord;
pub(crate) struct ReplacementOutcome {
    #[cfg(windows)]
    pub guard: Option<Box<RuntimeReplacementGuard>>,
    #[cfg(windows)]
    pub desktop: Option<Box<crate::desktop_disposition::DesktopDisposition>>,
    pub error: Option<String>,
}
#[cfg(windows)]
fn uncertainty(
    j: &mut UpdateJournal,
    a: &UpdateAuthority,
    s: &SupervisorRecord,
    permit: &RuntimeReplacementPermit,
    reason: &str,
) {
    let dir = PathBuf::from(&permit.intent.preparation.plan.runtime_directory).join("update-state");
    if let Ok(Some(saved)) = UpdateJournal::inspect_runtime_replacement(&dir, &s.spec.update_id) {
        if !matches!(
            saved.state,
            RuntimeReplacementState::FilesMoved { .. }
                | RuntimeReplacementState::Indeterminate { .. }
        ) {
            let text: String = reason
                .chars()
                .filter(|c| !c.is_control())
                .take(900)
                .collect();
            let _ = j.mark_runtime_replacement_indeterminate(
                a,
                s,
                &saved,
                permit,
                if text.is_empty() {
                    "Replacement failed; inspect original attempt".into()
                } else {
                    text
                },
            );
        }
    }
}
pub(crate) fn execute(
    j: &mut UpdateJournal,
    a: &UpdateAuthority,
    s: &SupervisorRecord,
    permit: RuntimeReplacementPermit,
    custody: &Custody,
    signal: CustodySignal,
) -> ReplacementOutcome {
    #[cfg(not(windows))]
    {
        let _ = (j, a, s, permit, custody, signal);
        ReplacementOutcome {
            error: Some("Runtime replacement requires native Windows".into()),
        }
    }
    #[cfg(windows)]
    {
        execute_native(j, a, s, permit, custody, signal, None)
    }
}
#[cfg(windows)]
pub(crate) fn execute_with_desktop(
    j: &mut UpdateJournal,
    a: &UpdateAuthority,
    s: &SupervisorRecord,
    permit: RuntimeReplacementPermit,
    custody: &Custody,
    signal: CustodySignal,
    desktop: Box<crate::desktop_disposition::DesktopDisposition>,
) -> ReplacementOutcome {
    execute_native(j, a, s, permit, custody, signal, Some(desktop))
}
#[cfg(windows)]
fn execute_native(
    j: &mut UpdateJournal,
    a: &UpdateAuthority,
    s: &SupervisorRecord,
    permit: RuntimeReplacementPermit,
    custody: &Custody,
    signal: CustodySignal,
    desktop: Option<Box<crate::desktop_disposition::DesktopDisposition>>,
) -> ReplacementOutcome {
    let started = std::time::Instant::now();
    let original = match custody.take_for_replacement(j, a, s, &permit) {
        Ok(original) => original,
        Err(reason) => {
            uncertainty(j, a, s, &permit, &reason);
            return ReplacementOutcome {
                guard: None,
                desktop,
                error: Some(reason),
            };
        }
    };
    let acquired = match desktop {
        Some(desktop) => RuntimeReplacementGuard::acquire_inner_owner(
            original,
            Some(*desktop),
            permit,
            j,
            a,
            s,
            signal,
        ),
        None => RuntimeReplacementGuard::acquire(original, permit, j, a, s, signal),
    };
    let mut guard = match acquired {
        Ok(guard) => Box::new(guard),
        Err(failure) => {
            failure.custody.report_timing(started.elapsed(), false);
            uncertainty(j, a, s, failure.custody.permit(), &failure.reason);
            return ReplacementOutcome {
                guard: Some(failure.custody),
                desktop: None,
                error: Some(failure.reason),
            };
        }
    };
    let result =
        RuntimeReplacementRecord::planned(guard.permit().intent().clone()).and_then(|record| {
            drive(
                record,
                &mut NativeSteps {
                    j,
                    a,
                    s,
                    guard: &mut guard,
                },
            )
        });
    guard.report_timing(started.elapsed(), result.is_ok());
    if let Err(reason) = &result {
        guard.stop(reason.clone());
        uncertainty(j, a, s, guard.permit(), reason);
    }
    ReplacementOutcome {
        guard: Some(guard),
        desktop: None,
        error: result.err(),
    }
}

// Only execute_native constructs this adapter after acquiring original custody.
#[cfg(windows)]
struct NativeSteps<'a> {
    j: &'a mut UpdateJournal,
    a: &'a UpdateAuthority,
    s: &'a SupervisorRecord,
    guard: &'a mut RuntimeReplacementGuard,
}

#[cfg(windows)]
impl ReplacementSteps for NativeSteps<'_> {
    fn create_directory(
        &mut self,
        r: &RuntimeReplacementRecord,
    ) -> Result<RuntimeReplacementRecord> {
        self.guard
            .create_retained_directory(self.j, self.a, self.s, r)
    }

    fn move_file(&mut self, r: &RuntimeReplacementRecord) -> Result<RuntimeReplacementRecord> {
        self.guard.execute_next_move(self.j, self.a, self.s, r)
    }

    fn persist(
        &mut self,
        r: &RuntimeReplacementRecord,
        next: RuntimeReplacementRecord,
    ) -> Result<RuntimeReplacementRecord> {
        self.guard
            .measure_journal_write(|guard| {
                self.j
                    .update_runtime_replacement(self.a, self.s, r, next, guard)
            })
            .map_err(|e| e.to_string())
    }

    fn finish(&mut self, r: &RuntimeReplacementRecord) -> Result<()> {
        self.guard
            .measure_journal_write(|guard| {
                self.j.finish_runtime_replacement(self.a, self.s, r, guard)
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(any(windows, test))]
pub(crate) trait ReplacementSteps {
    fn create_directory(
        &mut self,
        r: &RuntimeReplacementRecord,
    ) -> Result<RuntimeReplacementRecord>;
    fn move_file(&mut self, r: &RuntimeReplacementRecord) -> Result<RuntimeReplacementRecord>;
    fn persist(
        &mut self,
        r: &RuntimeReplacementRecord,
        next: RuntimeReplacementRecord,
    ) -> Result<RuntimeReplacementRecord>;
    fn finish(&mut self, r: &RuntimeReplacementRecord) -> Result<()>;
}

#[cfg(any(windows, test))]
pub(crate) fn drive(
    mut r: RuntimeReplacementRecord,
    steps: &mut impl ReplacementSteps,
) -> Result<()> {
    loop {
        let next = match &r.state {
            RuntimeReplacementState::Planned {} => r.issue_directory()?,
            RuntimeReplacementState::DirectoryIssued {} => steps.create_directory(&r)?,
            RuntimeReplacementState::Replacing { .. } => {
                let i = r
                    .batch
                    .next_file()?
                    .ok_or("Replacement missing terminal phase")?;
                match &r.batch.files[i].state {
                    FileExchangeState::Prepared {} => {
                        r.advance_file(i, r.batch.files[i].issue_retire()?)?
                    }
                    FileExchangeState::Retired { .. } => {
                        r.advance_file(i, r.batch.files[i].issue_place()?)?
                    }
                    FileExchangeState::RetireIssued {} | FileExchangeState::PlaceIssued { .. } => {
                        steps.move_file(&r)?
                    }
                    _ => return Err("Unknown replacement prefix; no replay".into()),
                }
            }
            RuntimeReplacementState::FilesMoved { .. } => {
                return steps.finish(&r);
            }
            RuntimeReplacementState::Indeterminate { .. } => {
                return Err("Replacement indeterminate; observe only".into())
            }
        };
        r = steps.persist(&r, next)?;
    }
}
