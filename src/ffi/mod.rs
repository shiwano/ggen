#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
pub mod sd {
    include!(concat!(env!("OUT_DIR"), "/sd.rs"));
}
pub mod audio {
    include!(concat!(env!("OUT_DIR"), "/audio.rs"));
}
pub mod image;
mod load;
pub mod sound;

pub(crate) use load::{load, prepare};
use std::{
    cell::RefCell,
    ffi::{CStr, CString, c_char, c_void},
    sync::{Arc, Mutex, MutexGuard, Weak},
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
                    name: name.into(),
                    memory_free: free,
                    memory_total: total,
                })
            })
            .collect()
    }
}

pub(crate) struct LogCapture {
    _buffer: Arc<Mutex<Vec<u8>>>,
    _guard: MutexGuard<'static, ()>,
}

thread_local! {
    static JOB_LOG: RefCell<Weak<Mutex<Vec<u8>>>> = const { RefCell::new(Weak::new()) };
}

impl LogCapture {
    pub(crate) fn dgl_program(source: &str) {
        if let Some(buffer) = JOB_LOG.with_borrow(Weak::upgrade)
            && let Ok(mut bytes) = buffer.lock()
        {
            bytes.extend_from_slice(b"Executing DGL program:\n");
            bytes.extend_from_slice(source.as_bytes());
            bytes.push(b'\n');
        }
    }

    pub fn start(buffer: Arc<Mutex<Vec<u8>>>) -> Self {
        unsafe extern "C" fn capture(
            _: sd::sd_log_level_t,
            text: *const c_char,
            data: *mut c_void,
        ) {
            if text.is_null() {
                return;
            }
            let buffer = unsafe { &*data.cast::<Mutex<Vec<u8>>>() };
            if let Ok(mut bytes) = buffer.lock() {
                bytes.extend_from_slice(unsafe { CStr::from_ptr(text) }.to_bytes());
            }
        }
        unsafe extern "C" fn progress(_: i32, _: i32, _: f32, _: *mut c_void) {}
        static CALLBACK: Mutex<()> = Mutex::new(());
        let guard = CALLBACK.lock().unwrap();
        unsafe {
            let data = Arc::as_ptr(&buffer).cast_mut().cast();
            sd::sd_set_log_callback(Some(capture), data);
            sd::sd_set_progress_callback(Some(progress), std::ptr::null_mut());
            audio::audiocpp_log_set(Some(capture), data);
        }
        JOB_LOG.set(Arc::downgrade(&buffer));
        Self {
            _buffer: buffer,
            _guard: guard,
        }
    }
}

impl Drop for LogCapture {
    fn drop(&mut self) {
        JOB_LOG.set(Weak::new());
        unsafe {
            audio::audiocpp_log_set(None, std::ptr::null_mut());
            sd::sd_set_log_callback(None, std::ptr::null_mut());
            sd::sd_set_progress_callback(None, std::ptr::null_mut());
        }
    }
}

#[test]
fn both_engines_report_versions_and_devices() {
    unsafe {
        for p in [sd::sd_version(), audio::audiocpp_build_version()] {
            assert!(!p.is_null());
            assert!(!CStr::from_ptr(p).to_bytes().is_empty());
        }
        assert!(sd::sd_list_devices(std::ptr::null_mut(), 0) > 0);
    }
}
