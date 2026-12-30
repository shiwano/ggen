use std::ffi::OsString;
use std::fmt;
use std::net::Ipv6Addr;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{ChildStdin, ChildStdout};
use tokio::sync::oneshot;

use crate::binary::Backend;
use crate::child::{self, Exited, KillOnDrop};
use crate::error::{Code, Error, Result};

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
    exited: Exited,
}

impl Server {
    pub(crate) async fn start(
        binary: &Path,
        backend: Backend,
        mut args: Vec<OsString>,
        env: Vec<(&'static str, String)>,
    ) -> Result<Self> {
        args.push("--exit-on-stdin-eof".into());
        let child = child::start(binary, "serve", args, env)?;
        let (first_tx, first) = oneshot::channel();
        tokio::spawn(read_stdout(child.stdout, first_tx));

        let mut abandon = KillOnDrop(Some(child.kill));
        let Ok(line) = first.await else {
            return Err(child.exited.wait().await.error);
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
            pid: child.pid,
            stdin: Mutex::new(Some(child.stdin)),
            closing: AtomicBool::new(false),
            exited: child.exited,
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
        let exit = self.exited.wait().await;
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
