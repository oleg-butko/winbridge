//! Durable GUI save/exit data. Neither these DTOs nor a saved receipt recreate
//! an original process, store freeze, file pin, or permission to close a window.
use serde::{Deserialize, Serialize};
use winbridge_core::update::{valid_hash, MAX_UPDATE_COUNTER};
use winbridge_protocol::update::*;
type Result<T> = std::result::Result<T, String>;

pub const CONTRACT: u16 = 1;
pub const MAX_EXIT_WINDOW_MS: u64 = DESKTOP_PREPARATION_WINDOW_MS;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExitWindow {
    Legacy,
    #[cfg(any(windows, test))]
    FiveMinutes,
    #[cfg(any(windows, test))]
    Extended,
}
impl ExitWindow {
    #[cfg(any(windows, test))]
    pub(crate) fn installed(
        worker: &crate::artifact::Pinned,
        desktop: &crate::artifact::Pinned,
    ) -> Result<Self> {
        if crate::worker_rehearsal::supports(worker, WORKER_SAVE_600_MARKER)?
            && crate::worker_rehearsal::supports(desktop, DESKTOP_SAVE_600_MARKER)?
        {
            return Ok(Self::Extended);
        }
        if crate::worker_rehearsal::supports(worker, WORKER_SAVE_300_MARKER)?
            && crate::worker_rehearsal::supports(desktop, DESKTOP_SAVE_300_MARKER)?
        {
            Ok(Self::FiveMinutes)
        } else {
            Ok(Self::Legacy)
        }
    }

    pub(crate) fn millis(self) -> u64 {
        match self {
            Self::Legacy => 120_000,
            #[cfg(any(windows, test))]
            Self::FiveMinutes => 300_000,
            #[cfg(any(windows, test))]
            Self::Extended => MAX_EXIT_WINDOW_MS,
        }
    }
}
fn id(value: &str) -> bool {
    uuid::Uuid::parse_str(value).is_ok_and(|id| id.to_string() == value)
}
fn text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}
fn time(value: u64) -> bool {
    value > 0 && value <= MAX_UPDATE_COUNTER
}
fn process(value: &SupervisorProcess) -> bool {
    value.process_id > 0
        && valid_hash(&value.host_id, &[64])
        && value
            .birth
            .parse::<u64>()
            .is_ok_and(|v| v > 0 && v.to_string() == value.birth)
}
pub(crate) fn digest(value: &impl Serialize) -> Result<String> {
    let mut bytes = b"winbridge.desktop-exit.v1\n".to_vec();
    bytes.extend(
        winbridge_protocol::canonical_evidence_json(
            &serde_json::to_value(value).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?,
    );
    Ok(crate::sha256(&bytes))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitBinding {
    pub update_id: String,
    pub launch_id: String,
    pub owner_id: String,
    pub owner_epoch: u64,
    /// Root stays at this verified revision until this separate outbox settles.
    pub root_revision: u64,
    pub request_sha256: String,
    pub runtime_baseline_sha256: String,
    pub updater_config_sha256: String,
    pub worker: SupervisorWorkerBinding,
    pub supervisor: SupervisorProcess,
    pub desktop: DesktopSessionBinding,
    pub admitted_at_ms: u64,
    pub deadline_at_ms: u64,
}
impl DesktopExitBinding {
    /// Data consistency only. The caller must separately retain and check the
    /// original ShutdownExitGuard; this comparison grants no physical custody.
    #[cfg(any(windows, test))]
    pub(crate) fn require_shutdown_scope(
        &self,
        shutdown: &crate::shutdown::ShutdownBinding,
    ) -> Result<()> {
        if self.update_id != shutdown.update_id
            || self.launch_id != shutdown.launch_id
            || self.owner_id != shutdown.owner_id
            || self.owner_epoch != shutdown.owner_epoch
            || self.worker != shutdown.worker
            || self.desktop.runtime_identity != shutdown.loaded_worker.runtime_identity
            || shutdown.parent_revision <= self.root_revision
            || shutdown.admitted_at_ms < self.admitted_at_ms
        {
            return Err("Desktop and shutdown belong to different original scopes".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitIntent {
    pub schema_version: u16,
    pub request_id: String,
    pub binding: DesktopExitBinding,
    pub reason: String,
    pub intent_sha256: String,
}
impl DesktopExitIntent {
    /// Pure construction. Physical discovery and original journal authority
    /// remain mandatory; this value itself is not a GUI command.
    pub fn new(request_id: String, binding: DesktopExitBinding, reason: String) -> Result<Self> {
        let intent_sha256 = digest(&(CONTRACT, &request_id, &binding, &reason))?;
        let value = Self {
            schema_version: CONTRACT,
            request_id,
            binding,
            reason,
            intent_sha256,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        let b = &self.binding;
        if self.schema_version != CONTRACT
            || !id(&self.request_id)
            || ![&b.update_id, &b.launch_id, &b.owner_id]
                .into_iter()
                .all(|v| id(v))
            || !time(b.owner_epoch)
            || !time(b.root_revision)
            || !time(b.admitted_at_ms)
            || !time(b.deadline_at_ms)
            || b.deadline_at_ms
                .checked_sub(b.admitted_at_ms)
                .is_none_or(|d| d == 0 || d > MAX_EXIT_WINDOW_MS)
            || ![
                &b.request_sha256,
                &b.runtime_baseline_sha256,
                &b.updater_config_sha256,
                &b.worker.config_sha256,
            ]
            .into_iter()
            .all(|h| valid_hash(h, &[64]))
            || !process(&b.supervisor)
            || !process(&b.worker.process)
            || !process(&b.desktop.process)
            || !b.desktop.valid_id()
            || b.desktop.descriptor.role != winbridge_protocol::ArtifactRole::Desktop
            || b.desktop.descriptor.schema_version != 1
            || b.desktop.descriptor.query_contract != 1
            || b.desktop.descriptor.kind != "winbridge_artifact"
            || b.desktop.descriptor.build.source_dirty
            || b.desktop.process.host_id != b.worker.process.host_id
            || b.supervisor.host_id != b.worker.process.host_id
            || !std::path::Path::new(&b.desktop.runtime_directory).is_absolute()
            || !text(&b.desktop.runtime_directory, 4096)
            || !text(&b.desktop.runtime_identity, 128)
            || !text(&self.reason, 2048)
            || self.intent_sha256 != digest(&(CONTRACT, &self.request_id, b, &self.reason))?
        {
            return Err("Desktop exit intent identity/binding/deadline/digest rejected".into());
        }
        Ok(())
    }
    pub fn validate_saved(&self, receipt: &DesktopSavedReceipt) -> Result<()> {
        self.validate()?;
        let expected = std::path::Path::new(&self.binding.desktop.runtime_directory)
            .join(winbridge_core::desktop_state::DESKTOP_STATE_FILE);
        if receipt.schema_version != 1
            || receipt.request_id != self.request_id
            || receipt.intent_sha256 != self.intent_sha256
            || receipt.desktop != self.binding.desktop
            || !time(receipt.saved_at_ms)
            || receipt.saved_at_ms < self.binding.admitted_at_ms
            || receipt.saved_at_ms >= self.binding.deadline_at_ms
            || Some(receipt.state_file.path.as_str()) != expected.to_str()
            || !text(&receipt.state_file.file_identity, 128)
            || receipt.state_file.bytes == 0
            || receipt.state_file.bytes > 1024 * 1024
            || !valid_hash(&receipt.state_file.sha256, &[64])
            || receipt.state_file.query_supported
        {
            return Err(
                "Desktop saved receipt is not this exact materialized state/session/intent".into(),
            );
        }
        Ok(())
    }
}

pub use winbridge_protocol::update::DesktopSavedReceipt;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitEvidence {
    pub process: SupervisorProcess,
    pub runtime_identity: String,
    pub observed_at_ms: u64,
    pub exact_process_exited: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "state",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum DesktopExitDelivery {
    Prepared,
    SaveIssued {
        at_ms: u64,
    },
    SaveUncertain {
        at_ms: u64,
        issued_at_ms: u64,
        reason: String,
    },
    Saved {
        at_ms: u64,
        receipt: Box<DesktopSavedReceipt>,
    },
    ExitIssued {
        at_ms: u64,
        receipt: Box<DesktopSavedReceipt>,
    },
    ExitUncertain {
        at_ms: u64,
        receipt: Box<DesktopSavedReceipt>,
        reason: String,
    },
    Exited {
        at_ms: u64,
        receipt: Box<DesktopSavedReceipt>,
        physical: DesktopExitEvidence,
    },
    Cancelled {
        at_ms: u64,
        reason: String,
    },
    Abandoned {
        at_ms: u64,
        receipt: Box<DesktopSavedReceipt>,
        reason: String,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesktopExitRecord {
    pub schema_version: u16,
    pub intent: DesktopExitIntent,
    pub revision: u64,
    pub delivery: DesktopExitDelivery,
}
impl DesktopExitRecord {
    pub fn prepared(intent: DesktopExitIntent) -> Result<Self> {
        intent.validate()?;
        Ok(Self {
            schema_version: 1,
            intent,
            revision: 0,
            delivery: DesktopExitDelivery::Prepared,
        })
    }
    pub fn updated_at_ms(&self) -> u64 {
        match &self.delivery {
            DesktopExitDelivery::Prepared => self.intent.binding.admitted_at_ms,
            DesktopExitDelivery::SaveIssued { at_ms }
            | DesktopExitDelivery::SaveUncertain { at_ms, .. }
            | DesktopExitDelivery::Saved { at_ms, .. }
            | DesktopExitDelivery::ExitIssued { at_ms, .. }
            | DesktopExitDelivery::ExitUncertain { at_ms, .. }
            | DesktopExitDelivery::Exited { at_ms, .. }
            | DesktopExitDelivery::Cancelled { at_ms, .. }
            | DesktopExitDelivery::Abandoned { at_ms, .. } => *at_ms,
        }
    }
    fn next(&self, at_ms: u64, delivery: DesktopExitDelivery) -> Result<Self> {
        self.validate()?;
        if !time(at_ms) || at_ms < self.updated_at_ms() {
            return Err("Desktop delivery timestamp regressed/out of range".into());
        }
        let value = Self {
            schema_version: 1,
            intent: self.intent.clone(),
            revision: self.revision + 1,
            delivery,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn issue_save(&self, at_ms: u64) -> Result<Self> {
        if self.delivery != DesktopExitDelivery::Prepared
            || at_ms >= self.intent.binding.deadline_at_ms
        {
            return Err("Save request already issued, expired or terminal; no replay".into());
        }
        self.next(at_ms, DesktopExitDelivery::SaveIssued { at_ms })
    }
    pub fn saved(&self, at_ms: u64, receipt: DesktopSavedReceipt) -> Result<Self> {
        self.intent.validate_saved(&receipt)?;
        if matches!(&self.delivery,DesktopExitDelivery::Saved{receipt:old,..} if old.as_ref()==&receipt)
        {
            return Ok(self.clone());
        }
        let issued_at_ms = match self.delivery {
            DesktopExitDelivery::SaveIssued { at_ms } => at_ms,
            DesktopExitDelivery::SaveUncertain { issued_at_ms, .. } => issued_at_ms,
            _ => return Err("Saved receipt cannot replace an old/terminal delivery".into()),
        };
        if receipt.saved_at_ms < issued_at_ms {
            return Err("Saved receipt precedes this original save issue".into());
        }
        // A late observation may be retained, but issue_exit still checks the
        // ORIGINAL deadline and cannot turn it into a renewed close grant.
        self.next(
            at_ms,
            DesktopExitDelivery::Saved {
                at_ms,
                receipt: Box::new(receipt),
            },
        )
    }
    pub fn issue_exit(&self, at_ms: u64) -> Result<Self> {
        let DesktopExitDelivery::Saved { receipt, .. } = &self.delivery else {
            return Err("Exit requires original checked saved receipt; no replay".into());
        };
        if at_ms >= self.intent.binding.deadline_at_ms {
            return Err("Original desktop deadline expired; exit not issued".into());
        }
        self.next(
            at_ms,
            DesktopExitDelivery::ExitIssued {
                at_ms,
                receipt: receipt.clone(),
            },
        )
    }
    pub fn uncertain(&self, at_ms: u64, reason: String) -> Result<Self> {
        if !text(&reason, 2048) {
            return Err("Invalid desktop uncertainty reason".into());
        }
        let delivery = match &self.delivery {
            DesktopExitDelivery::SaveIssued {
                at_ms: issued_at_ms,
            } => DesktopExitDelivery::SaveUncertain {
                at_ms,
                issued_at_ms: *issued_at_ms,
                reason,
            },
            DesktopExitDelivery::ExitIssued { receipt, .. } => DesktopExitDelivery::ExitUncertain {
                at_ms,
                receipt: receipt.clone(),
                reason,
            },
            _ => return Err("No new uncertainty record/reissue; observe original state".into()),
        };
        self.next(at_ms, delivery)
    }
    pub fn cancel_before_exit(&self, at_ms: u64, reason: String) -> Result<Self> {
        if !text(&reason, 2048) {
            return Err("Invalid desktop cancellation reason".into());
        }
        let delivery = match &self.delivery {
            DesktopExitDelivery::Prepared => DesktopExitDelivery::Cancelled { at_ms, reason },
            DesktopExitDelivery::Saved { receipt, .. } => DesktopExitDelivery::Abandoned {
                at_ms,
                receipt: receipt.clone(),
                reason,
            },
            _ => return Err("An issued/uncertain GUI command cannot be called cancelled".into()),
        };
        self.next(at_ms, delivery)
    }
    pub(crate) fn exited(&self, at_ms: u64, physical: DesktopExitEvidence) -> Result<Self> {
        if physical.observed_at_ms < self.updated_at_ms() {
            return Err("Exit observation precedes original exit issue".into());
        }
        let receipt = match &self.delivery {
            DesktopExitDelivery::ExitIssued { receipt, .. }
            | DesktopExitDelivery::ExitUncertain { receipt, .. } => receipt.clone(),
            _ => {
                return Err(
                    "Original exit must have been issued, not inferred from saved data".into(),
                )
            }
        };
        self.next(
            at_ms,
            DesktopExitDelivery::Exited {
                at_ms,
                receipt,
                physical,
            },
        )
    }
    pub fn validate(&self) -> Result<()> {
        self.intent.validate()?;
        let mut min = 0;
        let mut max = 0;
        let receipt = match &self.delivery {
            DesktopExitDelivery::Prepared => None,
            DesktopExitDelivery::SaveIssued { at_ms } => {
                if *at_ms >= self.intent.binding.deadline_at_ms {
                    return Err("Save issue outside original window".into());
                }
                min = 1;
                max = 1;
                None
            }
            DesktopExitDelivery::SaveUncertain {
                reason,
                issued_at_ms,
                at_ms,
            } => {
                if !text(reason, 2048)
                    || *issued_at_ms < self.intent.binding.admitted_at_ms
                    || *issued_at_ms >= self.intent.binding.deadline_at_ms
                    || *issued_at_ms > *at_ms
                {
                    return Err("Invalid uncertainty".into());
                }
                min = 2;
                max = 2;
                None
            }
            DesktopExitDelivery::Saved { receipt, .. } => {
                min = 2;
                max = 3;
                Some(receipt)
            }
            DesktopExitDelivery::ExitIssued { receipt, .. } => {
                min = 3;
                max = 4;
                Some(receipt)
            }
            DesktopExitDelivery::ExitUncertain {
                receipt, reason, ..
            } => {
                if !text(reason, 2048) {
                    return Err("Invalid uncertainty".into());
                }
                min = 4;
                max = 5;
                Some(receipt)
            }
            DesktopExitDelivery::Exited {
                receipt, physical, ..
            } => {
                if !physical.exact_process_exited
                    || physical.process != self.intent.binding.desktop.process
                    || physical.runtime_identity != self.intent.binding.desktop.runtime_identity
                    || !time(physical.observed_at_ms)
                    || physical.observed_at_ms < receipt.saved_at_ms
                    || physical.observed_at_ms > self.updated_at_ms()
                {
                    return Err("Original desktop exit evidence differs".into());
                }
                min = 4;
                max = 6;
                Some(receipt)
            }
            DesktopExitDelivery::Cancelled { reason, .. } => {
                if !text(reason, 2048) {
                    return Err("Invalid cancellation".into());
                }
                min = 1;
                max = 1;
                None
            }
            DesktopExitDelivery::Abandoned {
                receipt, reason, ..
            } => {
                if !text(reason, 2048) {
                    return Err("Invalid abandonment".into());
                }
                min = 3;
                max = 4;
                Some(receipt)
            }
        };
        if self.schema_version != 1
            || self.revision < min
            || self.revision > max
            || !time(self.updated_at_ms())
            || self.updated_at_ms() < self.intent.binding.admitted_at_ms
        {
            return Err("Desktop delivery revision/time differs".into());
        }
        if let Some(receipt) = receipt {
            self.intent.validate_saved(receipt)?;
            if receipt.saved_at_ms > self.updated_at_ms() {
                return Err("Receipt saved after its ACK".into());
            }
        }
        Ok(())
    }
}

/// Original admission and issue objects are not Clone/Serde. A duplicate or cold
/// read returns an observation, never one of these objects.
pub struct DesktopExitPermit {
    pub(crate) intent: DesktopExitIntent,
    pub(crate) deadline: std::time::Instant,
}
impl DesktopExitPermit {
    pub fn intent(&self) -> &DesktopExitIntent {
        &self.intent
    }
    pub(crate) fn require_original_deadline(&self, wall: u64) -> Result<()> {
        if wall < self.intent.binding.admitted_at_ms
            || wall >= self.intent.binding.deadline_at_ms
            || std::time::Instant::now() >= self.deadline
        {
            return Err(
                "Original desktop deadline expired/clock regressed; no renewed grant".into(),
            );
        }
        Ok(())
    }
}
pub enum DesktopExitAdmission {
    Fresh(Box<DesktopExitPermit>),
    Observed(Box<DesktopExitRecord>),
}
pub struct DesktopSaveIssuePermit {
    pub(crate) record: DesktopExitRecord,
}
impl DesktopSaveIssuePermit {
    pub fn record(&self) -> &DesktopExitRecord {
        &self.record
    }
}
pub enum DesktopSaveIssue {
    Fresh(Box<DesktopSaveIssuePermit>),
    Observed(Box<DesktopExitRecord>),
}
pub struct DesktopExitIssuePermit {
    pub(crate) record: DesktopExitRecord,
}
impl DesktopExitIssuePermit {
    pub fn record(&self) -> &DesktopExitRecord {
        &self.record
    }
}
pub enum DesktopExitIssue {
    Fresh(Box<DesktopExitIssuePermit>),
    Observed(Box<DesktopExitRecord>),
}
