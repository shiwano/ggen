use super::{Instance, Lease, Runpod};
use crate::error::Code;
use serde_json::Value;
use std::time::Duration;
use ureq::{Agent, Body, RequestBuilder, http::Response};

pub(super) fn agent() -> Agent {
    Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .new_agent()
}

/// The ggen server on a Pod.
pub(super) struct Server<'a> {
    agent: &'a Agent,
    url: String,
    key: &'a str,
}

impl Runpod {
    pub(super) fn server<'a>(&'a self, id: &str, key: &'a str) -> Server<'a> {
        Server {
            agent: &self.servers,
            url: self.url(id),
            key,
        }
    }

    pub(super) fn server_of<'a>(&'a self, instance: &'a Instance) -> Server<'a> {
        self.server(&instance.id, &instance.key)
    }
}

impl Server<'_> {
    fn request<B>(
        &self,
        method: fn(&Agent, String) -> RequestBuilder<B>,
        path: &str,
    ) -> RequestBuilder<B> {
        method(self.agent, format!("{}/v1/{path}", self.url))
            .header("Authorization", format!("Bearer {}", self.key))
    }

    /// Asks the server to exit unless it is in use: `None` when it does not
    /// answer.
    pub fn shut_down(&self) -> Option<bool> {
        for attempt in 1..=3 {
            match answer(self.request(Agent::post, "shutdown").send_empty()) {
                Some((202, _)) => return Some(true),
                Some((409, _)) => return Some(false),
                _ if attempt < 3 => std::thread::sleep(Duration::from_secs(1)),
                _ => {}
            }
        }
        None
    }

    pub fn lease(&self, lease: &str) -> Lease {
        let request = self.request(Agent::put, &format!("leases/{lease}"));
        let Some((status, body)) = answer(request.send_empty()) else {
            return Lease::NoAnswer;
        };
        match (status, body["expiresInMs"].as_u64()) {
            (200, Some(ms)) => Lease::Held(Duration::from_millis(ms) / 6),
            (503, _) if body["error"]["code"] == Code::ServerStopping.as_str() => Lease::Refused,
            _ => Lease::NoAnswer,
        }
    }

    pub fn end_lease(&self, lease: &str) {
        answer(
            self.request(Agent::delete, &format!("leases/{lease}"))
                .call(),
        );
    }

    /// The number of unfinished jobs, or `None` without an answer.
    pub fn jobs(&self) -> Option<usize> {
        let path = "jobs?status=downloading,queued,loading,running";
        let body = successful(self.request(Agent::get, path).call())?;
        Some(body["jobs"].as_array()?.len())
    }

    pub fn healthy(&self) -> bool {
        successful(self.request(Agent::get, "health").call())
            .is_some_and(|health| health["version"].is_string())
    }
}

/// The status and the JSON of an answer, null when it has none.
fn answer(response: Result<Response<Body>, ureq::Error>) -> Option<(u16, Value)> {
    let response = response.ok()?;
    let status = response.status().as_u16();
    let text = response.into_body().read_to_string().unwrap_or_default();
    Some((status, serde_json::from_str(&text).unwrap_or_default()))
}

fn successful(response: Result<Response<Body>, ureq::Error>) -> Option<Value> {
    answer(response).and_then(|(status, body)| (200..300).contains(&status).then_some(body))
}
