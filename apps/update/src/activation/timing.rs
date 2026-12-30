//! Bounded activation diagnostics; never part of a grant or wire view.
use std::{io::Write, time::Instant};

pub struct ActivationTiming {
    operation: &'static str,
    started: Instant,
    previous: Instant,
    deadline: Option<Instant>,
    phase: &'static str,
    hashes: [u64; 3],
}
impl ActivationTiming {
    pub fn new(operation: &'static str, deadline: Option<Instant>) -> Self {
        Self {
            operation,
            started: Instant::now(),
            previous: Instant::now(),
            deadline,
            phase: "begin",
            hashes: crate::artifact::hash_counters(),
        }
    }
    /// Observe a copy for diagnostics only; never replace the preparation window.
    pub fn observe_deadline(&mut self, deadline: Instant) {
        self.deadline = Some(deadline);
    }
    pub fn mark(
        &mut self,
        phase: &'static str,
        file_index: Option<usize>,
        checkpoint: Option<usize>,
    ) {
        let now = Instant::now();
        let hashes = crate::artifact::hash_counters();
        let _ = writeln!(
            std::io::stderr().lock(),
            "WinBridge activation timing {}",
            serde_json::json!({
                "schemaVersion": 1, "event": "checkpoint", "operation": self.operation,
                "phase": phase, "previousPhase": self.phase,
                "elapsedMs": now.duration_since(self.started).as_millis(),
                "stepMs": now.duration_since(self.previous).as_millis(),
                "remainingMs": self.deadline.map(|d| d.saturating_duration_since(now).as_millis()),
                "processId": std::process::id(),
                "processArtifactHashCallsDelta": hashes[0].saturating_sub(self.hashes[0]),
                "processArtifactHashBytesDelta": hashes[1].saturating_sub(self.hashes[1]),
                "processArtifactHashMsDelta": hashes[2].saturating_sub(self.hashes[2]) / 1_000_000,
                "fileIndex": file_index, "checkpoint": checkpoint
            })
        );
        self.previous = now;
        self.phase = phase;
        self.hashes = hashes;
    }
}
impl Drop for ActivationTiming {
    fn drop(&mut self) {
        // This is a timing endpoint on success OR failure, never a success receipt.
        self.mark("trace_end", None, None);
    }
}

/// Durations within a single worker read. A missing scan means the exact
/// snapshot had already passed validation. Zero ms can still mean a full scan.
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContinuationTiming {
    pub(crate) open_ms: u64,
    pub(crate) controller_ms: u64,
    pub(crate) info_ms: u64,
    pub(crate) scan: Option<FinalizationScanTiming>,
    pub(crate) ledger_ms: u64,
    pub(crate) validate_ms: u64,
    pub(crate) commit_ms: u64,
    pub(crate) require_ms: u64,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinalizationScanTiming {
    pub(crate) elapsed_ms: u64,
    pub(crate) rows: u64,
    /// Sum over readers. Can exceed elapsed_ms when work overlaps.
    pub(crate) prefix_ms: u64,
    pub(crate) readers: u8,
}

/// Local diagnostics only, never an IPC response or evidence of authority.
/// The supervisor forwards only numeric fields for the observed worker and time.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LifetimeReceiverTiming {
    pub process_id: u32,
    pub observed_at_ms: u64,
    pub local_checks_ms: u64,
    pub continuation_ms: u64,
    pub final_checks_ms: u64,
    pub read: ContinuationTiming,
}

impl LifetimeReceiverTiming {
    const PREFIX: &'static str = "WinBridge lifetime receiver ";

    pub fn emit(&self) {
        if let Ok(row) = serde_json::to_string(self) {
            let _ = writeln!(std::io::stderr().lock(), "{}{}", Self::PREFIX, row);
        }
    }

    #[cfg(any(windows, test))]
    pub(crate) fn from_tail(tail: &str, pid: u32, observed_at_ms: u64) -> Option<Self> {
        tail.lines().rev().find_map(|line| {
            let row: Self = serde_json::from_str(line.strip_prefix(Self::PREFIX)?).ok()?;
            (row.process_id == pid && row.observed_at_ms == observed_at_ms).then_some(row)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::LifetimeReceiverTiming as Timing;

    #[test]
    fn lifetime_timing_is_bound_to_observation_and_never_forwards_arbitrary_stderr() {
        let row = Timing {
            process_id: 42,
            observed_at_ms: 100,
            local_checks_ms: 1,
            continuation_ms: 2,
            final_checks_ms: 3,
            read: super::ContinuationTiming {
                scan: Some(super::FinalizationScanTiming {
                    elapsed_ms: 25_000,
                    prefix_ms: 40_000,
                    readers: 4,
                    rows: 38,
                }),
                ..Default::default()
            },
        };
        let raw = serde_json::to_string(&row).unwrap();
        let line = format!("{}{}", Timing::PREFIX, raw);
        assert!(line.len() + 2 <= 512);
        let invalid = line.replace(r#""rows":38"#, r#""rows":38,"extra":true"#);
        assert!(Timing::from_tail(&invalid, 42, 100).is_none());
        assert_eq!(
            Timing::from_tail(&line, 42, 100)
                .unwrap()
                .read
                .scan
                .unwrap()
                .rows,
            38
        );
        assert!(Timing::from_tail(&line, 43, 100).is_none());
        assert!(Timing::from_tail(&line, 42, 101).is_none());
        assert!(Timing::from_tail(&raw, 42, 100).is_none());
        let extra = line.replace('{', r#"{"unexpected":"text","#);
        assert!(Timing::from_tail(&extra, 42, 100).is_none());
        let tail = format!("partial\n{line}\r\n{extra}\n{}{{", Timing::PREFIX);
        assert_eq!(
            Timing::from_tail(&tail, 42, 100).unwrap().continuation_ms,
            2
        );
    }
}
