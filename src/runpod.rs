use crate::{
    error::{Code, Error},
    stdio::{Backend, Failure, Relay, Upload, Wait},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
use ureq::{Agent, RequestBuilder};

mod server;

pub const API_KEY_ENV: &str = "RUNPOD_API_KEY";
const API_URL_ENV: &str = "GGEN_RUNPOD_API_URL";
/// A URL with `{id}` in place of the Pod's ID.
const PROXY_URL_ENV: &str = "GGEN_RUNPOD_PROXY_URL";
const PREFIX: &str = "ggen-";
const PORT: u16 = 8080;
const START_TIMEOUT: Duration = Duration::from_secs(600);
const POLL: Duration = Duration::from_secs(2);
const TOKENS: [&str; 2] = ["HF_TOKEN", "CIVITAI_TOKEN"];
const SERVER_KEY_ENV: &str = "GGEN_API_KEY";
/// The env var of a Pod that holds the digest of its tokens: Runpod's answers
/// leave `HF_TOKEN` out of a Pod's env. A session starts only Pods with it.
const TOKENS_ENV: &str = "GGEN_TOKENS";
/// How often a relay without answers from the server asks whether its Pod runs.
const POD_CHECK: Duration = Duration::from_secs(10);
const CUDA_VERSION: &str = include_str!("../probe/cuda-version");

fn failed(message: impl Into<String>) -> Error {
    Error::new(Code::ProviderFailed, message)
}

pub fn check_name(name: &str) -> Result<String, String> {
    let valid = (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if valid {
        Ok(name.to_owned())
    } else {
        Err("expected 1 to 32 of a-z, 0-9 and -".into())
    }
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> String {
    let mut block = [0; 64];
    if key.len() > block.len() {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let pad = |byte: u8| block.map(|b| b ^ byte);
    let inner = Sha256::new()
        .chain_update(pad(0x36))
        .chain_update(message)
        .finalize();
    let outer = Sha256::new()
        .chain_update(pad(0x5c))
        .chain_update(inner)
        .finalize();
    format!("{outer:x}")
}

fn image() -> String {
    format!("ghcr.io/shiwano/ggen:{}-cuda", env!("CARGO_PKG_VERSION"))
}

/// The tokens a new Pod gets, empty when unset.
fn tokens() -> [String; 2] {
    TOKENS.map(|token| std::env::var(token).unwrap_or_default())
}

/// The digest of the tokens a new Pod with the server key `key` gets.
fn tokens_digest(key: &str) -> String {
    hmac_sha256(key.as_bytes(), json!(tokens()).to_string().as_bytes())
}

fn random_key() -> Result<String, Error> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|e| failed(format!("generating a server key: {e}")))?;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("ggen_{hex}"))
}

fn min_cuda_version() -> String {
    let parts: Vec<_> = CUDA_VERSION.trim().split('.').take(2).collect();
    parts.join(".")
}

fn detail(body: &Value) -> &str {
    body["detail"]
        .as_str()
        .or(body["title"].as_str())
        .unwrap_or("no detail")
}

pub struct Pod {
    pub id: String,
    pub name: String,
    pub image: String,
    pub gpu: String,
    pub status: String,
    pub created_at: String,
    disk: u64,
    /// The `GGEN_API_KEY` of its server.
    pub key: String,
    tokens: String,
}

impl Pod {
    fn from_json(pod: &Value) -> Option<Self> {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        Some(Self {
            id: pod["id"].as_str()?.to_owned(),
            name: text(&pod["name"]),
            image: text(&pod["image"]),
            gpu: text(&pod["gpu"]["id"]),
            status: text(&pod["status"]),
            created_at: text(&pod["createdAt"]),
            disk: pod["disk"].as_u64().unwrap_or_default(),
            key: text(&pod["env"][SERVER_KEY_ENV]),
            tokens: text(&pod["env"][TOKENS_ENV]),
        })
    }

    /// Whether a session given `spec` can use this Pod.
    fn fits(&self, name: &str, image: &str, spec: &Spec) -> bool {
        self.name == name
            && self.alive()
            && self.image == image
            && spec.gpus.contains(&self.gpu)
            && self.disk >= u64::from(spec.container_disk)
            && spec.server_key.is_none_or(|key| self.key == key)
            && self.tokens == tokens_digest(&self.key)
    }

    /// Orders Pods by creation, earliest first. Runpod drops the trailing
    /// zeros of `createdAt`'s fraction, so the text does not sort.
    fn created(&self) -> (Option<chrono::DateTime<chrono::FixedOffset>>, &str) {
        (
            chrono::DateTime::parse_from_rfc3339(&self.created_at).ok(),
            &self.id,
        )
    }

    fn alive(&self) -> bool {
        matches!(
            self.status.as_str(),
            "PROVISIONING" | "STARTING" | "RUNNING"
        )
    }
}

pub struct Spec<'a> {
    /// The name without `ggen-`.
    pub name: &'a str,
    pub gpus: &'a [String],
    pub container_disk: u32,
    /// Seconds the Pod's server waits once unused before it exits.
    pub unused_timeout: u64,
    /// The `GGEN_API_KEY` of the Pod's server; a new Pod gets a random one
    /// without it.
    pub server_key: Option<&'a str>,
}

/// The answer of a server to a lease.
pub enum Lease {
    /// Held: renew it after this long.
    Held(Duration),
    /// The server has decided to exit.
    Refused,
    NoAnswer,
}

enum Waited {
    /// Leased: renew it after this long.
    Ready(Duration),
    /// The Pod ended or its server has decided to exit.
    Ended(String),
}

#[derive(Clone)]
pub struct Instance {
    pub id: String,
    pub url: String,
    pub key: String,
    lease: String,
    /// A sixth of the lease's lifetime.
    pub renew_every: Duration,
}

enum Call<'a> {
    Get,
    Post(&'a Value),
    Delete,
}

#[derive(Clone)]
pub struct Runpod {
    agent: Agent,
    /// Sends the requests to the servers on the Pods.
    servers: Agent,
    api: String,
    proxy: String,
    key: String,
}

impl Runpod {
    pub fn configured() -> bool {
        std::env::var_os(API_KEY_ENV).is_some_and(|key| !key.is_empty())
    }

    pub fn from_env() -> Result<Self, Error> {
        let key = std::env::var(API_KEY_ENV)
            .ok()
            .filter(|key| !key.is_empty())
            .ok_or_else(|| failed(format!("{API_KEY_ENV}: not set")))?;
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_global(Some(Duration::from_secs(60)))
            .build()
            .new_agent();
        Ok(Self {
            agent,
            servers: server::agent(),
            api: std::env::var(API_URL_ENV)
                .unwrap_or_else(|_| "https://api.runpod.io/v2".into())
                .trim_end_matches('/')
                .to_owned(),
            proxy: std::env::var(PROXY_URL_ENV)
                .unwrap_or_else(|_| format!("https://{{id}}-{PORT}.proxy.runpod.net")),
            key,
        })
    }

    fn request<B>(
        &self,
        method: fn(&Agent, String) -> RequestBuilder<B>,
        path: &str,
    ) -> RequestBuilder<B> {
        method(&self.agent, format!("{}/{path}", self.api))
            .header("Authorization", format!("Bearer {}", self.key))
    }

    fn call(&self, call: Call, path: &str) -> Result<(u16, Value), Error> {
        let repeatable = !matches!(call, Call::Post(_));
        let mut attempt = 0;
        loop {
            attempt += 1;
            let response = match &call {
                Call::Get => self.request(Agent::get, path).call(),
                Call::Post(body) => self
                    .request(Agent::post, path)
                    .header("Content-Type", "application/json")
                    .send(body.to_string()),
                Call::Delete => self.request(Agent::delete, path).call(),
            };
            let retry = match &response {
                Ok(response) => {
                    let status = response.status().as_u16();
                    status == 429 || (repeatable && status >= 500)
                }
                Err(_) => repeatable,
            };
            if retry && attempt < 3 {
                std::thread::sleep(Duration::from_secs(2 * attempt));
                continue;
            }
            let response = response.map_err(|e| failed(format!("Runpod: {e}")))?;
            let status = response.status().as_u16();
            let text = response.into_body().read_to_string().unwrap_or_default();
            let body = serde_json::from_str(&text).unwrap_or(Value::Null);
            if status == 401 {
                return Err(failed(format!("Runpod: {API_KEY_ENV} is not valid")));
            }
            return Ok((status, body));
        }
    }

    fn checked(&self, what: &str, (status, body): (u16, Value)) -> Result<Value, Error> {
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            Err(failed(format!(
                "Runpod: {what}: HTTP {status}: {}",
                detail(&body)
            )))
        }
    }

    /// The Pods a session started: named `ggen-<NAME>`, with `GGEN_TOKENS`
    /// and a server key.
    pub fn pods(&self) -> Result<Vec<Pod>, Error> {
        let mut pods = Vec::new();
        let mut path = "pods".to_owned();
        loop {
            let body = self.checked("listing pods", self.call(Call::Get, &path)?)?;
            let listed = body["pods"]
                .as_array()
                .ok_or_else(|| failed("Runpod: listing pods: no pods in the answer"))?;
            pods.extend(listed.iter().filter_map(Pod::from_json).filter(|pod| {
                pod.name.starts_with(PREFIX)
                    && pod.status != "TERMINATED"
                    && !pod.tokens.is_empty()
                    && !pod.key.is_empty()
            }));
            match body["pagination"]["nextCursor"].as_str() {
                Some(cursor) if body["pagination"]["hasNextPage"] == true => {
                    path = format!(
                        "pods?cursor={}",
                        percent_encoding::utf8_percent_encode(
                            cursor,
                            percent_encoding::NON_ALPHANUMERIC
                        )
                    );
                }
                _ => return Ok(pods),
            }
        }
    }

    fn pod(&self, id: &str) -> Result<Option<Pod>, Error> {
        let response = self.call(Call::Get, &format!("pods/{id}"))?;
        if response.0 == 404 {
            return Ok(None);
        }
        Ok(Pod::from_json(&self.checked("getting a pod", response)?))
    }

    pub fn terminate(&self, id: &str) -> Result<(), Error> {
        let response = self.call(Call::Delete, &format!("pods/{id}"))?;
        if response.0 == 404 {
            return Ok(());
        }
        self.checked("terminating a pod", response).map(|_| ())
    }

    pub fn url(&self, id: &str) -> String {
        self.proxy.replace("{id}", id)
    }

    /// Terminates `pod` unless it is starting, or its server is in use or
    /// does not answer.
    pub fn stop_if_unused(&self, pod: &Pod) -> Result<bool, Error> {
        match pod.status.as_str() {
            "RUNNING" => {
                if self.server(&pod.id, &pod.key).shut_down() != Some(true) {
                    return Ok(false);
                }
            }
            "PROVISIONING" | "STARTING" => return Ok(false),
            _ => {}
        }
        self.terminate(&pod.id)?;
        Ok(true)
    }

    /// Terminates the Pod a session failed to start on, unless another
    /// session may use it.
    fn abandon(&self, instance: &Instance, created: bool) {
        let server = self.server_of(instance);
        let stop = match self.pod(&instance.id) {
            Ok(None) => false,
            Err(_) => server.shut_down() == Some(true),
            Ok(Some(pod)) if pod.status == "RUNNING" => server.shut_down().unwrap_or(created),
            Ok(Some(pod)) => created || !pod.alive(),
        };
        if stop {
            let _ = self.terminate(&instance.id);
        }
    }

    /// Renews this session's lease on `instance`'s server, and gives when to
    /// renew it next.
    pub fn lease(&self, instance: &Instance) -> Lease {
        self.server_of(instance).lease(&instance.lease)
    }

    /// Returns this session's lease and terminates `instance` unless another
    /// session uses it. Fails when its server does not answer.
    pub fn release(&self, instance: &Instance) -> Result<(), Error> {
        let server = self.server_of(instance);
        server.end_lease(&instance.lease);
        match server.shut_down() {
            Some(true) => self.terminate(&instance.id),
            Some(false) => Ok(()),
            None if self.pod(&instance.id)?.is_none_or(|pod| !pod.alive()) => {
                self.terminate(&instance.id)
            }
            None => Err(failed(format!(
                "Runpod: the server of {} does not answer; it exits by itself once unused",
                instance.id
            ))),
        }
    }

    /// The number of unfinished jobs of `pod`'s server, or `None`
    /// when it does not run or answer.
    pub fn jobs(&self, pod: &Pod) -> Option<usize> {
        (pod.status == "RUNNING")
            .then(|| self.server(&pod.id, &pod.key).jobs())
            .flatten()
    }

    /// Reuses the Pod named `ggen-<name>` or creates one, and waits until its
    /// server answers. `report` receives `creating`, `starting` and `waiting`.
    pub fn start(
        &self,
        spec: &Spec,
        report: &mut dyn FnMut(&str),
        stopped: &dyn Fn() -> bool,
    ) -> Result<Instance, Error> {
        if spec
            .server_key
            .is_some_and(|key| !key.bytes().all(|b| b.is_ascii_graphic()))
        {
            return Err(Error::invalid(format!(
                "{SERVER_KEY_ENV}: expected visible ASCII characters"
            )));
        }
        let name = format!("{PREFIX}{}", spec.name);
        let image = image();
        let started = Instant::now();
        let mut reusable = Vec::new();
        for pod in self.pods()?.into_iter().filter(|pod| pod.name == name) {
            if pod.fits(&name, &image, spec) {
                reusable.push(pod);
            } else if !self.stop_if_unused(&pod)? {
                return Err(failed(format!(
                    "Runpod: {name} runs {} on {} with other settings, and is starting, \
                     in use or without answers; stop it or give another name",
                    pod.image, pod.gpu
                )));
            }
        }
        reusable.sort_by(|a, b| b.created().cmp(&a.created()));
        let mut ending = Vec::new();
        loop {
            let (pod, created) = match reusable.pop() {
                Some(pod) => (pod, false),
                None => {
                    if let Some(error) = interrupted(started, stopped) {
                        return Err(error);
                    }
                    report("creating");
                    let pod = self.create(&name, &image, spec, &ending)?;
                    self.settle(&name, &image, spec, &ending, pod)?
                }
            };
            let instance = Instance {
                url: self.url(&pod.id),
                key: pod.key,
                id: pod.id,
                lease: format!("{:016x}", fastrand::u64(..)),
                renew_every: Duration::ZERO,
            };
            let error = match self.wait(&instance, started, report, stopped) {
                Ok(Waited::Ready(renew_every)) => {
                    return Ok(Instance {
                        renew_every,
                        ..instance
                    });
                }
                Ok(Waited::Ended(_)) if !created => {
                    ending.push(instance.id);
                    continue;
                }
                Ok(Waited::Ended(message)) => failed(message),
                Err(error) => error,
            };
            self.abandon(&instance, created);
            return Err(error);
        }
    }

    /// Keeps the earliest of the Pods named `name` that sessions started at
    /// once created, and terminates `pod` if it is another; and whether the
    /// kept one is `pod`.
    fn settle(
        &self,
        name: &str,
        image: &str,
        spec: &Spec,
        ending: &[String],
        pod: Pod,
    ) -> Result<(Pod, bool), Error> {
        let earliest = self
            .pods()?
            .into_iter()
            .filter(|other| other.fits(name, image, spec) && !ending.contains(&other.id))
            .min_by(|a, b| a.created().cmp(&b.created()));
        match earliest {
            Some(earliest) if earliest.id != pod.id => {
                self.terminate(&pod.id)?;
                Ok((earliest, false))
            }
            _ => Ok((pod, true)),
        }
    }

    /// Creates a Pod, or finds the one a lost answer created, other than the
    /// `ending` ones.
    fn create(
        &self,
        name: &str,
        image: &str,
        spec: &Spec,
        ending: &[String],
    ) -> Result<Pod, Error> {
        let key = match spec.server_key {
            Some(key) => key.to_owned(),
            None => random_key()?,
        };
        let mut env = json!({SERVER_KEY_ENV: key, TOKENS_ENV: tokens_digest(&key)});
        for token in TOKENS {
            if let Ok(value) = std::env::var(token)
                && !value.is_empty()
            {
                env[token] = json!(value);
            }
        }
        let cmd = [
            "serve".to_owned(),
            "--host".into(),
            "0.0.0.0".into(),
            "--port".into(),
            PORT.to_string(),
            "--exit-when-unused".into(),
            spec.unused_timeout.to_string(),
        ];
        let mut unavailable = Vec::new();
        for gpu in spec.gpus {
            let body = json!({
                "name": name,
                "image": image,
                "gpu": {"id": gpu, "count": 1, "minCudaVersion": min_cuda_version()},
                "cloud": "SECURE",
                "disk": spec.container_disk,
                "ports": [format!("{PORT}/http")],
                "env": env,
                "cmd": cmd,
                "restarts": {"policy": "NEVER", "terminateOnExit": true},
            });
            let created = self.call(Call::Post(&body), "pods");
            if let Ok((200..=299, response)) = &created
                && let Some(pod) = Pod::from_json(response)
            {
                return Ok(pod);
            }
            if created
                .as_ref()
                .map_or(true, |(status, _)| !(300..500).contains(status))
            {
                return self
                    .pods()?
                    .into_iter()
                    .find(|pod| {
                        pod.key == key && pod.fits(name, image, spec) && !ending.contains(&pod.id)
                    })
                    .ok_or_else(|| match created {
                        Ok((status, response)) => failed(format!(
                            "Runpod: creating a pod: HTTP {status}: {}",
                            detail(&response)
                        )),
                        Err(error) => error,
                    });
            }
            let (status, response) = created?;
            match status {
                400 | 403 => unavailable.push(format!("{gpu}: {}", detail(&response))),
                402 => {
                    return Err(failed(format!(
                        "Runpod: insufficient balance: {}",
                        detail(&response)
                    )));
                }
                _ => {
                    return Err(failed(format!(
                        "Runpod: creating a pod: HTTP {status}: {}",
                        detail(&response)
                    )));
                }
            }
        }
        Err(failed(format!(
            "Runpod: no GPU could be placed ({})",
            unavailable.join("; ")
        )))
    }

    /// Whether `instance`'s server answers and leases it, and when to renew the lease.
    fn healthy(&self, instance: &Instance) -> Lease {
        if self.server_of(instance).healthy() {
            self.lease(instance)
        } else {
            Lease::NoAnswer
        }
    }

    fn wait(
        &self,
        instance: &Instance,
        started: Instant,
        report: &mut dyn FnMut(&str),
        stopped: &dyn Fn() -> bool,
    ) -> Result<Waited, Error> {
        loop {
            let pod = self.pod(&instance.id)?;
            let status = pod.as_ref().map_or("TERMINATED", |pod| pod.status.as_str());
            match status {
                "RUNNING" => {
                    report("waiting");
                    match self.healthy(instance) {
                        Lease::Held(renew_every) => return Ok(Waited::Ready(renew_every)),
                        Lease::Refused => {
                            return Ok(Waited::Ended(
                                "Runpod: the pod's server exited while starting".into(),
                            ));
                        }
                        Lease::NoAnswer => {}
                    }
                }
                "PROVISIONING" | "STARTING" => report("starting"),
                _ => {
                    return Ok(Waited::Ended(format!(
                        "Runpod: the pod became {status} while starting"
                    )));
                }
            }
            let next = Instant::now() + POLL;
            while Instant::now() < next {
                if let Some(error) = interrupted(started, stopped) {
                    return Err(error);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

/// Why a session that began at `started` must stop starting its Pod, if it must.
fn interrupted(started: Instant, stopped: &dyn Fn() -> bool) -> Option<Error> {
    if stopped() {
        return Some(failed("Runpod: stopped while the pod started"));
    }
    (started.elapsed() > START_TIMEOUT).then(|| {
        failed(format!(
            "Runpod: the pod did not start within {} minutes",
            START_TIMEOUT.as_secs() / 60
        ))
    })
}

/// A relay to a Pod, which points a job that ran out of disk at
/// `--runpod-container-disk`. A wait without an answer from the server, such as
/// the empty 404 of the Pod's proxy while it starts, fails at once when Runpod
/// reports the Pod as gone.
pub struct PodRelay {
    relay: Relay,
    runpod: Runpod,
    pod: String,
    /// When Runpod was last asked about the Pod.
    checked: Mutex<Option<Instant>>,
    /// Why the Pod is gone, once found.
    gone: OnceLock<String>,
}

impl PodRelay {
    pub fn new(relay: Relay, runpod: Runpod, pod: String) -> Self {
        Self {
            relay,
            runpod,
            pod,
            checked: Mutex::new(None),
            gone: OnceLock::new(),
        }
    }

    /// Sends again while the proxy answers. The job ID keeps a submission from
    /// running twice.
    fn retried<T>(&self, send: impl Fn() -> Result<T, Failure>) -> Result<T, Error> {
        let mut attempt = 1;
        loop {
            match send() {
                Err(Failure::Unanswered(_)) if attempt < 5 => {
                    std::thread::sleep(Duration::from_secs(1));
                    attempt += 1;
                }
                result => return Ok(result?),
            }
        }
    }

    /// Fails once Runpod reports the Pod as gone, asking at most every
    /// `POD_CHECK`.
    fn check_pod(&self) -> Result<(), Error> {
        if let Some(message) = self.gone.get() {
            return Err(failed(message.clone()));
        }
        {
            let mut checked = self.checked.lock().unwrap();
            if checked.is_some_and(|at| at.elapsed() < POD_CHECK) {
                return Ok(());
            }
            *checked = Some(Instant::now());
        }
        let message = match self.runpod.pod(&self.pod) {
            Ok(Some(pod)) if pod.alive() => return Ok(()),
            Err(_) => return Ok(()),
            Ok(Some(pod)) => format!("Runpod: the pod {} became {}", self.pod, pod.status),
            Ok(None) => format!("Runpod: the pod {} is gone", self.pod),
        };
        Err(failed(self.gone.get_or_init(|| message).clone()))
    }
}

impl Backend for PodRelay {
    fn health(&self) -> Result<Value, Error> {
        self.relay.health()
    }
    fn upload(&self, id: &str, media_type: &str, file: &Upload) -> Result<(), Error> {
        self.retried(|| self.relay.send_upload(id, media_type, file))
    }
    fn submit(&self, id: &str, body: &Value) -> Result<Value, Error> {
        self.retried(|| self.relay.send_job(id, body))
    }
    fn cancel(&self, id: &str) -> Result<Value, Error> {
        self.relay.cancel(id)
    }
    fn wait(&self, id: &str, since: u64) -> Result<Wait, Error> {
        let mut info = match self.relay.poll(id, since) {
            Ok(Wait::Job(info)) => info,
            Ok(Wait::NoAnswer(error)) | Err(Failure::Unanswered(error)) => {
                self.check_pod()?;
                return Ok(Wait::NoAnswer(error));
            }
            Err(Failure::Other(error)) => return Err(error),
        };
        if info["status"] == "failed"
            && let Some(message) = info["error"]["message"].as_str()
            && message.contains("No space left on device")
        {
            info["error"]["message"] = json!(format!("{message}; raise --runpod-container-disk"));
        }
        Ok(Wait::Job(info))
    }
    fn output(&self, id: &str, name: &str, index: Option<usize>) -> Result<Box<dyn Read>, Error> {
        self.retried(|| self.relay.read_output(id, name, index))
    }
    fn log(&self, id: &str, start: usize) -> Result<Vec<Value>, Error> {
        self.relay.log(id, start)
    }
}

#[test]
fn hmac_matches_rfc_4231() {
    assert_eq!(
        hmac_sha256(b"Jefe", b"what do ya want for nothing?"),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
    assert_eq!(
        hmac_sha256(
            &[0xaa; 131],
            b"Test Using Larger Than Block-Size Key - Hash Key First"
        ),
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
    );
}

#[test]
fn names_are_short_lowercase_words() {
    assert!(check_name("a-0").is_ok());
    assert!(check_name(&"a".repeat(32)).is_ok());
    for name in ["", "A", "a_b", "a.b", &"a".repeat(33)] {
        assert!(check_name(name).is_err(), "{name}");
    }
}
