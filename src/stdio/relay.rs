use super::{Backend, Upload, Wait};
use crate::error::{Code, Error};
use serde_json::Value;
use std::{io::Read, time::Duration};
use ureq::{Agent, Body, SendBody, http::Response};

pub struct Relay {
    agent: Agent,
    base: String,
    key: Option<String>,
}

fn unreachable(error: ureq::Error) -> Error {
    Error::internal(format!("relay: {error}"))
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

    fn url(&self, path: &str) -> String {
        format!("{}/{path}", self.base)
    }

    fn checked(&self, response: Result<Response<Body>, ureq::Error>) -> Result<Body, Error> {
        let response = response.map_err(unreachable)?;
        let status = response.status();
        let mut body = response.into_body();
        if status.is_success() {
            return Ok(body);
        }
        let text = body.read_to_string().unwrap_or_default();
        Err(serde_json::from_str(&text)
            .ok()
            .and_then(|body| Error::from_json(&body))
            .unwrap_or_else(|| Error::internal(format!("relay: HTTP {status}"))))
    }

    fn request(
        &self,
        method: &str,
        path: &str,
    ) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
        let url = self.url(path);
        let mut request = match method {
            "HEAD" => self.agent.head(url),
            _ => self.agent.get(url),
        };
        if let Some(key) = &self.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        request
    }

    fn with_body(
        &self,
        method: &str,
        path: &str,
    ) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
        let url = self.url(path);
        let mut request = match method {
            "PUT" => self.agent.put(url),
            _ => self.agent.post(url),
        };
        if let Some(key) = &self.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        request
    }

    fn json(&self, body: Result<Body, Error>) -> Result<Value, Error> {
        let text = read_json(body?).map_err(unreachable)?;
        serde_json::from_str(&text).map_err(|e| Error::internal(format!("relay: {e}")))
    }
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
        let health = self.json(self.checked(self.request("GET", "health").call()))?;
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
        if file.stopped() {
            return Err(Error::cancelled());
        }
        let path = format!("uploads/{id}");
        let existing = self.request("HEAD", &path).call().map_err(unreachable)?;
        if existing.status().is_success() {
            return Ok(());
        }
        let (mut body, length) = file.open()?;
        let request = self
            .with_body("PUT", &path)
            .header("Content-Type", media_type)
            .header("Content-Length", length);
        let sent = self.checked(request.send(SendBody::from_reader(&mut body)));
        if sent.is_err() && file.stopped() {
            return Err(Error::cancelled());
        }
        sent.map(|_| ())
    }
    fn submit(&self, id: &str, body: &Value) -> Result<Value, Error> {
        let request = self
            .with_body("PUT", &job(id))
            .header("Content-Type", "application/json");
        self.json(self.checked(request.send(body.to_string())))
    }
    fn cancel(&self, id: &str) -> Result<Value, Error> {
        let path = format!("{}/cancel", job(id));
        self.json(self.checked(self.with_body("POST", &path).send_empty()))
    }
    fn wait(&self, id: &str, since: u64) -> Result<Wait, Error> {
        let path = format!("{}?since={since}&waitMs={}", job(id), super::WAIT_MS);
        let request = self
            .request("GET", &path)
            .config()
            .timeout_recv_body(Some(super::NO_ANSWER_LIMIT))
            .build();
        let response = match request.call() {
            Ok(response) => response,
            Err(error) => return Ok(Wait::NoAnswer(unreachable(error))),
        };
        let status = response.status();
        if matches!(status.as_u16(), 408 | 429 | 500..=599) {
            return Ok(Wait::NoAnswer(Error::internal(format!(
                "relay: HTTP {status}"
            ))));
        }
        let text = match read_json(self.checked(Ok(response))?) {
            Ok(text) => text,
            Err(error) => return Ok(Wait::NoAnswer(unreachable(error))),
        };
        serde_json::from_str(&text)
            .map(Wait::Job)
            .map_err(|e| Error::internal(format!("relay: {e}")))
    }
    fn output(&self, id: &str, name: &str, index: Option<usize>) -> Result<Box<dyn Read>, Error> {
        let mut path = format!("{}/outputs/{name}", job(id));
        if let Some(index) = index {
            path += &format!("/{index}");
        }
        let body = self.checked(self.request("GET", &path).call())?;
        Ok(Box::new(body.into_reader()))
    }
    fn log(&self, id: &str, start: usize) -> Result<Vec<Value>, Error> {
        let path = format!("{}/log?offset={start}", job(id));
        let mut body = self.json(self.checked(self.request("GET", &path).call()))?;
        match body["records"].take() {
            Value::Array(records) => Ok(records),
            _ => Err(Error::internal("relay: invalid log")),
        }
    }
}
