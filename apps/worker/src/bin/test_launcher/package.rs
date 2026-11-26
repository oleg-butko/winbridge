//! Reviewed, local service packages. A digest pins the whole command, not just its name.
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u16,
    pub slot: String,
    pub script: String,
    pub files: Vec<PackageFile>,
    pub arguments: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PackageFile {
    pub path: String,
    pub sha256: String,
}

pub fn sha256_valid(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

pub fn relative_file(value: &str) -> bool {
    !value.is_empty()
        && value.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with(['.', ' '])
                && !part
                    .chars()
                    .any(|c| c.is_control() || "\\:<>\"|?*".contains(c))
                && !matches!(
                    part.split('.')
                        .next()
                        .unwrap_or("")
                        .to_ascii_uppercase()
                        .as_str(),
                    "CON"
                        | "PRN"
                        | "AUX"
                        | "NUL"
                        | "COM1"
                        | "COM2"
                        | "COM3"
                        | "COM4"
                        | "COM5"
                        | "COM6"
                        | "COM7"
                        | "COM8"
                        | "COM9"
                        | "LPT1"
                        | "LPT2"
                        | "LPT3"
                        | "LPT4"
                        | "LPT5"
                        | "LPT6"
                        | "LPT7"
                        | "LPT8"
                        | "LPT9"
                )
        })
}

impl Manifest {
    pub fn validate(&self, slot: &str) -> Result<(), &'static str> {
        if self.schema_version != 1
            || self.slot != slot
            || self.files.is_empty()
            || self.files.len() > 64
            || self.arguments.len() > 128
            || !self.script.to_ascii_lowercase().ends_with(".ps1")
            || !relative_file(&self.script)
            || self
                .arguments
                .iter()
                .any(|a| a.contains('\0') || a.len() > 32768)
        {
            return Err("Invalid service package contract/slot");
        }
        let mut names = std::collections::HashSet::new();
        for file in &self.files {
            if !relative_file(&file.path)
                || !sha256_valid(&file.sha256)
                || !names.insert(file.path.to_ascii_lowercase())
            {
                return Err("Invalid or duplicate package file");
            }
        }
        if !self.files.iter().any(|file| file.path == self.script) {
            return Err("Entry script must be pinned in files");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Indeterminate,
    Running,
    Exited,
    StartFailed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Receipt {
    pub operation_id: uuid::Uuid,
    pub manifest_path: String,
    pub manifest_sha256: String,
    pub phase: Phase,
    pub process_id: Option<u32>,
    pub exit_code: Option<i32>,
    pub output_directory: String,
}

impl Receipt {
    pub fn terminal(&self) -> bool {
        matches!(self.phase, Phase::Exited | Phase::StartFailed)
    }
    pub fn same_request(&self, id: uuid::Uuid, path: &str, digest: &str) -> bool {
        self.operation_id == id && self.manifest_path == path && self.manifest_sha256 == digest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manifest() -> Manifest {
        Manifest {
            schema_version: 1,
            slot: "204".into(),
            script: "run.ps1".into(),
            files: vec![PackageFile {
                path: "run.ps1".into(),
                sha256: "a".repeat(64),
            }],
            arguments: vec!["-Path".into(), "K:\\folder with spaces\\x".into()],
        }
    }
    #[test]
    fn entry_and_all_files_require_an_exact_pinned_contract() {
        let mut m = manifest();
        assert!(m.validate("204").is_ok());
        assert!(m.validate("203").is_err());
        m.script = "unlisted.ps1".into();
        assert!(m.validate("204").is_err());
        m.script = "run.ps1".into();
        m.files.push(PackageFile {
            path: "RUN.ps1".into(),
            sha256: "b".repeat(64),
        });
        assert!(m.validate("204").is_err());
    }
    #[test]
    fn windows_aliases_and_traversal_are_not_package_files() {
        for name in [
            "../x",
            "a/../x",
            "C:/x",
            "a\\x",
            "/x",
            "a//x",
            "x:stream",
            "a./x",
            "NUL.txt",
            "com1",
            "a/LPT9.log",
            "run.ps1 ",
        ] {
            assert!(!relative_file(name), "{name}");
        }
        assert!(relative_file("helpers/read-state.py"));
    }
    #[test]
    fn unknown_outcome_is_not_a_new_launch_grant() {
        let id = uuid::Uuid::new_v4();
        let mut r = Receipt {
            operation_id: id,
            manifest_path: "p".into(),
            manifest_sha256: "a".repeat(64),
            phase: Phase::Indeterminate,
            process_id: None,
            exit_code: None,
            output_directory: "o".into(),
        };
        assert!(!r.terminal());
        assert!(r.same_request(id, "p", &"a".repeat(64)));
        assert!(!r.same_request(id, "p", &"b".repeat(64)));
        r.phase = Phase::Running;
        assert!(!r.terminal());
        r.phase = Phase::Exited;
        r.exit_code = Some(1);
        assert!(r.terminal());
    }
}
