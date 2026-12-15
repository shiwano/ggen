use super::*;
use std::{
    io::{BufRead, BufReader},
    net::TcpListener,
};

const INTERRUPTED: &[u8] = b"200 OK\r\nContent-Length: 6\r\nETag: \"model\"\r\n\r\nabc";
const COMPLETE: &[u8] = b"200 OK\r\nContent-Length: 6\r\n\r\nabcdef";
const RANGE: Option<&str> = Some("range: bytes=3-\r\nif-range: \"model\"\r\n");

type Reply = (&'static str, Option<&'static str>, &'static [u8]);

fn download(replies: Vec<Reply>, verify: bool) {
    download_from(b"", false, Some("same"), replies, verify);
}

fn download_from(
    start: &[u8],
    etag: bool,
    source: Option<&str>,
    replies: Vec<Reply>,
    verify: bool,
) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/weights", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        for (path, range, response) in replies {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
                headers.push_str(&line);
            }
            assert!(
                headers.starts_with(&format!("GET {path} HTTP/1.1\r\n")),
                "{headers}"
            );
            let headers = headers.to_ascii_lowercase();
            if let Some(range) = range {
                for header in range.lines() {
                    assert!(headers.contains(&format!("\r\n{header}\r\n")), "{headers}");
                }
            } else {
                assert!(!headers.contains("\r\nrange:"), "{headers}");
            }
            let status_end = response.iter().position(|&byte| byte == b'\r').unwrap();
            stream.write_all(b"HTTP/1.1 ").unwrap();
            stream.write_all(&response[..status_end]).unwrap();
            stream.write_all(b"\r\nConnection: close").unwrap();
            stream.write_all(&response[status_end..]).unwrap();
        }
    });
    let client = Agent::config_builder()
        .proxy(None)
        .timeout_global(Some(Duration::from_secs(5)))
        .build()
        .new_agent();
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(start).unwrap();
    let hash = verify.then(|| format!("{:x}", Sha256::digest(b"abcdef")));
    let source = source.map(|source| {
        if source == "same" {
            url.clone()
        } else {
            source.into()
        }
    });
    let partial = Partial {
        etag: etag.then_some("\"model\""),
        source: source.as_deref(),
        save: &mut |_, _| {},
    };
    fetch_with_agent(&client, &url, &mut file, hash.as_deref(), partial, |_| {
        Ok(())
    })
    .unwrap();
    file.rewind().unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, b"abcdef");
    server.join().unwrap();
}

#[test]
fn resumes_with_content_length_or_chunked_framing() {
    let partials: &[&[u8]] = &[
        b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef",
        b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nTransfer-Encoding: chunked\r\n\r\n1\r\nd\r\n2\r\nef\r\n0\r\n\r\n",
    ];
    for &partial in partials {
        download(
            vec![
                ("/weights", None, INTERRUPTED),
                ("/weights", RANGE, partial),
            ],
            false,
        );
    }
}

#[test]
fn keeps_resuming_after_a_server_error() {
    let partial: &[u8] =
        b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef";
    download_from(
        b"abc",
        true,
        Some("same"),
        vec![
            (
                "/weights",
                RANGE,
                b"503 Service Unavailable\r\nContent-Length: 0\r\n\r\n",
            ),
            ("/weights", RANGE, partial),
        ],
        false,
    );
}

#[test]
fn resumes_a_partial_file_from_an_earlier_process() {
    let partial: &[u8] =
        b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef";
    download_from(
        b"abc",
        true,
        Some("same"),
        vec![("/weights", RANGE, partial)],
        false,
    );
    download_from(
        b"abc",
        false,
        None,
        vec![("/weights", Some("range: bytes=3-"), partial)],
        true,
    );
    download_from(
        b"abc",
        false,
        Some("same"),
        vec![("/weights", None, COMPLETE)],
        false,
    );
    download_from(
        b"abc",
        true,
        None,
        vec![("/weights", None, COMPLETE)],
        false,
    );
    download_from(
        b"abc",
        true,
        Some("http://127.0.0.1:9/elsewhere"),
        vec![("/weights", RANGE, partial), ("/weights", None, COMPLETE)],
        false,
    );
    download_from(
        b"abc",
        true,
        Some("same"),
        vec![
            (
                "/weights",
                RANGE,
                b"416 Range Not Satisfiable\r\nContent-Length: 0\r\n\r\n",
            ),
            ("/weights", None, COMPLETE),
        ],
        false,
    );
}

#[test]
fn keeps_a_complete_partial_file_whose_checksum_matches() {
    download_from(b"abcdef", false, None, vec![], true);
}

#[test]
fn restarts_if_range_is_ignored() {
    download(
        vec![
            ("/weights", None, INTERRUPTED),
            ("/weights", RANGE, COMPLETE),
        ],
        true,
    );
}

#[test]
fn restarts_after_an_invalid_partial_response() {
    let partials: &[&[u8]] = &[
        b"206 Partial Content\r\nContent-Range: bytes 2-4/6\r\nContent-Length: 3\r\n\r\ncde",
        b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nTransfer-Encoding: chunked\r\n\r\n4\r\ndefg\r\n0\r\n\r\n",
        b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nTransfer-Encoding: chunked\r\nContent-Encoding: gzip\r\n\r\n0\r\n\r\n",
    ];
    for &partial in partials {
        download(
            vec![
                ("/weights", None, INTERRUPTED),
                ("/weights", RANGE, partial),
                ("/weights", None, COMPLETE),
            ],
            true,
        );
    }
}

#[test]
fn restarts_if_the_uri_changes_without_a_checksum() {
    download(
        vec![
            (
                "/weights",
                None,
                b"302 Found\r\nLocation: /old\r\nContent-Length: 0\r\n\r\n",
            ),
            (
                "/old",
                None,
                b"200 OK\r\nContent-Length: 6\r\nETag: \"model\"\r\n\r\nxyz",
            ),
            (
                "/weights",
                RANGE,
                b"302 Found\r\nLocation: /new\r\nContent-Length: 0\r\n\r\n",
            ),
            (
                "/new",
                RANGE,
                b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\nETag: \"model\"\r\n\r\ndef",
            ),
            ("/weights", None, COMPLETE),
        ],
        false,
    );
}

#[test]
fn restarts_if_the_resumed_download_has_the_wrong_checksum() {
    download(
        vec![
            ("/weights", None, b"200 OK\r\nContent-Length: 6\r\n\r\nxyz"),
            (
                "/weights",
                Some("range: bytes=3-"),
                b"206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef",
            ),
            ("/weights", None, COMPLETE),
        ],
        true,
    );
}

#[test]
fn decodes_a_full_gzip_response() {
    download(
        vec![(
            "/weights",
            None,
            b"200 OK\r\nContent-Length: 26\r\nContent-Encoding: gzip\r\n\r\n\x1f\x8b\x08\x00\x00\x00\x00\x00\x02\x03\x4b\x4c\x4a\x4e\x49\x4d\x03\x00\xef\x39\x8e\x4b\x06\x00\x00\x00",
        )],
        true,
    );
}

#[test]
fn retries_a_server_error() {
    download(
        vec![
            (
                "/weights",
                None,
                b"503 Service Unavailable\r\nContent-Length: 0\r\n\r\n",
            ),
            ("/weights", None, COMPLETE),
        ],
        true,
    );
}

#[test]
fn fails_a_client_error_without_retrying() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/weights", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut line = String::new();
        let mut reader = BufReader::new(&mut stream);
        while line != "\r\n" {
            line.clear();
            reader.read_line(&mut line).unwrap();
        }
        stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n")
            .unwrap();
        listener.set_nonblocking(true).unwrap();
        std::thread::sleep(Duration::from_millis(600));
        assert!(listener.accept().is_err());
    });
    let client = Agent::config_builder().proxy(None).build().new_agent();
    let mut file = tempfile::tempfile().unwrap();
    let partial = Partial {
        etag: None,
        source: None,
        save: &mut |_, _| {},
    };
    let error = fetch_with_agent(&client, &url, &mut file, None, partial, |_| Ok(())).unwrap_err();
    assert_eq!(error, crate::error::Error::unavailable("HTTP status 404"));
    server.join().unwrap();
}

#[test]
fn redacts_credentials_from_urls() {
    assert_eq!(
        redacted("https://user:secret@example.com/repo/model.gguf?token=abc#part"),
        "https://example.com/repo/model.gguf"
    );
}

#[test]
fn names_the_gated_hugging_face_repository() {
    let url = "https://huggingface.co/black-forest-labs/flux-3-image-klein-comfy/resolve/main/vae/flux2-vae.safetensors";
    let mut headers = ureq::http::HeaderMap::new();
    assert_eq!(refused(url, 401, &headers), "HTTP status 401");
    headers.insert("x-error-code", "GatedRepo".parse().unwrap());
    assert!(
        refused(url, 401, &headers).starts_with(
            "https://huggingface.co/black-forest-labs/flux-3-image-klein-comfy is gated"
        )
    );
    assert_eq!(refused("not a url", 403, &headers), "HTTP status 403");
}

#[test]
fn a_civitai_url_token_takes_precedence() {
    assert_eq!(
        token_var("https://civitai.red/api/download/models/1"),
        Some("CIVITAI_TOKEN")
    );
    assert_eq!(
        hub_token("https://civitai.com/api/download/models/1?token=abc"),
        None
    );
    assert_eq!(token_var("https://example.com/?token=abc"), None);
}

#[test]
fn names_the_civitai_token() {
    let url = "https://civitai.com/api/download/models/1190596?token=secret";
    let headers = ureq::http::HeaderMap::new();
    assert_eq!(
        refused(url, 401, &headers),
        "https://civitai.com/api/download/models/1190596 was refused with HTTP status 401: \
         if it requires a Civitai login, set CIVITAI_TOKEN to an API key"
    );
    assert_eq!(refused(url, 404, &headers), "HTTP status 404");
    assert!(
        refused("https://civitai.red/api/download/models/1", 401, &headers)
            .contains("set CIVITAI_TOKEN")
    );
    assert_eq!(
        refused("http://civitai.com/api/download/models/1", 401, &headers),
        "HTTP status 401"
    );
}

#[test]
fn rehashing_a_partial_file_can_be_cancelled() {
    let client = Agent::config_builder().proxy(None).build().new_agent();
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(&[0; 200_000]).unwrap();
    let hash = format!("{:x}", Sha256::digest(b"abcdef"));
    let partial = Partial {
        etag: None,
        source: None,
        save: &mut |_, _| {},
    };
    let mut checks = 0;
    let error = fetch_with_agent(
        &client,
        "http://127.0.0.1:9/weights",
        &mut file,
        Some(&hash),
        partial,
        |_| {
            checks += 1;
            if checks == 2 {
                Err(crate::error::Error::cancelled())
            } else {
                Ok(())
            }
        },
    )
    .unwrap_err();
    assert_eq!((error, checks), (crate::error::Error::cancelled(), 2));
}
