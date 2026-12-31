use clap::{CommandFactory, Parser};
use std::{net::IpAddr, path::PathBuf};

#[derive(Parser)]
#[command(version)]
pub enum Cli {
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
pub enum InstancesCommand {
    /// Print the instances as JSON
    List,
    /// Stop the instances without queued or running jobs and print them as JSON
    Stop(StopArgs),
}

#[derive(clap::Args)]
pub struct StopArgs {
    /// The names a session was given, such as with --runpod-name [default: every instance]
    #[arg(value_parser = ggen::runpod::check_name)]
    pub names: Vec<String>,
    /// Stop instances that a session or a job uses too
    #[arg(long)]
    pub force: bool,
}

#[derive(clap::Args)]
pub struct BundleArgs {
    pub kinds: Vec<String>,
    /// Writes the binaries to `<binary-dir>/<version>/`
    #[arg(long, requires = "backends")]
    pub binary_dir: Option<PathBuf>,
    #[arg(long, default_value_t = ggen::bundle::platform(),
          value_parser = clap::builder::PossibleValuesParser::new(ggen::bundle::PLATFORMS))]
    pub platform: String,
    #[arg(long = "backend", requires = "binary_dir",
          value_parser = clap::builder::PossibleValuesParser::new(ggen::bundle::BACKENDS))]
    pub backends: Vec<String>,
    #[arg(long, default_value_t = ggen::bundle::default_manifest())]
    pub manifest: String,
    #[arg(long)]
    pub model_dir: Vec<PathBuf>,
    #[arg(long = "allow-download-host")]
    pub allow_download_hosts: Vec<String>,
    /// Compute the SHA-256 of every weight already in the model dirs
    #[arg(long)]
    pub verify: bool,
}

#[derive(clap::Args)]
pub struct FetchArgs {
    #[arg(required = true)]
    pub kinds: Vec<String>,
    #[arg(long)]
    pub model_dir: Vec<PathBuf>,
    #[arg(long = "allow-download-host")]
    pub allow_download_hosts: Vec<String>,
    /// Compute the SHA-256 of every weight already in the model dirs
    #[arg(long)]
    pub verify: bool,
}

#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
pub enum EngineKind {
    Native,
    Fake,
}

#[derive(clap::Args)]
pub struct EngineArgs {
    #[arg(long)]
    pub model_dir: Vec<PathBuf>,
    #[arg(long)]
    pub backend: Option<String>,
    #[arg(long, default_value_t = 0)]
    pub device: usize,
    #[arg(long = "allow-download-host")]
    pub allow_download_hosts: Vec<String>,
    #[arg(long, value_enum, default_value_t = EngineKind::Native)]
    pub engine: EngineKind,
    #[arg(long)]
    pub offline: bool,
}

#[derive(clap::Args)]
pub struct ServeArgs {
    #[command(flatten)]
    pub engine: EngineArgs,
    #[arg(long, default_value = "127.0.0.1")]
    pub host: IpAddr,
    #[arg(long, default_value_t = 0)]
    pub port: u16,
    #[arg(long)]
    pub exit_on_stdin_eof: bool,
    /// Exit after this long with no lease, queued or running job, upload or output download
    #[arg(long, value_name = "SECONDS")]
    pub exit_when_unused: Option<u64>,
    /// How long a lease lasts without a renewal
    #[arg(long, value_name = "SECONDS", default_value_t = 60, hide = true)]
    pub lease_ttl: u64,
    #[arg(long, default_value_t = 500 << 20)]
    pub max_upload_bytes: u64,
    #[arg(long, default_value_t = 16 << 20)]
    pub max_job_bytes: u64,
    #[arg(long, value_name = "SECONDS", default_value_t = 3600)]
    pub job_ttl: u64,
    #[arg(long, value_name = "SECONDS", default_value_t = 3600)]
    pub upload_ttl: u64,
}

#[derive(clap::Args)]
pub struct SessionArgs {
    #[command(flatten)]
    pub engine: EngineArgs,
    #[arg(long)]
    pub url: Option<String>,
    /// Run jobs on a Runpod Pod with this GPU, such as "NVIDIA A40"; repeated, the first that can be placed
    #[arg(
        long = "runpod-gpu",
        value_name = "ID",
        requires = "runpod_name",
        conflicts_with = "url"
    )]
    pub runpod_gpus: Vec<String>,
    /// Names the Pod ggen-<NAME>; a session of the same name reuses it
    #[arg(long, value_name = "NAME", requires = "runpod_gpus", value_parser = ggen::runpod::check_name)]
    pub runpod_name: Option<String>,
    /// The Pod's container disk, which holds the weights
    #[arg(
        long,
        value_name = "GB",
        default_value_t = 100,
        requires = "runpod_gpus"
    )]
    pub runpod_container_disk: u32,
    /// Seconds the Pod stays once no session or job uses it, at least 60; a reused Pod keeps the value it was created with
    #[arg(long, value_name = "SECONDS", default_value_t = 300, requires = "runpod_gpus",
          value_parser = clap::value_parser!(u64).range(60..))]
    pub runpod_unused_timeout: u64,
    /// Keeps the outputs here instead of a temporary directory
    #[arg(long)]
    pub output_dir: Option<PathBuf>,
    /// How long a finished job and its outputs in the temporary directory last
    #[arg(long, value_name = "SECONDS", default_value_t = 3600, conflicts_with = "output_dir",
          value_parser = clap::value_parser!(u64).range(1..))]
    pub output_ttl: u64,
    #[arg(long, default_value_t = 16 << 20)]
    pub max_job_bytes: u64,
}

#[derive(clap::Args)]
pub struct RunArgs {
    #[arg(value_parser = clap::builder::PossibleValuesParser::new(
        ggen::operations::kinds().collect::<Vec<_>>()))]
    pub kind: String,
    #[command(flatten)]
    pub engine: EngineArgs,
    #[arg(long)]
    pub url: Option<String>,
    /// The file for the job's one output
    #[arg(short, long, conflicts_with = "output_dir")]
    pub output: Option<PathBuf>,
    /// The directory for the job's outputs [default: .]
    #[arg(long)]
    pub output_dir: Option<PathBuf>,
    /// A request body to start from, or - for stdin; the flags override its inputs
    #[arg(long, value_name = "FILE")]
    pub request: Option<PathBuf>,
    /// An output format, such as audio=ogg, frame=0 or frames=0,-1
    #[arg(long = "format", value_name = "KEY=VALUE")]
    pub formats: Vec<String>,
}

/// The command line, without the flags of a kind given to `run`.
pub fn command() -> clap::Command {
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
