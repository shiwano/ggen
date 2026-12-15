mod parent;
mod run;
use bytes::Bytes;
use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser};
use ggen::{
    error::{Code, Error},
    openapi::openapi,
    operations::operations,
    server::{
        jobs::Jobs,
        uploads::{self, Uploads},
    },
    stdio,
};
use http_body_util::{BodyExt, Full, combinators::BoxBody};
use hyper::{
    Method, Request, Response, StatusCode,
    body::{Body as _, Frame, Incoming, SizeHint},
    header::{AUTHORIZATION, CONNECTION, CONTENT_LENGTH, CONTENT_TYPE, HOST, HeaderValue, ORIGIN},
    service::service_fn,
};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    convert::Infallible,
    env,
    io::{self, Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener},
    path::PathBuf,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context as TaskContext, Poll},
    time::{Duration, Instant},
};
use tokio::sync::mpsc;

#[derive(Parser)]
#[command(version)]
enum Cli {
    /// Serve the HTTP API
    Serve(ServeArgs),
    /// Exchange JSON lines over stdin and stdout
    Session(SessionArgs),
    /// Run one job and write its outputs
    Run(RunArgs),
    /// Download the default weights of kinds
    Fetch(FetchArgs),
    /// List the GPU backends this machine can run
    Devices,
    /// Write binaries and weights for shipping with an application
    Bundle(BundleArgs),
    /// Print the licenses of ggen and the software it includes
    Licenses,
    /// List or stop the instances that sessions started on GPU clouds
    #[command(subcommand)]
    Instances(InstancesCommand),
}

#[derive(clap::Subcommand)]
enum InstancesCommand {
    /// Print the instances as JSON
    List,
    /// Stop the instances without queued or running jobs and print them as JSON
    Stop(StopArgs),
}

#[derive(clap::Args)]
struct StopArgs {
    /// The names a session was given, such as with --runpod-name [default: every instance]
    #[arg(value_parser = ggen::runpod::check_name)]
    names: Vec<String>,
    /// Stop instances that a session or a job uses too
    #[arg(long)]
    force: bool,
}

#[derive(clap::Args)]
struct BundleArgs {
    kinds: Vec<String>,
    /// Writes the binaries to `<binary-dir>/<version>/`
    #[arg(long, requires = "backends")]
    binary_dir: Option<PathBuf>,
    #[arg(long, default_value_t = ggen::bundle::platform(),
          value_parser = clap::builder::PossibleValuesParser::new(ggen::bundle::PLATFORMS))]
    platform: String,
    #[arg(long = "backend", requires = "binary_dir",
          value_parser = clap::builder::PossibleValuesParser::new(ggen::bundle::BACKENDS))]
    backends: Vec<String>,
    #[arg(long, default_value_t = ggen::bundle::default_manifest())]
    manifest: String,
    #[arg(long)]
    model_dir: Vec<PathBuf>,
    #[arg(long = "allow-download-host")]
    allow_download_hosts: Vec<String>,
    /// Compute the SHA-256 of every weight already in the model dirs
    #[arg(long)]
    verify: bool,
}

#[derive(clap::Args)]
struct FetchArgs {
    #[arg(required = true)]
    kinds: Vec<String>,
    #[arg(long)]
    model_dir: Vec<PathBuf>,
    #[arg(long = "allow-download-host")]
    allow_download_hosts: Vec<String>,
    /// Compute the SHA-256 of every weight already in the model dirs
    #[arg(long)]
    verify: bool,
}

#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
enum EngineKind {
    Native,
    Fake,
}

#[derive(clap::Args)]
struct EngineArgs {
    #[arg(long)]
    model_dir: Vec<PathBuf>,
    #[arg(long)]
    backend: Option<String>,
    #[arg(long, default_value_t = 0)]
    device: usize,
    #[arg(long = "allow-download-host")]
    allow_download_hosts: Vec<String>,
    #[arg(long, value_enum, default_value_t = EngineKind::Native)]
    engine: EngineKind,
    #[arg(long)]
    offline: bool,
}

#[derive(clap::Args)]
struct ServeArgs {
    #[command(flatten)]
    engine: EngineArgs,
    #[arg(long, default_value = "127.0.0.1")]
    host: IpAddr,
    #[arg(long, default_value_t = 0)]
    port: u16,
    #[arg(long)]
    exit_on_stdin_eof: bool,
    /// Exit after this long with no lease, queued or running job, upload or output download
    #[arg(long, value_name = "SECONDS")]
    exit_when_unused: Option<u64>,
    /// How long a lease lasts without a renewal
    #[arg(long, value_name = "SECONDS", default_value_t = 60, hide = true)]
    lease_ttl: u64,
    #[arg(long, default_value_t = 500 << 20)]
    max_upload_bytes: u64,
    #[arg(long, default_value_t = 16 << 20)]
    max_job_bytes: u64,
    #[arg(long, value_name = "SECONDS", default_value_t = 3600)]
    job_ttl: u64,
    #[arg(long, value_name = "SECONDS", default_value_t = 3600)]
    upload_ttl: u64,
}

#[derive(clap::Args)]
struct SessionArgs {
    #[command(flatten)]
    engine: EngineArgs,
    #[arg(long, conflicts_with_all = ["model_dir", "backend", "device", "allow_download_hosts", "engine", "offline"])]
    url: Option<String>,
    /// Run jobs on a Runpod Pod with this GPU, such as "NVIDIA A40"; repeated, the first that can be placed
    #[arg(long = "runpod-gpu", value_name = "ID", requires = "runpod_name",
          conflicts_with_all = ["url", "model_dir", "backend", "device", "allow_download_hosts", "engine", "offline"])]
    runpod_gpus: Vec<String>,
    /// Names the Pod ggen-<NAME>; a session of the same name reuses it
    #[arg(long, value_name = "NAME", requires = "runpod_gpus", value_parser = ggen::runpod::check_name)]
    runpod_name: Option<String>,
    /// The Pod's container disk, which holds the weights
    #[arg(
        long,
        value_name = "GB",
        default_value_t = 100,
        requires = "runpod_gpus"
    )]
    runpod_container_disk: u32,
    /// Seconds the Pod stays once no session or job uses it, at least 60; a reused Pod keeps the value it was created with
    #[arg(long, value_name = "SECONDS", default_value_t = 300, requires = "runpod_gpus",
          value_parser = clap::value_parser!(u64).range(60..))]
    runpod_unused_timeout: u64,
    #[arg(long)]
    output_dir: Option<PathBuf>,
    #[arg(long, default_value_t = 16 << 20)]
    max_job_bytes: u64,
}

#[derive(clap::Args)]
struct RunArgs {
    #[arg(value_parser = clap::builder::PossibleValuesParser::new(
        ggen::operations::kinds().collect::<Vec<_>>()))]
    kind: String,
    #[command(flatten)]
    engine: EngineArgs,
    #[arg(long, conflicts_with_all = ["model_dir", "backend", "device", "allow_download_hosts", "engine", "offline"])]
    url: Option<String>,
    /// The file for the job's one output
    #[arg(short, long, conflicts_with = "output_dir")]
    output: Option<PathBuf>,
    /// The directory for the job's outputs [default: .]
    #[arg(long)]
    output_dir: Option<PathBuf>,
    /// A request body to start from, or - for stdin; the flags override its inputs and params
    #[arg(long, value_name = "FILE")]
    request: Option<PathBuf>,
    /// An output format, such as audio=ogg or frame=0
    #[arg(long = "format", value_name = "KEY=VALUE")]
    formats: Vec<String>,
}

struct Started {
    jobs: Arc<Jobs>,
    worker: std::thread::JoinHandle<()>,
    backend: String,
    device: usize,
}

fn model_dirs(dirs: Vec<PathBuf>) -> Result<Vec<PathBuf>, String> {
    if !dirs.is_empty() {
        return Ok(dirs);
    }
    let dir = ggen::default_model_dir().ok_or("no default model dir; pass --model-dir")?;
    Ok(vec![dir])
}

impl EngineArgs {
    fn start(self) -> Result<Started, String> {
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
                jobs,
                worker,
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
            jobs,
            worker,
            backend,
            device: self.device,
        })
    }
}

const API_KEY_ENV: &str = "GGEN_API_KEY";

fn api_key() -> Result<Option<String>, String> {
    match env::var(API_KEY_ENV) {
        Ok(key) if key.is_empty() => Err(format!("{API_KEY_ENV}: empty")),
        Ok(key) => Ok(Some(key)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(e) => Err(format!("{API_KEY_ENV}: {e}")),
    }
}

fn watch_stop_signals() {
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

fn exit_after_grace_period() {
    exit_with_after_grace_period(0);
}

fn exit_with_after_grace_period(status: i32) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        exit_now(status);
    });
}

fn exit_now(status: i32) -> ! {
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

const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// How long `run` waits for its job to end after a stop signal.
const RUN_STOP_WAIT: Duration = Duration::from_secs(15);
const CHUNK: usize = 64 * 1024;

static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn request_stop(signal: libc::c_int) {
    STOP.store(true, Ordering::Release);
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

type Body = BoxBody<Bytes, io::Error>;

fn full(bytes: impl Into<Bytes>) -> Body {
    Full::new(bytes.into())
        .map_err(|never| match never {})
        .boxed()
}

fn with_type(status: u16, media_type: &str, body: Body) -> Response<Body> {
    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::from_u16(status).unwrap();
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_str(media_type).unwrap());
    response
}

fn reply(status: u16, body: Value) -> Response<Body> {
    with_type(status, "application/json", full(body.to_string()))
}

fn fail(error: &Error) -> Response<Body> {
    let status = error.code.http_status().unwrap_or(500);
    reply(status, error.to_json())
}

fn closing(error: &Error) -> Response<Body> {
    let mut response = fail(error);
    response
        .headers_mut()
        .insert(CONNECTION, HeaderValue::from_static("close"));
    response
}

fn respond(result: Result<Value, Error>) -> Response<Body> {
    match result {
        Ok(body) => reply(200, body),
        Err(error) => fail(&error),
    }
}

fn not_found() -> Error {
    Error::new(Code::NotFound, "resource not found")
}

fn header(req: &Request<Incoming>, name: impl hyper::header::AsHeaderName) -> &str {
    req.headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
}

fn decode_path(path: &str) -> Option<String> {
    path.split('/')
        .map(|segment| {
            percent_encoding::percent_decode_str(segment)
                .decode_utf8()
                .ok()
                .filter(|s| !s.contains('/'))
        })
        .collect::<Option<Vec<_>>>()
        .map(|segments| segments.join("/"))
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(work).await.unwrap()
}

enum BodyError {
    TooLarge,
    Failed(io::Error),
}

fn body_error(error: io::Error, field: &str) -> Error {
    if error.kind() == io::ErrorKind::TimedOut {
        Error::new(Code::RequestTimeout, "request body timed out").at(field)
    } else {
        error.into()
    }
}

async fn next_chunk(body: &mut Incoming) -> Result<Option<Bytes>, io::Error> {
    loop {
        let frame = tokio::time::timeout(READ_TIMEOUT, body.frame())
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "request body timed out"))?;
        match frame {
            None => return Ok(None),
            Some(Err(error)) => return Err(io::Error::other(error)),
            Some(Ok(frame)) => {
                if let Ok(data) = frame.into_data() {
                    return Ok(Some(data));
                }
            }
        }
    }
}

fn declared_length(body: &Incoming) -> u64 {
    body.size_hint().lower()
}

async fn read_body(body: &mut Incoming, max: u64) -> Result<Vec<u8>, BodyError> {
    if declared_length(body) > max {
        return Err(BodyError::TooLarge);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = next_chunk(body).await.map_err(BodyError::Failed)? {
        if (bytes.len() + chunk.len()) as u64 > max {
            return Err(BodyError::TooLarge);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

struct ChannelBody {
    chunks: mpsc::Receiver<io::Result<Bytes>>,
    size: u64,
    /// Ends when hyper drops the body, which can be before its write buffer
    /// reaches a slow client.
    _transfer: Transfer,
}

impl hyper::body::Body for ChannelBody {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        self.chunks
            .poll_recv(cx)
            .map(|chunk| chunk.map(|chunk| chunk.map(Frame::data)))
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.size)
    }
}

#[derive(Default)]
struct Transfers(std::sync::Mutex<TransferCount>);

#[derive(Default)]
struct TransferCount {
    active: usize,
    started: u64,
    /// Transfers not yet accepted, which hold off closing but are not use.
    pending: usize,
    closed: bool,
}

struct Transfer {
    transfers: Arc<Transfers>,
    accepted: bool,
}

impl Transfers {
    fn begin(self: &Arc<Self>) -> Result<Transfer, Error> {
        let mut count = self.0.lock().unwrap();
        if count.closed {
            return Err(Error::stopping());
        }
        count.pending += 1;
        Ok(Transfer {
            transfers: self.clone(),
            accepted: false,
        })
    }

    fn count(&self) -> (usize, u64) {
        let count = self.0.lock().unwrap();
        (count.active, count.started)
    }

    /// Refuses transfers from now on if none started after the `started`th and `stop` succeeds.
    fn close_if(&self, started: u64, stop: impl FnOnce() -> bool) -> bool {
        let mut count = self.0.lock().unwrap();
        count.closed = count.closed
            || (count.active == 0 && count.pending == 0 && count.started == started && stop());
        count.closed
    }
}

struct Leases {
    ttl: Duration,
    state: std::sync::Mutex<LeaseState>,
}

#[derive(Default)]
struct LeaseState {
    expiries: HashMap<String, Instant>,
    renewed: u64,
    closed: bool,
}

impl LeaseState {
    fn live(&mut self) -> usize {
        let now = Instant::now();
        self.expiries.retain(|_, expiry| *expiry > now);
        self.expiries.len()
    }
}

impl Leases {
    fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            state: Default::default(),
        }
    }

    fn renew(&self, id: &str) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(Error::stopping());
        }
        state.live();
        state
            .expiries
            .insert(id.to_owned(), Instant::now() + self.ttl);
        state.renewed += 1;
        Ok(())
    }

    fn release(&self, id: &str) {
        self.state.lock().unwrap().expiries.remove(id);
    }

    /// The live leases, and the number of renewals ever made.
    fn count(&self) -> (usize, u64) {
        let mut state = self.state.lock().unwrap();
        (state.live(), state.renewed)
    }

    /// Refuses leases from now on if none is live or renewed after the `renewed`th and `stop` succeeds.
    fn close_if(&self, renewed: u64, stop: impl FnOnce() -> bool) -> bool {
        let mut state = self.state.lock().unwrap();
        state.closed = state.closed || (state.live() == 0 && state.renewed == renewed && stop());
        state.closed
    }
}

impl Transfer {
    fn accept(mut self) -> Self {
        let mut count = self.transfers.0.lock().unwrap();
        count.pending -= 1;
        count.active += 1;
        count.started += 1;
        drop(count);
        self.accepted = true;
        self
    }
}

impl Drop for Transfer {
    fn drop(&mut self) {
        let mut count = self.transfers.0.lock().unwrap();
        if self.accepted {
            count.active -= 1;
        } else {
            count.pending -= 1;
        }
    }
}

fn stream<R: Read + Send + 'static>(reader: R, size: u64, transfer: Transfer) -> Body {
    let (send, chunks) = mpsc::channel(4);
    tokio::spawn(async move {
        let mut reader = Some(reader);
        let mut buffer = vec![0; CHUNK];
        loop {
            let (r, b, read) = blocking(move || {
                let mut r: R = reader.unwrap();
                let read = r.read(&mut buffer);
                (r, buffer, read)
            })
            .await;
            (reader, buffer) = (Some(r), b);
            let chunk = match read {
                Ok(0) => break,
                Ok(n) => Ok(Bytes::copy_from_slice(&buffer[..n])),
                Err(error) => Err(error),
            };
            let failed = chunk.is_err();
            if send.send(chunk).await.is_err() || failed {
                break;
            }
        }
    });
    ChannelBody {
        chunks,
        size,
        _transfer: transfer,
    }
    .boxed()
}

struct Context {
    uploads: Uploads,
    jobs: Arc<Jobs>,
    backend: String,
    device: usize,
    key: Option<KeyDigest>,
    loopback: bool,
    max_job_bytes: u64,
    transfers: Arc<Transfers>,
    leases: Arc<Leases>,
    /// Whether leases and shutdown are served, with `--exit-when-unused`.
    leasing: bool,
}

impl Context {
    /// Stops unless something happened after `seen` or is still in use.
    fn close_if_unused(&self, (submitted, started, renewed): (u64, u64, u64)) -> bool {
        self.leases.close_if(renewed, || {
            self.transfers
                .close_if(started, || self.jobs.stop_if_idle(submitted))
        })
    }

    fn seen(&self) -> (u64, u64, u64) {
        (
            self.jobs.activity().1,
            self.transfers.count().1,
            self.leases.count().1,
        )
    }
}

impl Context {
    fn health(&self) -> Value {
        ggen::server::health(&self.backend, self.device, &self.jobs)
    }
}

fn query_value(query: &str, name: &str) -> Option<String> {
    url::form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

fn query_numbers(query: &str) -> Result<HashMap<String, u64>, Error> {
    url::form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| matches!(name.as_ref(), "since" | "waitMs" | "offset"))
        .map(|(name, value)| match value.parse() {
            Ok(number) => Ok((name.into_owned(), number)),
            Err(_) => {
                let message = format!("{name}: expected a non-negative integer");
                Err(Error::invalid(message).at(name))
            }
        })
        .collect()
}

async fn submit(mut req: Request<Incoming>, context: Arc<Context>, id: String) -> Response<Body> {
    let too_large = || {
        let error = Error::new(Code::PayloadTooLarge, "body exceeds --max-job-bytes");
        error.at("body")
    };
    let body = match read_body(req.body_mut(), context.max_job_bytes).await {
        Ok(body) => body,
        Err(BodyError::TooLarge) => return closing(&too_large()),
        Err(BodyError::Failed(error)) => return closing(&body_error(error, "body")),
    };
    let submission = blocking(move || {
        let body =
            serde_json::from_slice(&body).map_err(|e| Error::invalid(e.to_string()).at("body"))?;
        context
            .jobs
            .submit_with_uploads(&id, body, Some(&context.uploads))
    })
    .await;
    match submission {
        Ok(submission) => reply(if submission.created { 201 } else { 200 }, submission.job),
        Err(error) => fail(&error),
    }
}

async fn job_route(
    req: Request<Incoming>,
    context: Arc<Context>,
    id: String,
    suffix: String,
) -> Response<Body> {
    let numbers = match query_numbers(req.uri().query().unwrap_or("")) {
        Ok(numbers) => numbers,
        Err(error) => return fail(&error),
    };
    let number = |name: &str| numbers.get(name).copied();
    let jobs = context.jobs.clone();
    match (req.method().clone(), suffix.as_str()) {
        (Method::PUT, "") => submit(req, context, id).await,
        (Method::GET, "") => {
            let wait = number("waitMs").unwrap_or(0);
            respond(jobs.wait(&id, number("since"), wait).await)
        }
        (Method::POST, "cancel") => respond(blocking(move || jobs.cancel(&id)).await),
        (Method::DELETE, "") => {
            respond(blocking(move || jobs.delete(&id).map(|()| json!({}))).await)
        }
        (Method::GET, "log") => {
            let offset = number("offset").unwrap_or(0) as usize;
            respond(
                blocking(move || jobs.log(&id, offset))
                    .await
                    .map(|(records, next)| json!({"records": records, "nextOffset": next})),
            )
        }
        (Method::GET, suffix) => {
            let output = suffix
                .strip_prefix("outputs/")
                .and_then(|path| match path.split_once('/') {
                    None => Some((path.to_owned(), None)),
                    Some((name, index)) => index
                        .parse()
                        .ok()
                        .filter(|_| index.bytes().all(|b| b.is_ascii_digit()))
                        .map(|index| (name.to_owned(), Some(index))),
                })
                .ok_or_else(not_found);
            let transfer = match context.transfers.begin() {
                Ok(transfer) => transfer,
                Err(error) => return fail(&error),
            };
            let output = match output {
                Ok((name, index)) => blocking(move || jobs.output(&id, &name, index)).await,
                Err(error) => Err(error),
            };
            match output {
                Ok((reader, size, media_type)) => {
                    let body = stream(reader, size, transfer.accept());
                    let mut response = with_type(200, media_type, body);
                    response
                        .headers_mut()
                        .insert(CONTENT_LENGTH, HeaderValue::from(size));
                    response
                }
                Err(error) => fail(&error),
            }
        }
        _ => fail(&not_found()),
    }
}

async fn put_upload(
    mut req: Request<Incoming>,
    context: Arc<Context>,
    id: String,
) -> Response<Body> {
    let transfer = match context.transfers.begin() {
        Ok(transfer) => transfer,
        Err(error) => return closing(&error),
    };
    if declared_length(req.body()) > context.uploads.max_bytes() {
        return closing(&uploads::too_large());
    }
    let media = header(&req, CONTENT_TYPE).to_owned();
    let store = context.clone();
    let mut pending = match blocking(move || store.uploads.begin(&id, &media)).await {
        Ok(uploads::Started::New(pending)) => pending,
        Ok(uploads::Started::Existing(metadata)) => {
            let _transfer = transfer.accept();
            let mut response = reply(200, metadata);
            response
                .headers_mut()
                .insert(CONNECTION, HeaderValue::from_static("close"));
            return response;
        }
        Err(error) => return closing(&error),
    };
    let _transfer = transfer.accept();
    loop {
        let chunk = match next_chunk(req.body_mut()).await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(error) => return closing(&body_error(error, "upload")),
        };
        let written = blocking(move || pending.write(&chunk).map(|()| pending)).await;
        pending = match written {
            Ok(pending) => pending,
            Err(error) => return closing(&error),
        };
    }
    respond(blocking(move || context.uploads.finish(pending)).await)
}

async fn upload_route(req: Request<Incoming>, context: Arc<Context>, id: String) -> Response<Body> {
    match req.method().clone() {
        Method::PUT => put_upload(req, context, id).await,
        Method::HEAD => {
            let status = if context.uploads.metadata(&id).is_some() {
                StatusCode::OK
            } else {
                StatusCode::NOT_FOUND
            };
            let mut response = Response::new(full(Bytes::new()));
            *response.status_mut() = status;
            response
        }
        Method::DELETE if context.uploads.delete(&id) => reply(200, json!({})),
        Method::DELETE => fail(&Error::new(Code::NotFound, "upload not found")),
        _ => fail(&not_found()),
    }
}

/// A rebound DNS name reaches a loopback listener only with that name as Host.
fn local_host(host: &str) -> bool {
    if let Some(rest) = host.strip_prefix('[') {
        return rest
            .split_once(']')
            .is_some_and(|(ip, port)| ip.parse::<Ipv6Addr>().is_ok() && !port.contains(']'));
    }
    let name = host.split_once(':').map_or(host, |(name, _)| name);
    name.eq_ignore_ascii_case("localhost") || name.parse::<Ipv4Addr>().is_ok()
}

type KeyDigest = sha2::digest::Output<Sha256>;

/// Compares digests so that the time taken reveals neither the key's length nor its bytes.
fn same_secret(given: &str, key: &KeyDigest) -> bool {
    let given = Sha256::digest(given);
    let difference = given
        .iter()
        .zip(key.iter())
        .fold(0, |difference, (a, b)| difference | (a ^ b));
    std::hint::black_box(difference) == 0
}

async fn dispatch(req: Request<Incoming>, context: Arc<Context>) -> Response<Body> {
    if context.loopback && !local_host(header(&req, HOST)) {
        let message = "Host must be localhost or an IP address";
        return fail(&Error::new(Code::Unauthorized, message));
    }
    if context.loopback && req.headers().contains_key(ORIGIN) {
        let message = "a request from a web page is not accepted";
        return fail(&Error::new(Code::Unauthorized, message));
    }
    if context.key.as_ref().is_some_and(|key| {
        let token = header(&req, AUTHORIZATION).strip_prefix("Bearer ");
        !token.is_some_and(|token| same_secret(token, key))
    }) {
        return fail(&Error::new(Code::Unauthorized, "invalid bearer token"));
    }
    let Some(url) = decode_path(req.uri().path()) else {
        return fail(&not_found());
    };
    if let Some(path) = url.strip_prefix("/v1/jobs/") {
        let (id, suffix) = path.split_once('/').unwrap_or((path, ""));
        let (id, suffix) = (id.to_owned(), suffix.to_owned());
        return job_route(req, context, id, suffix).await;
    }
    if let Some(id) = url.strip_prefix("/v1/uploads/") {
        let id = id.to_owned();
        return upload_route(req, context, id).await;
    }
    if let Some(id) = url.strip_prefix("/v1/leases/")
        && context.leasing
    {
        return match *req.method() {
            Method::PUT => respond(
                context
                    .leases
                    .renew(id)
                    .map(|()| json!({"expiresInMs": context.leases.ttl.as_millis() as u64})),
            ),
            Method::DELETE => {
                context.leases.release(id);
                reply(200, json!({}))
            }
            _ => fail(&not_found()),
        };
    }
    match (req.method().clone(), url.as_str()) {
        (Method::GET, "/v1/health") => reply(200, blocking(move || context.health()).await),
        (Method::POST, "/v1/unload") => {
            respond(blocking(move || context.jobs.unload().map(|()| context.health())).await)
        }
        (Method::GET, "/v1/operations") => reply(200, operations()),
        (Method::GET, "/v1/jobs") => {
            let status = query_value(req.uri().query().unwrap_or(""), "status");
            respond(blocking(move || context.jobs.list(status.as_deref())).await)
        }
        (Method::GET, "/v1/uploads") => reply(200, context.uploads.list()),
        (Method::GET, "/v1/openapi.json") => reply(200, openapi().clone()),
        (Method::POST, "/v1/shutdown") if context.leasing => {
            if blocking(move || context.close_if_unused(context.seen())).await {
                tokio::spawn(async {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    STOP.store(true, Ordering::Release);
                });
                reply(202, json!({}))
            } else {
                let message = "a lease, a job or a transfer is in progress";
                fail(&Error::new(Code::JobConflict, message))
            }
        }
        _ => fail(&not_found()),
    }
}

async fn serve_http(listener: tokio::net::TcpListener, context: Arc<Context>) {
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(error) => {
                eprintln!("accept failed: {error}");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let context = context.clone();
        tokio::spawn(async move {
            let service = service_fn(move |req| {
                let context = context.clone();
                async move { Ok::<_, Infallible>(dispatch(req, context).await) }
            });
            let _ = hyper::server::conn::http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(READ_TIMEOUT)
                .half_close(true)
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

#[derive(Default)]
struct Unused {
    since: Option<Instant>,
    seen: (u64, u64, u64),
}

impl Unused {
    fn for_at_least(&mut self, limit: Duration, context: &Context) -> bool {
        let (busy, submitted) = context.jobs.activity();
        let (transferring, started) = context.transfers.count();
        let (leased, renewed) = context.leases.count();
        let seen = (submitted, started, renewed);
        let active = busy || transferring > 0 || leased > 0 || seen != self.seen;
        self.seen = seen;
        if active {
            self.since = None;
            return false;
        }
        self.since.get_or_insert_with(Instant::now).elapsed() >= limit
    }
}

fn serve(args: ServeArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let parent = parent::Parent::current()?;
    let key = api_key()?;
    eprintln!(
        "API key: {}",
        if key.is_some() { "required" } else { "none" }
    );
    let listener = TcpListener::bind((args.host, args.port))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let Started {
        jobs,
        worker,
        backend,
        device,
    } = args.engine.start()?;
    jobs.set_ttl(Duration::from_secs(args.job_ttl));
    let context = Arc::new(Context {
        uploads: Uploads::with_limit(args.max_upload_bytes)?
            .with_ttl(Duration::from_secs(args.upload_ttl)),
        jobs: jobs.clone(),
        backend,
        device,
        key: key.map(Sha256::digest),
        loopback: args.host.to_canonical().is_loopback(),
        max_job_bytes: args.max_job_bytes,
        transfers: Arc::default(),
        leases: Arc::new(Leases::new(Duration::from_secs(args.lease_ttl))),
        leasing: args.exit_when_unused.is_some(),
    });
    let watched = context.clone();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let listener = {
        let _guard = runtime.enter();
        tokio::net::TcpListener::from_std(listener)?
    };
    let sweeping = Arc::downgrade(&context);
    std::thread::spawn(move || {
        while let Some(context) = sweeping.upgrade() {
            let interval = context.uploads.sweep();
            drop(context);
            std::thread::sleep(interval);
        }
    });
    runtime.spawn(serve_http(listener, context));
    println!(
        "{}",
        json!({"event":"listening","host":args.host,"port":port})
    );
    io::stdout().flush()?;
    watch_stop_signals();
    if args.exit_on_stdin_eof {
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while matches!(io::stdin().read(&mut buffer), Ok(n) if n > 0) {}
            STOP.store(true, Ordering::Release);
        });
    }
    let unused_limit = args.exit_when_unused.map(Duration::from_secs);
    let mut unused = Unused::default();
    while parent.alive() && !STOP.load(Ordering::Acquire) {
        std::thread::sleep(Duration::from_millis(100));
        if unused_limit.is_some_and(|limit| unused.for_at_least(limit, &watched))
            && watched.close_if_unused(unused.seen)
        {
            eprintln!("exiting: unused for {}s", args.exit_when_unused.unwrap());
            break;
        }
    }
    drop(watched);
    exit_after_grace_period();
    jobs.stop();
    runtime.shutdown_background();
    ggen::output::remove_directory();
    worker.join().map_err(|_| "job worker panicked")?;
    Ok(())
}

fn session(args: SessionArgs) -> i32 {
    let fail = |message: String| {
        let error = Error::internal(message);
        println!(
            "{}",
            json!({"type": "error", "error": error.to_json()["error"]})
        );
        1
    };
    let parent = match parent::Parent::current() {
        Ok(parent) => parent,
        Err(error) => return fail(error.to_string()),
    };
    watch_stop_signals();
    let stopped = move || !parent.alive() || STOP.load(Ordering::Acquire);
    let mut options = stdio::Options {
        output_dir: args.output_dir,
        max_line_bytes: args.max_job_bytes,
        closing: || {},
    };
    let input = io::BufReader::new(io::stdin());
    let output = Box::new(io::stdout());
    if let Some(name) = args.runpod_name {
        let spec = ggen::runpod::Spec {
            name: &name,
            gpus: &args.runpod_gpus,
            container_disk: args.runpod_container_disk,
            unused_timeout: args.runpod_unused_timeout,
        };
        return runpod_session(&spec, options, output, stopped);
    }
    if let Some(url) = args.url {
        let key = match api_key() {
            Ok(key) => key,
            Err(error) => return fail(error),
        };
        options.closing = exit_after_grace_period;
        return stdio::run(
            stdio::Relay::new(&url, key),
            options,
            input,
            output,
            stopped,
        );
    }
    let Started {
        jobs,
        worker,
        backend,
        device,
    } = match args.engine.start() {
        Ok(started) => started,
        Err(error) => return fail(error),
    };
    let local = match stdio::Local::new(jobs.clone(), backend, device) {
        Ok(local) => local,
        Err(error) => return fail(error.to_string()),
    };
    let status = stdio::run(local, options, input, output, stopped);
    exit_after_grace_period();
    jobs.stop();
    ggen::output::remove_directory();
    let _ = worker.join();
    status
}

type Pod = (ggen::runpod::Runpod, ggen::runpod::Instance);

static POD: std::sync::Mutex<Option<Pod>> = std::sync::Mutex::new(None);

static POD_LEFT: AtomicBool = AtomicBool::new(false);
const POD_GRACE_PERIOD: Duration = Duration::from_secs(30);

/// Whether the Pod is gone or left to another session, once an earlier call
/// has finished releasing it.
fn release_pod() -> bool {
    let mut pod = POD.lock().unwrap();
    if let Some((runpod, instance)) = pod.take()
        && let Err(error) = runpod.release(&instance)
    {
        eprintln!("{error}");
        POD_LEFT.store(true, Ordering::Release);
    }
    !POD_LEFT.load(Ordering::Acquire)
}

/// Renews the lease until the Pod is released.
fn lease_pod((runpod, instance): Pod) {
    std::thread::spawn(move || {
        let mut every = instance.renew_every;
        loop {
            let next = Instant::now() + every;
            while Instant::now() < next {
                std::thread::sleep(Duration::from_millis(100));
                if POD.lock().unwrap().is_none() {
                    return;
                }
            }
            let held = POD.lock().unwrap();
            if held.is_none() {
                return;
            }
            if let ggen::runpod::Lease::Held(renew_every) = runpod.lease(&instance) {
                every = renew_every;
            }
            drop(held);
        }
    });
}

/// Exits with 1 if the session's jobs are not cancelled and the Pod released
/// within the grace period, so that the caller stops it.
fn close_pod() {
    std::thread::spawn(|| {
        std::thread::sleep(POD_GRACE_PERIOD);
        exit_now(1);
    });
}

/// Stdin, read from now on so that its end is seen before the session runs.
struct EarlyInput {
    chunks: std::sync::mpsc::Receiver<Vec<u8>>,
    chunk: io::Cursor<Vec<u8>>,
}

impl EarlyInput {
    fn start(ended: Arc<AtomicBool>) -> Self {
        let (send, chunks) = std::sync::mpsc::sync_channel(4);
        std::thread::spawn(move || {
            let mut stdin = io::stdin();
            loop {
                let mut chunk = vec![0; 64 << 10];
                match stdin.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        chunk.truncate(read);
                        if send.send(chunk).is_err() {
                            break;
                        }
                    }
                }
            }
            ended.store(true, Ordering::Release);
        });
        Self {
            chunks,
            chunk: io::Cursor::default(),
        }
    }
}

impl io::Read for EarlyInput {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let read = self.chunk.read(buffer)?;
            if read > 0 || buffer.is_empty() {
                return Ok(read);
            }
            match self.chunks.recv() {
                Ok(chunk) => self.chunk = io::Cursor::new(chunk),
                Err(_) => return Ok(0),
            }
        }
    }
}

fn runpod_session(
    spec: &ggen::runpod::Spec,
    mut options: stdio::Options,
    output: Box<dyn Write + Send>,
    stopped: impl Fn() -> bool + Send + Sync + 'static,
) -> i32 {
    let fail = |error: Error| {
        let event = json!({"type": "error", "error": error.to_json()["error"]});
        let _ = writeln!(io::stdout(), "{event}");
        1
    };
    let runpod = match ggen::runpod::Runpod::from_env() {
        Ok(runpod) => runpod,
        Err(error) => return fail(error),
    };
    let ended = Arc::new(AtomicBool::new(false));
    let input = io::BufReader::new(EarlyInput::start(ended.clone()));
    let started = Instant::now();
    let mut report = |status: &str| {
        let event = json!({"type": "provision", "name": spec.name, "status": status,
            "elapsedMs": started.elapsed().as_millis() as u64});
        if writeln!(io::stdout(), "{event}").is_err() {
            ended.store(true, Ordering::Release);
        }
    };
    let ended_or_stopped = || ended.load(Ordering::Acquire) || stopped();
    let instance = match runpod.start(spec, &mut report, &ended_or_stopped) {
        Ok(instance) => instance,
        Err(error) => return fail(error),
    };
    let relay = ggen::runpod::PodRelay::new(
        stdio::Relay::new(&instance.url, Some(instance.key.clone())),
        runpod.clone(),
        instance.id.clone(),
    );
    let pod = (runpod, instance);
    *POD.lock().unwrap() = Some(pod.clone());
    lease_pod(pod);
    options.closing = close_pod;
    let status = stdio::run(relay, options, input, output, stopped);
    if release_pod() { status } else { 1 }
}

fn instances(command: InstancesCommand) -> i32 {
    match list_instances(command) {
        Ok(entries) => {
            println!("{}", Value::Array(entries));
            0
        }
        Err(error) => {
            println!("{}", error.to_json());
            1
        }
    }
}

fn list_instances(command: InstancesCommand) -> Result<Vec<Value>, Error> {
    use ggen::runpod::Runpod;
    let mut entries = Vec::new();
    if !Runpod::configured() {
        return Ok(entries);
    }
    let runpod = Runpod::from_env()?;
    for pod in runpod.pods()? {
        let name = pod.name.strip_prefix("ggen-").unwrap_or(&pod.name);
        if let InstancesCommand::Stop(args) = &command
            && !args.names.is_empty()
            && !args.names.iter().any(|n| n == name)
        {
            continue;
        }
        let mut entry = json!({"provider": "runpod", "id": pod.id, "name": name, "gpu": pod.gpu,
            "status": pod.status, "createdAt": pod.created_at, "jobs": runpod.jobs(&pod)});
        if let InstancesCommand::Stop(args) = &command {
            if args.force {
                runpod.terminate(&pod.id)?;
            } else if !runpod.stop_if_unused(&pod)? {
                continue;
            }
        }
        entry["status"] = json!(match &command {
            InstancesCommand::Stop(_) => "TERMINATED",
            InstancesCommand::List => &pod.status,
        });
        entries.push(entry);
    }
    Ok(entries)
}

fn read_request(path: &PathBuf) -> Result<Value, String> {
    let text = if path.as_os_str() == "-" {
        io::read_to_string(io::stdin())
    } else {
        std::fs::read_to_string(path)
    };
    let text = text.map_err(|e| format!("--request: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("--request: {e}"))
}

fn report_progress(message: &Value, reported: &std::sync::Mutex<String>) {
    match message["type"].as_str() {
        Some("log") if message["record"]["level"] != "debug" => {
            let record = &message["record"];
            let _ = writeln!(
                io::stderr(),
                "{}: {}",
                record["level"].as_str().unwrap_or_default(),
                record["message"].as_str().unwrap_or_default()
            );
        }
        Some("status") => {
            let mut line = message["status"].as_str().unwrap_or_default().to_owned();
            if let Some(position) = message["queuePosition"].as_u64() {
                line = format!("{line} #{position}");
            }
            if let Some(fraction) = message["fraction"].as_f64() {
                line = format!("{line} {}%", (fraction * 100.0).floor());
            }
            let mut reported = reported.lock().unwrap();
            if *reported != line {
                let _ = writeln!(io::stderr(), "{line}");
                *reported = line;
            }
        }
        _ => {}
    }
}

fn run_job(args: RunArgs, matches: &ArgMatches) -> i32 {
    let fail = |message: String| {
        eprintln!("Error: {message}");
        1
    };
    let base = match args.request.as_ref().map(read_request).transpose() {
        Ok(base) => base,
        Err(error) => return fail(error),
    };
    let request = match run::request(
        &args.kind,
        matches,
        base,
        &args.formats,
        args.output.as_deref(),
    ) {
        Ok(request) => request,
        Err(error) => return fail(error),
    };
    let keep_existing = args.output.is_none() && args.output_dir.is_none();
    let dir = match (&args.output, args.output_dir) {
        (Some(output), _) => output
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), PathBuf::from),
        (None, dir) => dir.unwrap_or_else(|| PathBuf::from(".")),
    };
    let staging = std::fs::create_dir_all(&dir)
        .and_then(|()| std::path::absolute(&dir))
        .and_then(|dir| {
            let staging = tempfile::Builder::new()
                .prefix(".ggen-run-")
                .tempdir_in(&dir)?;
            Ok((dir, staging))
        });
    let (dir, staging) = match staging {
        Ok(staging) => staging,
        Err(error) => return fail(format!("{}: {error}", dir.display())),
    };
    let output = args.output.as_ref().map(std::path::absolute).transpose();
    match output {
        Ok(output)
            if output
                .iter()
                .chain([&staging.path().to_owned()])
                .all(|p| p.to_str().is_some()) => {}
        Ok(_) => return fail("the output path is not valid UTF-8".into()),
        Err(error) => return fail(format!("-o: {error}")),
    }
    watch_stop_signals();
    let staged = staging.path().to_owned();
    std::thread::spawn(move || {
        while !STOP.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(RUN_STOP_WAIT);
        let _ = std::fs::remove_dir_all(&staged);
        let _ = writeln!(io::stderr(), "{}", Error::cancelled().to_json());
        exit_now(1);
    });
    let stopped = || STOP.load(Ordering::Acquire);
    let reported = std::sync::Mutex::default();
    let report = move |message: &Value| report_progress(message, &reported);
    let staged = staging.path().to_owned();
    let mut shutdown = None;
    let message = if let Some(url) = args.url {
        let key = match api_key() {
            Ok(key) => key,
            Err(error) => return fail(error),
        };
        stdio::run_once(
            stdio::Relay::new(&url, key),
            &request,
            staged,
            report,
            stopped,
        )
    } else {
        let Started {
            jobs,
            worker,
            backend,
            device,
        } = match args.engine.start() {
            Ok(started) => started,
            Err(error) => return fail(error),
        };
        let local = match stdio::Local::new(jobs.clone(), backend, device) {
            Ok(local) => local,
            Err(error) => return fail(error.to_string()),
        };
        shutdown = Some((jobs, worker));
        stdio::run_once(local, &request, staged, report, stopped)
    };
    let status = match message["type"].as_str() {
        Some("succeeded") => {
            let mut outputs = message["outputs"].clone();
            let output = args.output.as_deref();
            match run::place(&mut outputs, staging.path(), output, &dir, keep_existing) {
                Ok(()) => {
                    println!(
                        "{}",
                        json!({"request": message["request"], "outputs": outputs})
                    );
                    0
                }
                Err(error) => fail(error),
            }
        }
        Some("cancelled") => {
            eprintln!("{}", Error::cancelled().to_json());
            1
        }
        _ => {
            let error = Error::from_detail(&message["error"])
                .unwrap_or_else(|| Error::internal(message["error"].to_string()));
            eprintln!("{}", error.to_json());
            1
        }
    };
    drop(staging);
    if let Some((jobs, worker)) = shutdown {
        exit_with_after_grace_period(status);
        jobs.stop();
        ggen::output::remove_directory();
        let _ = worker.join();
    }
    status
}

fn fetch(args: FetchArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let dirs = model_dirs(args.model_dir)?;
    exit_on_error(fetch_kinds(
        dirs,
        args.allow_download_hosts,
        args.kinds,
        args.verify,
    ))
}

fn exit_on_error(
    result: Result<(), Error>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Err(error) = result {
        eprintln!("{}", error.to_json());
        std::process::exit(1);
    }
    Ok(())
}

fn fetch_kinds(
    dirs: Vec<PathBuf>,
    hosts: Vec<String>,
    kinds: Vec<String>,
    verify: bool,
) -> Result<(), Error> {
    let (jobs, worker) = Jobs::start(dirs, "cpu".into(), hosts);
    watch_stop_signals();
    let mut result = Ok(());
    for (i, kind) in kinds.into_iter().enumerate() {
        let id = format!("fetch-{i}");
        let body =
            json!({"kind": ggen::operations::FETCH, "model": {"kind": kind}, "verify": verify});
        let mut job = match jobs.submit(&id, body) {
            Ok(submission) => submission.job,
            Err(error) => {
                result = Err(error);
                break;
            }
        };
        let mut reported = Value::Null;
        while !matches!(
            job["status"].as_str(),
            Some("succeeded" | "failed" | "cancelled")
        ) {
            if STOP.load(Ordering::Acquire) {
                jobs.cancel(&id)?;
            }
            if let Some(fraction) = job["fraction"].as_f64() {
                let percent = json!((fraction * 100.0).floor() as u64);
                if percent != reported {
                    eprintln!("{kind}: {percent}%");
                    reported = percent;
                }
            }
            job = jobs.get(&id, job["revision"].as_u64(), 200)?;
        }
        if job["status"] != "succeeded" {
            result = Err(Error::from_detail(&job["error"]).unwrap_or_else(Error::cancelled));
            break;
        }
        eprintln!("{kind}: done");
    }
    jobs.stop();
    if worker.join().is_err() {
        return Err(Error::internal("job worker panicked"));
    }
    result
}

fn bundle(args: BundleArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if args.kinds.is_empty() && args.binary_dir.is_none() {
        return Err("pass kinds, --binary-dir, or both".into());
    }
    if let Some(binary_dir) = &args.binary_dir {
        let manifest = ggen::bundle::read_manifest(&args.manifest)?;
        let binary_dir = &ggen::bundle::version_dir(&manifest, binary_dir)?;
        let _lock = ggen::bundle::lock(binary_dir)?;
        let reserved = ggen::bundle::reserve_manifest(&manifest, binary_dir)?;
        for (i, backend) in args.backends.iter().enumerate() {
            match ggen::bundle::install(&manifest, &args.platform, backend, binary_dir) {
                Ok(dir) => {
                    let key = format!("{}-{backend}", args.platform);
                    ggen::bundle::record_manifest(&manifest, &[key], binary_dir)?;
                    eprintln!("{}", dir.display());
                }
                Err(error) => {
                    if reserved && i == 0 {
                        ggen::bundle::withdraw_manifest(binary_dir)?;
                    }
                    return Err(error.into());
                }
            }
        }
    }
    if args.kinds.is_empty() {
        return Ok(());
    }
    let dirs = model_dirs(args.model_dir)?;
    exit_on_error(fetch_kinds(
        dirs,
        args.allow_download_hosts,
        args.kinds,
        args.verify,
    ))
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn cli_command() -> clap::Command {
    Cli::command()
}

fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut command = cli_command();
    let args: Vec<String> = env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    if let Some(kind) = run::named_kind(&command, &args) {
        command = command.mut_subcommand("run", |run| run::with_kind_args(run, kind));
    }
    let matches = command.get_matches();
    match Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit()) {
        Cli::Serve(args) => serve(args),
        Cli::Session(args) => std::process::exit(session(args)),
        Cli::Run(args) => {
            std::process::exit(run_job(args, matches.subcommand_matches("run").unwrap()))
        }
        Cli::Fetch(args) => fetch(args),
        Cli::Devices => {
            println!("{}", ggen_probe::devices());
            Ok(())
        }
        Cli::Bundle(args) => bundle(args),
        Cli::Instances(command) => std::process::exit(instances(command)),
        Cli::Licenses => {
            let licenses = include_str!(concat!(env!("OUT_DIR"), "/licenses.txt"));
            match io::stdout().write_all(licenses.as_bytes()) {
                Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error.into()),
                _ => Ok(()),
            }
        }
    }
}
