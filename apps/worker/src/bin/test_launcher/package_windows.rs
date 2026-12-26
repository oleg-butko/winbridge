//! A package runs as a direct child of the outside-Job launcher. No shell/breakaway.
use super::super::package::{sha256_valid, Manifest, Phase, Receipt};
use super::{outside_job, persist_json, ROOT};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};
use winbridge_platform::{
    infrastructure::{stamp, PinnedProcess},
    require_safe_path,
};
use winbridge_worker::test_launcher::TestSlot;
use windows_sys::Win32::{
    Storage::FileSystem::FILE_SHARE_READ, System::Threading::CREATE_NO_WINDOW,
};

const POWERSHELL: &str = r"K:\_portable\_utils\ps765\pwsh.exe";

pub struct Packages {
    directory: PathBuf,
    current: Option<Receipt>,
    child: Option<Child>,
    pins: Vec<File>,
}

fn pinned_file(path: &Path, digest: &str, max: u64) -> io::Result<(File, Vec<u8>)> {
    if !sha256_valid(digest) {
        return Err(io::Error::other("Invalid SHA-256"));
    }
    require_safe_path(path)?;
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(path)?;
    if !file.metadata()?.is_file() || file.metadata()?.len() > max {
        return Err(io::Error::other("Package file exceeds limit/not regular"));
    }
    let mut bytes = Vec::new();
    file.by_ref().take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max || format!("{:x}", Sha256::digest(&bytes)) != digest {
        return Err(io::Error::other("Reviewed package hash differs"));
    }
    Ok((file, bytes))
}

impl Packages {
    pub fn load(directory: PathBuf) -> io::Result<Self> {
        require_safe_path(&directory)?;
        fs::create_dir_all(&directory)?;
        let path = directory.join("current.json");
        let mut current: Option<Receipt> = match fs::read(&path) {
            Ok(bytes) => Some(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        if let Some(r) = current.as_mut() {
            if !r.terminal() {
                r.phase = Phase::Indeterminate;
                persist_json(&path, r)?;
            }
        }
        Ok(Self {
            directory,
            current,
            child: None,
            pins: Vec::new(),
        })
    }
    fn receipt_path(&self, id: uuid::Uuid) -> PathBuf {
        self.directory.join(id.to_string()).join("receipt.json")
    }
    fn save(&self) -> io::Result<()> {
        if let Some(r) = &self.current {
            // current is the admission gate. Never admit a later operation if its update failed.
            persist_json(&self.directory.join("current.json"), r)?;
            persist_json(&self.receipt_path(r.operation_id), r)?;
        }
        Ok(())
    }
    fn observe(&mut self) -> io::Result<()> {
        if let Some(child) = self.child.as_mut() {
            if let Some(exit) = child.try_wait()? {
                if let Some(r) = self.current.as_mut() {
                    r.phase = Phase::Exited;
                    r.exit_code = exit.code();
                }
                self.save()?;
                self.child = None;
                self.pins.clear();
            }
        }
        Ok(())
    }
    pub fn status(&mut self, id: uuid::Uuid) -> io::Result<Receipt> {
        self.observe()?;
        if let Some(r) = &self.current {
            if r.operation_id == id {
                return Ok(r.clone());
            }
        }
        let r: Receipt = serde_json::from_slice(&fs::read(self.receipt_path(id))?)?;
        if r.operation_id != id {
            return Err(io::Error::other("Operation receipt differs"));
        }
        Ok(r)
    }
    pub fn start(
        &mut self,
        slot: TestSlot,
        id: uuid::Uuid,
        path: &str,
        digest: &str,
    ) -> io::Result<Receipt> {
        self.observe()?;
        if let Ok(r) = self.status(id) {
            if !r.same_request(id, path, digest) {
                return Err(io::Error::other(
                    "Operation ID is bound to a different package",
                ));
            }
            return Ok(r);
        }
        if self.current.as_ref().is_some_and(|r| !r.terminal()) {
            return Err(io::Error::other(
                "Previous service operation is running/indeterminate; inspect it, never replay",
            ));
        }
        outside_job(&PinnedProcess::live(&stamp(std::process::id())?)?)?;
        let manifest_path = Path::new(path);
        if !manifest_path.is_absolute() {
            return Err(io::Error::other("Absolute package manifest path required"));
        }
        require_safe_path(manifest_path)?;
        let parent = manifest_path
            .parent()
            .ok_or_else(|| io::Error::other("Package directory required"))?;
        let staging = Path::new(ROOT)
            .join(r".winbridge\updater\staging")
            .canonicalize()?;
        if !parent.canonicalize()?.starts_with(&staging) {
            return Err(io::Error::other(
                "Service package must reside in local updater staging",
            ));
        }
        let (pin, bytes) = pinned_file(manifest_path, digest, 256 * 1024)?;
        let manifest: Manifest = serde_json::from_slice(&bytes)?;
        manifest.validate(slot.name()).map_err(io::Error::other)?;
        let mut pins = vec![pin];
        for file in &manifest.files {
            pins.push(pinned_file(&parent.join(&file.path), &file.sha256, 128 * 1024 * 1024)?.0);
        }
        require_safe_path(Path::new(POWERSHELL))?;
        let output = self.directory.join(id.to_string());
        // create_dir, not create_dir_all: an orphan intent can never authorize replay.
        fs::create_dir(&output)?;
        let stdout = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join("stdout.log"))?;
        let stderr = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join("stderr.log"))?;
        self.current = Some(Receipt {
            operation_id: id,
            manifest_path: path.into(),
            manifest_sha256: digest.into(),
            phase: Phase::Indeterminate,
            process_id: None,
            exit_code: None,
            output_directory: output.to_string_lossy().into_owned(),
        });
        self.pins = pins;
        self.save()?;
        let result = Command::new(POWERSHELL)
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-File"])
            .arg(parent.join(&manifest.script))
            .args(&manifest.arguments)
            .env(
                "WINBRIDGE_TEST_LAUNCHER_PID",
                std::process::id().to_string(),
            )
            .current_dir(parent)
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        match result {
            Ok(child) => {
                let pid = child.id();
                self.child = Some(child);
                self.current.as_mut().unwrap().process_id = Some(pid);
                self.save()?;
                let identity = stamp(pid)?;
                outside_job(&PinnedProcess::live(&identity)?)?;
                persist_json(&output.join("process.json"), &identity)?;
                self.current.as_mut().unwrap().phase = Phase::Running;
                self.save()?;
            }
            Err(e) => {
                self.current.as_mut().unwrap().phase = Phase::StartFailed;
                self.save()?;
                self.pins.clear();
                return Err(e);
            }
        }
        Ok(self.current.as_ref().unwrap().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_package_bytes_cannot_be_replaced_while_retained() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("run.ps1");
        fs::write(&p, b"Write-Output 'ok'").unwrap();
        assert!(pinned_file(&p, &"0".repeat(64), 1024).is_err());
        let hash = format!("{:x}", Sha256::digest(fs::read(&p).unwrap()));
        let (pin, _) = pinned_file(&p, &hash, 1024).unwrap();
        assert!(OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&p)
            .is_err());
        assert!(fs::remove_file(&p).is_err());
        drop(pin);
        fs::write(&p, b"changed").unwrap();
        assert!(pinned_file(&p, &hash, 1024).is_err());
    }
    #[test]
    fn restart_keeps_unknown_operation_and_never_admits_a_different_one() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("operations");
        let mut packages = Packages::load(dir).unwrap();
        let id = uuid::Uuid::new_v4();
        fs::create_dir(packages.directory.join(id.to_string())).unwrap();
        packages.current = Some(Receipt {
            operation_id: id,
            manifest_path: "reviewed.json".into(),
            manifest_sha256: "a".repeat(64),
            phase: Phase::Running,
            process_id: Some(42),
            exit_code: None,
            output_directory: "logs".into(),
        });
        packages.save().unwrap();
        drop(packages);
        let mut restored = Packages::load(d.path().join("operations")).unwrap();
        assert_eq!(restored.status(id).unwrap().phase, Phase::Indeterminate);
        assert_eq!(
            restored
                .start(TestSlot::Agent204, id, "reviewed.json", &"a".repeat(64))
                .unwrap()
                .process_id,
            Some(42)
        );
        assert!(restored
            .start(TestSlot::Agent204, id, "reviewed.json", &"b".repeat(64))
            .is_err());
        assert!(restored
            .start(
                TestSlot::Agent204,
                uuid::Uuid::new_v4(),
                "new.json",
                &"b".repeat(64)
            )
            .is_err());
    }
}
