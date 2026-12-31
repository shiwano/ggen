//! Runpod's REST API v2 for Pods. A Pod's ID is the port of a proxy in front
//! of its server, and `GGEN_RUNPOD_PROXY_URL` points ggen at it. As Runpod
//! does, only the answer to a creation shows a Pod's `HF_TOKEN`.

use crate::{Fleet, Instance, Provider, Request, http::respond};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
};

/// The switches, set by `PATCH /fake/state` with these names in camelCase.
#[derive(Default)]
pub struct Runpod {
    key: String,
    /// The GPU IDs a Pod can be created on; none by default.
    placeable: Vec<String>,
    /// Answers a creation with 402.
    broke: bool,
    /// Keeps new Pods `STARTING`.
    starting: bool,
    /// Keeps a new Pod `STARTING` for this many reads of it.
    starting_reads: u64,
    /// The reads left before each Pod of `starting_reads` runs.
    reads_left: HashMap<String, u64>,
    /// Answers a creation with 500 after creating the Pod.
    lose_creation: bool,
    /// Cuts the answer to a creation short after creating the Pod.
    cut_creation: bool,
    /// Answers a termination with 500.
    undeletable: bool,
    /// Creates an earlier Pod of the same name on this GPU too, as another
    /// session would.
    twin: Option<String>,
    /// Answers the list of Pods without `pods`.
    broken_list: bool,
    /// Lists no Pods until this many have been created.
    listed_after: usize,
    /// Lists this many Pods a page, or all without it.
    page_size: Option<usize>,
    /// The Pods created, which gives each a `createdAt` a millisecond later.
    started: u32,
    /// Has a new Pod's proxy answer this many reads of a job with an empty 404.
    missing_jobs: u64,
}

impl Runpod {
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            ..Self::default()
        }
    }

    fn start(&mut self, body: &Value, fleet: &Fleet, status: &str) -> Instance {
        let args: Vec<String> = body["cmd"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|arg| arg.as_str().map(str::to_owned))
            .collect();
        let key = body["env"]["GGEN_API_KEY"].as_str().unwrap_or_default();
        let (server, port) = fleet.start(&args, key).expect("start ggen serve");
        let id = proxy(port, self.missing_jobs).to_string();
        let ms = 850 + self.started;
        self.started += 1;
        let fraction = format!("{:03}", ms % 1000);
        let fraction = fraction.trim_end_matches('0');
        let dot = if fraction.is_empty() { "" } else { "." };
        if !self.starting && self.starting_reads > 0 {
            self.reads_left.insert(id.clone(), self.starting_reads);
        }
        let mut env = body["env"].clone();
        if let Some(env) = env.as_object_mut() {
            env.remove("HF_TOKEN");
        }
        Instance {
            json: json!({"id": id, "name": body["name"], "image": body["image"], "env": env,
                "disk": body["disk"], "gpu": {"id": body["gpu"]["id"]}, "status": status,
                "createdAt": format!("2026-12-13T00:00:{:02}{dot}{fraction}Z", ms / 1000)}),
            server: Some(server),
        }
    }
}

impl Provider for Runpod {
    fn env(&self, base: &str) -> Vec<(String, String)> {
        vec![
            ("GGEN_RUNPOD_API_URL".into(), format!("{base}/v2")),
            (
                "GGEN_RUNPOD_PROXY_URL".into(),
                "http://127.0.0.1:{id}".into(),
            ),
            ("HF_TOKEN".into(), String::new()),
            ("CIVITAI_TOKEN".into(), String::new()),
        ]
    }

    fn set(&mut self, switches: &Value) -> Result<(), String> {
        let switches = switches.as_object().ok_or("expected an object")?;
        for (name, value) in switches {
            let flag = || value.as_bool().ok_or(format!("{name}: expected a boolean"));
            match name.as_str() {
                "placeable" => {
                    self.placeable = value
                        .as_array()
                        .and_then(|gpus| {
                            gpus.iter()
                                .map(|gpu| gpu.as_str().map(str::to_owned))
                                .collect()
                        })
                        .ok_or("placeable: expected GPU IDs")?;
                }
                "broke" => self.broke = flag()?,
                "starting" => self.starting = flag()?,
                "startingReads" => {
                    self.starting_reads =
                        value.as_u64().ok_or("startingReads: expected a count")?;
                }
                "loseCreation" => self.lose_creation = flag()?,
                "cutCreation" => self.cut_creation = flag()?,
                "undeletable" => self.undeletable = flag()?,
                "brokenList" => self.broken_list = flag()?,
                "twin" => self.twin = value.as_str().map(str::to_owned),
                "missingJobs" => {
                    self.missing_jobs = value.as_u64().ok_or("missingJobs: expected a count")?;
                }
                "pageSize" => {
                    self.page_size = value
                        .as_u64()
                        .and_then(|count| usize::try_from(count).ok())
                        .filter(|count| *count > 0)
                        .map(Some)
                        .ok_or("pageSize: expected a positive count")?;
                }
                "listedAfter" => {
                    self.listed_after = value
                        .as_u64()
                        .and_then(|count| usize::try_from(count).ok())
                        .ok_or("listedAfter: expected a count")?;
                }
                _ => return Err(format!("{name}: no such switch")),
            }
        }
        Ok(())
    }

    fn handle(&mut self, request: &Request, fleet: &mut Fleet, client: &mut TcpStream) {
        if request.bearer() != Some(&self.key) {
            return respond(client, 401, &json!({"detail": "unauthorized"}));
        }
        let exited = fleet.exited();
        for (instance, exited) in fleet.instances.iter_mut().zip(exited) {
            if exited {
                instance.json["status"] = json!("EXITED");
            }
        }
        let (path, query) = request
            .path
            .split_once('?')
            .unwrap_or((request.path.as_str(), ""));
        match (request.method.as_str(), path) {
            ("GET", "/v2/pods") if self.broken_list => respond(client, 200, &json!({})),
            ("GET", "/v2/pods") => {
                let pods: Vec<_> = if (self.started as usize) < self.listed_after {
                    Vec::new()
                } else {
                    fleet.instances.iter().map(|pod| pod.json.clone()).collect()
                };
                let start = match query.strip_prefix("cursor=") {
                    Some(cursor) => cursor
                        .strip_prefix("after%2B")
                        .and_then(|start| start.parse().ok())
                        .filter(|start| *start <= pods.len()),
                    None => Some(0),
                };
                let Some(start) = start else {
                    return respond(client, 400, &json!({"detail": "invalid cursor"}));
                };
                let end = self
                    .page_size
                    .map_or(pods.len(), |size| pods.len().min(start + size));
                let more = end < pods.len();
                let page = json!({
                    "nextCursor": more.then(|| format!("after+{end}")),
                    "hasNextPage": more,
                });
                respond(
                    client,
                    200,
                    &json!({"pods": pods[start..end], "pagination": page}),
                );
            }
            ("POST", "/v2/pods") => {
                let Some(body) = request.json() else {
                    return respond(client, 422, &json!({"detail": "expected JSON"}));
                };
                fleet.created.push(body.clone());
                if self.broke {
                    return respond(client, 402, &json!({"detail": "balance too low"}));
                }
                if !self.placeable.iter().any(|gpu| body["gpu"]["id"] == **gpu) {
                    return respond(client, 400, &json!({"detail": "no capacity"}));
                }
                let status = if self.starting || self.starting_reads > 0 {
                    "STARTING"
                } else {
                    "RUNNING"
                };
                if let Some(gpu) = self.twin.clone() {
                    let mut twin = self.start(&body, fleet, status);
                    twin.json["gpu"]["id"] = json!(gpu);
                    twin.json["createdAt"] = json!("2026-12-12T00:00:00Z");
                    fleet.instances.push(twin);
                }
                let pod = self.start(&body, fleet, status);
                let mut answer = pod.json.clone();
                if let Some(token) = body["env"].get("HF_TOKEN") {
                    answer["env"]["HF_TOKEN"] = token.clone();
                }
                if self.cut_creation {
                    let _ = write!(
                        client,
                        "HTTP/1.1 201 X\r\nContent-Type: application/json\r\nContent-Length: 1000\r\nConnection: close\r\n\r\n{{\"id\""
                    );
                } else {
                    let created = if self.lose_creation { 500 } else { 201 };
                    respond(client, created, &answer);
                }
                fleet.instances.push(pod);
            }
            (method, _) => {
                let found = path.strip_prefix("/v2/pods/").and_then(|id| fleet.find(id));
                match (method, found) {
                    (_, None) => respond(client, 404, &json!({"detail": "pod not found"})),
                    ("GET", Some(at)) => {
                        let pod = &mut fleet.instances[at].json;
                        respond(client, 200, pod);
                        let id = pod["id"].as_str().unwrap_or_default();
                        if let Some(left) = self.reads_left.get_mut(id) {
                            *left -= 1;
                            if *left == 0 {
                                self.reads_left.remove(id);
                                pod["status"] = json!("RUNNING");
                            }
                        }
                    }
                    ("DELETE", _) if self.undeletable => {
                        respond(client, 500, &json!({"detail": "down"}));
                    }
                    ("DELETE", Some(at)) => {
                        fleet.remove(at);
                        respond(client, 204, &Value::Null);
                    }
                    _ => respond(client, 404, &json!({"detail": "no route"})),
                }
            }
        }
    }
}

/// Forwards to `port`, but answers the first job submission with an empty
/// body and the first `missing` reads of a job with an empty 404, as Runpod's
/// proxy did to a server that had just started.
fn proxy(port: u16, mut missing: u64) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a proxy");
    let proxy = listener.local_addr().expect("proxy address").port();
    std::thread::spawn(move || {
        let mut emptied = false;
        for mut client in listener.incoming().flatten() {
            let Ok(reader) = client.try_clone() else {
                continue;
            };
            let mut reader = BufReader::new(reader);
            let (mut head, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap_or(0);
                }
                if !lower.starts_with("connection:") {
                    head.push_str(&line);
                }
            }
            let mut body = vec![0; length];
            if reader.read_exact(&mut body).is_err() {
                continue;
            }
            if head.starts_with("PUT /v1/jobs/") && !emptied {
                emptied = true;
                let _ = client.write_all(
                    b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
                );
                continue;
            }
            if head.starts_with("GET /v1/jobs/") && missing > 0 {
                missing -= 1;
                let _ = client.write_all(
                    b"HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
                );
                continue;
            }
            let Ok(mut server) = TcpStream::connect(("127.0.0.1", port)) else {
                continue;
            };
            let _ = server.write_all(head.as_bytes());
            let _ = server.write_all(b"Connection: close\r\n\r\n");
            let _ = server.write_all(&body);
            let _ = std::io::copy(&mut server, &mut client);
        }
    });
    proxy
}
