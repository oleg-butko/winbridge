//! Local management records. Only the original attempt creates each file.
use crate::Result;
use serde::Serialize;
use std::{fs, io::Write, path::Path};

pub(super) fn write_new(path: &Path, value: &impl Serialize) -> Result<()> {
    winbridge_platform::require_safe_path(path).map_err(|e| e.to_string())?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    winbridge_platform::source_files::sync_parent(path).map_err(|e| e.to_string())
}

// Persist only the bounded phase snapshots. In particular, never serialize
// the supervisor spec, request, native handles or private client here.
pub(super) fn save_handoff_timings(
    directory: &Path,
    update_id: &str,
    launch_id: &str,
    diagnostics: &serde_json::Value,
) -> Result<()> {
    write_new(
        &directory.join("bootstrap-handoff.json"),
        &serde_json::json!({
            "schemaVersion": 1,
            "updateId": update_id,
            "launchId": launch_id,
            "authorityEvidence": false,
            "diagnostics": diagnostics,
        }),
    )
}
