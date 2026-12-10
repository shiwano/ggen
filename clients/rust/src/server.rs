use std::ffi::OsString;
use std::fmt;
use std::net::Ipv6Addr;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::{Notify, oneshot, watch};
use tokio::task::JoinHandle;

use crate::binary::Backend;
use crate::error::{Code, Error, Result};
use crate::session::{KillOnDrop, Tail, read_stderr, tail_text};

#[derive(Clone)]
struct Exit {
    success: bool,
    error: Error,
}

/// One `ggen serve` process, from [`Builder::serve`](crate::Builder::serve). It lives until
/// [`Server::close`], or until it is dropped, which ends the process without waiting for it.
pub struct Server {
    backend: Backend,
    host: String,
    port: u16,
    url: String,
    pid: Option<u32>,
    stdin: Mutex<Option<ChildStdin>>,
    closing: AtomicBool,
    exit: watch::Receiver<Option<Exit>>,
}

impl Server {
    pub(crate) async fn start(
        binary: &Path,
        backend: Backend,
        args: Vec<OsString>,
        env: Vec<(&'static str, String)>,
    ) -> Result<Self> {
        let mut child = Command::new(binary)
            .arg("serve")
            .args(args)
            .arg("--exit-on-stdin-eof")
            .env_remove("GGEN_API_KEY")
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| Error::new(Code::ProcessExited, format!("{}: {e}", binary.display())))?;
        let pid = child.id();
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let stderr = child.stderr.take().expect("piped stderr");

        let tail = Tail::default();
        let kill = Arc::new(Notify::new());
        let (first_tx, first) = oneshot::channel();
        let (exit_tx, exit) = watch::channel(None);
        tokio::spawn(read_stdout(stdout, first_tx));
        let stderr = tokio::spawn(read_stderr(stderr, tail.clone()));
        tokio::spawn(wait(
            child,
            kill.clone(),
            stderr,
            tail,
            binary.to_path_buf(),
            exit_tx,
        ));

        let mut abandon = KillOnDrop(Some(kill));
        let Ok(line) = first.await else {
            let mut exit = exit.clone();
            let Ok(exit) = exit.wait_for(Option::is_some).await else {
                return Err(Error::new(Code::ProcessExited, "the server ended"));
            };
            return Err(exit.as_ref().expect("an exit").error.clone());
        };
        let Some((host, port)) = listening(&line) else {
            return Err(Error::new(
                Code::ProcessExited,
                format!(
                    "{}: unexpected output: {}",
                    binary.display(),
                    String::from_utf8_lossy(&line).trim_end()
                ),
            ));
        };
        abandon.0 = None;
        Ok(Self {
            backend,
            url: format!("http://{}:{port}", url_host(&host)),
            host,
            port,
            pid,
            stdin: Mutex::new(Some(stdin)),
            closing: AtomicBool::new(false),
            exit,
        })
    }

    /// The backend the server runs.
    pub fn backend(&self) -> Backend {
        self.backend
    }

    /// The address it listens on.
    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// The URL to pass to [`Builder::url`](crate::Builder::url): the loopback address when it
    /// listens on every address.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The process ID of `ggen serve`.
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// Waits for the process to exit: `Ok` after [`Server::close`] or a clean exit,
    /// [`Code::ProcessExited`] otherwise.
    pub async fn wait(&self) -> Result<()> {
        let mut exit = self.exit.clone();
        let exit = match exit.wait_for(Option::is_some).await {
            Ok(exit) => exit.clone().expect("an exit"),
            Err(_) => return Err(Error::new(Code::ProcessExited, "the server ended")),
        };
        if exit.success || self.closing.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err(exit.error)
        }
    }

    /// Cancels unfinished jobs and waits for the process to exit.
    pub async fn close(&self) {
        self.closing.store(true, Ordering::SeqCst);
        drop(self.stdin.lock().unwrap().take());
        let _ = self.wait().await;
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.stdin.lock().unwrap().take());
    }
}

impl fmt::Debug for Server {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Server")
            .field("backend", &self.backend)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("url", &self.url)
            .field("pid", &self.pid)
            .finish_non_exhaustive()
    }
}

/// Sends the first line, then reads the rest so that the process never blocks on its stdout.
async fn read_stdout(stdout: ChildStdout, first: oneshot::Sender<Vec<u8>>) {
    let mut stdout = BufReader::new(stdout);
    let mut line = Vec::new();
    match stdout.read_until(b'\n', &mut line).await {
        Ok(n) if n > 0 => {
            let _ = first.send(line);
        }
        _ => return,
    }
    let _ = tokio::io::copy_buf(&mut stdout, &mut tokio::io::sink()).await;
}

async fn wait(
    mut child: Child,
    kill: Arc<Notify>,
    stderr: JoinHandle<()>,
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
    .with_stderr(tail_text(&tail));
    let _ = exit.send(Some(Exit { success, error }));
}

/// The host and port of the `listening` event.
pub(crate) fn listening(line: &[u8]) -> Option<(String, u16)> {
    let event: Value = serde_json::from_slice(line).ok()?;
    if event.get("event")?.as_str()? != "listening" {
        return None;
    }
    let host = event.get("host")?.as_str()?.to_owned();
    let port = u16::try_from(event.get("port")?.as_u64()?).ok()?;
    Some((host, port))
}

pub(crate) fn url_host(host: &str) -> String {
    match host {
        "0.0.0.0" => "127.0.0.1".into(),
        "::" => "[::1]".into(),
        _ if host.parse::<Ipv6Addr>().is_ok() => format!("[{host}]"),
        _ => host.into(),
    }
}
