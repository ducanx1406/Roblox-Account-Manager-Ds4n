use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, FILETIME, HANDLE};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
    TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetProcessTimes, OpenEventW, OpenProcess, QueryFullProcessImageNameW,
    ReleaseMutex, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
    SYNCHRONIZATION_SYNCHRONIZE,
};

#[derive(Debug, Clone)]
pub struct RobloxProcessInfo {
    pub pid: u32,
    pub exe_path: Option<String>,
    pub uptime_secs: u64,
}

pub struct MultiInstanceGuard {
    mutex_handle: HANDLE,
    event_blocker_handle: HANDLE,
    event_name: String,
}

impl MultiInstanceGuard {
    pub fn acquire_named(mutex_name: &str, event_blocker_name: &str) -> Result<Self, String> {
        if is_named_event_held(event_blocker_name) {
            return Err(
                "Roblox đã mở trước và đang giữ khóa đơn nhiệm (ROBLOX_singletonEvent). Hãy đóng Roblox hiện tại rồi bật lại khóa."
                    .into(),
            );
        }

        let m_handle = create_world_mutex(mutex_name)?;
        let e_handle = match create_world_mutex(event_blocker_name) {
            Ok(h) => h,
            Err(err) => {
                // SAFETY: `m_handle` was just returned non-null from `CreateMutexW`.
                unsafe {
                    ReleaseMutex(m_handle);
                    CloseHandle(m_handle);
                }
                return Err(err);
            }
        };

        if is_named_event_held(event_blocker_name) {
            // SAFETY: Both handles are valid kernel mutex handles.
            unsafe {
                ReleaseMutex(e_handle);
                CloseHandle(e_handle);
                ReleaseMutex(m_handle);
                CloseHandle(m_handle);
            }
            return Err("Không thể chiếm khóa ROBLOX_singletonEvent dưới dạng Mutex.".into());
        }

        Ok(Self {
            mutex_handle: m_handle,
            event_blocker_handle: e_handle,
            event_name: event_blocker_name.to_string(),
        })
    }

    pub fn acquire() -> Result<Self, String> {
        Self::acquire_named("ROBLOX_singletonMutex", "ROBLOX_singletonEvent")
    }

    pub fn is_active(&self) -> bool {
        !self.mutex_handle.is_null()
            && !self.event_blocker_handle.is_null()
            && !is_named_event_held(&self.event_name)
    }
}

impl Drop for MultiInstanceGuard {
    fn drop(&mut self) {
        // SAFETY: Releases ownership and closes each valid mutex handle once on drop.
        unsafe {
            if !self.event_blocker_handle.is_null() {
                ReleaseMutex(self.event_blocker_handle);
                CloseHandle(self.event_blocker_handle);
                self.event_blocker_handle = null_mut();
            }
            if !self.mutex_handle.is_null() {
                ReleaseMutex(self.mutex_handle);
                CloseHandle(self.mutex_handle);
                self.mutex_handle = null_mut();
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Creates a named Mutex with Everyone (WorldSid) Generic All access (`D:(A;;GA;;;WD)`),
/// matching MultiRoblox's `CreateSharedMutex`.
fn create_world_mutex(name: &str) -> Result<HANDLE, String> {
    let sddl = to_wide("D:(A;;GA;;;WD)");
    let wide_name = to_wide(name);
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();

    // SAFETY: `sddl` is null-terminated UTF-16; `sd` is freed via `LocalFree` after `CreateMutexW`.
    let sd_ok = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &mut sd,
            null_mut(),
        )
    };

    let sa = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: if sd_ok != 0 { sd } else { null_mut() },
        bInheritHandle: 0,
    };

    // SAFETY: `sa` and `wide_name` live across `CreateMutexW`.
    let handle = unsafe {
        CreateMutexW(
            if sd_ok != 0 { &sa } else { null() },
            1,
            wide_name.as_ptr(),
        )
    };
    let last_err = unsafe { GetLastError() };

    if sd_ok != 0 && !sd.is_null() {
        // SAFETY: `sd` was allocated by `ConvertStringSecurityDescriptorToSecurityDescriptorW`.
        unsafe {
            LocalFree(sd);
        }
    }

    if handle.is_null() {
        return Err(format!(
            "CreateMutexW({name}) thất bại (Win32 error {last_err})"
        ));
    }
    Ok(handle)
}

/// Returns `true` if `name` currently exists in the kernel namespace as a Win32 Event object.
pub fn is_named_event_held(name: &str) -> bool {
    let wide = to_wide(name);
    // SAFETY: `wide` is null-terminated UTF-16; any opened handle is immediately closed.
    unsafe {
        let h = OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide.as_ptr());
        if !h.is_null() {
            CloseHandle(h);
            true
        } else {
            false
        }
    }
}

pub fn is_event_held_by_roblox() -> bool {
    is_named_event_held("ROBLOX_singletonEvent")
}

fn filetime_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn current_filetime_100ns() -> u64 {
    // Difference between 1601-01-01 and 1970-01-01 in 100-ns intervals
    const EPOCH_DIFF_100NS: u64 = 116_444_736_000_000_000;
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_nanos() / 100) as u64 + EPOCH_DIFF_100NS)
        .unwrap_or(0)
}

fn inspect_process_details(pid: u32) -> (Option<String>, u64) {
    // SAFETY: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION` is read-only; handle is closed before return.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return (None, 0);
        }

        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let exe_path = if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size) != 0 {
            Some(String::from_utf16_lossy(&buf[..size as usize]))
        } else {
            None
        };

        let mut creation: FILETIME = zeroed();
        let mut exit: FILETIME = zeroed();
        let mut kernel: FILETIME = zeroed();
        let mut user: FILETIME = zeroed();
        let uptime_secs = if GetProcessTimes(h, &mut creation, &mut exit, &mut kernel, &mut user)
            != 0
        {
            let start = filetime_to_u64(creation);
            let now = current_filetime_100ns();
            now.saturating_sub(start) / 10_000_000
        } else {
            0
        };

        CloseHandle(h);
        (exe_path, uptime_secs)
    }
}

/// Lists all currently running `RobloxPlayerBeta.exe` processes via Win32 ToolHelp32 snapshot.
pub fn list_roblox_processes() -> Vec<RobloxProcessInfo> {
    let mut list = Vec::new();
    // SAFETY: Standard Toolhelp32 process enumeration; snapshot handle is closed before returning.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap == (-1isize as HANDLE) {
            return list;
        }

        let mut entry: PROCESSENTRY32W = zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                if name.eq_ignore_ascii_case("RobloxPlayerBeta.exe") {
                    let (exe_path, uptime_secs) = inspect_process_details(entry.th32ProcessID);
                    list.push(RobloxProcessInfo {
                        pid: entry.th32ProcessID,
                        exe_path,
                        uptime_secs,
                    });
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    list
}

pub fn kill_process(pid: u32) -> bool {
    // SAFETY: Opens target PID with `PROCESS_TERMINATE`, terminates it, and closes handle.
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = TerminateProcess(h, 1) != 0;
        CloseHandle(h);
        ok
    }
}

pub fn stop_all_roblox() -> usize {
    let procs = list_roblox_processes();
    let mut killed = 0;
    for p in procs {
        if kill_process(p.pid) {
            killed += 1;
        }
    }
    if killed > 0 {
        std::thread::sleep(std::time::Duration::from_millis(600));
    }
    killed
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::CreateEventW;

    #[test]
    fn guard_acquires_both_mutexes_and_blocks_event_with_same_name() {
        let m_name = format!("DS4N_Test_Mutex_{}", std::process::id());
        let e_name = format!("DS4N_Test_Event_{}", std::process::id());

        let guard = MultiInstanceGuard::acquire_named(&m_name, &e_name)
            .expect("must acquire both named mutexes");
        assert!(guard.is_active());
        assert!(
            !is_named_event_held(&e_name),
            "Event name must be held as a Mutex, NOT an Event"
        );

        let wide = to_wide(&e_name);
        let evt = unsafe { CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr()) };
        assert!(
            evt.is_null(),
            "CreateEventW must collide with our Mutex blocker and return null"
        );

        drop(guard);

        let evt_after = unsafe { CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr()) };
        assert!(!evt_after.is_null(), "Event name freed after guard drop");
        assert!(is_named_event_held(&e_name));
        unsafe {
            CloseHandle(evt_after);
        }
    }

    #[test]
    fn guard_detects_when_roblox_already_holds_singleton_event() {
        let m_name = format!("DS4N_Conflict_Mutex_{}", std::process::id());
        let e_name = format!("DS4N_Conflict_Event_{}", std::process::id());
        let wide = to_wide(&e_name);
        let pre_existing_evt = unsafe { CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr()) };
        assert!(!pre_existing_evt.is_null());

        assert!(is_named_event_held(&e_name));
        let res = MultiInstanceGuard::acquire_named(&m_name, &e_name);
        assert!(
            res.is_err(),
            "acquire_named must fail cleanly when an Event already owns the singletonEvent name"
        );

        unsafe {
            CloseHandle(pre_existing_evt);
        }
    }

    #[test]
    fn list_roblox_processes_executes_cleanly() {
        let procs = list_roblox_processes();
        for p in procs {
            assert!(p.pid > 0);
        }
    }
}
