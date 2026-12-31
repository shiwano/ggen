mod downloads;
pub mod http;
pub mod jobs;
mod media;
mod progress;
pub mod uploads;
pub mod usage;

pub fn health(backend: &str, device: usize, jobs: &jobs::Jobs) -> serde_json::Value {
    serde_json::json!({
        "status": "ready",
        "version": env!("CARGO_PKG_VERSION"),
        "backend": backend,
        "device": device,
        "devices": crate::device::describe(backend),
        "loaded": jobs.loaded(),
    })
}
