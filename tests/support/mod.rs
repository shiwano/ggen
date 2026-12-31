#![allow(dead_code)]

pub mod process;

use ggen::server::jobs::Jobs;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const JOB_TIMEOUT: Duration = Duration::from_secs(60);
pub const TERMINAL: [&str; 3] = ["succeeded", "failed", "cancelled"];

fn strict(schema: &mut Value) {
    match schema {
        Value::Object(fields) => {
            if fields.contains_key("properties") && !fields.contains_key("additionalProperties") {
                fields.insert("additionalProperties".into(), json!(false));
            }
            fields.values_mut().for_each(strict);
        }
        Value::Array(items) => items.iter_mut().for_each(strict),
        _ => {}
    }
}

pub fn validator(name: &str, response: bool) -> jsonschema::Validator {
    let mut components = ggen::openapi::openapi()["components"].clone();
    if response {
        strict(&mut components);
    }
    let schema = json!({"$ref": format!("#/components/schemas/{name}"), "components": components});
    jsonschema::draft202012::new(&schema).unwrap()
}

pub fn assert_response(name: &str, instance: &Value) {
    let errors: Vec<_> = validator(name, true)
        .iter_errors(instance)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{name} {instance}: {errors:?}");
}

pub fn with_default_components(mut body: Value) -> Value {
    body["components"] = ggen::operations::validate(&body, &[]).unwrap()["components"].clone();
    body
}

/// `tests/requests/<name>.json`.
pub fn request(name: &str) -> Value {
    let path = format!("{}/tests/requests/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&text).unwrap()
}

/// Whether `done` holds before `limit` has passed.
pub fn within(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

pub fn wait_until(limit: Duration, what: &str, done: impl FnMut() -> bool) {
    assert!(within(limit, done), "not within {limit:?}: {what}");
}

/// The states of a job up to the first in `statuses`, which no other end may precede.
/// `get` waits for a revision after the one given.
pub fn job_states(statuses: &[&str], get: impl Fn(Option<u64>) -> Value) -> Vec<Value> {
    let deadline = Instant::now() + JOB_TIMEOUT;
    let mut states = vec![get(None)];
    loop {
        let job = states.last().unwrap();
        assert_response("Job", job);
        let status = job["status"].as_str().unwrap();
        if statuses.contains(&status) {
            return states;
        }
        assert!(!TERMINAL.contains(&status), "{job}");
        assert!(Instant::now() < deadline, "{job}");
        states.push(get(job["revision"].as_u64()));
    }
}

pub fn states(jobs: &Jobs, id: &str, statuses: &[&str]) -> Vec<Value> {
    job_states(statuses, |since| jobs.get(id, since, 1000).unwrap())
}

pub fn wait_for(jobs: &Jobs, id: &str, statuses: &[&str]) -> Value {
    states(jobs, id, statuses).pop().unwrap()
}

pub fn png(color: png::ColorType, width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(color);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    drop(writer);
    bytes
}

pub fn gray_png(width: u32, height: u32) -> Vec<u8> {
    let pixels = vec![128; (width * height * 3) as usize];
    png(png::ColorType::Rgb, width, height, &pixels)
}
