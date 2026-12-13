use std::ffi::OsString;
use std::fmt;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;

use serde::Deserialize;

use crate::error::{Code, Error, ErrorDetail, Result};

/// A session on a Runpod Pod, for [`crate::Builder::runpod`]. Its api key also serves
/// [`crate::Builder::instances`] and [`crate::Builder::stop_instances`].
#[derive(Clone, Default)]
pub struct Runpod {
    gpus: Vec<String>,
    name: Option<String>,
    container_disk: Option<u32>,
    unused_timeout: Option<u32>,
    api_key: Option<String>,
}

impl Runpod {
    /// The GPU IDs, such as `NVIDIA A40`, tried in order until one can be placed.
    pub fn new<S: Into<String>>(gpus: impl IntoIterator<Item = S>) -> Self {
        Self {
            gpus: gpus.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    /// `--runpod-name`: the Pod is `ggen-<name>`, and a session of the same name reuses it. The
    /// default is a random name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// `--runpod-container-disk`: the GB of the Pod's container disk, which holds the weights.
    /// The default is 100.
    pub fn container_disk(mut self, gb: u32) -> Self {
        self.container_disk = Some(gb);
        self
    }

    /// `--runpod-unused-timeout`: the seconds the Pod stays once no session or job uses it, at
    /// least 60. The default is 300. A reused Pod keeps the value it was created with.
    pub fn unused_timeout(mut self, seconds: u32) -> Self {
        self.unused_timeout = Some(seconds);
        self
    }

    /// The default is the `RUNPOD_API_KEY` environment variable.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    pub(crate) fn api_key_env(&self) -> Option<(&'static str, String)> {
        self.api_key.clone().map(|key| ("RUNPOD_API_KEY", key))
    }

    pub(crate) fn check(&self) -> Result<()> {
        if self.gpus.is_empty() || self.gpus.iter().any(String::is_empty) {
            return Err(
                Error::new(Code::InputInvalid, "runpod.gpu: expected GPU IDs")
                    .with_field("runpod.gpu"),
            );
        }
        if let Some(name) = &self.name {
            check_name(name, "runpod.name")?;
        }
        for (field, value, least) in [
            ("containerDisk", self.container_disk, 1),
            ("unusedTimeout", self.unused_timeout, 60),
        ] {
            if value.is_some_and(|v| v < least) {
                return Err(Error::new(
                    Code::InputInvalid,
                    format!("runpod.{field}: expected an integer of at least {least}"),
                )
                .with_field(format!("runpod.{field}")));
            }
        }
        Ok(())
    }

    pub(crate) fn args(&self) -> Vec<OsString> {
        let name = self.name.clone().unwrap_or_else(|| {
            let mut b = [0u8; 8];
            getrandom::fill(&mut b).expect("the OS random source");
            crate::binary::hex(&b)
        });
        let mut args = vec![format!("--runpod-name={name}").into()];
        for gpu in &self.gpus {
            args.push(format!("--runpod-gpu={gpu}").into());
        }
        if let Some(gb) = self.container_disk {
            args.push(format!("--runpod-container-disk={gb}").into());
        }
        if let Some(seconds) = self.unused_timeout {
            args.push(format!("--runpod-unused-timeout={seconds}").into());
        }
        args
    }
}

impl fmt::Debug for Runpod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Runpod")
            .field("gpus", &self.gpus)
            .field("name", &self.name)
            .field("container_disk", &self.container_disk)
            .field("unused_timeout", &self.unused_timeout)
            .field("api_key", &self.api_key.as_ref().map(|_| "…"))
            .finish()
    }
}

/// The start of a session's Pod, until its server answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provision {
    /// [`Runpod::name`], or the random one.
    pub name: String,
    /// `creating` the Pod, `starting` its container, or `waiting` for its server.
    pub status: String,
    /// Since the session started.
    pub elapsed_ms: u64,
}

pub(crate) type OnProvision = Arc<dyn Fn(&Provision) + Send + Sync>;

/// An instance a session started on a GPU cloud, as `ggen instances list` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    /// `runpod`.
    pub provider: String,
    /// The provider's ID of the instance.
    pub id: String,
    /// The session's name, such as [`Runpod::name`].
    pub name: String,
    pub gpu: String,
    pub status: String,
    pub created_at: String,
    /// Queued and running jobs, or `None` when its server does not answer.
    pub jobs: Option<u32>,
}

pub(crate) fn check_name(name: &str, field: &str) -> Result<()> {
    let valid = (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if valid {
        return Ok(());
    }
    Err(Error::new(
        Code::InputInvalid,
        format!("{field}: expected 1 to 32 of a-z, 0-9 and -"),
    )
    .with_field(field))
}

/// Runs `ggen instances <args>` and gives the instances it printed, or the error it printed.
pub(crate) async fn instances(
    binary: &Path,
    args: Vec<OsString>,
    env: Option<(&'static str, String)>,
) -> Result<Vec<Instance>> {
    let command = std::iter::once(binary.display().to_string())
        .chain(std::iter::once("instances".into()))
        .chain(args.iter().map(|a| a.to_string_lossy().into_owned()))
        .collect::<Vec<_>>()
        .join(" ");
    let output = tokio::process::Command::new(binary)
        .arg("instances")
        .args(&args)
        .env_remove("GGEN_API_KEY")
        .envs(env)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| Error::new(Code::ProcessExited, format!("{command}: {e}")))?;
    let stderr = || {
        let tail = &output.stderr[output.stderr.len().saturating_sub(8192)..];
        String::from_utf8_lossy(tail).into_owned()
    };
    if output.status.success() {
        return serde_json::from_slice(&output.stdout)
            .map_err(|e| Error::new(Code::Internal, format!("{command}: {e}")));
    }
    #[derive(Deserialize)]
    struct Printed {
        error: Option<ErrorDetail>,
    }
    if let Ok(Printed { error: Some(error) }) = serde_json::from_slice(&output.stdout) {
        return Err(ErrorDetail::into_error(Some(error)).with_stderr(stderr()));
    }
    let code = output.status.code().unwrap_or(-1);
    Err(
        Error::new(Code::ProcessExited, format!("{command} exited with {code}"))
            .with_stderr(stderr()),
    )
}
