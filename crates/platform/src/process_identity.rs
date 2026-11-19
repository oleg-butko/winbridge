//! Physical observations never infer tree ownership from a PID alone.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProcessIdentity {
    pub job_name: String,
    pub host_id: String,
    pub session_id: u32,
    pub process_id: u32,
    pub creation_time: u64,
}

#[derive(Debug)]
pub enum ProcessObservation {
    Empty(String),
    Occupied(String),
    Unknown(String),
}

pub fn observe_process(identity: &ProcessIdentity) -> ProcessObservation {
    #[cfg(windows)]
    {
        super::windows::observe(identity)
    }
    #[cfg(not(windows))]
    {
        let _ = identity;
        ProcessObservation::Unknown("Windows Job Object нельзя проверить на этой платформе".into())
    }
}

/// Only the updater's named activation Jobs are checked across logon sessions.
#[cfg(windows)]
pub fn observe_activation_job(job_name: &str, host_id: &str) -> ProcessObservation {
    let suffix = job_name.strip_prefix("Global\\WinBridge-Activation-");
    if !suffix.is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())) {
        return ProcessObservation::Unknown("Invalid activation Job identity".into());
    }
    super::windows::observe_global_job(job_name, host_id)
}
