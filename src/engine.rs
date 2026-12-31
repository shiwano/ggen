use crate::{
    cli::{EngineArgs, EngineKind},
    signals,
};
use ggen::server::jobs::Jobs;
use std::{path::PathBuf, sync::Arc};

pub struct Started {
    pub engine: Engine,
    pub backend: String,
    pub device: usize,
}

pub struct Engine {
    pub jobs: Arc<Jobs>,
    pub worker: std::thread::JoinHandle<()>,
}

impl Engine {
    /// Ends the process with `status` if the worker is still running after
    /// the grace period.
    pub fn stop(self, status: i32) -> Result<(), &'static str> {
        signals::exit_after_grace_period(status);
        self.jobs.stop();
        ggen::output::remove_directory();
        self.worker.join().map_err(|_| "job worker panicked")
    }
}

pub fn model_dirs(dirs: Vec<PathBuf>) -> Result<Vec<PathBuf>, String> {
    if !dirs.is_empty() {
        return Ok(dirs);
    }
    let dir = ggen::default_model_dir().ok_or("no default model dir; pass --model-dir")?;
    Ok(vec![dir])
}

impl EngineArgs {
    pub fn start(self) -> Result<Started, String> {
        let dirs = model_dirs(self.model_dir)?;
        if self.engine == EngineKind::Fake {
            if self.device != 0 {
                return Err("unavailable device index".into());
            }
            let (jobs, worker) = Jobs::fake_with_hosts(dirs, self.allow_download_hosts);
            if self.offline {
                jobs.set_offline();
            }
            let backend = "cpu".into();
            return Ok(Started {
                engine: Engine { jobs, worker },
                backend,
                device: 0,
            });
        }
        let devices = ggen::device::devices();
        let available: Vec<_> = ["cuda", "rocm", "vulkan", "metal", "cpu"]
            .into_iter()
            .filter(|name| devices.iter().any(|device| device.kind() == *name))
            .collect();
        let backend = self
            .backend
            .or_else(|| available.first().map(|name| name.to_string()))
            .ok_or("no backend device available")?;
        if !available.contains(&backend.as_str()) {
            return Err(format!("backend unavailable: {backend}"));
        }
        let engine_backend = devices
            .iter()
            .filter(|device| device.kind() == backend)
            .nth(self.device)
            .ok_or("unavailable device index")?
            .id
            .clone();
        let (jobs, worker) = Jobs::start(dirs, engine_backend, self.allow_download_hosts);
        if self.offline {
            jobs.set_offline();
        }
        Ok(Started {
            engine: Engine { jobs, worker },
            backend,
            device: self.device,
        })
    }
}
