//! Real NTFS/loader tests; no updater grant, network or desktop window.
use super::*;
use std::{
    error::Error as _,
    io::Write,
    thread,
    time::{Duration, Instant},
};

struct Image {
    root: PathBuf,
    path: PathBuf,
    identity: String,
    bytes: u64,
    sha256: String,
}
impl Image {
    fn new() -> Self {
        let root = tempfile::Builder::new()
            .prefix("winbridge-retained-desktop-move-")
            .tempdir()
            .unwrap()
            .keep();
        std::fs::write(root.join("README.storage.txt"), b"Owned no-network image/Job proof; preserve original identities and partial logs. No slot reuse after unconfirmed cleanup.\n").unwrap();
        writeln!(
            io::stderr().lock(),
            "WinBridge retained desktop move context: {}",
            root.display()
        )
        .unwrap();
        let path = root.join("image.exe");
        std::fs::copy(std::env::current_exe().unwrap(), &path).unwrap();
        let mut file = File::open(&path).unwrap();
        let identity = crate::file_identity(&file).unwrap();
        let bytes = file.metadata().unwrap().len();
        let sha256 = hash(&mut file, bytes).unwrap();
        Self {
            root,
            path,
            identity,
            bytes,
            sha256,
        }
    }
    fn owner(&self) -> OwnedDesktopImage {
        OwnedDesktopImage::acquire(&self.path, &self.identity, self.bytes, &self.sha256).unwrap()
    }
    fn parent(&self) -> String {
        crate::source_files::directory_identity(&self.root).unwrap()
    }
    fn read_denied(path: &Path) {
        assert!(
            File::open(path).is_err(),
            "A new data open must remain excluded"
        );
        assert!(OpenOptions::new().write(true).open(path).is_err());
    }
    fn loader(&self, image: &Path, phase: &str) -> bool {
        let job = format!("WinBridge-desktop-move-{}", next_job_suffix());
        let command = winbridge_protocol::ResolvedCommand {
            executable: image.to_string_lossy().into(),
            arguments: vec!["--help".into()],
            working_directory: self.root.to_string_lossy().into(),
            timeout_ms: 30000,
        };
        match crate::ManagedChild::prepare_atomic_executable(&command, Some(&job), None) {
            Err(error) => {
                let code = error
                    .source()
                    .and_then(|e| e.downcast_ref::<io::Error>())
                    .and_then(io::Error::raw_os_error);
                let mut report = File::create_new(self.root.join(format!("{phase}.json"))).unwrap();
                report.write_all(serde_json::to_string_pretty(&serde_json::json!({"processCreated":false,"noProcessCreated":error.no_process_created,"nativeError":code,"image":image,"jobName":job,"fileIdentity":self.identity,"imageSha256":self.sha256})).unwrap().as_bytes()).unwrap();
                report.sync_all().unwrap();
                assert!(
                    error.no_process_created,
                    "No unknown CreateProcess outcome may be retried"
                );
                assert!(matches!(code, Some(5 | 32)), "{error}");
                false
            }
            Ok((mut child, mut stdout, mut stderr)) => {
                let context = self.root.join(format!("{phase}.json"));
                std::fs::write(&context,serde_json::to_vec_pretty(&serde_json::json!({"processCreated":true,"pid":child.id(),"identity":child.identity(),"jobName":job,"image":image,"resumeRequested":false,"fileIdentity":self.identity,"imageSha256":self.sha256})).unwrap()).unwrap();
                let termination = child.terminate_tree();
                let until = Instant::now() + Duration::from_secs(10);
                let closed = loop {
                    if matches!(child.try_wait(), Ok(Some(_)))
                        && child.tree_is_empty().unwrap_or(false)
                    {
                        break true;
                    }
                    if Instant::now() >= until {
                        break false;
                    }
                    thread::sleep(Duration::from_millis(10));
                };
                if !closed {
                    child.close_unconfirmed();
                    panic!(
                        "Original child/Job exit unconfirmed; retain {}",
                        self.root.display()
                    );
                }
                let mut out =
                    File::create_new(self.root.join(format!("{phase}-stdout.log"))).unwrap();
                let mut err =
                    File::create_new(self.root.join(format!("{phase}-stderr.log"))).unwrap();
                io::copy(&mut stdout, &mut out).unwrap();
                io::copy(&mut stderr, &mut err).unwrap();
                termination.unwrap();
                std::fs::write(
                    self.root.join(format!("{phase}-retired")),
                    b"Same parent handle reaped; owned Job empty; never resumed",
                )
                .unwrap();
                true
            }
        }
    }
}
fn next_job_suffix() -> String {
    // No new dependency or network listener. Each retained tempfile name is a
    // unique already-created namespace; append the monotonic test sequence.
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )
}

/// A genuine image view in THIS process, with its file/mapping handles closed.
/// No PE entrypoint, process, GUI, network or updater authority is involved.
struct ImageView(Option<windows_sys::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS>);
impl ImageView {
    fn acquire(path: &Path) -> io::Result<Self> {
        use windows_sys::Win32::{Foundation::CloseHandle, System::Memory::*};
        let file = File::open(path)?;
        let section = unsafe {
            CreateFileMappingW(
                file.as_raw_handle(),
                std::ptr::null(),
                PAGE_READONLY | SEC_IMAGE,
                0,
                0,
                std::ptr::null(),
            )
        };
        if section.is_null() {
            return Err(io::Error::last_os_error());
        }
        let view = unsafe { MapViewOfFile(section, FILE_MAP_READ, 0, 0, 0) };
        let mapped = if view.Value.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(Some(view)))
        };
        if unsafe { CloseHandle(section) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // The view keeps the image section alive independently of these opens.
        drop(file);
        mapped
    }
    fn close(&mut self) -> io::Result<()> {
        if let Some(view) = self.0 {
            if unsafe { windows_sys::Win32::System::Memory::UnmapViewOfFile(view) } == 0 {
                return Err(io::Error::last_os_error());
            }
            self.0 = None;
        }
        Ok(())
    }
}
impl Drop for ImageView {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            eprintln!(
                "Original image view release unconfirmed; retain mapped-view context: {error}"
            );
        }
    }
}

#[test]
fn mapped_image_without_file_handles_requires_write_access_for_quiescence_check() {
    let f = Image::new();
    let mut view = ImageView::acquire(&f.path).unwrap();
    // Preserve the old READ+DELETE behavior as a real OS counterexample.
    let control = OpenOptions::new()
        .access_mode(0x8000_0000 | 0x0001_0000)
        .share_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&f.path);
    let control_allowed = control.is_ok();
    let control_error = control.as_ref().err().and_then(io::Error::raw_os_error);
    drop(control);
    let desktop = OwnedDesktopImage::acquire(&f.path, &f.identity, f.bytes, &f.sha256);
    let desktop_allowed = desktop.is_ok();
    let desktop_error = desktop.as_ref().err().and_then(io::Error::raw_os_error);
    drop(desktop);
    // No byte is written. FILE_WRITE_DATA requests the OS image-section check.
    let writer = OpenOptions::new()
        .access_mode(0x8000_0000 | 0x0001_0000 | 0x2)
        .share_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&f.path);
    let writer_allowed = writer.is_ok();
    let writer_error = writer.as_ref().err().and_then(io::Error::raw_os_error);
    drop(writer);
    std::fs::write(
        f.root.join("mapped-view.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "image":f.path,"fileIdentity":f.identity,"imageSha256":f.sha256,
            "actualImageView":true,"fileAndSectionHandlesClosed":true,
            "readDeleteControlAllowed":control_allowed,"readDeleteControlError":control_error,
            "desktopOwnerAllowed":desktop_allowed,"desktopOwnerError":desktop_error,
            "writeDataAllowed":writer_allowed,"writeDataError":writer_error,
            "noEntrypointExecuted":true,"noProcessCreated":true
        }))
        .unwrap(),
    )
    .unwrap();
    view.close().unwrap();
    std::fs::write(
        f.root.join("mapped-view-retired"),
        b"Original view unmapped; no process or entrypoint executed",
    )
    .unwrap();
    // Assert only after the ORIGINAL mapped view has actually been retired.
    assert!(
        control_allowed,
        "Experiment control must expose READ+DELETE's missing image check"
    );
    assert!(!writer_allowed);
    assert_eq!(writer_error, Some(32));
    assert!(!desktop_allowed);
    assert_eq!(desktop_error, Some(32));
    let mut owner = f.owner();
    owner.revalidate().unwrap();
    assert_eq!(owner.identity(), f.identity);
    Image::read_denied(&f.path);
    assert!(!f.loader(&f.path, "mapped-view-write-owner-denied"));
    drop(owner);
    assert!(f.loader(&f.path, "mapped-view-write-owner-released"));
}

#[test]
fn original_image_owner_denies_loader_before_and_after_its_one_owned_rename() {
    let f = Image::new();
    let mut owner = f.owner();
    let moved = f.root.join("перенесённый-🧪.exe");
    Image::read_denied(&f.path);
    assert!(!f.loader(&f.path, "before-move"));
    owner.move_new(&moved, &f.parent()).unwrap();
    assert_eq!(owner.identity(), f.identity);
    assert_eq!(owner.path(), moved.canonicalize().unwrap());
    owner.revalidate().unwrap();
    Image::read_denied(&moved);
    assert!(!f.loader(&moved, "after-move"));
    assert!(owner
        .move_new(&f.root.join("second.exe"), &f.parent())
        .is_err());
    Image::read_denied(&moved);
    drop(owner);
    assert!(f.loader(&moved, "after-release"));
}
#[test]
fn old_and_new_images_remain_excluded_through_both_handle_moves() {
    let old = Image::new();
    let new = Image::new();
    let mut prior = old.owner();
    let mut candidate = new.owner();
    let retained = old.root.join("retained-old.exe");
    prior.move_new(&retained, &old.parent()).unwrap();
    Image::read_denied(&retained);
    Image::read_denied(&new.path);
    candidate.move_new(&old.path, &old.parent()).unwrap();
    prior.revalidate().unwrap();
    candidate.revalidate().unwrap();
    assert_eq!(prior.identity(), old.identity);
    assert_eq!(candidate.identity(), new.identity);
    Image::read_denied(&retained);
    Image::read_denied(&old.path);
    assert!(!old.loader(&retained, "retired-denied"));
    assert!(!new.loader(&old.path, "placed-denied"));
    drop(candidate);
    drop(prior);
    assert!(old.loader(&retained, "retired-released"));
    assert!(new.loader(&old.path, "placed-released"));
}
#[test]
fn occupied_destination_preserves_foreign_bytes_and_original_exclusion_without_replay() {
    let f = Image::new();
    let mut owner = f.owner();
    let occupied = f.root.join("occupied.exe");
    std::fs::write(&occupied, b"preserve foreign destination").unwrap();
    assert!(owner.move_new(&occupied, &f.parent()).is_err());
    assert_eq!(
        std::fs::read(&occupied).unwrap(),
        b"preserve foreign destination"
    );
    owner.revalidate().unwrap();
    Image::read_denied(&f.path);
    assert!(owner
        .move_new(&f.root.join("free.exe"), &f.parent())
        .is_err());
    assert!(!f.root.join("free.exe").exists());
}
#[test]
fn existing_read_pin_and_changed_identity_or_content_cannot_be_adopted() {
    let f = Image::new();
    let pin = File::open(&f.path).unwrap();
    assert!(OwnedDesktopImage::acquire(&f.path, &f.identity, f.bytes, &f.sha256).is_err());
    drop(pin);
    assert!(OwnedDesktopImage::acquire(&f.path, "foreign", f.bytes, &f.sha256).is_err());
    assert!(OwnedDesktopImage::acquire(&f.path, &f.identity, f.bytes + 1, &f.sha256).is_err());
    assert!(OwnedDesktopImage::acquire(&f.path, &f.identity, f.bytes, &"0".repeat(64)).is_err());
    let mut owner = f.owner();
    let destination = f.root.join("fresh.exe");
    assert!(owner.move_new(&destination, "wrong parent").is_err());
    Image::read_denied(&f.path);
    assert!(!destination.exists());
    owner.revalidate().unwrap();
}
#[test]
fn generic_read_handoff_cannot_silently_release_a_loader_exclusion() {
    let f = Image::new();
    let file = OwnedRuntimeFile::acquire_with_sharing(
        &f.path,
        &f.identity,
        f.bytes,
        &f.sha256,
        ReadSharing::Excluded,
    )
    .unwrap();
    let failed = file
        .into_read_pin_checked(|| panic!("No generic handoff checkpoint may run"))
        .err()
        .unwrap();
    assert!(failed.move_owner_retained());
    Image::read_denied(&f.path);
    assert!(!f.loader(&f.path, "failed-handoff-denied"));
    drop(failed);
    assert!(f.loader(&f.path, "failed-handoff-released"));
}

#[test]
fn foreign_delete_handles_and_external_rename_cannot_rebind_the_original_owned_name() {
    let f = Image::new();
    let mut owner = f.owner();
    let displaced = f.root.join("foreign-renamed-original.exe");
    assert!(OpenOptions::new()
        .access_mode(0x0001_0000)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .open(&f.path)
        .is_err());
    assert!(std::fs::rename(&f.path, &displaced).is_err());
    assert!(!displaced.exists());
    owner.revalidate().unwrap();
    Image::read_denied(&f.path);
    // The DELETE access on THIS original handle still authorizes its single
    // own rename; no second DELETE handle is opened for that effect.
    owner.move_new(&displaced, &f.parent()).unwrap();
    owner.revalidate().unwrap();
    Image::read_denied(&displaced);
    assert_eq!(owner.identity(), f.identity);
}
