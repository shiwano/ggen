use super::Backend;
use crate::{
    error::Error,
    server::{health, jobs::Jobs, uploads::Uploads},
};
use serde_json::Value;
use std::{fs::File, io::Read, path::Path, sync::Arc};

pub struct Local {
    jobs: Arc<Jobs>,
    uploads: Uploads,
    backend: String,
    device: usize,
}

impl Local {
    pub fn new(jobs: Arc<Jobs>, backend: String, device: usize) -> std::io::Result<Self> {
        Ok(Self {
            jobs,
            uploads: Uploads::new()?,
            backend,
            device,
        })
    }
}

impl Backend for Local {
    fn health(&self) -> Result<Value, Error> {
        Ok(health(&self.backend, self.device, &self.jobs))
    }
    fn upload(&self, id: &str, media_type: &str, file: &Path) -> Result<(), Error> {
        self.uploads
            .put(id, media_type, File::open(file)?)
            .map(|_| ())
    }
    fn submitted(&self, uploads: &[String]) {
        for id in uploads {
            self.uploads.delete(id);
        }
    }
    fn submit(&self, id: &str, body: &Value) -> Result<Value, Error> {
        self.jobs
            .submit_with_uploads(id, body.clone(), Some(&self.uploads))
            .map(|submission| submission.job)
    }
    fn cancel(&self, id: &str) -> Result<Value, Error> {
        self.jobs.cancel(id)
    }
    fn wait(&self, id: &str, since: u64) -> Result<Option<Value>, Error> {
        self.jobs.get(id, Some(since), super::WAIT_MS).map(Some)
    }
    fn output(&self, id: &str, name: &str, index: Option<usize>) -> Result<Box<dyn Read>, Error> {
        let (reader, _, _) = self.jobs.output(id, name, index)?;
        Ok(Box::new(reader))
    }
    fn log(&self, id: &str, start: usize) -> Result<Vec<Value>, Error> {
        Ok(self.jobs.log(id, start)?.0)
    }
    fn delete(&self, id: &str) {
        let _ = self.jobs.delete(id);
    }
}
