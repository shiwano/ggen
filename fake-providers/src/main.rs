//! `ggen-fake-provider <PROVIDER> --ggen <PATH> --api-key <KEY> [--lease-ttl <SECONDS>]`
//!
//! Serves the fake of `PROVIDER` until stdin ends. Once it listens, it prints
//! one line of JSON: `env`, the environment variables that point ggen at it,
//! and `control`, the base URL of its control API.

use ggen_fake_providers::{Fake, Options};
use serde_json::json;
use std::{
    io::{Read, Write},
    path::PathBuf,
    process::ExitCode,
};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(provider) = args.next() else {
        return usage();
    };
    let (mut ggen, mut api_key, mut lease_ttl) = (None, None, 60);
    while let Some(arg) = args.next() {
        let Some(value) = args.next() else {
            return usage();
        };
        match arg.as_str() {
            "--ggen" => ggen = Some(PathBuf::from(value)),
            "--api-key" => api_key = Some(value),
            "--lease-ttl" => match value.parse() {
                Ok(seconds) => lease_ttl = seconds,
                Err(_) => return usage(),
            },
            _ => return usage(),
        }
    }
    let (Some(ggen), Some(api_key)) = (ggen, api_key) else {
        return usage();
    };
    let options = Options {
        ggen,
        api_key,
        lease_ttl,
    };
    let fake = match Fake::start(&provider, options) {
        Ok(fake) => fake,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let env: serde_json::Map<_, _> = fake
        .env()
        .iter()
        .map(|(name, value)| (name.clone(), json!(value)))
        .collect();
    let started = json!({"env": env, "control": fake.control()});
    if let Err(error) = writeln!(std::io::stdout(), "{started}") {
        eprintln!("stdout: {error}");
        return ExitCode::FAILURE;
    }
    let _ = std::io::stdin().read_to_end(&mut Vec::new());
    ExitCode::SUCCESS
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: ggen-fake-provider <PROVIDER> --ggen <PATH> --api-key <KEY> [--lease-ttl <SECONDS>]"
    );
    ExitCode::from(2)
}
