use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};

use serde::Deserialize;
use tokio::io::AsyncReadExt;
use tokio::process::{ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::{Notify, watch};

use crate::error::{Code, Error, ErrorDetail, Result};

const STDERR_TAIL: usize = 16 * 1024;

/// A `ggen` process that lives until its stdin ends.
pub(crate) struct Child {
    pub(crate) stdin: ChildStdin,
    pub(crate) stdout: ChildStdout,
    pub(crate) stderr: Tail,
    pub(crate) pid: Option<u32>,
    pub(crate) kill: Arc<Notify>,
    pub(crate) exited: Exited,
}

/// The end of the stderr so far.
#[derive(Clone, Default)]
pub(crate) struct Tail(Arc<Mutex<Vec<u8>>>);

impl Tail {
    pub(crate) fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }

    async fn read(self, mut stderr: ChildStderr) {
        let mut buf = vec![0; 8192];
        while let Ok(n) = stderr.read(&mut buf).await {
            if n == 0 {
                return;
            }
            let mut tail = self.0.lock().unwrap();
            tail.extend_from_slice(&buf[..n]);
            let excess = tail.len().saturating_sub(STDERR_TAIL);
            tail.drain(..excess);
        }
    }
}

/// Kills the process when the start is abandoned.
pub(crate) struct KillOnDrop(pub(crate) Option<Arc<Notify>>);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        if let Some(kill) = &self.0 {
            kill.notify_one();
        }
    }
}

#[derive(Clone)]
pub(crate) struct Exit {
    pub(crate) success: bool,
    /// [`Code::ProcessExited`] with how it ended.
    pub(crate) error: Error,
}

#[derive(Clone)]
pub(crate) struct Exited(watch::Receiver<Option<Exit>>);

impl Exited {
    /// Waits until the process exited and its stderr ended.
    pub(crate) async fn wait(&self) -> Exit {
        let mut exit = self.0.clone();
        match exit.wait_for(Option::is_some).await {
            Ok(exit) => exit.clone().expect("an exit"),
            Err(_) => Exit {
                success: false,
                error: Error::new(Code::ProcessExited, "the process ended"),
            },
        }
    }
}

pub(crate) fn start(
    binary: &Path,
    command: &str,
    args: Vec<OsString>,
    env: Vec<(&'static str, String)>,
) -> Result<Child> {
    let mut child = Command::new(binary)
        .arg(command)
        .args(args)
        .env_remove("GGEN_API_KEY")
        .envs(env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| Error::new(Code::ProcessExited, format!("{}: {e}", binary.display())))?;
    let tail = Tail::default();
    let kill = Arc::new(Notify::new());
    let (exit, exited) = watch::channel(None);
    let started = Child {
        stdin: child.stdin.take().expect("piped stdin"),
        stdout: child.stdout.take().expect("piped stdout"),
        stderr: tail.clone(),
        pid: child.id(),
        kill: kill.clone(),
        exited: Exited(exited),
    };
    let stderr = child.stderr.take().expect("piped stderr");
    let stderr = tokio::spawn(tail.clone().read(stderr));
    tokio::spawn(wait(child, kill, stderr, tail, binary.to_path_buf(), exit));
    Ok(started)
}

async fn wait(
    mut child: tokio::process::Child,
    kill: Arc<Notify>,
    stderr: tokio::task::JoinHandle<()>,
    tail: Tail,
    binary: PathBuf,
    exit: watch::Sender<Option<Exit>>,
) {
    let status = tokio::select! {
        status = child.wait() => status,
        () = kill.notified() => {
            let _ = child.start_kill();
            child.wait().await
        }
    };
    let _ = stderr.await;
    let (success, how) = match status {
        Ok(status) => (status.success(), status.to_string()),
        Err(e) => (false, e.to_string()),
    };
    let error = Error::new(
        Code::ProcessExited,
        format!("{} exited ({how})", binary.display()),
    )
    .with_stderr(tail.text());
    let _ = exit.send(Some(Exit { success, error }));
}

/// Runs `binary` with `env` set, or removed where it is `None`, and gives its stdout, or the
/// error it printed there.
pub(crate) async fn run(
    binary: &Path,
    args: &[impl AsRef<OsStr>],
    env: &[(&str, Option<&str>)],
) -> Result<Vec<u8>, Error> {
    let command = std::iter::once(binary.display().to_string())
        .chain(
            args.iter()
                .map(|a| a.as_ref().to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>()
        .join(" ");
    let mut process = Command::new(binary);
    process.args(args).stdin(Stdio::null()).kill_on_drop(true);
    for (name, value) in env {
        match value {
            Some(value) => process.env(name, value),
            None => process.env_remove(name),
        };
    }
    let output = process
        .output()
        .await
        .map_err(|e| Error::new(Code::ProcessExited, format!("{command}: {e}")))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let tail = &output.stderr[output.stderr.len().saturating_sub(STDERR_TAIL)..];
    let stderr = String::from_utf8_lossy(tail).into_owned();
    #[derive(Deserialize)]
    struct Printed {
        error: Option<ErrorDetail>,
    }
    if let Ok(Printed { error: Some(error) }) = serde_json::from_slice(&output.stdout) {
        return Err(ErrorDetail::into_error(Some(error)).with_stderr(stderr));
    }
    let code = output.status.code().unwrap_or(-1);
    Err(
        Error::new(Code::ProcessExited, format!("{command} exited with {code}"))
            .with_stderr(stderr),
    )
}
