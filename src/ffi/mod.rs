#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
pub mod sd {
    include!(concat!(env!("OUT_DIR"), "/sd.rs"));
}
pub mod audio {
    include!(concat!(env!("OUT_DIR"), "/audio.rs"));
}
mod fields;
mod frames;
pub mod image;
pub mod imaging;
mod load;
pub mod sound;

use crate::joblog::{Level, Sink};
pub(crate) use load::{load, prepare};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    sync::{Mutex, MutexGuard},
};

pub fn devices() -> Vec<crate::device::Device> {
    unsafe {
        let len = sd::sd_list_devices(std::ptr::null_mut(), 0);
        let mut buf = vec![0u8; len + 1];
        sd::sd_list_devices(buf.as_mut_ptr().cast(), buf.len());
        String::from_utf8_lossy(&buf[..len])
            .lines()
            .filter_map(|line| {
                let (backend, name) = line.split_once('\t')?;
                let device = CString::new(backend).ok()?;
                let (mut free, mut total) = (0, 0);
                sd::sd_device_memory(device.as_ptr(), &mut free, &mut total);
                Some(crate::device::Device {
                    id: backend.to_lowercase(),
                    name: name.trim().into(),
                    memory_free: free,
                    memory_total: total,
                })
            })
            .collect()
    }
}

pub(crate) struct LogCapture {
    _sink: Box<*const Sink<'static>>,
    _guard: MutexGuard<'static, ()>,
}

unsafe fn send(data: *mut c_void, level: Option<Level>, text: *const c_char) {
    if text.is_null() {
        return;
    }
    let sink = unsafe { &**data.cast::<*const Sink<'static>>() };
    sink(level, &unsafe { CStr::from_ptr(text) }.to_string_lossy());
}

impl LogCapture {
    /// # Safety
    /// `sink` must outlive the returned value.
    pub(crate) unsafe fn start(sink: *const Sink<'static>) -> Self {
        unsafe extern "C" fn sd_log(
            level: sd::sd_log_level_t,
            text: *const c_char,
            data: *mut c_void,
        ) {
            let level = match level {
                sd::sd_log_level_t_SD_LOG_INFO => Level::Info,
                sd::sd_log_level_t_SD_LOG_WARN => Level::Warn,
                sd::sd_log_level_t_SD_LOG_ERROR => Level::Error,
                _ => Level::Debug,
            };
            unsafe { send(data, Some(level), text) };
        }
        unsafe extern "C" fn audio_log(
            level: audio::audiocpp_log_level,
            text: *const c_char,
            data: *mut c_void,
        ) {
            let level = match level {
                audio::audiocpp_log_level_AUDIOCPP_LOG_LEVEL_CONT => None,
                audio::audiocpp_log_level_AUDIOCPP_LOG_LEVEL_DEBUG => Some(Level::Debug),
                audio::audiocpp_log_level_AUDIOCPP_LOG_LEVEL_WARN => Some(Level::Warn),
                audio::audiocpp_log_level_AUDIOCPP_LOG_LEVEL_ERROR => Some(Level::Error),
                _ => Some(Level::Info),
            };
            unsafe { send(data, level, text) };
        }
        unsafe extern "C" fn imaging_log(level: i32, text: *const c_char, data: *mut c_void) {
            let level = match level {
                1 => Some(Level::Debug),
                3 => Some(Level::Warn),
                4 => Some(Level::Error),
                5 => None,
                _ => Some(Level::Info),
            };
            unsafe { send(data, level, text) };
        }
        static CALLBACK: Mutex<()> = Mutex::new(());
        let guard = CALLBACK.lock().unwrap();
        let sink = Box::new(sink);
        unsafe {
            let data = (&raw const *sink).cast_mut().cast();
            sd::sd_set_log_callback(Some(sd_log), data, false);
            audio::audiocpp_log_set(Some(audio_log), data);
            imaging::log_set(Some(imaging_log), data);
        }
        Self {
            _sink: sink,
            _guard: guard,
        }
    }
}

impl Drop for LogCapture {
    fn drop(&mut self) {
        unsafe {
            imaging::log_set(None, std::ptr::null_mut());
            audio::audiocpp_log_set(None, std::ptr::null_mut());
            sd::sd_set_log_callback(None, std::ptr::null_mut(), false);
        }
    }
}

#[test]
fn engines_report_versions_and_devices() {
    unsafe {
        for p in [
            sd::sd_version(),
            audio::audiocpp_build_version(),
            imaging::sys::imaging_build_version(),
        ] {
            assert!(!p.is_null());
            assert!(!CStr::from_ptr(p).to_bytes().is_empty());
        }
        assert!(sd::sd_list_devices(std::ptr::null_mut(), 0) > 0);
    }
}
