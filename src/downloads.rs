use crate::error::Error;
use flate2::read::MultiGzDecoder;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    time::Duration,
};
use ureq::{Agent, ResponseExt};

#[cfg(test)]
mod tests;

const MAX_ATTEMPTS: u64 = 3;

/// What an earlier download of the file left behind.
pub(crate) struct Partial<'a> {
    pub etag: Option<&'a str>,
    pub source: Option<&'a str>,
    pub save: &'a mut dyn FnMut(Option<&str>, &str),
}

pub(crate) enum Event {
    Check,
    Hashed(u64),
    Received(u64, Option<u64>),
    Resumed(u64),
}

pub(crate) fn agent() -> Agent {
    Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .new_agent()
}

fn token_var(url: &str) -> Option<&'static str> {
    let url = url::Url::parse(url)
        .ok()
        .filter(|u| u.scheme() == "https")?;
    match url.host_str()? {
        "huggingface.co" => Some("HF_TOKEN"),
        "civitai.com" | "civitai.red" => Some("CIVITAI_TOKEN"),
        _ => None,
    }
}

fn hub_token(url: &str) -> Option<String> {
    let var = token_var(url)?;
    let query_token = var == "CIVITAI_TOKEN"
        && url::Url::parse(url)
            .ok()?
            .query_pairs()
            .any(|(key, value)| key == "token" && !value.is_empty());
    if query_token {
        return None;
    }
    std::env::var(var).ok()
}

pub(crate) fn fetch(
    url: &str,
    temp: &mut File,
    expected: Option<&str>,
    partial: Partial,
    check: impl FnMut(Event) -> Result<(), Error>,
) -> Result<(), Error> {
    fetch_with_agent(&agent(), url, temp, expected, partial, check)
}

const SIZE_REQUESTS: usize = 4;
static SIZE_SLOTS: (std::sync::Mutex<usize>, std::sync::Condvar) = (
    std::sync::Mutex::new(SIZE_REQUESTS),
    std::sync::Condvar::new(),
);

/// Sends the size of each file at its URL until `done` is set, with at most
/// `SIZE_REQUESTS` requests in flight across the server.
pub(crate) fn sizes(
    urls: Vec<(usize, String)>,
    send: std::sync::mpsc::Sender<(usize, u64)>,
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    use std::sync::atomic::Ordering;
    let (slots, freed) = &SIZE_SLOTS;
    for (index, url) in urls {
        let mut free = slots.lock().unwrap();
        while *free == 0 && !done.load(Ordering::Relaxed) {
            free = freed
                .wait_timeout(free, Duration::from_millis(200))
                .unwrap()
                .0;
        }
        if done.load(Ordering::Relaxed) {
            return;
        }
        *free -= 1;
        drop(free);
        let send = send.clone();
        let spawned = std::thread::Builder::new().spawn(move || {
            if let Some(size) = size(&url) {
                let _ = send.send((index, size));
            }
            *SIZE_SLOTS.0.lock().unwrap() += 1;
            SIZE_SLOTS.1.notify_one();
        });
        if spawned.is_err() {
            *slots.lock().unwrap() += 1;
            freed.notify_one();
        }
    }
}

/// `url` without its credentials, query and fragment.
pub(crate) fn redacted(url: &str) -> String {
    let Ok(mut url) = url::Url::parse(url) else {
        return String::new();
    };
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.set_query(None);
    url.set_fragment(None);
    url.to_string()
}

/// The size of the file at `url`, from a HEAD request, else on Civitai, whose
/// HEAD does not reach the file, from the first byte's range.
fn size(url: &str) -> Option<u64> {
    let token = hub_token(url);
    let authorized = |request: ureq::RequestBuilder<_>| match &token {
        Some(token) => request.header("Authorization", format!("Bearer {token}")),
        None => request,
    };
    let unencoded = |headers: &ureq::http::HeaderMap| {
        headers
            .get("content-encoding")
            .is_none_or(|encoding| encoding == "identity")
    };
    let head = authorized(
        agent()
            .head(url)
            .config()
            .http_status_as_error(false)
            .build()
            .header("Accept-Encoding", "identity"),
    )
    .call()
    .ok()
    .filter(|response| response.status().is_success() && unencoded(response.headers()))
    .and_then(|response| {
        let headers = response.headers();
        ["x-linked-size", "content-length"]
            .into_iter()
            .find_map(|name| headers.get(name)?.to_str().ok()?.parse().ok())
    });
    if let Some(size) = head.filter(|&size| size > 0) {
        return Some(size);
    }
    if token_var(url) != Some("CIVITAI_TOKEN") {
        return None;
    }
    let response = authorized(
        agent()
            .get(url)
            .config()
            .http_status_as_error(false)
            .build()
            .header("Accept-Encoding", "identity")
            .header("Range", "bytes=0-0"),
    )
    .call()
    .ok()
    .filter(|response| response.status() == 206 && unencoded(response.headers()))?;
    response
        .headers()
        .get("content-range")?
        .to_str()
        .ok()?
        .strip_prefix("bytes 0-0/")?
        .parse()
        .ok()
        .filter(|&size| size > 0)
}

fn fetch_with_agent(
    client: &Agent,
    url: &str,
    temp: &mut File,
    expected: Option<&str>,
    partial: Partial,
    mut check: impl FnMut(Event) -> Result<(), Error>,
) -> Result<(), Error> {
    let token = hub_token(url);
    let mut completed = temp.seek(SeekFrom::End(0)).map_err(Error::model_io)?;
    let mut total = None;
    let mut etag = partial
        .etag
        .and_then(|tag| ureq::http::HeaderValue::from_str(tag).ok());
    let mut source = partial
        .source
        .and_then(|uri| uri.parse::<ureq::http::Uri>().ok());
    let mut identity = true;
    let mut hash = expected.map(|_| Sha256::new());
    let mut buf = [0; 65536];
    let mut attempt = 1;
    let mut resumed = completed > 0 && (expected.is_some() || (etag.is_some() && source.is_some()));
    if resumed {
        if let Some(hash) = &mut hash {
            temp.rewind().map_err(Error::model_io)?;
            let mut remaining = completed;
            while remaining > 0 {
                check(Event::Hashed(completed - remaining))?;
                let size = remaining.min(buf.len() as u64) as usize;
                temp.read_exact(&mut buf[..size]).map_err(Error::model_io)?;
                hash.update(&buf[..size]);
                remaining -= size as u64;
            }
            if expected.is_some_and(|expected| {
                expected.eq_ignore_ascii_case(&format!("{:x}", hash.clone().finalize()))
            }) {
                return check(Event::Check);
            }
        }
    } else {
        temp.set_len(0).map_err(Error::model_io)?;
        temp.rewind().map_err(Error::model_io)?;
        completed = 0;
    }
    let mut furthest = completed;

    loop {
        check(Event::Check)?;
        let resume = completed > 0
            && identity
            && (resumed || total.is_some_and(|length| completed < length))
            && (etag.is_some() || expected.is_some());
        let mut request = client
            .get(url)
            .config()
            .http_status_as_error(false)
            .build()
            .header("Accept-Encoding", "identity");
        if let Some(token) = &token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        if resume {
            request = request.header("Range", format!("bytes={completed}-"));
            if let Some(tag) = &etag {
                request = request.header("If-Range", tag);
            }
        }
        let error = match request.call() {
            Ok(mut response) => {
                let initial = std::mem::take(&mut resumed);
                let length = response.body().content_length();
                let headers = response.headers();
                let response_etag = headers.get("etag");
                let encoding = headers.get("content-encoding");
                let unencoded = encoding.is_none_or(|value| value == "identity");
                let gzip = encoding.is_some_and(|value| value == "gzip");
                let status = response.status();
                if !matches!(status.as_u16(), 200 | 206) {
                    match status.as_u16() {
                        416 if resume => total = None,
                        408 | 429 | 500..=599 => resumed = initial,
                        _ => {
                            return Err(Error::unavailable(refused(url, status.as_u16(), headers)));
                        }
                    }
                    attempt = retry(attempt, &format!("HTTP status {status}"))?;
                    continue;
                }
                if status == 200 {
                    if completed > 0 {
                        temp.set_len(0).map_err(Error::model_io)?;
                        temp.rewind().map_err(Error::model_io)?;
                        completed = 0;
                        hash = expected.map(|_| Sha256::new());
                    }
                    total = length.filter(|_| !gzip);
                    let uri = response.get_uri().clone();
                    etag = response_etag
                        .filter(|tag| {
                            tag.to_str().is_ok_and(|tag| {
                                tag.len() >= 2 && tag.starts_with('"') && tag.ends_with('"')
                            })
                        })
                        .cloned();
                    identity = unencoded;
                    (partial.save)(
                        etag.as_ref().and_then(|tag| tag.to_str().ok()),
                        &uri.to_string(),
                    );
                    source = Some(uri);
                } else if status == 206 && resume {
                    if initial {
                        total = headers
                            .get("content-range")
                            .and_then(|range| range.to_str().ok())
                            .and_then(|range| range.rsplit_once('/'))
                            .and_then(|(_, size)| size.parse().ok())
                            .filter(|&size| size > completed);
                    }
                    let Some(size) = total else {
                        attempt = retry(attempt, "invalid partial response")?;
                        continue;
                    };
                    let range = format!("bytes {completed}-{}/{size}", size - 1);
                    if !unencoded
                        || length.is_some_and(|length| length != size - completed)
                        || (expected.is_none()
                            && source.as_ref().is_some_and(|uri| uri != response.get_uri()))
                        || headers
                            .get("content-range")
                            .is_none_or(|value| value != range.as_str())
                        || matches!((&etag, response_etag), (Some(old), Some(new)) if old != new)
                    {
                        total = None;
                        attempt = retry(attempt, "invalid partial response")?;
                        continue;
                    }
                    check(Event::Resumed(completed))?;
                } else {
                    return Err(Error::unavailable(format!(
                        "unexpected HTTP status {status}"
                    )));
                }
                let mut raw = response.body_mut().as_reader();
                let mut decoded;
                let reader: &mut dyn Read = if gzip {
                    decoded = MultiGzDecoder::new(raw);
                    &mut decoded
                } else {
                    &mut raw
                };
                loop {
                    check(Event::Received(completed, total))?;
                    match reader.read(&mut buf) {
                        Ok(0) if total.is_some_and(|size| completed != size) => {
                            break "incomplete download".into();
                        }
                        Ok(0) => {
                            if let (Some(digest), Some(expected)) = (&hash, expected)
                                && !expected.eq_ignore_ascii_case(&format!(
                                    "{:x}",
                                    digest.clone().finalize()
                                ))
                            {
                                if status == 206 {
                                    total = None;
                                    break "SHA-256 mismatch".into();
                                }
                                return Err(Error::unavailable("SHA-256 mismatch"));
                            }
                            return check(Event::Check);
                        }
                        Ok(count) => {
                            if total.is_some_and(|size| count as u64 > size - completed) {
                                total = None;
                                break "download exceeds expected length".into();
                            }
                            temp.write_all(&buf[..count]).map_err(Error::model_io)?;
                            if let Some(hash) = &mut hash {
                                hash.update(&buf[..count]);
                            }
                            completed += count as u64;
                            if completed > furthest {
                                furthest = completed;
                                if status == 206 {
                                    attempt = 1;
                                }
                            }
                        }
                        Err(error) => break error.to_string(),
                    }
                }
            }
            Err(error) => {
                match error {
                    ureq::Error::Io(_)
                    | ureq::Error::Timeout(_)
                    | ureq::Error::ConnectionFailed
                    | ureq::Error::HostNotFound => {}
                    _ => return Err(Error::unavailable(error.to_string())),
                }
                error.to_string()
            }
        };
        attempt = retry(attempt, &error)?;
    }
}

fn refused(url: &str, status: u16, headers: &ureq::http::HeaderMap) -> String {
    let gated = headers
        .get("x-error-code")
        .is_some_and(|code| code == "GatedRepo");
    let civitai = status == 401 && token_var(url) == Some("CIVITAI_TOKEN");
    let redacted = redacted(url);
    let url = url::Url::parse(url).ok();
    let repository = url.as_ref().and_then(|url| {
        let mut path = url.path_segments()?;
        let (owner, repo) = (path.next()?, path.next()?);
        Some(format!(
            "{}/{owner}/{repo}",
            url.origin().ascii_serialization()
        ))
    });
    match repository {
        Some(repository) if gated => format!(
            "{repository} is gated: accept its terms on Hugging Face \
             and set HF_TOKEN to a token with access"
        ),
        _ if civitai => format!(
            "{redacted} was refused with HTTP status 401: if it requires a Civitai login, \
             set CIVITAI_TOKEN to an API key"
        ),
        _ => format!("HTTP status {status}"),
    }
}

fn retry(attempt: u64, error: &str) -> Result<u64, Error> {
    if attempt == MAX_ATTEMPTS {
        return Err(Error::unavailable(error));
    }
    std::thread::sleep(Duration::from_millis(250 * attempt));
    Ok(attempt + 1)
}
