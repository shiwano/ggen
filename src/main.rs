mod parent;
mod run;
use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser};
use ggen::{
    error::Error,
    server::{
        http::{self, Context},
        jobs::Jobs,
        uploads::Uploads,
        usage::Unused,
    },
    stdio,
};
use serde_json::{Value, json};
use std::{
    env,
    io::{self, Read, Write},
    net::{IpAddr, TcpListener},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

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
    #[arg(long)]
    url: Option<String>,
    /// Run jobs on a Runpod Pod with this GPU, such as "NVIDIA A40"; repeated, the first that can be placed
    #[arg(
        long = "runpod-gpu",
        value_name = "ID",
        requires = "runpod_name",
        conflicts_with = "url"
    )]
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
    /// Keeps the outputs here instead of a temporary directory
    #[arg(long)]
    output_dir: Option<PathBuf>,
    /// How long a finished job and its outputs in the temporary directory last
    #[arg(long, value_name = "SECONDS", default_value_t = 3600, conflicts_with = "output_dir",
          value_parser = clap::value_parser!(u64).range(1..))]
    output_ttl: u64,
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
    #[arg(long)]
    url: Option<String>,
    /// The file for the job's one output
    #[arg(short, long, conflicts_with = "output_dir")]
    output: Option<PathBuf>,
    /// The directory for the job's outputs [default: .]
    #[arg(long)]
    output_dir: Option<PathBuf>,
    /// A request body to start from, or - for stdin; the flags override its inputs
    #[arg(long, value_name = "FILE")]
    request: Option<PathBuf>,
    /// An output format, such as audio=ogg, frame=0 or frames=0,-1
    #[arg(long = "format", value_name = "KEY=VALUE")]
    formats: Vec<String>,
}

struct Started {
    engine: Engine,
    backend: String,
    device: usize,
}

struct Engine {
    jobs: Arc<Jobs>,
    worker: std::thread::JoinHandle<()>,
}

impl Engine {
    /// Ends the process with `status` if the worker is still running after
    /// the grace period.
    fn stop(self, status: i32) -> Result<(), &'static str> {
        exit_with_after_grace_period(status);
        self.jobs.stop();
        ggen::output::remove_directory();
        self.worker.join().map_err(|_| "job worker panicked")
    }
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

/// How long `run` waits for its job to end after a stop signal.
const RUN_STOP_WAIT: Duration = Duration::from_secs(15);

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
    let uploads =
        Uploads::with_limit(args.max_upload_bytes)?.with_ttl(Duration::from_secs(args.upload_ttl));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let listener = {
        let _guard = runtime.enter();
        tokio::net::TcpListener::from_std(listener)?
    };
    let Started {
        engine,
        backend,
        device,
    } = args.engine.start()?;
    engine.jobs.set_ttl(Duration::from_secs(args.job_ttl));
    let context = Arc::new(Context::new(http::Options {
        uploads,
        jobs: engine.jobs.clone(),
        backend,
        device,
        api_key: key,
        loopback: args.host.to_canonical().is_loopback(),
        max_job_bytes: args.max_job_bytes,
        lease_ttl: Duration::from_secs(args.lease_ttl),
        leasing: args.exit_when_unused.is_some(),
        shutdown: Box::new(|| STOP.store(true, Ordering::Release)),
    }));
    let watched = context.clone();
    context.sweep_uploads();
    runtime.spawn(http::serve(listener, context));
    let listening = json!({"event":"listening","host":args.host,"port":port});
    let flushed = writeln!(io::stdout(), "{listening}").and_then(|()| io::stdout().flush());
    if flushed.is_ok() {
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
            if unused_limit.is_some_and(|limit| unused.close_after(limit, &watched.usage)) {
                eprintln!("exiting: unused for {}s", args.exit_when_unused.unwrap());
                break;
            }
        }
    }
    drop(watched);
    runtime.shutdown_background();
    engine.stop(i32::from(flushed.is_err()))?;
    Ok(flushed?)
}

fn session(args: SessionArgs) -> i32 {
    let fail = |message: String| {
        let error = Error::internal(message);
        let _ = writeln!(io::stdout(), "{}", error.event());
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
        output_ttl: Duration::from_secs(args.output_ttl),
        max_line_bytes: args.max_job_bytes,
        closing: || {},
    };
    let input = io::BufReader::new(io::stdin());
    let output = Box::new(io::stdout());
    if let Some(name) = args.runpod_name {
        let key = match api_key() {
            Ok(key) => key,
            Err(error) => return fail(error),
        };
        let spec = ggen::runpod::Spec {
            name: &name,
            gpus: &args.runpod_gpus,
            container_disk: args.runpod_container_disk,
            unused_timeout: args.runpod_unused_timeout,
            server_key: key.as_deref(),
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
        engine,
        backend,
        device,
    } = match args.engine.start() {
        Ok(started) => started,
        Err(error) => return fail(error),
    };
    let status = match stdio::Local::new(engine.jobs.clone(), backend, device) {
        Ok(local) => stdio::run(local, options, input, output, stopped),
        Err(error) => fail(error.to_string()),
    };
    let _ = engine.stop(status);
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
        let (send, chunks) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut stdin = io::stdin();
            let mut buffer = vec![0; 64 << 10];
            loop {
                match stdin.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        if send.send(buffer[..read].to_vec()).is_err() {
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
        let event = error.event();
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
        Ok(entries) => print_result(&Value::Array(entries)),
        Err(error) => {
            print_result(&error.to_json());
            1
        }
    }
}

/// Prints to stdout; a reader that has gone is no error.
fn print(text: impl std::fmt::Display) -> io::Result<()> {
    let mut stdout = io::stdout();
    match write!(stdout, "{text}").and_then(|()| stdout.flush()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error),
        _ => Ok(()),
    }
}

/// Prints a line and returns the exit status.
fn print_result(line: &impl std::fmt::Display) -> i32 {
    match print(format_args!("{line}\n")) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("Error: stdout: {error}");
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
            "status": pod.status, "createdAt": pod.created_at, "url": runpod.url(&pod.id),
            "jobs": runpod.jobs(&pod)});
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
            let staging = ggen::temp::Staging::new_in(&dir)?;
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
    let mut engine = None;
    let message = if let Some(url) = args.url {
        let key = match api_key() {
            Ok(key) => key,
            Err(error) => return fail(error),
        };
        Ok(stdio::run_once(
            stdio::Relay::new(&url, key),
            &request,
            staged,
            report,
            stopped,
        ))
    } else {
        let Started {
            engine: started,
            backend,
            device,
        } = match args.engine.start() {
            Ok(started) => started,
            Err(error) => return fail(error),
        };
        let local = stdio::Local::new(started.jobs.clone(), backend, device);
        engine = Some(started);
        local.map(|local| stdio::run_once(local, &request, staged, report, stopped))
    };
    let status = match message {
        Err(error) => fail(error.to_string()),
        Ok(message) => run_status(
            message,
            args.output.as_deref(),
            staging.path(),
            &dir,
            keep_existing,
        ),
    };
    drop(staging);
    if let Some(engine) = engine {
        let _ = engine.stop(status);
    }
    status
}

fn run_status(
    message: Value,
    output: Option<&Path>,
    staging: &Path,
    dir: &Path,
    keep_existing: bool,
) -> i32 {
    match message["type"].as_str() {
        Some("succeeded") => {
            let mut outputs = message["outputs"].clone();
            match run::place(&mut outputs, staging, output, dir, keep_existing) {
                Ok(()) => print_result(&json!({"request": message["request"], "outputs": outputs})),
                Err(error) => {
                    eprintln!("Error: {error}");
                    1
                }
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
    }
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
    let engine_args: Vec<_> = <EngineArgs as clap::Args>::augment_args(clap::Command::new(""))
        .get_arguments()
        .map(|arg| arg.get_id().clone())
        .collect();
    let without_engine = |arg: clap::Arg| arg.conflicts_with_all(engine_args.clone());
    Cli::command()
        .mut_subcommand("session", |session| {
            session
                .mut_arg("url", without_engine)
                .mut_arg("runpod_gpus", without_engine)
        })
        .mut_subcommand("run", |run| run.mut_arg("url", without_engine))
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
            print(format_args!("{}\n", ggen_probe::devices()))?;
            Ok(())
        }
        Cli::Bundle(args) => bundle(args),
        Cli::Instances(command) => std::process::exit(instances(command)),
        Cli::Licenses => {
            print(include_str!(concat!(env!("OUT_DIR"), "/licenses.txt")))?;
            Ok(())
        }
    }
}
