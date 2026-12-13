//! Fakes of the providers ggen rents GPUs from, for tests. Each serves the
//! provider's API on this machine, and its instances are
//! `ggen serve --engine fake` processes.
//!
//! `/fake/` holds the control API, without authorization:
//!
//! | request | does |
//! | --- | --- |
//! | `GET /fake/instances` | lists the instances as the provider reports them |
//! | `GET /fake/created` | lists the bodies of the creation requests |
//! | `PATCH /fake/state` | sets the provider's switches |
//! | `POST /fake/instances` | adds an instance without a server |
//! | `POST /fake/instances/{id}/silence` | kills the instance's server but keeps its status |

mod http;
mod runpod;

use serde_json::{Value, json};
use std::{
    io::{self, BufRead, BufReader},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
};

pub use http::Request;

pub struct Options {
    /// The `ggen` binary that the instances run.
    pub ggen: PathBuf,
    /// The provider API key the fake accepts.
    pub api_key: String,
    /// The `--lease-ttl` of the instances' servers.
    pub lease_ttl: u64,
}

trait Provider: Send {
    /// The environment variables that point ggen at the fake served at `base`.
    fn env(&self, base: &str) -> Vec<(String, String)>;
    fn handle(&mut self, request: &Request, fleet: &mut Fleet, client: &mut TcpStream);
    fn set(&mut self, switches: &Value) -> Result<(), String>;
}

struct Instance {
    json: Value,
    server: Option<Child>,
}

/// The instances, and what the fake needs to start more.
struct Fleet {
    instances: Vec<Instance>,
    created: Vec<Value>,
    options: Options,
    models: tempfile::TempDir,
}

impl Fleet {
    /// Starts `ggen` with `args`, on a free port of 127.0.0.1, and gives the
    /// process and its port.
    fn start(&self, args: &[String], key: &str) -> io::Result<(Child, u16)> {
        let mut args = args.to_vec();
        for (flag, value) in [("--host", "127.0.0.1"), ("--port", "0")] {
            if let Some(at) = args.iter().position(|arg| arg == flag) {
                args[at + 1] = value.into();
            }
        }
        let mut server = Command::new(&self.options.ggen)
            .args(&args)
            .args(["--engine", "fake", "--model-dir"])
            .arg(self.models.path())
            .args(["--lease-ttl", &self.options.lease_ttl.to_string()])
            .env("GGEN_API_KEY", key)
            .env_remove("HF_TOKEN")
            .env_remove("CIVITAI_TOKEN")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut line = String::new();
        BufReader::new(server.stdout.take().unwrap()).read_line(&mut line)?;
        let port = serde_json::from_str::<Value>(&line)
            .ok()
            .and_then(|listening| listening["port"].as_u64())
            .ok_or_else(|| io::Error::other(format!("ggen did not listen: {line}")))?;
        Ok((server, port as u16))
    }

    fn find(&self, id: &str) -> Option<usize> {
        self.instances
            .iter()
            .position(|instance| instance.json["id"] == id)
    }

    fn remove(&mut self, at: usize) {
        let mut instance = self.instances.remove(at);
        if let Some(server) = &mut instance.server {
            let _ = server.kill();
            let _ = server.wait();
        }
    }

    /// Whether each instance's server has exited.
    fn exited(&mut self) -> Vec<bool> {
        let instances = self.instances.iter_mut();
        instances
            .map(|instance| {
                instance
                    .server
                    .as_mut()
                    .is_some_and(|server| server.try_wait().is_ok_and(|status| status.is_some()))
            })
            .collect()
    }
}

struct Shared {
    provider: Box<dyn Provider>,
    fleet: Fleet,
    /// Set once the `Fake` is dropped, when a request may still hold this.
    closed: bool,
}

/// A fake provider, serving until dropped.
pub struct Fake {
    shared: Arc<Mutex<Shared>>,
    url: String,
    env: Vec<(String, String)>,
}

impl Fake {
    /// Serves the fake of `provider`, such as `runpod`.
    pub fn start(provider: &str, options: Options) -> io::Result<Self> {
        let provider: Box<dyn Provider> = match provider {
            "runpod" => Box::new(runpod::Runpod::new(&options.api_key)),
            _ => return Err(io::Error::other(format!("no fake of {provider}"))),
        };
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let url = format!("http://{}", listener.local_addr()?);
        let env = provider.env(&url);
        let fleet = Fleet {
            instances: Vec::new(),
            created: Vec::new(),
            options,
            models: tempfile::tempdir()?,
        };
        let shared = Arc::new(Mutex::new(Shared {
            provider,
            fleet,
            closed: false,
        }));
        let weak = Arc::downgrade(&shared);
        std::thread::spawn(move || {
            for client in listener.incoming().flatten() {
                let Some(shared) = weak.upgrade() else { return };
                std::thread::spawn(move || serve(client, &shared));
            }
        });
        Ok(Self { shared, url, env })
    }

    /// The environment variables that point ggen at this fake.
    pub fn env(&self) -> &[(String, String)] {
        &self.env
    }

    /// The base URL of the control API.
    pub fn control(&self) -> String {
        format!("{}/fake", self.url)
    }

    pub fn instances(&self) -> Vec<Value> {
        let shared = self.shared.lock().unwrap();
        shared
            .fleet
            .instances
            .iter()
            .map(|i| i.json.clone())
            .collect()
    }

    pub fn created(&self) -> Vec<Value> {
        self.shared.lock().unwrap().fleet.created.clone()
    }

    pub fn set(&self, switches: Value) {
        let mut shared = self.shared.lock().unwrap();
        shared.provider.set(&switches).unwrap();
    }

    pub fn insert(&self, json: Value) {
        let mut shared = self.shared.lock().unwrap();
        shared.fleet.instances.push(Instance { json, server: None });
    }

    pub fn silence(&self, id: &str) {
        silence(&mut self.shared.lock().unwrap().fleet, id);
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        let mut shared = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        shared.closed = true;
        while !shared.fleet.instances.is_empty() {
            shared.fleet.remove(0);
        }
    }
}

fn silence(fleet: &mut Fleet, id: &str) -> bool {
    let Some(at) = fleet.find(id) else {
        return false;
    };
    if let Some(mut server) = fleet.instances[at].server.take() {
        let _ = server.kill();
        let _ = server.wait();
    }
    true
}

fn serve(mut client: TcpStream, shared: &Mutex<Shared>) {
    let Ok(request) = Request::read(&mut client) else {
        return;
    };
    let mut shared = shared.lock().unwrap();
    let Shared {
        provider,
        fleet,
        closed,
    } = &mut *shared;
    if *closed {
        return http::respond(&mut client, 503, &json!({"error": "closed"}));
    }
    let Some(path) = request.path.strip_prefix("/fake/") else {
        return provider.handle(&request, fleet, &mut client);
    };
    let (status, body) = match (request.method.as_str(), path) {
        ("GET", "instances") => {
            let instances: Vec<_> = fleet.instances.iter().map(|i| i.json.clone()).collect();
            (200, json!(instances))
        }
        ("GET", "created") => (200, json!(fleet.created)),
        ("PATCH", "state") => match request.json().map(|switches| provider.set(&switches)) {
            Some(Ok(())) => (200, json!({})),
            Some(Err(message)) => (400, json!({"error": message})),
            None => (400, json!({"error": "expected JSON"})),
        },
        ("POST", "instances") => match request.json() {
            Some(json) => {
                fleet.instances.push(Instance { json, server: None });
                (200, json!({}))
            }
            None => (400, json!({"error": "expected JSON"})),
        },
        ("POST", path) => match path
            .strip_prefix("instances/")
            .and_then(|rest| rest.strip_suffix("/silence"))
        {
            Some(id) if silence(fleet, id) => (200, json!({})),
            _ => (404, json!({"error": "no such instance"})),
        },
        _ => (404, json!({"error": "no route"})),
    };
    http::respond(&mut client, status, &body);
}
