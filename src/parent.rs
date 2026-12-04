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
    Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_TIMEOUT},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    },
};

#[cfg(windows)]
pub struct Parent(HANDLE);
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
            let parent = OpenProcess(PROCESS_SYNCHRONIZE, 0, entry.th32ParentProcessID);
            if parent.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            Ok(Self(parent))
        }
    }
    pub fn alive(&self) -> bool {
        unsafe { WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT }
    }
}
#[cfg(windows)]
impl Drop for Parent {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
