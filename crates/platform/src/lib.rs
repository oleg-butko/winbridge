//! Process ownership. No task policy, journals, or deployment paths.
use std::{
    io::{self, Read},
    process::{Child, Command, ExitStatus, Stdio},
};
use winbridge_protocol::ResolvedCommand;

#[cfg(windows)]
pub mod desktop_image_gate;
pub mod desktop_launch_gate;
pub mod desktop_state_file;
pub mod desktop_update_status;
pub mod event_log;
pub mod execution_domain;
pub mod infrastructure;
#[cfg(all(windows, test))]
mod lifetime_spike;
pub mod process_identity;
#[cfg(any(windows, test))]
mod process_snapshot;
pub mod reports;
#[cfg(windows)]
pub mod runtime_files;
pub mod source_files;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_atomic;

enum RootChild {
    Standard(Child),
    #[cfg(windows)]
    Atomic(windows_atomic::NativeChild),
}
impl RootChild {
    fn standard(&mut self) -> &mut Child {
        match self {
            Self::Standard(child) => child,
            #[cfg(windows)]
            Self::Atomic(_) => unreachable!("Standard process setup only"),
        }
    }
    fn id(&self) -> u32 {
        match self {
            Self::Standard(child) => child.id(),
            #[cfg(windows)]
            Self::Atomic(child) => child.id(),
        }
    }
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        match self {
            Self::Standard(child) => child.try_wait(),
            #[cfg(windows)]
            Self::Atomic(child) => child.try_wait(),
        }
    }
    fn wait(&mut self) -> io::Result<ExitStatus> {
        match self {
            Self::Standard(child) => child.wait(),
            #[cfg(windows)]
            Self::Atomic(child) => child.wait(),
        }
    }
}

pub struct ManagedChild {
    child: RootChild,
    #[cfg(windows)]
    job: windows::Job,
    #[cfg(windows)]
    identity: Option<process_identity::ProcessIdentity>,
    #[cfg(windows)]
    resumed: bool,
}

pub type OutputReader = Box<dyn Read + Send>;

/// Opt-in native gate diagnostics. Never include executable arguments or output.
pub fn trace_process(event: &str, process_id: Option<u32>) {
    if std::env::var_os("WINBRIDGE_PROCESS_TRACE").as_deref() != Some(std::ffi::OsStr::new("1")) {
        return;
    }
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    eprintln!("process-trace at_ms={at} pid={process_id:?} {event}");
}

/// A spawn error may happen after OS process creation. Only failures before
/// creation authorize the caller to release resources without tree reconciliation.
#[derive(Debug)]
pub struct SpawnFailure {
    pub no_process_created: bool,
    error: io::Error,
}
impl From<io::Error> for SpawnFailure {
    fn from(error: io::Error) -> Self {
        Self {
            no_process_created: true,
            error,
        }
    }
}
impl std::fmt::Display for SpawnFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.error.fmt(f)
    }
}
impl std::error::Error for SpawnFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

/// Reject linked/reparse/special paths before accessing managed state or project files.
pub fn require_safe_path(path: &std::path::Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::Error::other("Filesystem path must be absolute"));
    }
    for ancestor in path.ancestors() {
        match std::fs::symlink_metadata(ancestor) {
            Ok(metadata) => {
                let mut linked = metadata.file_type().is_symlink();
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    linked |= metadata.file_attributes() & 0x400 != 0;
                }
                #[cfg(not(windows))]
                {
                    let _ = &mut linked;
                }
                if linked || !(metadata.is_dir() || metadata.is_file()) {
                    return Err(io::Error::other(format!(
                        "Linked/reparse/special path refused: {}",
                        ancestor.display()
                    )));
                }
                if metadata.is_file() {
                    require_single_link(ancestor)?;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(io::Error::new(
                    e.kind(),
                    format!("{}: {e}", ancestor.display()),
                ))
            }
        }
    }
    Ok(())
}

/// Stable identity of the opened file, independent of name and length.
pub fn file_identity(file: &std::fs::File) -> io::Result<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = file.metadata()?;
        Ok(format!("{}:{}", meta.dev(), meta.ino()))
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        let mut meta: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut meta) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(format!(
            "{}:{}:{}",
            meta.dwVolumeSerialNumber, meta.nFileIndexHigh, meta.nFileIndexLow
        ))
    }
}

/// Check syntax without touching a network path. Canonical Windows drive paths
/// use VerbatimDisk (`\\?\K:\...`), which is distinct from VerbatimUNC.
pub fn require_local_path_prefix(path: &std::path::Path) -> io::Result<()> {
    #[cfg(windows)]
    let local = matches!(
        path.components().next(),
        Some(std::path::Component::Prefix(prefix))
            if matches!(prefix.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_))
    );
    #[cfg(not(windows))]
    let local = !path.to_string_lossy().replace('\\', "/").starts_with("//");
    if !local {
        return Err(io::Error::other(
            "state/workspace directory must use a local disk path, not UNC/network or device storage",
        ));
    }
    Ok(())
}

pub fn require_local_disk(path: &std::path::Path) -> io::Result<()> {
    require_local_path_prefix(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumePathNameW};
        let mut parent = path;
        while !parent.exists() {
            parent = parent
                .parent()
                .ok_or_else(|| io::Error::other("local disk path has no existing parent"))?;
        }
        let canonical = std::fs::canonicalize(parent)?;
        let wide: Vec<u16> = canonical.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut root = vec![0u16; 32768];
        if unsafe { GetVolumePathNameW(wide.as_ptr(), root.as_mut_ptr(), root.len() as u32) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if unsafe { GetDriveTypeW(root.as_ptr()) } != 3 {
            return Err(io::Error::other("state/workspace directory must use a local fixed disk; network/shared/removable storage is unsupported"));
        }
    }
    #[cfg(unix)]
    {
        let mut parent = path;
        while !parent.exists() {
            parent = parent
                .parent()
                .ok_or_else(|| io::Error::other("local disk path has no existing parent"))?;
        }
        let canonical = std::fs::canonicalize(parent)?;
        let mounts = std::fs::read_to_string("/proc/mounts")?;
        for line in mounts.lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() > 2 && fields[2].contains("vmhgfs") && canonical.starts_with(fields[1])
            {
                return Err(io::Error::other(
                    "state/workspace directory cannot use VMware Shared Folders",
                ));
            }
        }
    }
    Ok(())
}

impl ManagedChild {
    /// Stable Win32 path for trusted absolute .exe commands with CRT argv.
    /// Process and Job membership are created together; no post-create assign
    /// gap or breakaway. Other Windows command forms use the existing adapter.
    pub fn prepare_atomic_executable(
        command: &ResolvedCommand,
        job_name: Option<&str>,
        domain: Option<&execution_domain::ExecutionDomain>,
    ) -> Result<(Self, OutputReader, OutputReader), SpawnFailure> {
        #[cfg(not(windows))]
        {
            Self::prepare_in_domain(command, job_name, domain)
        }
        #[cfg(windows)]
        {
            let job = windows::Job::new(job_name)?;
            let host = if job_name.is_some() {
                Some(windows::host_binding()?)
            } else {
                None
            };
            let (child, stdout, stderr) = windows_atomic::spawn(command, &job, domain)?;
            let mut owner = Self {
                child: RootChild::Atomic(child),
                job,
                identity: None,
                resumed: false,
            };
            if let (Some(name), Some((host_id, session_id))) = (job_name, host) {
                let RootChild::Atomic(child) = &owner.child else {
                    unreachable!()
                };
                let created = match child.creation_time() {
                    Ok(time) => time,
                    Err(error) => {
                        owner.close_unconfirmed();
                        return Err(SpawnFailure {
                            no_process_created: false,
                            error,
                        });
                    }
                };
                owner.identity = Some(process_identity::ProcessIdentity {
                    job_name: name.into(),
                    host_id,
                    session_id,
                    process_id: owner.id(),
                    creation_time: created,
                });
            }
            Ok((owner, stdout, stderr))
        }
    }
    pub fn spawn(
        command: &ResolvedCommand,
    ) -> Result<(Self, OutputReader, OutputReader), SpawnFailure> {
        let (mut child, stdout, stderr) = Self::prepare(command, None)?;
        child.resume().map_err(|error| SpawnFailure {
            no_process_created: false,
            error,
        })?;
        Ok((child, stdout, stderr))
    }
    /// Windows remains suspended until the caller commits PID and physical ownership.
    /// Unix is a development adapter and does not offer recoverable tree identity.
    pub fn prepare(
        command: &ResolvedCommand,
        job_name: Option<&str>,
    ) -> Result<(Self, OutputReader, OutputReader), SpawnFailure> {
        Self::prepare_in_domain(command, job_name, None)
    }
    pub fn prepare_in_domain(
        command: &ResolvedCommand,
        job_name: Option<&str>,
        domain: Option<&execution_domain::ExecutionDomain>,
    ) -> Result<(Self, OutputReader, OutputReader), SpawnFailure> {
        trace_process("prepare.begin", None);
        #[cfg(not(windows))]
        let _ = (job_name, domain);
        let mut builder = Command::new(&command.executable);
        builder
            .args(&command.arguments)
            .current_dir(&command.working_directory)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            builder.process_group(0);
        }
        #[cfg(windows)]
        let (job, host) = {
            use std::os::windows::process::CommandExt;
            use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED};
            // No user code runs before the process belongs to the worker's Job Object.
            builder.creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW);
            let host = if job_name.is_some() {
                trace_process("host-binding.begin", None);
                Some(windows::host_binding()?)
            } else {
                None
            };
            trace_process("job-create.begin", None);
            let job = windows::Job::new(job_name)?;
            trace_process("job-create.complete", None);
            (job, host)
        };
        trace_process("os-spawn.begin", None);
        let child = builder.spawn()?;
        trace_process("os-spawn.complete", Some(child.id()));
        #[cfg(windows)]
        if let Err(error) = domain
            .map_or(Ok(()), |domain| domain.job.assign(&child))
            .and_then(|_| job.assign(&child))
        {
            let mut child = child;
            let _ = child.kill();
            let _ = child.wait();
            return Err(SpawnFailure {
                no_process_created: false,
                error,
            });
        }
        // Own the tree before any further fallible pipe setup. An early return
        // must never drop a bare Child (which does not terminate its process).
        let mut owner = Self {
            child: RootChild::Standard(child),
            #[cfg(windows)]
            job,
            #[cfg(windows)]
            identity: None,
            #[cfg(windows)]
            resumed: false,
        };
        trace_process("process-owned", Some(owner.id()));
        #[cfg(windows)]
        if let (Some(name), Some((host_id, session_id))) = (job_name, host) {
            owner.identity = Some(process_identity::ProcessIdentity {
                job_name: name.into(),
                host_id,
                session_id,
                process_id: owner.id(),
                creation_time: windows::creation_time(owner.child.standard()).map_err(|error| {
                    SpawnFailure {
                        no_process_created: false,
                        error,
                    }
                })?,
            });
        }
        trace_process("identity.complete", Some(owner.id()));
        let stdout =
            Box::new(
                owner
                    .child
                    .standard()
                    .stdout
                    .take()
                    .ok_or_else(|| SpawnFailure {
                        no_process_created: false,
                        error: io::Error::other("stdout pipe missing"),
                    })?,
            );
        let stderr =
            Box::new(
                owner
                    .child
                    .standard()
                    .stderr
                    .take()
                    .ok_or_else(|| SpawnFailure {
                        no_process_created: false,
                        error: io::Error::other("stderr pipe missing"),
                    })?,
            );
        trace_process("prepare.complete", Some(owner.id()));
        Ok((owner, stdout, stderr))
    }

    pub fn identity(&self) -> Option<&process_identity::ProcessIdentity> {
        #[cfg(windows)]
        {
            self.identity.as_ref()
        }
        #[cfg(not(windows))]
        {
            None
        }
    }
    pub fn resume(&mut self) -> io::Result<()> {
        #[cfg(windows)]
        if !self.resumed {
            match &mut self.child {
                RootChild::Standard(child) => self.job.resume(child)?,
                RootChild::Atomic(child) => child.resume()?,
            }
            self.resumed = true;
        }
        Ok(())
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }
    pub fn terminate_tree(&mut self) -> io::Result<()> {
        #[cfg(windows)]
        {
            self.job.terminate()
        }
        #[cfg(unix)]
        {
            // Negative PID selects the process group created before exec.
            let result = unsafe { libc::kill(-(self.child.id() as i32), libc::SIGKILL) };
            if result != 0 && io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH) {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }
    }
    pub fn tree_is_empty(&self) -> io::Result<bool> {
        #[cfg(windows)]
        {
            self.job.is_empty()
        }
        #[cfg(unix)]
        {
            Ok(true)
        } // SIGKILL plus joined pipe readers and reaped child is the portable test adapter.
    }

    /// Cumulative kernel/user CPU in 100ns ticks and active/total process
    /// counts for this exact owned Job, including its exited descendants.
    #[cfg(windows)]
    pub fn tree_cpu_ticks(&self) -> io::Result<(u64, u64, u32, u32)> {
        let info = self.job.accounting()?;
        let read = |ticks| {
            u64::try_from(ticks).map_err(|_| io::Error::other("Invalid negative Windows Job CPU"))
        };
        Ok((
            read(info.TotalKernelTime)?,
            read(info.TotalUserTime)?,
            info.ActiveProcesses,
            info.TotalProcesses,
        ))
    }

    /// Release owned handles after cleanup became indeterminate, without an
    /// unbounded wait in Drop. This does not prove process/tree exit. The caller
    /// must retain its durable barrier and reconcile the saved physical identity.
    pub fn close_unconfirmed(self) {
        let mut owned = std::mem::ManuallyDrop::new(self);
        let _ = owned.terminate_tree();
        // SAFETY: take each resource-owning field exactly once. ManuallyDrop
        // suppresses the original destructor; no original field is accessed
        // after the extracted resources are dropped.
        let mut child = unsafe { std::ptr::read(&owned.child) };
        // Closing this owned Windows Job also requests kill-on-close. No PID or
        // foreign Job is opened for termination, and no breakaway is requested.
        #[cfg(windows)]
        {
            let job = unsafe { std::ptr::read(&owned.job) };
            let identity = unsafe { std::ptr::read(&owned.identity) };
            drop(identity);
            drop(job);
        }
        let _ = child.try_wait();
        // Child::drop closes handles without waiting; ManagedChild::drop never runs.
        drop(child);
    }
}

impl Drop for ManagedChild {
    fn drop(&mut self) {
        let _ = self.terminate_tree();
        let _ = self.child.wait();
    }
}

/// Check regular-file hard links on the real filesystem, including NTFS.
pub fn require_single_link(path: &std::path::Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
            FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        };
        // Path classification needs metadata, not file data. GENERIC_READ would
        // conflict with an otherwise legitimate FileShare::None cache lease.
        let file = std::fs::OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("Linked/reparse/non-file path refused"));
        }
        require_single_link_handle(&file)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        require_single_link_count(std::fs::symlink_metadata(path)?.nlink())?;
    }
    Ok(())
}

/// Check the exact opened file, including handles opened only for attributes.
/// This does not reopen a locked file for data access or grant any write/lease.
pub fn require_single_link_handle(file: &std::fs::File) -> io::Result<()> {
    #[cfg(windows)]
    let links = {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        let mut information: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut information) } == 0 {
            return Err(io::Error::last_os_error());
        }
        u64::from(information.nNumberOfLinks)
    };
    #[cfg(unix)]
    let links = {
        use std::os::unix::fs::MetadataExt;
        file.metadata()?.nlink()
    };
    require_single_link_count(links)
}

fn require_single_link_count(links: u64) -> io::Result<()> {
    match links {
        // SQLite can unlink a WAL between opening the guard's attribute handle
        // and querying it. This remains a refusal for the opened file; callers
        // validating an optional path may then revalidate the whole path.
        0 => Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Regular file is unlinked (link count 0)",
        )),
        1 => Ok(()),
        _ => Err(io::Error::other(format!(
            "Hard-linked regular file refused (link count {links})"
        ))),
    }
}
