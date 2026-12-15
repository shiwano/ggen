#[cfg(unix)]
pub struct Parent(libc::pid_t);

#[cfg(unix)]
impl Parent {
    pub fn current() -> std::io::Result<Self> {
        Ok(Self(unsafe { libc::getppid() }))
    }
    pub fn alive(&self) -> bool {
        unsafe { libc::getppid() == self.0 }
    }
}

#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, FILETIME, HANDLE,
        INVALID_HANDLE_VALUE, WAIT_TIMEOUT,
    },
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{
            GetCurrentProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            PROCESS_SYNCHRONIZE, WaitForSingleObject,
        },
    },
};

/// `None` when the parent had exited before this process started: like Unix,
/// its exit is not seen.
#[cfg(windows)]
pub struct Parent(Option<HANDLE>);
// The handle is only waited on, which any thread may do.
#[cfg(windows)]
unsafe impl Send for Parent {}
#[cfg(windows)]
unsafe impl Sync for Parent {}
#[cfg(windows)]
impl Parent {
    pub fn current() -> std::io::Result<Self> {
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return Err(std::io::Error::last_os_error());
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of_val(&entry) as u32;
            let mut found = Process32FirstW(snapshot, &mut entry);
            while found != 0 && entry.th32ProcessID != std::process::id() {
                found = Process32NextW(snapshot, &mut entry);
            }
            CloseHandle(snapshot);
            if found == 0 {
                return Err(std::io::Error::other("parent process not found"));
            }
            let id = entry.th32ParentProcessID;
            let mut parent = OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                0,
                id,
            );
            let mut dated = true;
            if parent.is_null()
                && std::io::Error::last_os_error().raw_os_error()
                    == Some(ERROR_ACCESS_DENIED as i32)
            {
                parent = OpenProcess(PROCESS_SYNCHRONIZE, 0, id);
                dated = false;
            }
            if parent.is_null() {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
                    return Ok(Self(None));
                }
                return Err(error);
            }
            let exited = WaitForSingleObject(parent, 0) != WAIT_TIMEOUT;
            if dated
                && let (Some(parent_times), Some(this)) =
                    (times(parent), times(GetCurrentProcess()))
            {
                // A process created after this one holds the exited parent's reused ID.
                let reused = parent_times.0 > this.0;
                let orphaned = exited && parent_times.1 < this.0;
                if reused || orphaned {
                    CloseHandle(parent);
                    return Ok(Self(None));
                }
            }
            Ok(Self(Some(parent)))
        }
    }
    pub fn alive(&self) -> bool {
        self.0
            .is_none_or(|handle| unsafe { WaitForSingleObject(handle, 0) == WAIT_TIMEOUT })
    }
}
#[cfg(windows)]
impl Drop for Parent {
    fn drop(&mut self) {
        if let Some(handle) = self.0 {
            unsafe {
                CloseHandle(handle);
            }
        }
    }
}

/// The process's creation and exit times.
#[cfg(windows)]
unsafe fn times(process: HANDLE) -> Option<(u64, u64)> {
    let mut times = [FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    }; 4];
    let [creation, exit, kernel, user] = &mut times;
    if unsafe { GetProcessTimes(process, creation, exit, kernel, user) } == 0 {
        return None;
    }
    let value =
        |time: &FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    Some((value(creation), value(exit)))
}
