mod binaries;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::time::Duration;

use crate::binary::{probe_devices, saved_manifest};
use crate::resolver::{BinaryOptions, resolve_binary};
use crate::server::{listening, url_host};
use crate::{Backend, SERVER_VERSION, VERSION};

#[cfg(unix)]
#[tokio::test]
async fn a_probe_with_a_space_in_its_path_runs_without_arguments() {
    let dir = tempfile::TempDir::new().unwrap();
    let dir = dir.path().join("with space");
    std::fs::create_dir_all(&dir).unwrap();
    let probe = dir.join("a probe");
    let script = "#!/bin/sh\n[ $# -eq 0 ] || exit 2\n\
                  echo '{\"devices\":[{\"backend\":\"cpu\",\"index\":0,\"name\":\"cpu\",\"memoryTotal\":1}]}'\n";
    let mut sh = std::process::Command::new("sh")
        .args(["-c", "cat > \"$0\" && chmod 755 \"$0\""])
        .arg(&probe)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut sh.stdin.take().unwrap(), script.as_bytes()).unwrap();
    assert!(sh.wait().unwrap().success());
    let listed = probe_devices(&probe)
        .await
        .map_err(|e| e.message().to_owned());
    assert!(
        listed
            .as_ref()
            .is_ok_and(|l| l.len() == 1 && l[0].backend == Backend::Cpu),
        "{listed:?}"
    );
}

#[test]
fn a_saved_manifest_that_is_not_utf8_is_unreadable() {
    let dir = tempfile::TempDir::new().unwrap();
    let mut text = format!(r#"{{"version":"{SERVER_VERSION}","archives":{{"x":{{"url":"http://a/"#)
        .into_bytes();
    text.push(0xff);
    text.extend(format!(r#"","sha256":"{}","size":1}}}}}}"#, "0".repeat(64)).bytes());
    std::fs::write(dir.path().join("manifest.json"), text).unwrap();
    assert!(matches!(
        saved_manifest(dir.path(), SERVER_VERSION),
        Ok(None)
    ));
}

#[test]
fn the_crate_runs_the_server_of_this_tree_and_shares_its_major_and_minor() {
    let cargo =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml"))
            .unwrap();
    let server = regex::Regex::new(r#"(?ms)^\[package\][^\[]*?^version = "([^"]+)""#)
        .unwrap()
        .captures(&cargo)
        .unwrap()[1]
        .to_owned();
    assert_eq!(server, SERVER_VERSION);
    let parts = |v: &str| -> Vec<u64> { v.split('.').map(|p| p.parse().unwrap()).collect() };
    let (client, server) = (parts(VERSION), parts(SERVER_VERSION));
    assert!(
        client[..2] == server[..2] && client[2] >= server[2],
        "VERSION {VERSION} must keep the major and minor of SERVER_VERSION {SERVER_VERSION} and a patch not below it"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn dropping_the_future_stops_the_download() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for mut stream in listener.incoming().flatten() {
            let _ = stream.read(&mut [0; 1024]);
            held.push(stream);
        }
    });
    let dir = tempfile::TempDir::new().unwrap();
    let options = BinaryOptions {
        binary_dir: Some(dir.path().to_path_buf()),
        prune_binaries: true,
        download: true,
        on_download: None,
        releases: Some(url),
        idle_timeout: None,
    };
    let resolved = tokio::time::timeout(
        Duration::from_millis(500),
        resolve_binary(options, Some(Backend::Cpu)),
    )
    .await;
    assert!(resolved.is_err(), "{resolved:?}");
}

#[tokio::test]
async fn an_unknown_backend_is_refused() {
    let e = "opengl".parse::<Backend>().unwrap_err();
    assert_eq!(e.field.as_deref(), Some("backend"));
}

/// Downloads the CPU binary of SERVER_VERSION into `$GGEN_RESOLVE_DIR` and appends
/// `GGEN_BIN=<its path>` to `$GGEN_RESOLVE_ENV`, for testing a release against it.
#[tokio::test(flavor = "multi_thread")]
async fn resolve_the_released_binary() {
    let Some(dir) = std::env::var_os("GGEN_RESOLVE_DIR") else {
        return;
    };
    let options = BinaryOptions {
        binary_dir: Some(dir.into()),
        prune_binaries: true,
        download: true,
        on_download: None,
        releases: None,
        idle_timeout: None,
    };
    let resolved = resolve_binary(options, Some(Backend::Cpu)).await.unwrap();
    let mut env = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var_os("GGEN_RESOLVE_ENV").unwrap())
        .unwrap();
    writeln!(env, "GGEN_BIN={}", resolved.path.display()).unwrap();
}

#[test]
fn the_url_host_is_the_loopback_address_for_every_address_and_brackets_ipv6() {
    assert_eq!(url_host("0.0.0.0"), "127.0.0.1");
    assert_eq!(url_host("::"), "[::1]");
    assert_eq!(url_host("::1"), "[::1]");
    assert_eq!(url_host("192.168.0.2"), "192.168.0.2");
}

#[test]
fn only_the_listening_event_is_accepted() {
    assert_eq!(
        listening(br#"{"event":"listening","host":"127.0.0.1","port":8080}"#),
        Some(("127.0.0.1".into(), 8080))
    );
    for line in [
        &b"null"[..],
        br#"{"event":"ready","host":"127.0.0.1","port":8080}"#,
        br#"{"event":"listening","host":1,"port":8080}"#,
        br#"{"event":"listening","host":"127.0.0.1","port":"8080"}"#,
    ] {
        assert_eq!(listening(line), None);
    }
}
