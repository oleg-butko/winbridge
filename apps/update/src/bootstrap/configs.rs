//! Read pins for a live worker session. No journal or launch authority.
use crate::artifact::{self, Pinned};
use std::path::Path;

/// Retain both exact configurations across a bootstrap/control session.
/// Construction only pins files; the worker must independently bind their
/// paths and hashes to its original loaded runtime and sealed Active owner.
pub struct BootstrapConfigPins {
    updater: Pinned,
    worker: Pinned,
}

fn pin(path: &Path, hash: &str) -> super::Result<Pinned> {
    let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !winbridge_core::update::valid_hash(hash, &[64])
        || !metadata.is_file()
        || metadata.len() == 0
        || metadata.len() > 65536
    {
        return Err("Session configuration hash/size rejected".into());
    }
    let pin = artifact::pin(path)?;
    if pin.evidence.sha256 != hash || pin.evidence.bytes > 65536 {
        return Err("Session configuration changed before pinning".into());
    }
    winbridge_platform::require_single_link_handle(&pin.file).map_err(|e| e.to_string())?;
    Ok(pin)
}

impl BootstrapConfigPins {
    pub fn updater_evidence(&self) -> &crate::artifact::ImageEvidence {
        &self.updater.evidence
    }
    pub fn worker_evidence(&self) -> &crate::artifact::ImageEvidence {
        &self.worker.evidence
    }
    pub fn acquire(
        updater: &Path,
        updater_sha256: &str,
        worker: &Path,
        worker_sha256: &str,
    ) -> super::Result<Self> {
        let value = Self {
            updater: pin(updater, updater_sha256)?,
            worker: pin(worker, worker_sha256)?,
        };
        if value.updater.evidence.file_identity == value.worker.evidence.file_identity {
            return Err("Worker and updater configurations alias".into());
        }
        value.require_current()?;
        Ok(value)
    }

    pub fn require_current(&self) -> super::Result<()> {
        for original in [&self.updater, &self.worker] {
            winbridge_platform::require_single_link_handle(&original.file)
                .map_err(|e| e.to_string())?;
            let current = pin(
                Path::new(&original.evidence.path),
                &original.evidence.sha256,
            )?;
            if current.evidence != original.evidence
                || winbridge_platform::file_identity(&original.file).map_err(|e| e.to_string())?
                    != original.evidence.file_identity
            {
                return Err("Original session configuration identity changed".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_pins_need_exact_distinct_bounded_files_and_never_open_sqlite() {
        let dir = tempfile::tempdir().unwrap();
        let updater = dir.path().join("update.json");
        let worker = dir.path().join("worker.json");
        let sql = dir.path().join("updates.sqlite");
        std::fs::write(&updater, b"{\"updater\":true}").unwrap();
        std::fs::write(&worker, b"{\"worker\":true}").unwrap();
        std::fs::write(&sql, b"unsupported future schema sentinel").unwrap();
        let u = crate::sha256(&std::fs::read(&updater).unwrap());
        let w = crate::sha256(&std::fs::read(&worker).unwrap());
        assert!(BootstrapConfigPins::acquire(&updater, &w, &worker, &w).is_err());
        assert!(BootstrapConfigPins::acquire(&updater, &u, &updater, &u).is_err());
        let pins = BootstrapConfigPins::acquire(&updater, &u, &worker, &w).unwrap();
        pins.require_current().unwrap();
        assert_eq!(
            std::fs::read(sql).unwrap(),
            b"unsupported future schema sentinel"
        );
        drop(pins);
        std::fs::write(&worker, vec![b'x'; 65537]).unwrap();
        let huge = crate::sha256(&std::fs::read(&worker).unwrap());
        assert!(BootstrapConfigPins::acquire(&updater, &u, &worker, &huge).is_err());
        std::fs::write(&worker, b"").unwrap();
        assert!(BootstrapConfigPins::acquire(&updater, &u, &worker, &crate::sha256(b"")).is_err());
        assert!(BootstrapConfigPins::acquire(&updater, &u, dir.path(), &u).is_err());
    }

    #[test]
    fn session_config_hardlinks_are_refused_before_custody() {
        let dir = tempfile::tempdir().unwrap();
        let updater = dir.path().join("update.json");
        let worker = dir.path().join("worker.json");
        std::fs::write(&updater, b"updater").unwrap();
        std::fs::write(&worker, b"worker").unwrap();
        std::fs::hard_link(&worker, dir.path().join("worker-alias")).unwrap();
        assert!(BootstrapConfigPins::acquire(
            &updater,
            &crate::sha256(b"updater"),
            &worker,
            &crate::sha256(b"worker")
        )
        .is_err());
    }

    #[cfg(unix)]
    #[test]
    fn original_session_detects_same_bytes_rebound_inode_and_changed_configuration() {
        let dir = tempfile::tempdir().unwrap();
        let updater = dir.path().join("update.json");
        let worker = dir.path().join("worker.json");
        std::fs::write(&updater, b"updater").unwrap();
        std::fs::write(&worker, b"worker").unwrap();
        let pins = BootstrapConfigPins::acquire(
            &updater,
            &crate::sha256(b"updater"),
            &worker,
            &crate::sha256(b"worker"),
        )
        .unwrap();
        std::fs::write(&worker, b"edited").unwrap();
        assert!(pins.require_current().is_err());
        std::fs::write(&worker, b"worker").unwrap();
        pins.require_current().unwrap();
        std::fs::rename(&worker, dir.path().join("retained-worker")).unwrap();
        std::fs::write(&worker, b"worker").unwrap();
        assert!(pins.require_current().is_err());
    }

    #[cfg(windows)]
    #[test]
    fn original_session_pins_deny_windows_config_write_replace_and_release_explicitly() {
        let dir = tempfile::tempdir().unwrap();
        let updater = dir.path().join("update.json");
        let worker = dir.path().join("worker.json");
        std::fs::write(&updater, b"updater").unwrap();
        std::fs::write(&worker, b"worker").unwrap();
        let pins = BootstrapConfigPins::acquire(
            &updater,
            &crate::sha256(b"updater"),
            &worker,
            &crate::sha256(b"worker"),
        )
        .unwrap();
        for file in [&updater, &worker] {
            assert!(std::fs::OpenOptions::new().write(true).open(file).is_err());
            assert!(std::fs::rename(file, dir.path().join("displaced")).is_err());
            assert!(std::fs::remove_file(file).is_err());
        }
        pins.require_current().unwrap();
        drop(pins);
        for file in [&updater, &worker] {
            std::fs::write(file, b"explicitly released").unwrap();
        }
    }
}
