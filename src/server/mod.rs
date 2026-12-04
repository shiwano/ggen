mod downloads;
pub mod jobs;
mod media;
pub mod uploads;

pub fn health(backend: &str, jobs: &jobs::Jobs) -> serde_json::Value {
    serde_json::json!({
        "status": "ready",
        "version": env!("CARGO_PKG_VERSION"),
        "backend": backend,
        "devices": crate::device::describe(backend),
        "loaded": jobs.loaded(),
    })
}
