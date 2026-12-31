use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

static STOP: AtomicBool = AtomicBool::new(false);

pub fn stopped() -> bool {
    STOP.load(Ordering::Acquire)
}

pub fn stop() {
    STOP.store(true, Ordering::Release);
}

pub fn watch_stop_signals() {
    #[cfg(unix)]
    unsafe {
        let handler = request_stop as extern "C" fn(libc::c_int) as libc::sighandler_t;
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGTERM, handler);
    }
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleCtrlHandler(Some(request_stop), 1);
    }
}

/// Ends the process with `status` if it still runs after the grace period.
pub fn exit_after_grace_period(status: i32) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        exit_now(status);
    });
}

pub fn exit_now(status: i32) -> ! {
    #[cfg(unix)]
    unsafe {
        libc::_exit(status);
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

        unsafe { TerminateProcess(GetCurrentProcess(), status as u32) };
        std::process::abort();
    }
}

#[cfg(unix)]
extern "C" fn request_stop(signal: libc::c_int) {
    stop();
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
    }
}

/// Handles the first Ctrl+C or Ctrl+Break; the next one ends the process.
/// A close, logoff or shutdown event ends the process once the handler
/// returns, so the handler never returns and the cleanup ends the process.
#[cfg(windows)]
unsafe extern "system" fn request_stop(event: u32) -> windows_sys::core::BOOL {
    use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT};

    let first = !STOP.swap(true, Ordering::AcqRel);
    if event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT {
        return i32::from(first);
    }
    loop {
        std::thread::park();
    }
}
