pub mod bundle;
pub mod codec;
pub mod device;
mod downloads;
pub mod error;
pub mod fake;
#[cfg(feature = "native")]
pub mod ffi;
pub mod joblog;
pub(crate) mod models;
pub(crate) mod raw;
pub use models::default_dir as default_model_dir;
pub mod openapi;
pub mod operations;
pub mod output;
pub mod runpod;
pub mod server;
pub mod session;
pub mod stdio;
pub mod temp;

pub fn backend_kind(device: &str) -> &str {
    match device.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "mtl" => "metal",
        kind => kind,
    }
}

#[test]
fn backend_device_names_use_public_api_names() {
    assert_eq!(backend_kind("mtl0"), "metal");
    assert_eq!(backend_kind("cuda12"), "cuda");
    assert_eq!(backend_kind("rocm2"), "rocm");
    assert_eq!(backend_kind("vulkan0"), "vulkan");
    assert_eq!(backend_kind("cpu"), "cpu");
}
