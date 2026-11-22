//! Bounded scheduler and resident-service timings.
use std::{
    io::Write,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(crate) enum Phase {
    Maintenance,
    Recovery,
    Admission,
    Workflows,
    QueueRead,
    Dispatch,
}
const NAMES: [&str; 6] = [
    "maintenance",
    "recovery",
    "admission_wait",
    "workflows",
    "queue_read",
    "dispatch",
];

fn verbose() -> bool {
    std::env::var("WINBRIDGE_SCHEDULER_DIAGNOSTICS").as_deref() == Ok("1")
}

pub(crate) struct Diagnostics {
    since: Instant,
    ticks: u64,
    total: Duration,
    max: Duration,
    phases: [Duration; 6],
    pending_max: [usize; 3],
    verbose: bool,
}
impl Diagnostics {
    pub(crate) fn new() -> Self {
        Self {
            since: Instant::now(),
            ticks: 0,
            total: Duration::ZERO,
            max: Duration::ZERO,
            phases: [Duration::ZERO; 6],
            pending_max: [0; 3],
            verbose: verbose(),
        }
    }
    fn observe(&mut self, total: Duration, phases: &[Duration; 6], pending: &[usize; 3]) {
        self.ticks += 1;
        self.total += total;
        self.max = self.max.max(total);
        for (sum, value) in self.phases.iter_mut().zip(phases) {
            *sum += *value;
        }
        for (max, value) in self.pending_max.iter_mut().zip(pending) {
            *max = (*max).max(*value);
        }
        let window = self.since.elapsed();
        if window < Duration::from_secs(30) {
            return;
        }
        // Wall occupancy, not CPU usage: contention and slow storage are included.
        let occupancy = self.total.as_secs_f64() / window.as_secs_f64();
        if self.verbose || occupancy >= 0.05 || self.max >= Duration::from_millis(100) {
            let phases = NAMES
                .iter()
                .zip(self.phases)
                .map(|(name, time)| format!("{name}Ms={:.1}", time.as_secs_f64() * 1000.0))
                .collect::<Vec<_>>()
                .join(" ");
            eprintln!("WinBridge scheduler: windowMs={:.0} ticks={} wallMs={:.1} maxTickMs={:.1} wallPercent={:.2} {} pendingMax(tasks/imports/workflows)={}/{}/{} (wall time includes lock waits; not process CPU)",
                window.as_secs_f64()*1000.0, self.ticks, self.total.as_secs_f64()*1000.0,
                self.max.as_secs_f64()*1000.0, occupancy*100.0, phases,
                self.pending_max[0], self.pending_max[1], self.pending_max[2]);
        }
        self.since = Instant::now();
        self.ticks = 0;
        self.total = Duration::ZERO;
        self.max = Duration::ZERO;
        self.phases = [Duration::ZERO; 6];
        self.pending_max = [0; 3];
    }
}

pub(crate) struct Tick<'a> {
    diagnostics: &'a Mutex<Diagnostics>,
    start: Instant,
    changed: Instant,
    phase: Phase,
    phases: [Duration; 6],
    pending: [usize; 3],
}
impl<'a> Tick<'a> {
    pub(crate) fn new(diagnostics: &'a Mutex<Diagnostics>) -> Self {
        let now = Instant::now();
        Self {
            diagnostics,
            start: now,
            changed: now,
            phase: Phase::Maintenance,
            phases: [Duration::ZERO; 6],
            pending: [0; 3],
        }
    }
    pub(crate) fn phase(&mut self, phase: Phase) {
        let now = Instant::now();
        self.phases[self.phase as usize] += now.duration_since(self.changed);
        self.changed = now;
        self.phase = phase;
    }
    pub(crate) fn pending(&mut self, tasks: usize, imports: usize, workflows: usize) {
        self.pending = [tasks, imports, workflows];
    }
}
impl Drop for Tick<'_> {
    fn drop(&mut self) {
        let now = Instant::now();
        self.phases[self.phase as usize] += now.duration_since(self.changed);
        if let Ok(mut diagnostics) = self.diagnostics.lock() {
            diagnostics.observe(now.duration_since(self.start), &self.phases, &self.pending);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ActiveCheck {
    Scheduler,
    Watchdog,
    StatePins,
}

#[derive(Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckTotals {
    calls: u64,
    wall_us: u128,
    cpu_samples: u64,
    kernel_us: u128,
    user_us: u128,
}

struct ActiveWindow {
    since: Instant,
    checks: [CheckTotals; 3],
}

/// Optional timing for the resident service, with no log writes or new
/// lock acquisitions on the disabled path.
pub(crate) struct ActiveDiagnostics(Option<Mutex<ActiveWindow>>);
impl ActiveDiagnostics {
    pub(crate) fn new(resident_service: bool) -> Self {
        Self::with_sampling(resident_service && verbose())
    }

    fn with_sampling(enabled: bool) -> Self {
        Self(enabled.then(|| {
            Mutex::new(ActiveWindow {
                since: Instant::now(),
                checks: Default::default(),
            })
        }))
    }

    pub(crate) fn measure<T>(&self, check: ActiveCheck, operation: impl FnOnce() -> T) -> T {
        let Some(window) = &self.0 else {
            return operation();
        };
        let started = Instant::now();
        let before = thread_cpu_time();
        let result = operation();
        let cpu = before.and_then(|(kernel, user)| {
            let (now_kernel, now_user) = thread_cpu_time()?;
            Some((now_kernel.checked_sub(kernel)?, now_user.checked_sub(user)?))
        });
        let wall = started.elapsed();
        let report = window.lock().ok().and_then(|mut window| {
            let totals = &mut window.checks[check as usize];
            totals.calls += 1;
            totals.wall_us += wall.as_micros();
            if let Some((kernel, user)) = cpu {
                totals.cpu_samples += 1;
                totals.kernel_us += kernel.as_micros();
                totals.user_us += user.as_micros();
            }
            let elapsed = window.since.elapsed();
            // Store callers may hold other worker locks. Let the enclosing
            // scheduler or watchdog step publish after it releases those.
            if elapsed < Duration::from_secs(30) || matches!(check, ActiveCheck::StatePins) {
                return None;
            }
            window.since = Instant::now();
            Some((elapsed, std::mem::take(&mut window.checks)))
        });
        if let Some((elapsed, checks)) = report {
            let _ = writeln!(
                std::io::stderr(),
                "WinBridge resident worker timing {}",
                serde_json::json!({
                    "processId": std::process::id(),
                    "observedAtMs": crate::store::now_ms(),
                    "windowMs": elapsed.as_millis(),
                    "scheduler": checks[ActiveCheck::Scheduler as usize],
                    "watchdog": checks[ActiveCheck::Watchdog as usize],
                    "statePins": checks[ActiveCheck::StatePins as usize],
                })
            );
        }
        result
    }
}

#[cfg(all(test, windows))]
impl ActiveDiagnostics {
    pub(crate) fn for_test() -> Self {
        Self::with_sampling(true)
    }

    pub(crate) fn counts(&self, check: ActiveCheck) -> (u64, u64) {
        let window = self.0.as_ref().unwrap().lock().unwrap();
        let totals = &window.checks[check as usize];
        (totals.calls, totals.cpu_samples)
    }
}

fn thread_cpu_time() -> Option<(Duration, Duration)> {
    #[cfg(windows)]
    {
        winbridge_platform::infrastructure::current_thread_cpu_time().ok()
    }
    #[cfg(not(windows))]
    {
        None
    }
}
