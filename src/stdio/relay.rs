use super::{Backend, Upload, Wait};
use crate::error::{Code, Error};
use serde_json::Value;
use std::{io::Read, time::Duration};
use ureq::{Agent, Body, RequestBuilder, SendBody, http::Response};

pub struct Relay {
    agent: Agent,
    base: String,
    key: Option<String>,
}

/// Why a request to a server failed.
pub enum Failure {
    /// No answer came, or one that is not the server's, such as a proxy's.
    Unanswered(Error),
    Other(Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Other(error)
    }
}

impl From<Failure> for Error {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Unanswered(error) | Failure::Other(error) => error,
        }
    }
}

fn relay_error(cause: impl std::fmt::Display) -> Error {
    Error::internal(format!("relay: {cause}"))
}

fn unanswered(cause: impl std::fmt::Display) -> Failure {
    Failure::Unanswered(relay_error(cause))
}

impl Relay {
    pub fn new(url: &str, key: Option<String>) -> Self {
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_send_request(Some(Duration::from_secs(60)))
            .timeout_recv_response(Some(Duration::from_secs(90)))
            .timeout_send_body(Some(Duration::from_secs(1800)))
            .timeout_recv_body(Some(Duration::from_secs(1800)))
            .build()
            .new_agent();
        Self {
            agent,
            base: format!("{}/v1", url.trim_end_matches('/')),
            key,
        }
    }

    fn request<B>(
        &self,
        method: fn(&Agent, String) -> RequestBuilder<B>,
        path: &str,
    ) -> RequestBuilder<B> {
        let request = method(&self.agent, format!("{}/{path}", self.base));
        match &self.key {
            Some(key) => request.header("Authorization", format!("Bearer {key}")),
            None => request,
        }
    }

    pub fn send_upload(&self, id: &str, media_type: &str, file: &Upload) -> Result<(), Failure> {
        if file.stopped() {
            return Err(Error::cancelled().into());
        }
        let path = format!("uploads/{id}");
        let existing = self
            .request(Agent::head, &path)
            .call()
            .map_err(unanswered)?;
        if existing.status().is_success() {
            return Ok(());
        }
        let (mut body, length) = file.open().map_err(Error::from)?;
        let request = self
            .request(Agent::put, &path)
            .header("Content-Type", media_type)
            .header("Content-Length", length);
        let sent = checked(request.send(SendBody::from_reader(&mut body)));
        if sent.is_err() && file.stopped() {
            return Err(Error::cancelled().into());
        }
        sent.map(|_| ())
    }

    pub fn send_job(&self, id: &str, body: &Value) -> Result<Value, Failure> {
        let request = self
            .request(Agent::put, &job(id))
            .header("Content-Type", "application/json");
        json(checked(request.send(body.to_string())))
    }

    pub fn poll(&self, id: &str, since: u64) -> Result<Wait, Failure> {
        let path = format!("{}?since={since}&waitMs={}", job(id), super::WAIT_MS);
        let request = self
            .request(Agent::get, &path)
            .config()
            .timeout_recv_body(Some(super::NO_ANSWER_LIMIT))
            .build();
        let response = match request.call() {
            Ok(response) => response,
            Err(error) => return Ok(Wait::NoAnswer(relay_error(error))),
        };
        let status = response.status();
        if matches!(status.as_u16(), 408 | 429 | 500..=599) {
            return Ok(Wait::NoAnswer(relay_error(format_args!("HTTP {status}"))));
        }
        let text = match read_json(checked(Ok(response))?) {
            Ok(text) => text,
            Err(error) => return Ok(Wait::NoAnswer(relay_error(error))),
        };
        serde_json::from_str(&text)
            .map(Wait::Job)
            .map_err(unanswered)
    }

    pub fn read_output(
        &self,
        id: &str,
        name: &str,
        index: Option<usize>,
    ) -> Result<Box<dyn Read>, Failure> {
        let mut path = format!("{}/outputs/{name}", job(id));
        if let Some(index) = index {
            path += &format!("/{index}");
        }
        let body = checked(self.request(Agent::get, &path).call())?;
        Ok(Box::new(body.into_reader()))
    }
}

fn checked(response: Result<Response<Body>, ureq::Error>) -> Result<Body, Failure> {
    let response = response.map_err(unanswered)?;
    let status = response.status();
    let mut body = response.into_body();
    if status.is_success() {
        return Ok(body);
    }
    let text = body.read_to_string().unwrap_or_default();
    Err(serde_json::from_str(&text)
        .ok()
        .and_then(|body| Error::from_json(&body))
        .map_or_else(|| unanswered(format_args!("HTTP {status}")), Failure::Other))
}

fn json(body: Result<Body, Failure>) -> Result<Value, Failure> {
    let text = read_json(body?).map_err(unanswered)?;
    serde_json::from_str(&text).map_err(unanswered)
}

const MAX_JSON_BYTES: u64 = 1 << 30;

fn read_json(mut body: Body) -> Result<String, ureq::Error> {
    body.with_config().limit(MAX_JSON_BYTES).read_to_string()
}

fn job(id: &str) -> String {
    format!(
        "jobs/{}",
        percent_encoding::utf8_percent_encode(id, percent_encoding::NON_ALPHANUMERIC)
    )
}

impl Backend for Relay {
    fn health(&self) -> Result<Value, Error> {
        let health = json(checked(self.request(Agent::get, "health").call()))?;
        let version = env!("CARGO_PKG_VERSION");
        if health["version"] != version {
            return Err(Error::new(
                Code::VersionMismatch,
                format!(
                    "relay: the server is ggen {}, not {version}",
                    health["version"]
                        .as_str()
                        .unwrap_or("of an unknown version")
                ),
            ));
        }
        Ok(health)
    }
    fn upload(&self, id: &str, media_type: &str, file: &Upload) -> Result<(), Error> {
        Ok(self.send_upload(id, media_type, file)?)
    }
    fn submit(&self, id: &str, body: &Value) -> Result<Value, Error> {
        Ok(self.send_job(id, body)?)
    }
    fn cancel(&self, id: &str) -> Result<Value, Error> {
        let path = format!("{}/cancel", job(id));
        Ok(json(checked(
            self.request(Agent::post, &path).send_empty(),
        ))?)
    }
    fn wait(&self, id: &str, since: u64) -> Result<Wait, Error> {
        Ok(self.poll(id, since)?)
    }
    fn output(&self, id: &str, name: &str, index: Option<usize>) -> Result<Box<dyn Read>, Error> {
        Ok(self.read_output(id, name, index)?)
    }
    fn log(&self, id: &str, start: usize) -> Result<Vec<Value>, Error> {
        let path = format!("{}/log?offset={start}", job(id));
        let mut body = json(checked(self.request(Agent::get, &path).call()))?;
        match body["records"].take() {
            Value::Array(records) => Ok(records),
            _ => Err(relay_error("invalid log")),
        }
    }
}
