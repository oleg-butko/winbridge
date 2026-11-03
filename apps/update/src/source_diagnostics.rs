//! Readonly timings use the same complete verifier as supervisor startup. No
//! config, journal, authority or runtime operation is opened by this diagnostic.
use crate::VerifiedSource;
use serde::Serialize;
use std::{path::Path, time::Instant};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkpoint {
    checkpoint: &'static str,
    elapsed_ns: u64,
    since_previous_ns: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    schema_version: u16,
    kind: &'static str,
    read_only: bool,
    pub passed: bool,
    total_elapsed_ns: u64,
    checkpoints: Vec<Checkpoint>,
    verified: Option<VerifiedSource>,
    error: Option<String>,
}

pub fn inspect(root: &Path, expected_manifest_sha256: &str) -> Report {
    let began = Instant::now();
    let elapsed = || u64::try_from(began.elapsed().as_nanos()).unwrap_or(u64::MAX);
    let mut checkpoints = Vec::with_capacity(5);
    let mut previous = 0;
    let result = winbridge_workspace_sync::source_tree::verify_source_observed(
        root,
        expected_manifest_sha256,
        &mut |checkpoint| {
            let at = elapsed();
            checkpoints.push(Checkpoint {
                checkpoint,
                elapsed_ns: at,
                since_previous_ns: at - previous,
            });
            previous = at;
        },
    );
    let (verified, error) = match result {
        Ok(v) => (Some(v), None),
        Err(e) => (None, Some(e)),
    };
    Report {
        schema_version: 1,
        kind: "source_verification_breakdown",
        read_only: true,
        passed: verified.is_some(),
        total_elapsed_ns: elapsed(),
        checkpoints,
        verified,
        error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_diagnostics_never_publish_verified_source_or_hide_content_changes() {
        let root = tempfile::tempdir().unwrap();
        let missing = inspect(root.path(), &"a".repeat(64));
        assert!(!missing.passed && missing.verified.is_none() && missing.error.is_some());
        assert_eq!(missing.checkpoints.len(), 1);
        let manifest = winbridge_protocol::update::SourceManifest {
            schema_version: 1,
            source_commit: "a".repeat(40),
            dirty: false,
            created_at: "2026-11-03T00:00:00Z".into(),
            includes_built_ui: false,
            files: vec![winbridge_protocol::update::SourceFile {
                path: "Cargo.toml".into(),
                bytes: 7,
                sha256: crate::sha256(b"fixture"),
            }],
        };
        let raw = serde_json::to_vec(&manifest).unwrap();
        std::fs::write(root.path().join("winbridge-source-manifest.json"), &raw).unwrap();
        std::fs::write(root.path().join("Cargo.toml"), b"fixture").unwrap();
        let pin = crate::sha256(&raw);
        let valid = inspect(root.path(), &pin);
        assert!(valid.passed && valid.error.is_none());
        assert_eq!(valid.verified.as_ref().unwrap().file_count, 1);
        assert_eq!(valid.checkpoints.len(), 5);
        let mut previous = 0;
        for c in &valid.checkpoints {
            assert_eq!(c.elapsed_ns - previous, c.since_previous_ns);
            previous = c.elapsed_ns;
        }
        assert!(valid.total_elapsed_ns >= previous);
        std::fs::write(root.path().join("Cargo.toml"), b"revised").unwrap();
        let changed = inspect(root.path(), &pin);
        assert!(!changed.passed && changed.verified.is_none() && changed.error.is_some());
        assert_eq!(
            changed.checkpoints.last().unwrap().checkpoint,
            "source_files_hashed"
        );
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
    }
}
