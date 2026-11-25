//! Infrastructure is outside the specified worker domain, never a breakaway task.
use crate::execution_domain::ExecutionDomain;
use std::{
    fs::File,
    io,
    path::Path,
    process::{Child, Command, Stdio},
};
pub use winbridge_protocol::update::SupervisorProcess as ProcessStamp;

/// CPU time accumulated by the calling thread, in (kernel, user) order.
#[cfg(windows)]
pub fn current_thread_cpu_time() -> io::Result<(std::time::Duration, std::time::Duration)> {
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::Threading::{GetCurrentThread, GetThreadTimes},
    };
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // The pseudo-handle belongs to this thread and requires no close.
    if unsafe {
        GetThreadTimes(
            GetCurrentThread(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let duration = |value: FILETIME| {
        let ticks = (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime);
        std::time::Duration::new(ticks / 10_000_000, (ticks % 10_000_000) as u32 * 100)
    };
    Ok((duration(kernel), duration(user)))
}

/// A handle to the exact live Windows process, retained across shutdown. A PID
/// lookup after exit cannot recreate this capability or prove the old exit.
pub struct PinnedProcess {
    #[cfg(windows)]
    handle: std::os::windows::io::OwnedHandle,
    identity: ProcessStamp,
}
impl PinnedProcess {
    pub fn live(expected: &ProcessStamp) -> io::Result<Self> {
        #[cfg(windows)]
        {
            use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
            use windows_sys::Win32::{
                Foundation::FILETIME,
                System::Threading::{
                    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
                    PROCESS_SYNCHRONIZE,
                },
            };
            let raw = unsafe {
                OpenProcess(
                    PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                    0,
                    expected.process_id,
                )
            };
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
            let (mut born, mut exit, mut kernel, mut user): (
                FILETIME,
                FILETIME,
                FILETIME,
                FILETIME,
            ) = unsafe { std::mem::zeroed() };
            if unsafe {
                GetProcessTimes(
                    handle.as_raw_handle(),
                    &mut born,
                    &mut exit,
                    &mut kernel,
                    &mut user,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            let (host_id, session_id) =
                crate::windows::host_binding_for_process(expected.process_id)?;
            let identity = ProcessStamp {
                process_id: expected.process_id,
                birth: (((born.dwHighDateTime as u64) << 32) | born.dwLowDateTime as u64)
                    .to_string(),
                host_id,
                session_id,
            };
            if identity != *expected {
                return Err(io::Error::other(
                    "Exact process birth/host/session differs; no shutdown pin",
                ));
            }
            let pin = Self { handle, identity };
            pin.require_live()?;
            Ok(pin)
        }
        #[cfg(not(windows))]
        {
            let _ = expected;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Exact shutdown process pin requires Windows",
            ))
        }
    }
    pub fn identity(&self) -> &ProcessStamp {
        &self.identity
    }
    /// Observe the image name through this ORIGINAL process handle. This is
    /// neither a mapped-file identity/hash nor installation or exit authority.
    /// Callers separately verify their runtime/file pins and compiled session.
    pub fn image_path(&self) -> io::Result<std::path::PathBuf> {
        #[cfg(windows)]
        {
            self.require_live()?;
            use std::os::windows::{ffi::OsStringExt, io::AsRawHandle};
            use windows_sys::Win32::System::Threading::QueryFullProcessImageNameW;
            let mut buffer = [0u16; 32768];
            let mut length = buffer.len() as u32;
            if unsafe {
                QueryFullProcessImageNameW(
                    self.handle.as_raw_handle(),
                    0,
                    buffer.as_mut_ptr(),
                    &mut length,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            if length == 0 || length as usize >= buffer.len() {
                return Err(io::Error::other("Pinned process image name length invalid"));
            }
            let path =
                std::path::PathBuf::from(std::ffi::OsString::from_wide(&buffer[..length as usize]));
            self.require_live()?;
            Ok(path)
        }
        #[cfg(not(windows))]
        {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Exact process image observation requires Windows",
            ))
        }
    }
    pub fn require_live(&self) -> io::Result<()> {
        if self.exited()? {
            Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Pinned process has exited",
            ))
        } else {
            Ok(())
        }
    }
    /// Query-only membership in an existing Job. Never create a Job, retain a
    /// child-side Job handle, alter limits, or infer ownership from its name.
    pub fn require_job_membership(&self, name: &str) -> io::Result<()> {
        if !self.job_membership(name)? {
            return Err(io::Error::other(
                "Pinned process is outside the original activation Job",
            ));
        }
        Ok(())
    }
    /// Negative membership in a specific EXISTING Job. This is a live kernel
    /// observation only, never a spawn grant. Missing/denied Jobs, unsupported
    /// platforms and process exit remain errors, not evidence of exclusion.
    pub fn require_outside_job(&self, name: &str) -> io::Result<()> {
        if self.job_membership(name)? {
            return Err(io::Error::other(
                "Pinned process is inside the excluded Job",
            ));
        }
        Ok(())
    }
    fn job_membership(&self, name: &str) -> io::Result<bool> {
        self.require_live()?;
        #[cfg(windows)]
        {
            use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
            use windows_sys::Win32::System::{
                JobObjects::{IsProcessInJob, OpenJobObjectW},
                SystemServices::JOB_OBJECT_QUERY,
            };
            let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
            if name.is_empty() || name.contains('\0') {
                return Err(io::Error::other("Invalid Job observation name"));
            }
            let raw = unsafe { OpenJobObjectW(JOB_OBJECT_QUERY, 0, wide.as_ptr()) };
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = unsafe { OwnedHandle::from_raw_handle(raw) };
            let mut member = 0;
            if unsafe {
                IsProcessInJob(
                    self.handle.as_raw_handle(),
                    job.as_raw_handle(),
                    &mut member,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            drop(job);
            self.require_live()?;
            Ok(member != 0)
        }
        #[cfg(not(windows))]
        {
            let _ = name;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Exact Job membership requires Windows",
            ))
        }
    }
    /// Only the retained kernel object decides this result. Access denied and
    /// an invalid wait never become positive evidence of exit.
    pub fn exited(&self) -> io::Result<bool> {
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::{
                Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
                System::Threading::WaitForSingleObject,
            };
            match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), 0) } {
                WAIT_OBJECT_0 => Ok(true),
                WAIT_TIMEOUT => Ok(false),
                _ => Err(io::Error::last_os_error()),
            }
        }
        #[cfg(not(windows))]
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Exact shutdown process wait requires Windows",
        ))
    }
    /// Blocking kernel wait on this SAME object. Run on a bounded owner/blocking
    /// thread, never an executor thread. No PID lookup or polling is performed.
    pub fn wait_for_exit(&self) -> io::Result<()> {
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::{
                Foundation::WAIT_OBJECT_0,
                System::Threading::{WaitForSingleObject, INFINITE},
            };
            if unsafe { WaitForSingleObject(self.handle.as_raw_handle(), INFINITE) }
                == WAIT_OBJECT_0
            {
                Ok(())
            } else {
                Err(io::Error::last_os_error())
            }
        }
        #[cfg(not(windows))]
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Exact kernel exit wait requires Windows",
        ))
    }
}

pub fn stamp(pid: u32) -> io::Result<ProcessStamp> {
    #[cfg(windows)]
    {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        use windows_sys::Win32::{
            Foundation::{FILETIME, WAIT_OBJECT_0, WAIT_TIMEOUT},
            System::Threading::{
                GetProcessTimes, OpenProcess, WaitForSingleObject,
                PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
            },
        };
        let raw = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                0,
                pid,
            )
        };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let h = unsafe { OwnedHandle::from_raw_handle(raw) };
        match unsafe { WaitForSingleObject(h.as_raw_handle(), 0) } {
            WAIT_TIMEOUT => {}
            WAIT_OBJECT_0 => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "Infrastructure process exited",
                ))
            }
            _ => return Err(io::Error::last_os_error()),
        }
        let (mut born, mut exit, mut kernel, mut user): (FILETIME, FILETIME, FILETIME, FILETIME) =
            unsafe { std::mem::zeroed() };
        if unsafe {
            GetProcessTimes(
                h.as_raw_handle(),
                &mut born,
                &mut exit,
                &mut kernel,
                &mut user,
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        let (host, session) = crate::windows::host_binding_for_process(pid)?;
        Ok(ProcessStamp {
            process_id: pid,
            birth: (((born.dwHighDateTime as u64) << 32) | born.dwLowDateTime as u64).to_string(),
            host_id: host,
            session_id: session,
        })
    }
    #[cfg(target_os = "linux")]
    {
        use sha2::{Digest, Sha256};
        let value = std::fs::read_to_string(format!("/proc/{pid}/stat"))?;
        let fields = value
            .rsplit_once(')')
            .ok_or_else(|| io::Error::other("Process stat missing"))?
            .1
            .split_whitespace()
            .collect::<Vec<_>>();
        if fields.first().is_some_and(|s| matches!(*s, "Z" | "X")) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Infrastructure process exited",
            ));
        }
        let birth = fields
            .get(19)
            .ok_or_else(|| io::Error::other("Process birth missing"))?
            .to_string();
        let session_id = fields
            .get(3)
            .ok_or_else(|| io::Error::other("Process session missing"))?
            .parse()
            .map_err(io::Error::other)?;
        let boot = std::fs::read("/proc/sys/kernel/random/boot_id")?;
        Ok(ProcessStamp {
            process_id: pid,
            birth,
            host_id: format!("{:x}", Sha256::digest(boot)),
            session_id,
        })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = pid;
        Err(io::Error::other(
            "Infrastructure process identity unsupported",
        ))
    }
}
pub fn matches(expected: &ProcessStamp) -> io::Result<bool> {
    Ok(stamp(expected.process_id)? == *expected)
}

/// A missing or reused PID is distinct from an access or observation error.
#[cfg(windows)]
pub fn require_process_gone(expected: &ProcessStamp) -> io::Result<()> {
    use windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER;
    if expected.process_id == 0 {
        return Err(io::Error::other("Invalid original process ID"));
    }
    match stamp(expected.process_id) {
        Ok(observed)
            if observed.host_id == expected.host_id && observed.birth != expected.birth =>
        {
            Ok(())
        }
        Ok(_) => Err(io::Error::other("Original process is still running")),
        Err(error)
            if error.kind() == io::ErrorKind::NotFound
                || error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) =>
        {
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            require_process_gone_after_denied(expected, error)
        }
        Err(error) => Err(error),
    }
}

#[cfg(windows)]
fn require_process_gone_after_denied(expected: &ProcessStamp, error: io::Error) -> io::Result<()> {
    use windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER;
    // A reused PID can belong to a service which permits a limited identity
    // query but denies SYNCHRONIZE. This only proves absence of the saved
    // process; it never grants a handle or authority over the new process.
    if expected.process_id == 0
        || expected
            .birth
            .parse::<u64>()
            .ok()
            .filter(|b| *b > 0 && b.to_string() == expected.birth)
            .is_none()
    {
        return Err(io::Error::other("Invalid original process identity"));
    }
    let (host, _) = crate::windows::host_binding()?;
    if host != expected.host_id {
        return Err(io::Error::other("Original process belongs to another host"));
    }
    match query_process_birth(expected.process_id) {
        Ok(birth) if birth != expected.birth => Ok(()),
        Ok(_) => Err(error), // The same birth is never proof of exit.
        Err(query_error)
            if query_error.kind() == io::ErrorKind::NotFound
                || query_error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) =>
        {
            Ok(())
        }
        Err(query_error) if query_error.kind() == io::ErrorKind::PermissionDenied => {
            let own_birth = query_process_birth(std::process::id())?
                .parse::<u64>()
                .map_err(|_| io::Error::other("Invalid self process birth"))?;
            match crate::process_snapshot::birth(expected.process_id, own_birth) {
                Ok(None) => Ok(()),
                Ok(Some(birth)) if birth.to_string() != expected.birth => Ok(()),
                Ok(Some(_)) => Err(error),
                Err(snapshot_error) => Err(io::Error::other(format!(
                    "Original process PID {} cannot be checked: wait query: {error}; limited identity query: {query_error}; system snapshot: {snapshot_error}",
                    expected.process_id
                ))),
            }
        }
        Err(query_error) => Err(query_error),
    }
}

#[cfg(windows)]
fn query_process_birth(pid: u32) -> io::Result<String> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    };
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    let (mut birth, mut exit, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    if unsafe {
        GetProcessTimes(
            handle.as_raw_handle(),
            &mut birth,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let birth = (u64::from(birth.dwHighDateTime) << 32) | u64::from(birth.dwLowDateTime);
    if birth == 0 {
        return Err(io::Error::other("Process creation time is missing"));
    }
    Ok(birth.to_string())
}
pub fn require_parent_outside(domain: Option<&ExecutionDomain>) -> io::Result<()> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        let domain = domain.ok_or_else(|| {
            io::Error::other("Worker execution domain required for infrastructure launch")
        })?;
        if domain.job.contains(unsafe { GetCurrentProcess() })? {
            return Err(io::Error::other(
                "Infrastructure launch from a managed worker domain is forbidden",
            ));
        }
    }
    #[cfg(not(windows))]
    let _ = domain;
    Ok(())
}
/// Uncommitted children are killed on drop. Detach before sending handoff, never
/// after its ACK: a lost ACK must not kill an accepted independent supervisor.
pub struct InfrastructureChild {
    child: Option<Child>,
    kill_on_drop: bool,
    pub identity: ProcessStamp,
}
impl InfrastructureChild {
    pub fn spawn(
        image: &Path,
        args: &[String],
        cwd: &Path,
        stdout: File,
        stderr: File,
        domain: Option<&ExecutionDomain>,
    ) -> io::Result<Self> {
        require_parent_outside(domain)?;
        let owner = Self::spawn_process(image, args, cwd, stdout, stderr)?;
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            if domain
                .unwrap()
                .job
                .contains(owner.child.as_ref().unwrap().as_raw_handle())?
            {
                return Err(io::Error::other(
                    "Infrastructure inherited the worker execution domain",
                ));
            }
        }
        Ok(owner)
    }
    /// Trusted keeper primitive: query two EXISTING Jobs before and after the
    /// sole CreateProcess call. No breakaway, Job creation or limit changes.
    #[cfg(windows)]
    pub fn spawn_excluding_jobs(
        parent: &PinnedProcess,
        excluded: [&str; 2],
        image: &Path,
        args: &[String],
        cwd: &Path,
        outputs: [File; 2],
    ) -> io::Result<Self> {
        if parent.identity().process_id != std::process::id()
            || excluded[0] == excluded[1]
            || excluded.iter().any(|name| {
                name.is_empty() || name.len() > 1024 || name.chars().any(char::is_control)
            })
        {
            return Err(io::Error::other(
                "Keeper parent or excluded Job identities changed",
            ));
        }
        for name in excluded {
            parent.require_outside_job(name)?;
        }
        crate::require_safe_path(cwd)?;
        crate::require_local_disk(cwd)?;
        let [stdout, stderr] = outputs;
        let owner = Self::spawn_process(image, args, cwd, stdout, stderr)?;
        let child = PinnedProcess::live(&owner.identity)?;
        for name in excluded {
            parent.require_outside_job(name)?;
            child.require_outside_job(name)?;
        }
        Ok(owner)
    }
    fn spawn_process(
        image: &Path,
        args: &[String],
        cwd: &Path,
        stdout: File,
        stderr: File,
    ) -> io::Result<Self> {
        crate::require_safe_path(image)?;
        crate::require_local_disk(image)?;
        let mut command = Command::new(image);
        command
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(stderr);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let mut child = command.spawn()?;
        let identity = match stamp(child.id()) {
            Ok(v) => v,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        Ok(Self {
            child: Some(child),
            identity,
            kill_on_drop: true,
        })
    }
    pub fn detached(&mut self) {
        self.kill_on_drop = false;
    }
    /// Query the SAME owned child handle; no PID lookup or inferred exit.
    pub fn try_wait(&mut self) -> io::Result<Option<std::process::ExitStatus>> {
        self.child.as_mut().unwrap().try_wait()
    }
    pub fn exited(&mut self) -> io::Result<bool> {
        Ok(self.try_wait()?.is_some())
    }
}
impl Drop for InfrastructureChild {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            if self.kill_on_drop {
                let _ = child.kill();
                let _ = child.wait();
            } else {
                #[cfg(unix)]
                {
                    let _ = std::thread::Builder::new()
                        .name("infrastructure-reaper".into())
                        .spawn(move || {
                            let _ = child.wait();
                        });
                }
                #[cfg(not(unix))]
                drop(child);
            }
        }
    }
}

/// Readonly environment observation, never authorization to leave a Job.
pub fn job_observation(expected: &ProcessStamp) -> io::Result<Option<bool>> {
    if !matches(expected)? {
        return Err(io::Error::other(
            "Process identity changed before Job observation",
        ));
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        use windows_sys::Win32::System::{
            JobObjects::IsProcessInJob,
            Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
        };
        let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, expected.process_id) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let h = unsafe { OwnedHandle::from_raw_handle(raw) };
        let mut member = 0;
        if unsafe { IsProcessInJob(h.as_raw_handle(), std::ptr::null_mut(), &mut member) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if !matches(expected)? {
            return Err(io::Error::other(
                "Process identity changed during Job observation",
            ));
        }
        Ok(Some(member != 0))
    }
    #[cfg(not(windows))]
    {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_identity_rejects_a_reused_or_forged_birth() {
        let current = stamp(std::process::id()).unwrap();
        assert!(matches(&current).unwrap());
        let mut wrong = current.clone();
        wrong.birth.push('0');
        assert!(!matches(&wrong).unwrap());
    }
    #[cfg(not(windows))]
    #[test]
    fn windows_process_pin_never_claims_exit_on_an_unsupported_platform() {
        assert!(PinnedProcess::live(&stamp(std::process::id()).unwrap()).is_err());
        let pin = PinnedProcess {
            identity: stamp(std::process::id()).unwrap(),
        };
        assert!(pin.require_outside_job("unsupported").is_err());
        assert!(pin.require_job_membership("unsupported").is_err());
        assert_eq!(
            pin.image_path().unwrap_err().kind(),
            io::ErrorKind::Unsupported
        );
    }
    #[cfg(windows)]
    #[test]
    fn limited_birth_query_distinguishes_reused_pid_without_granting_process_custody() {
        let original = stamp(std::process::id()).unwrap();
        assert_eq!(
            query_process_birth(original.process_id).unwrap(),
            original.birth
        );
        let denied = || io::Error::from(io::ErrorKind::PermissionDenied);
        assert!(require_process_gone_after_denied(&original, denied()).is_err());
        let mut reused = original.clone();
        reused.birth = (original.birth.parse::<u64>().unwrap() - 1).to_string();
        require_process_gone_after_denied(&reused, denied()).unwrap();
        reused.host_id = "wrong-host".into();
        assert!(require_process_gone_after_denied(&reused, denied()).is_err());
        reused = original.clone();
        reused.birth = "unknown".into();
        assert!(require_process_gone_after_denied(&reused, denied()).is_err());
        reused.birth = "0".into();
        assert!(require_process_gone_after_denied(&reused, denied()).is_err());
        reused = original;
        reused.process_id = 0;
        assert!(require_process_gone_after_denied(&reused, denied()).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn pinned_process_image_name_uses_its_original_live_handle() {
        let identity = stamp(std::process::id()).unwrap();
        let pin = PinnedProcess::live(&identity).unwrap();
        assert_eq!(
            pin.image_path().unwrap().canonicalize().unwrap(),
            std::env::current_exe().unwrap().canonicalize().unwrap()
        );
        assert_eq!(pin.identity(), &identity);
        pin.require_live().unwrap();
    }
    #[cfg(windows)]
    #[test]
    fn pinned_process_requires_exact_live_identity_and_observes_owned_exit() {
        use std::time::{Duration, Instant};
        let root = tempfile::tempdir().unwrap();
        let command = winbridge_protocol::ResolvedCommand {
            executable: std::env::current_exe().unwrap().to_str().unwrap().into(),
            arguments: vec![
                "--exact".into(),
                "infrastructure::tests::unconfirmed_lifetime_helper".into(),
                "--ignored".into(),
            ],
            working_directory: root.path().to_str().unwrap().into(),
            timeout_ms: 10000,
        };
        // Membership needs a known existing Job name. prepare(None) creates an
        // unnamed Job and intentionally exposes no recoverable ProcessIdentity.
        let job_name = format!(
            "Global\\WinBridge-ProcessPinTest-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let (mut child, _out, _err) =
            crate::ManagedChild::prepare(&command, Some(&job_name)).unwrap();
        let identity = stamp(child.id()).unwrap();
        for field in ["birth", "host", "session"] {
            let mut wrong = identity.clone();
            match field {
                "birth" => wrong.birth.push('0'),
                "host" => wrong.host_id = "0".repeat(64),
                _ => wrong.session_id = wrong.session_id.wrapping_add(1),
            }
            assert!(PinnedProcess::live(&wrong).is_err(), "{field}");
        }
        let pin = PinnedProcess::live(&identity).unwrap();
        assert_eq!(pin.identity(), &identity);
        assert!(!pin.exited().unwrap());
        let job = child.identity().unwrap().job_name.clone();
        pin.require_job_membership(&job).unwrap();
        assert!(pin.require_outside_job(&job).is_err());
        assert!(pin
            .require_job_membership(&format!(
                "Global\\WinBridge-Missing-{}-{}",
                identity.process_id, identity.birth
            ))
            .is_err());
        assert!(pin
            .require_outside_job(&format!(
                "Global\\WinBridge-Missing-{}-{}",
                identity.process_id, identity.birth
            ))
            .is_err());
        for invalid in ["", "invalid\0job"] {
            assert!(pin.require_outside_job(invalid).is_err());
        }
        let parent = PinnedProcess::live(&stamp(std::process::id()).unwrap()).unwrap();
        parent.require_outside_job(&job).unwrap();
        assert!(parent.require_job_membership(&job).is_err());
        // Query failure does not alter the original membership or limits.
        pin.require_job_membership(&job).unwrap();
        child.resume().unwrap();
        pin.require_live().unwrap();
        child.terminate_tree().unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while !pin.exited().unwrap() {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(pin.require_live().is_err());
        assert!(
            pin.require_outside_job(&job).is_err(),
            "An exited pin is not outside-job evidence"
        );
        assert!(PinnedProcess::live(&identity).is_err());
        while child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    #[cfg(windows)]
    #[test]
    fn keeper_launch_requires_two_existing_jobs_and_an_exact_local_parent() {
        use std::time::{Duration, Instant};
        let root = tempfile::tempdir().unwrap();
        let exe = std::env::current_exe().unwrap();
        let args = vec![
            "--exact".into(),
            "infrastructure::tests::unconfirmed_lifetime_helper".into(),
            "--ignored".into(),
            "--test-threads=1".into(),
        ];
        let command = winbridge_protocol::ResolvedCommand {
            executable: exe.to_str().unwrap().into(),
            arguments: args.clone(),
            working_directory: root.path().to_str().unwrap().into(),
            timeout_ms: 10000,
        };
        let jobs = [
            format!(
                "Local\\WinBridge-Exclude-A-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ),
            format!(
                "Local\\WinBridge-Exclude-B-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ),
        ];
        let (a, _ao, _ae) = crate::ManagedChild::prepare(&command, Some(&jobs[0])).unwrap();
        let (b, _bo, _be) = crate::ManagedChild::prepare(&command, Some(&jobs[1])).unwrap();
        let parent = PinnedProcess::live(&stamp(std::process::id()).unwrap()).unwrap();
        let foreign = PinnedProcess::live(&stamp(a.id()).unwrap()).unwrap();
        let second = PinnedProcess::live(&stamp(b.id()).unwrap()).unwrap();
        let mut outputs_id = 0;
        let mut outputs = || {
            outputs_id += 1;
            [
                File::create(root.path().join(format!("{outputs_id}.out"))).unwrap(),
                File::create(root.path().join(format!("{outputs_id}.err"))).unwrap(),
            ]
        };
        assert!(InfrastructureChild::spawn_excluding_jobs(
            &foreign,
            [&jobs[0], &jobs[1]],
            &exe,
            &args,
            root.path(),
            outputs()
        )
        .is_err());
        assert!(InfrastructureChild::spawn_excluding_jobs(
            &parent,
            [&jobs[0], &jobs[0]],
            &exe,
            &args,
            root.path(),
            outputs()
        )
        .is_err());
        let missing = format!(
            "Local\\WinBridge-Missing-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        assert!(InfrastructureChild::spawn_excluding_jobs(
            &parent,
            [&jobs[0], &missing],
            &exe,
            &args,
            root.path(),
            outputs()
        )
        .is_err());
        let child = InfrastructureChild::spawn_excluding_jobs(
            &parent,
            [&jobs[0], &jobs[1]],
            &exe,
            &args,
            root.path(),
            outputs(),
        )
        .unwrap();
        let pin = PinnedProcess::live(&child.identity).unwrap();
        pin.require_outside_job(&jobs[0]).unwrap();
        pin.require_outside_job(&jobs[1]).unwrap();
        let waiting = std::sync::Arc::new(pin);
        let same = std::sync::Arc::clone(&waiting);
        let (sent, received) = std::sync::mpsc::channel();
        let waiter = std::thread::spawn(move || sent.send(same.wait_for_exit()).unwrap());
        assert!(
            matches!(
                received.recv_timeout(Duration::from_millis(60)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ),
            "Kernel exit wait returned while the original process was still live"
        );
        drop(child); // Still owned: only the caller may later detach before start.
        received
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        waiter.join().unwrap();
        assert!(waiting.exited().unwrap());
        a.close_unconfirmed();
        b.close_unconfirmed();
        // Both helper roots were suspended throughout and could not create a
        // descendant. Confirm their exact kernel objects exited after Job close.
        let deadline = Instant::now() + Duration::from_secs(5);
        for pin in [foreign, second] {
            while !pin.exited().unwrap() {
                assert!(
                    Instant::now() < deadline,
                    "Excluded Job helper exit unconfirmed"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
    #[test]
    fn unconfirmed_owned_cleanup_does_not_wait_for_process_lifetime() {
        use std::time::{Duration, Instant};
        let root = tempfile::tempdir().unwrap();
        let command = winbridge_protocol::ResolvedCommand {
            executable: std::env::current_exe().unwrap().to_str().unwrap().into(),
            arguments: [
                "--exact",
                "infrastructure::tests::unconfirmed_lifetime_helper",
                "--ignored",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            working_directory: root.path().to_str().unwrap().into(),
            timeout_ms: 1000,
        };
        let (child, _stdout, _stderr) = crate::ManagedChild::prepare(&command, None).unwrap();
        let identity = stamp(child.id()).unwrap();
        let at = Instant::now();
        child.close_unconfirmed();
        assert!(at.elapsed() < Duration::from_secs(2));
        let until = Instant::now() + Duration::from_secs(5);
        while matches(&identity).unwrap_or(false) {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    #[test]
    #[ignore = "Owned process lifetime fixture"]
    fn unconfirmed_lifetime_helper() {
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
    #[cfg(windows)]
    #[test]
    fn managed_domain_cannot_launch_infrastructure() {
        use crate::{ManagedChild, OutputReader};
        use winbridge_protocol::ResolvedCommand;
        let dir = tempfile::tempdir().unwrap();
        let owner = format!("00000000-0000-4000-8000-{:012x}", std::process::id());
        let identity = ExecutionDomain::identity_for(dir.path().to_str().unwrap(), &owner)
            .unwrap()
            .unwrap();
        let domain = ExecutionDomain::open(&identity).unwrap();
        std::fs::write(
            dir.path().join("domain.json"),
            serde_json::to_vec(&identity).unwrap(),
        )
        .unwrap();
        let cmd = ResolvedCommand {
            executable: std::env::current_exe().unwrap().to_str().unwrap().into(),
            arguments: vec![
                "--exact".into(),
                "infrastructure::tests::domain_helper".into(),
                "--ignored".into(),
                "--nocapture".into(),
            ],
            working_directory: dir.path().to_str().unwrap().into(),
            timeout_ms: 10000,
        };
        let (mut child, out, err) =
            ManagedChild::prepare_in_domain(&cmd, None, Some(&domain)).unwrap();
        let drain = |mut r: OutputReader| {
            std::thread::spawn(move || {
                let mut b = Vec::new();
                let _ = std::io::Read::read_to_end(&mut r, &mut b);
                b
            })
        };
        let stdout = drain(out);
        let stderr = drain(err);
        child.resume().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some(exit) = child.try_wait().unwrap() {
                assert_eq!(exit.code(), Some(43));
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = stdout.join();
        let _ = stderr.join();
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "Owned managed-domain helper"]
    fn domain_helper() {
        let identity = serde_json::from_slice(
            &std::fs::read(std::env::current_dir().unwrap().join("domain.json")).unwrap(),
        )
        .unwrap();
        let domain = ExecutionDomain::open(&identity).unwrap();
        assert!(require_parent_outside(Some(&domain)).is_err());
        std::process::exit(43);
    }
}
