use super::{assert_response, wait_until};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::mpsc,
    time::Duration,
};

const MESSAGE_TIMEOUT: Duration = Duration::from_secs(20);
const EXIT_TIMEOUT: Duration = Duration::from_secs(60);

pub const GGEN: &str = env!("CARGO_BIN_EXE_ggen");

pub fn ggen(args: &[&str]) -> Command {
    let mut command = Command::new(GGEN);
    command.args(args).env_remove("GGEN_API_KEY");
    command
}

/// A ggen process that writes JSON lines, killed on drop.
pub struct Process {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: mpsc::Receiver<Value>,
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Process {
    pub fn spawn(command: &mut Command) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let line = line.unwrap();
                let message = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{line}: {e}"));
                if send.send(message).is_err() {
                    return;
                }
            }
        });
        Self {
            stdin: child.stdin.take(),
            child,
            lines,
        }
    }

    /// A session that is ready.
    pub fn session(args: &[&str]) -> Self {
        let session = Self::spawn(&mut ggen(&[&["session"], args].concat()));
        let ready = session.next();
        assert_eq!(ready["type"], "ready", "{ready}");
        session
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn write(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{line}").unwrap();
        stdin.flush().unwrap();
    }

    pub fn send(&mut self, message: Value) {
        assert_response("SessionCommand", &message);
        self.write(&message.to_string());
    }

    pub fn submit(&mut self, id: &str, request: Value) {
        self.send(json!({"type": "submit", "id": id, "request": request}));
    }

    fn line(&self) -> Value {
        self.lines.recv_timeout(MESSAGE_TIMEOUT).expect("message")
    }

    pub fn next(&self) -> Value {
        let message = self.line();
        assert_response("SessionEvent", &message);
        message
    }

    /// The messages of `id` up to its first of type `kind`.
    pub fn until(&self, id: &str, kind: &str) -> Vec<Value> {
        self.until_message(id, |message| message["type"] == kind)
    }

    /// Waits for a status with a fraction, which only a running job has under the fake engine.
    pub fn until_fraction(&self, id: &str) -> Vec<Value> {
        self.until_message(id, |message| message["fraction"].is_number())
    }

    fn until_message(&self, id: &str, done: impl Fn(&Value) -> bool) -> Vec<Value> {
        let mut messages = Vec::new();
        loop {
            let message = self.next();
            if message["id"] != id {
                continue;
            }
            let done = done(&message);
            let ended = matches!(
                message["type"].as_str(),
                Some("succeeded" | "failed" | "cancelled" | "error")
            );
            assert!(done || !ended, "{message}");
            messages.push(message);
            if done {
                return messages;
            }
        }
    }

    pub fn close_stdin(&mut self) {
        drop(self.stdin.take());
    }

    pub fn running(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }

    pub fn wait(&mut self) -> ExitStatus {
        wait_until(EXIT_TIMEOUT, "the process ends", || !self.running());
        self.child.wait().unwrap()
    }

    /// Ends the input and returns the messages left once the process has succeeded.
    pub fn close(&mut self) -> Vec<Value> {
        self.close_stdin();
        assert!(self.wait().success());
        self.lines.iter().collect()
    }

    pub fn kill(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

/// A `ggen serve` that listens.
pub struct Server {
    pub process: Process,
    pub port: u16,
}

impl Server {
    pub fn spawn(command: &mut Command) -> Self {
        let process = Process::spawn(command);
        let port = process.line()["port"].as_u64().unwrap() as u16;
        Self { process, port }
    }

    pub fn fake(models: &Path, args: &[&str]) -> Self {
        let mut command = ggen(&["serve", "--engine", "fake"]);
        Self::spawn(command.args(args).arg("--model-dir").arg(models))
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
}
