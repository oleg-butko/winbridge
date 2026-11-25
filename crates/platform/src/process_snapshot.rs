//! Read-only PID/birth observations. A snapshot never grants process custody.
use std::{collections::BTreeMap, io};

// SYSTEM_PROCESS_INFORMATION's CreateTime prefix follows the Windows layout
// used by golang.org/x/sys/windows (types_windows.go).
// Decode only integer fields, never kernel-provided pointers. Runtime callers
// must verify the layout against their own exact process birth before use.
fn decode(bytes: &[u8], pointer_bytes: usize) -> io::Result<BTreeMap<u32, u64>> {
    let pid_offset = match pointer_bytes {
        8 => 80,
        4 => 68,
        _ => return Err(io::Error::other("Unsupported process snapshot layout")),
    };
    let header = pid_offset + pointer_bytes;
    let invalid = || io::Error::other("Invalid or incomplete system process snapshot");
    let mut rows = BTreeMap::new();
    let mut offset = 0;
    loop {
        let row = bytes.get(offset..).ok_or_else(invalid)?;
        if row.len() < header {
            return Err(invalid());
        }
        let next = u32::from_le_bytes(row[..4].try_into().unwrap()) as usize;
        let birth = u64::from_le_bytes(row[32..40].try_into().unwrap());
        let pid = if pointer_bytes == 8 {
            u64::from_le_bytes(row[pid_offset..header].try_into().unwrap())
        } else {
            u64::from(u32::from_le_bytes(
                row[pid_offset..header].try_into().unwrap(),
            ))
        };
        let pid = u32::try_from(pid).map_err(|_| invalid())?;
        if birth > i64::MAX as u64 || rows.insert(pid, birth).is_some() {
            return Err(invalid());
        }
        if next == 0 {
            return Ok(rows);
        }
        if next < header || !next.is_multiple_of(pointer_bytes) || next > row.len() {
            return Err(invalid());
        }
        offset = offset.checked_add(next).ok_or_else(invalid)?;
    }
}

fn verified_birth(
    bytes: &[u8],
    pointer_bytes: usize,
    own_pid: u32,
    own_birth: u64,
    target: u32,
) -> io::Result<Option<u64>> {
    let rows = decode(bytes, pointer_bytes)?;
    if own_pid == 0 || own_birth == 0 || rows.get(&own_pid) != Some(&own_birth) {
        return Err(io::Error::other(
            "System process snapshot self-check failed",
        ));
    }
    match rows.get(&target).copied() {
        Some(0) => Err(io::Error::other(
            "Target process birth is unavailable in snapshot",
        )),
        observed => Ok(observed),
    }
}

#[cfg(windows)]
pub(crate) fn birth(target: u32, own_birth: u64) -> io::Result<Option<u64>> {
    use std::{ffi::c_void, mem::size_of};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    type Query = unsafe extern "system" fn(u32, *mut c_void, u32, *mut u32) -> i32;
    let name: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
    let module = unsafe { GetModuleHandleW(name.as_ptr()) };
    if module.is_null() {
        return Err(io::Error::last_os_error());
    }
    let address = unsafe { GetProcAddress(module, c"NtQuerySystemInformation".as_ptr().cast()) }
        .ok_or_else(io::Error::last_os_error)?;
    // SAFETY: ntdll is already loaded by Windows; this is the documented NT ABI.
    let query: Query = unsafe { std::mem::transmute(address) };
    let mut size: usize = 64 * 1024;
    for _ in 0..8 {
        if size > 16 * 1024 * 1024 {
            break;
        }
        // u64 storage supplies the alignment required by the native records.
        let mut storage = vec![0u64; size.div_ceil(size_of::<u64>())];
        let capacity = storage.len() * size_of::<u64>();
        let mut returned = 0u32;
        let status = unsafe {
            query(
                5,
                storage.as_mut_ptr().cast(),
                capacity as u32,
                &mut returned,
            )
        };
        if status == 0xC0000004u32 as i32 {
            size = capacity.saturating_mul(2).max(returned as usize);
            continue;
        }
        if status != 0 || returned == 0 || returned as usize > capacity {
            return Err(io::Error::other(format!(
                "System process snapshot failed: NTSTATUS {status:#x}, bytes {returned}"
            )));
        }
        // SAFETY: initialized storage remains alive; returned was bounded above.
        let bytes =
            unsafe { std::slice::from_raw_parts(storage.as_ptr().cast::<u8>(), returned as usize) };
        return verified_birth(
            bytes,
            size_of::<usize>(),
            std::process::id(),
            own_birth,
            target,
        );
    }
    Err(io::Error::other(
        "System process snapshot exceeded its bounded observation budget",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(pid: u32, birth: u64, pointer_bytes: usize) -> Vec<u8> {
        let mut bytes = vec![0; 128];
        bytes[32..40].copy_from_slice(&birth.to_le_bytes());
        let pid_offset = if pointer_bytes == 8 { 80 } else { 68 };
        bytes[pid_offset..pid_offset + 4].copy_from_slice(&pid.to_le_bytes());
        bytes
    }
    fn snapshot(pointer_bytes: usize) -> Vec<u8> {
        let mut own = row(10, 100, pointer_bytes);
        own[..4].copy_from_slice(&128u32.to_le_bytes());
        own.extend(row(20, 200, pointer_bytes));
        own
    }
    #[test]
    fn snapshot_proves_only_birth_or_absence_after_self_check() {
        for width in [4, 8] {
            let bytes = snapshot(width);
            assert_eq!(
                verified_birth(&bytes, width, 10, 100, 20).unwrap(),
                Some(200)
            );
            assert_eq!(verified_birth(&bytes, width, 10, 100, 30).unwrap(), None);
            assert!(verified_birth(&bytes, width, 10, 101, 20).is_err());
            assert!(verified_birth(&bytes, width, 11, 100, 20).is_err());
        }
    }
    #[test]
    fn malformed_snapshot_never_reports_a_process_absent() {
        let mut invalid = vec![vec![], snapshot(8)[..127].to_vec()];
        for next in [1, 80, 129, u32::MAX] {
            let mut bytes = snapshot(8);
            bytes[..4].copy_from_slice(&next.to_le_bytes());
            invalid.push(bytes);
        }
        let mut duplicate = snapshot(8);
        duplicate[208..212].copy_from_slice(&10u32.to_le_bytes());
        invalid.push(duplicate);
        let mut zero_birth = snapshot(8);
        zero_birth[160..168].fill(0);
        assert!(verified_birth(&zero_birth, 8, 10, 100, 20).is_err());
        for bytes in invalid {
            assert!(verified_birth(&bytes, 8, 10, 100, 30).is_err());
        }
    }
    #[cfg(windows)]
    #[test]
    fn native_snapshot_matches_exact_current_process_creation_time() {
        let current = crate::infrastructure::stamp(std::process::id()).unwrap();
        let original = current.birth.parse().unwrap();
        assert_eq!(birth(current.process_id, original).unwrap(), Some(original));
        assert!(birth(current.process_id, original + 1).is_err());
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "requires an externally observed reused Windows PID and original birth"]
    fn native_reused_service_pid_requires_a_different_kernel_birth() {
        let current = crate::infrastructure::stamp(std::process::id()).unwrap();
        let mut saved = current.clone();
        saved.process_id = std::env::var("WINBRIDGE_REUSED_PID")
            .unwrap()
            .parse()
            .unwrap();
        saved.birth = std::env::var("WINBRIDGE_REUSED_BIRTH").unwrap();
        let own_birth = current.birth.parse().unwrap();
        let old_birth = saved.birth.parse::<u64>().unwrap();
        assert!(old_birth > 0);
        assert_ne!(birth(saved.process_id, own_birth).unwrap(), Some(old_birth));
        crate::infrastructure::require_process_gone(&saved).unwrap();
    }
}
