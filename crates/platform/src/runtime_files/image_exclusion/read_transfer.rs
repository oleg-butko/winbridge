//! REJECTED EXPERIMENT: attributes-only handles cannot bridge write denial.
//! Never integrate/use this API. See rejected-metadata-transfer-205-2026-11-13.md.
//! The following proposed contract and tests are deliberately unvalidated.
//! One-use file custody transfer. Caller separately retains original exited GUI,
//! state/launch gate, all other read pins and updater authority. No spawn grant.
use super::*;
use std::os::windows::fs::MetadataExt;
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;

#[derive(Default)]
struct Custody {
    // Drop the data owner before its auxiliary metadata/directory handles.
    owner: Option<OwnedDesktopImage>,
    read: Option<File>,
    attributes: Option<File>,
    directory: Option<PinnedDirectory>,
}

/// Failure retains the SAME original read handle before release, or an original
/// attributes handle denying writes after release, plus any acquired exclusion.
/// Attributes alone do not exclude readers/loaders and do not attest exit.
/// No conversion/retry method creates a fresh transfer from this failure.
#[must_use = "retain the failed original transfer and its physical custody"]
pub struct DesktopReadTransferFailure {
    reason: io::Error,
    custody: Box<Custody>,
}
impl DesktopReadTransferFailure {
    pub fn reason(&self) -> &io::Error {
        &self.reason
    }
    pub fn original_read_retained(&self) -> bool {
        self.custody.read.is_some()
    }
    pub fn loader_exclusion_retained(&self) -> bool {
        self.custody.owner.is_some()
    }
}
impl std::fmt::Debug for DesktopReadTransferFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DesktopReadTransferFailure")
            .field("reason", &self.reason)
            .field("original_read_retained", &self.original_read_retained())
            .field(
                "loader_exclusion_retained",
                &self.loader_exclusion_retained(),
            )
            .finish_non_exhaustive()
    }
}
impl std::fmt::Display for DesktopReadTransferFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Desktop original read transfer stopped: {}", self.reason)
    }
}
impl std::error::Error for DesktopReadTransferFailure {}

fn attributes(path: &Path, deny_write: bool) -> io::Result<File> {
    OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(
            FILE_SHARE_READ | FILE_SHARE_DELETE | if deny_write { 0 } else { FILE_SHARE_WRITE },
        )
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}
fn exact_attributes(file: &File, identity: &str, bytes: u64) -> io::Result<()> {
    let m = file.metadata()?;
    crate::require_single_link_handle(file)?;
    if !m.is_file()
        || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || m.len() != bytes
        || crate::file_identity(file)? != identity
    {
        return Err(error("Original desktop transfer object/id/size differs"));
    }
    Ok(())
}

impl OwnedDesktopImage {
    /// Consume one actual read pin; never infer that other pins are absent.
    /// A metadata handle denies WRITE continuously across releasing READ and
    /// acquiring READ+DELETE. That interval does allow rename and data opens:
    /// the original caller must retain its independent launch/exit/scope guards.
    /// Rebinding, outstanding readers or a failed checkpoint stop this attempt.
    /// Success does not grant any move, installation or process authority.
    pub fn from_read_pin_checked(
        read: File,
        path: &Path,
        identity: &str,
        bytes: u64,
        sha256: &str,
        mut checkpoint: impl FnMut() -> io::Result<()>,
    ) -> Result<Self, DesktopReadTransferFailure> {
        let mut custody = Custody {
            read: Some(read),
            ..Custody::default()
        };
        let result = (|| -> io::Result<()> {
            checkpoint()?;
            if identity.is_empty()
                || bytes == 0
                || bytes > 256 * 1024 * 1024
                || sha256.len() != 64
                || !sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err(error("Invalid desktop transfer evidence"));
            }
            crate::require_safe_path(path)?;
            custody.directory = Some(PinnedDirectory::acquire(
                path.parent()
                    .ok_or_else(|| error("Desktop transfer parent missing"))?,
                None,
            )?);
            let read = custody.read.as_mut().expect("Original read not released");
            exact_attributes(read, identity, bytes)?;
            // This open excludes existing writers too. Keep it on every later
            // error, including an inability to acquire the new exclusive owner.
            custody.attributes = Some(attributes(path, true)?);
            exact_attributes(custody.attributes.as_ref().unwrap(), identity, bytes)?;
            exact_attributes(read, identity, bytes)?;
            if hash(read, bytes)? != sha256 {
                return Err(error("Original desktop transfer bytes differ"));
            }
            checkpoint()?;
            custody.directory.as_ref().unwrap().revalidate()?;
            exact_attributes(&attributes(path, false)?, identity, bytes)?;
            drop(custody.read.take());
            // Same attributes object continues denying WRITE; no new attempt
            // may replay this release/acquisition sequence after any failure.
            checkpoint()?;
            custody.owner = Some(Self::acquire(path, identity, bytes, sha256)?);
            exact_attributes(custody.attributes.as_ref().unwrap(), identity, bytes)?;
            custody.directory.as_ref().unwrap().revalidate()?;
            checkpoint()?;
            custody.owner.as_mut().unwrap().revalidate()
        })();
        match result {
            Ok(()) => Ok(custody.owner.take().expect("Original exclusion acquired")),
            Err(reason) => Err(DesktopReadTransferFailure {
                reason,
                custody: Box::new(custody),
            }),
        }
    }
}
