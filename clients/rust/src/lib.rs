//! Image, video and audio generation with a `ggen session` child process, which [`GGen::open`]
//! downloads on first use.
//!
//! ```no_run
//! use ggen_rs::{GGen, Krea2ImageGenerate, Krea2ImageGenerateInputs};
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let ggen = GGen::open().await?;
//! let teapot = ggen
//!     .generate(Krea2ImageGenerate {
//!         inputs: Krea2ImageGenerateInputs {
//!             prompt: "A white ceramic teapot.".into(),
//!             width: 1280,
//!             height: 720,
//!         },
//!         ..Default::default()
//!     })
//!     .await?;
//! teapot.image.save("teapot.png").await?;
//! ggen.close().await;
//! # Ok(())
//! # }
//! ```

mod binary;
mod error;
mod kinds;
mod outputs;
mod request;
mod resolver;
mod server;
mod session;
mod version;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fmt;
use std::future::{Future, IntoFuture};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use serde::Deserialize;

pub use binary::{Backend, Device, DownloadProgress, Platform};
pub use error::{Code, Error, LogRecord, Result};
pub use kinds::*;
pub use outputs::{Audio, AudioTrack, File, Image, Images, Output, RawResult, Video};
pub use request::{
    AudioFormat, AudioFormats, Component, ComponentWithLoras, FetchRequest, GuideMedia,
    ImageFormat, ImageFormats, Lora, Media, Model, Raw, Request, VideoFormats, VideoInput,
};
pub use server::Server;
pub use version::{SERVER_VERSION, VERSION};

use binary::{place_binaries, platform, relay_backend};
use outputs::Moves;
use resolver::{BinaryOptions, list_devices, resolve_binary};
use session::{JobEvent, Session};

/// A `ggen session` process. It lives until [`GGen::close`], or until it is dropped, which ends
/// the process without waiting for it.
pub struct GGen {
    session: Session,
    moves: Arc<Moves>,
}

/// Options of [`GGen`] and [`Server`], from [`GGen::builder`].
#[derive(Clone)]
pub struct Builder {
    model_dirs: Vec<PathBuf>,
    binary_dir: Option<PathBuf>,
    prune_binaries: bool,
    backend: Option<Backend>,
    device: Option<u32>,
    download: bool,
    engine: Option<String>,
    hf_token: Option<String>,
    civitai_token: Option<String>,
    url: Option<String>,
    api_key: Option<String>,
    host: Option<String>,
    port: Option<u16>,
    on_download: Option<binary::OnDownload>,
    releases: Option<String>,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            model_dirs: Vec::new(),
            binary_dir: None,
            prune_binaries: true,
            backend: None,
            device: None,
            download: true,
            engine: None,
            hf_token: None,
            civitai_token: None,
            url: None,
            api_key: None,
            host: None,
            port: None,
            on_download: None,
            releases: None,
        }
    }
}

impl Builder {
    /// Passes `dir` as `--model-dir`, once per call. The default is the binary's.
    pub fn model_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.model_dirs.push(dir.into());
        self
    }

    /// The binaries go to `<dir>/<SERVER_VERSION>`. The default is `~/.cache/ggen/bin`.
    pub fn binary_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.binary_dir = Some(dir.into());
        self
    }

    /// `false` keeps the other versions' directories in [`Builder::binary_dir`] after
    /// downloading a binary. The default is `true`.
    pub fn prune_binaries(mut self, prune: bool) -> Self {
        self.prune_binaries = prune;
        self
    }

    /// The backend. Without it, the session runs the first of CUDA, ROCm, Vulkan and CPU that
    /// [`GGen::devices`] lists, and Metal on macOS arm64.
    pub fn backend(mut self, backend: Backend) -> Self {
        self.backend = Some(backend);
        self
    }

    /// The index of a device of the backend. The default is 0.
    pub fn device(mut self, index: u32) -> Self {
        self.device = Some(index);
        self
    }

    /// `false` downloads neither the binary nor weights; with [`Builder::url`], only the binary.
    pub fn download(mut self, download: bool) -> Self {
        self.download = download;
        self
    }

    /// The engine; `fake` runs jobs without an engine or weights.
    pub fn engine(mut self, engine: impl Into<String>) -> Self {
        self.engine = Some(engine.into());
        self
    }

    /// Passes `token` to the process as `HF_TOKEN`.
    pub fn hf_token(mut self, token: impl Into<String>) -> Self {
        self.hf_token = Some(token.into());
        self
    }

    /// Passes `token` to the process as `CIVITAI_TOKEN`.
    pub fn civitai_token(mut self, token: impl Into<String>) -> Self {
        self.civitai_token = Some(token.into());
        self
    }

    /// Relays jobs to the `ggen serve` at `url` through the CPU binary, Metal's on macOS arm64.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// The API key of the server of [`Builder::url`], or the bearer token every request to
    /// [`Builder::serve`] must carry.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// The IP address [`Builder::serve`] listens on. The default is `127.0.0.1`.
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }

    /// The port [`Builder::serve`] listens on. The default is 0, a free port.
    pub fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    /// Calls `f` while the binary downloads.
    pub fn on_download(mut self, f: impl Fn(&DownloadProgress) + Send + Sync + 'static) -> Self {
        self.on_download = Some(Arc::new(f));
        self
    }

    #[doc(hidden)]
    pub fn releases(mut self, base: impl Into<String>) -> Self {
        self.releases = Some(base.into());
        self
    }

    fn binary(&self) -> BinaryOptions {
        BinaryOptions {
            binary_dir: self.binary_dir.clone(),
            prune_binaries: self.prune_binaries,
            download: self.download,
            on_download: self.on_download.clone(),
            releases: self.releases.clone(),
        }
    }

    /// Downloads the binary unless it is there and starts a session. Dropping the future stops
    /// the start.
    pub async fn open(self) -> Result<GGen> {
        if let Some(field) = [("host", self.host.is_some()), ("port", self.port.is_some())]
            .iter()
            .find_map(|(name, set)| set.then_some(*name))
        {
            return Err(
                Error::new(Code::InputInvalid, format!("{field}: only with serve"))
                    .with_field(field),
            );
        }
        let relay = self.url.is_some();
        let set = [
            ("modelDir", !self.model_dirs.is_empty()),
            ("backend", self.backend.is_some()),
            ("device", self.device.is_some()),
            ("hfToken", self.hf_token.is_some()),
            ("civitaiToken", self.civitai_token.is_some()),
            ("engine", self.engine.is_some()),
            ("apiKey", self.api_key.is_some()),
        ];
        let misplaced: Vec<&str> = set
            .iter()
            .filter(|(name, set)| *set && relay == (*name != "apiKey"))
            .map(|(name, _)| *name)
            .collect();
        if let Some(first) = misplaced.first() {
            let place = if relay { "without" } else { "with" };
            return Err(Error::new(
                Code::InputInvalid,
                format!("{}: only {place} url", misplaced.join(", ")),
            )
            .with_field(*first));
        }

        let backend = if relay {
            Some(relay_backend(platform()?))
        } else {
            self.backend
        };
        let resolved = resolve_binary(self.binary(), backend).await?;
        let mut env = Vec::new();
        let args = if let Some(url) = self.url {
            if let Some(key) = self.api_key {
                env.push(("GGEN_API_KEY", key));
            }
            vec!["--url".into(), url.into()]
        } else {
            self.local_args(resolved.backend, &mut env)
        };
        let session = Session::start(&resolved.path, args, env).await?;
        Ok(GGen {
            session,
            moves: Arc::default(),
        })
    }

    /// Downloads the binary unless it is there and starts a `ggen serve` with the options of a
    /// session without [`Builder::url`], which returns once it listens. Dropping the future stops
    /// the start.
    pub async fn serve(self) -> Result<Server> {
        if self.url.is_some() {
            return Err(Error::new(Code::InputInvalid, "url: only with open").with_field("url"));
        }
        let resolved = resolve_binary(self.binary(), self.backend).await?;
        let mut env = Vec::new();
        let mut args = self.local_args(resolved.backend, &mut env);
        if let Some(host) = self.host {
            args.extend(["--host".into(), host.into()]);
        }
        if let Some(port) = self.port {
            args.extend(["--port".into(), port.to_string().into()]);
        }
        if let Some(key) = self.api_key {
            env.push(("GGEN_API_KEY", key));
        }
        Server::start(&resolved.path, resolved.backend, args, env).await
    }

    fn local_args(&self, backend: Backend, env: &mut Vec<(&'static str, String)>) -> Vec<OsString> {
        let mut args: Vec<OsString> = Vec::new();
        for dir in &self.model_dirs {
            args.extend(["--model-dir".into(), dir.into()]);
        }
        args.extend(["--backend".into(), backend.as_str().into()]);
        if let Some(device) = self.device {
            args.extend(["--device".into(), device.to_string().into()]);
        }
        if let Some(engine) = &self.engine {
            args.extend(["--engine".into(), engine.into()]);
        }
        if !self.download {
            args.push("--offline".into());
        }
        if let Some(token) = &self.hf_token {
            env.push(("HF_TOKEN", token.clone()));
        }
        if let Some(token) = &self.civitai_token {
            env.push(("CIVITAI_TOKEN", token.clone()));
        }
        args
    }

    /// Lists the devices of the backends this machine can run, as `ggen devices`. It takes
    /// [`Builder::binary_dir`], [`Builder::prune_binaries`], [`Builder::download`] and
    /// [`Builder::on_download`].
    pub async fn devices(self) -> Result<Vec<Device>> {
        list_devices(self.binary()).await
    }
}

impl GGen {
    /// Opens a session with the default options.
    pub async fn open() -> Result<Self> {
        Builder::default().open().await
    }

    /// The options of a session.
    pub fn builder() -> Builder {
        Builder::default()
    }

    /// Starts a `ggen serve` with the default options.
    pub async fn serve() -> Result<Server> {
        Builder::default().serve().await
    }

    /// Lists the devices of the backends this machine can run, with the default options.
    pub async fn devices() -> Result<Vec<Device>> {
        Builder::default().devices().await
    }

    /// Writes the binaries of [`Bundle::backend`] for [`Bundle::platform`] to
    /// [`Bundle::binary_dir`] and the weights of [`Bundle::model`] to [`Bundle::model_dir`], with
    /// the CPU binary of this machine, Metal on macOS arm64. Awaiting it runs; dropping the
    /// future stops it.
    pub fn bundle<'a>() -> Bundle<'a> {
        Bundle {
            models: Vec::new(),
            platform: None,
            backends: Vec::new(),
            binary_dir: None,
            model_dirs: Vec::new(),
            hf_token: None,
            civitai_token: None,
            verify: false,
            on_progress: None,
        }
    }

    /// The backend the session runs.
    pub fn backend(&self) -> Backend {
        self.session.backend
    }

    /// The process ID of `ggen session`.
    pub fn pid(&self) -> Option<u32> {
        self.session.pid
    }

    /// A job of `request`. Awaiting it runs the job; dropping the future cancels it. Several may
    /// run at once.
    pub fn generate<R: Request>(&self, request: R) -> Job<'_, R> {
        Job {
            ggen: self,
            request,
            id: None,
            on_progress: None,
            on_log: None,
        }
    }

    /// A job that downloads the weights a kind loads without generating.
    pub fn fetch(&self, request: impl Into<FetchRequest>) -> Job<'_, FetchRequest> {
        self.generate(request.into())
    }

    /// The backend, the device that runs jobs, the devices with their free memory, and the
    /// loaded model.
    pub async fn health(&self) -> Result<Health> {
        self.session.health().await
    }

    /// Cancels unfinished jobs, removes unsaved outputs and waits for the process to exit.
    pub async fn close(&self) {
        self.session.close().await;
    }
}

/// What to ship with an app: the binaries of a platform and the weights of families, from
/// [`GGen::bundle`].
#[must_use = "a bundle is written when it is awaited"]
pub struct Bundle<'a> {
    models: Vec<Model>,
    platform: Option<Platform>,
    backends: Vec<Backend>,
    binary_dir: Option<PathBuf>,
    model_dirs: Vec<PathBuf>,
    hf_token: Option<String>,
    civitai_token: Option<String>,
    verify: bool,
    on_progress: Option<FamilyCallback<'a>>,
}

/// The binary that runs [`Bundle`].
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct Runner {
    pub binary_dir: Option<PathBuf>,
    pub backend: Option<Backend>,
    pub releases: Option<String>,
    pub engine: Option<String>,
}

impl<'a> Bundle<'a> {
    /// A kind whose weights, with its components, go to the model dir, once per call.
    pub fn model(mut self, model: impl Into<Model>) -> Self {
        self.models.push(model.into());
        self
    }

    /// The platform of the binaries. The default is this machine's.
    pub fn platform(mut self, platform: Platform) -> Self {
        self.platform = Some(platform);
        self
    }

    /// A backend whose binary goes to `<binary_dir>/<SERVER_VERSION>`, once per call; given with
    /// [`Bundle::binary_dir`].
    pub fn backend(mut self, backend: Backend) -> Self {
        self.backends.push(backend);
        self
    }

    /// Where the binaries go, given with [`Bundle::backend`].
    pub fn binary_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.binary_dir = Some(dir.into());
        self
    }

    /// Passes `dir` as `--model-dir`, once per call. The default is the binary's,
    /// `~/.cache/ggen/models`.
    pub fn model_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.model_dirs.push(dir.into());
        self
    }

    /// Passes `token` to the process as `HF_TOKEN`.
    pub fn hf_token(mut self, token: impl Into<String>) -> Self {
        self.hf_token = Some(token.into());
        self
    }

    /// Passes `token` to the process as `CIVITAI_TOKEN`.
    pub fn civitai_token(mut self, token: impl Into<String>) -> Self {
        self.civitai_token = Some(token.into());
        self
    }

    /// Computes the SHA-256 of each weight already in the model dir instead of trusting its
    /// record.
    pub fn verify(mut self, verify: bool) -> Self {
        self.verify = verify;
        self
    }

    /// Calls `f` with the kind and each progress of fetching its weights.
    pub fn on_progress(mut self, f: impl FnMut(&str, &Progress) + Send + 'a) -> Self {
        self.on_progress = Some(Box::new(f));
        self
    }

    #[doc(hidden)]
    pub async fn run_with(self, runner: Runner) -> Result<()> {
        let Bundle {
            models,
            platform: target,
            backends,
            binary_dir,
            model_dirs,
            hf_token,
            civitai_token,
            verify,
            mut on_progress,
        } = self;
        if binary_dir.is_none() != backends.is_empty() {
            let field = if binary_dir.is_none() {
                "binaryDir"
            } else {
                "backends"
            };
            return Err(
                Error::new(Code::InputInvalid, "binaryDir, backends: only together")
                    .with_field(field),
            );
        }
        let backend = match runner.backend {
            Some(backend) => backend,
            None => relay_backend(platform()?),
        };
        let binary = BinaryOptions {
            binary_dir: runner.binary_dir.clone(),
            prune_binaries: true,
            download: true,
            on_download: None,
            releases: runner.releases.clone(),
        };
        if let Some(dir) = binary_dir {
            let target = match target {
                Some(target) => target.as_str(),
                None => platform()?,
            };
            let resolved = resolve_binary(binary, Some(backend)).await?;
            let releases = runner.releases.as_deref().unwrap_or(binary::RELEASES_URL);
            place_binaries(&resolved.path, &dir, target, &backends, releases).await?;
        }
        if models.is_empty() {
            return Ok(());
        }
        let ggen = Builder {
            model_dirs,
            binary_dir: runner.binary_dir,
            backend: Some(backend),
            engine: runner.engine,
            hf_token,
            civitai_token,
            releases: runner.releases,
            ..Builder::default()
        }
        .open()
        .await?;
        let fetched = async {
            for model in &models {
                let mut job = ggen.fetch(FetchRequest {
                    kind: model.kind.clone(),
                    components: model.components.clone(),
                    verify,
                });
                if let Some(f) = &mut on_progress {
                    job = job.on_progress(move |p| f(&model.kind, p));
                }
                job.await?;
            }
            Ok(())
        }
        .await;
        ggen.close().await;
        fetched
    }
}

impl<'a> IntoFuture for Bundle<'a> {
    type Output = Result<()>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send + 'a>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.run_with(Runner::default()))
    }
}

impl fmt::Debug for Bundle<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bundle")
            .field("models", &self.models)
            .field("platform", &self.platform)
            .field("backends", &self.backends)
            .field("binary_dir", &self.binary_dir)
            .field("model_dirs", &self.model_dirs)
            .field("hf_token", &self.hf_token.as_ref().map(|_| "…"))
            .field("civitai_token", &self.civitai_token.as_ref().map(|_| "…"))
            .field("verify", &self.verify)
            .finish_non_exhaustive()
    }
}

/// A job's status. `queue_position` is set while queued.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub status: String,
    pub queue_position: Option<u32>,
    /// Progress of `status` from 0 to 1, or `None` while unknown.
    pub fraction: Option<f64>,
}

type Callback<'a, T> = Box<dyn FnMut(&T) + Send + 'a>;
type FamilyCallback<'a> = Box<dyn FnMut(&str, &Progress) + Send + 'a>;

/// A job of [`GGen::generate`] or [`GGen::fetch`], run by awaiting it.
#[must_use = "a job runs when it is awaited"]
pub struct Job<'a, R> {
    ggen: &'a GGen,
    request: R,
    id: Option<String>,
    on_progress: Option<Callback<'a, Progress>>,
    on_log: Option<Callback<'a, LogRecord>>,
}

impl<'a, R: Request + 'a> Job<'a, R> {
    /// The job ID, a random UUID by default. Resubmitting the ID of a finished job returns its
    /// result.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Calls `f` with each progress of the job, on the task that awaits it.
    pub fn on_progress(mut self, f: impl FnMut(&Progress) + Send + 'a) -> Self {
        self.on_progress = Some(Box::new(f));
        self
    }

    /// Calls `f` with each line added to the job log, on the task that awaits it.
    pub fn on_log(mut self, f: impl FnMut(&LogRecord) + Send + 'a) -> Self {
        self.on_log = Some(Box::new(f));
        self
    }

    async fn run(self) -> Result<R::Result> {
        let Job {
            ggen,
            request,
            id,
            mut on_progress,
            mut on_log,
        } = self;
        let encoded = request.encode()?;
        drop(request);
        let id = id.unwrap_or_else(new_id);
        let (serial, mut events) = ggen.session.submit(&id, &encoded)?;
        drop(encoded);
        let mut pending = CancelOnDrop {
            session: &ggen.session,
            id: &id,
            serial,
            armed: true,
        };
        loop {
            let Some(event) = events.recv().await else {
                pending.armed = false;
                return Err(Error::new(Code::ProcessExited, "the session ended"));
            };
            match event {
                JobEvent::Update(e) => {
                    if let Some(status) = e.status {
                        if let Some(f) = &mut on_progress {
                            f(&Progress {
                                status,
                                queue_position: e.queue_position,
                                fraction: e.fraction,
                            });
                        }
                    } else if let (Some(record), Some(f)) = (e.record, &mut on_log) {
                        f(&record);
                    }
                }
                JobEvent::Succeeded(e) => {
                    pending.armed = false;
                    let outputs = e
                        .outputs
                        .into_iter()
                        .map(|o| o.into_output(&ggen.moves))
                        .collect::<Result<_>>()?;
                    return R::decode(RawResult {
                        outputs,
                        request: e.request,
                    });
                }
                JobEvent::Failed(e) => {
                    pending.armed = false;
                    return Err(e);
                }
                JobEvent::Cancelled => {
                    pending.armed = false;
                    return Err(Error::new(
                        Code::Cancelled,
                        format!("job {id} was cancelled"),
                    ));
                }
            }
        }
    }
}

impl<'a, R: Request + 'a> IntoFuture for Job<'a, R> {
    type Output = Result<R::Result>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send + 'a>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.run())
    }
}

impl fmt::Debug for GGen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GGen")
            .field("backend", &self.session.backend)
            .field("pid", &self.session.pid)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let redacted = |secret: &Option<String>| secret.as_ref().map(|_| "…");
        f.debug_struct("Builder")
            .field("model_dirs", &self.model_dirs)
            .field("binary_dir", &self.binary_dir)
            .field("prune_binaries", &self.prune_binaries)
            .field("backend", &self.backend)
            .field("device", &self.device)
            .field("download", &self.download)
            .field("engine", &self.engine)
            .field("hf_token", &redacted(&self.hf_token))
            .field("civitai_token", &redacted(&self.civitai_token))
            .field("url", &self.url)
            .field("api_key", &redacted(&self.api_key))
            .field("host", &self.host)
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}

impl<R: fmt::Debug> fmt::Debug for Job<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Job")
            .field("request", &self.request)
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Cancels a job whose future is dropped before it ends.
struct CancelOnDrop<'a> {
    session: &'a Session,
    id: &'a str,
    serial: u64,
    armed: bool,
}

impl Drop for CancelOnDrop<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.session.cancel(self.id, self.serial);
        }
    }
}

/// The state of the server.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    pub status: String,
    pub version: String,
    pub backend: Backend,
    /// The `index` of the device in `devices` that runs jobs.
    pub device: u32,
    pub devices: Vec<HealthDevice>,
    /// The loaded model, if any.
    pub loaded: Option<LoadedSession>,
}

/// A device of the session's backend. Memory is in bytes.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthDevice {
    pub index: u32,
    pub name: String,
    pub memory_free: u64,
    pub memory_total: u64,
}

/// The model configuration a session holds.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedSession {
    pub family: String,
    /// `None` for the family's default variant.
    pub variant: Option<String>,
    pub config_id: String,
}

pub(crate) fn new_id() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("the OS random source");
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h = binary::hex(&b);
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}
