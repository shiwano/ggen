use super::{
    jobs::Jobs,
    uploads::{self, Uploads},
};
use crate::{
    error::{Code, Error},
    openapi::openapi,
    operations::operations,
};
use bytes::Bytes;
use http_body_util::{BodyExt, Full, combinators::BoxBody};
use hyper::{
    Method, Request, Response, StatusCode,
    body::{Body as _, Frame, Incoming, SizeHint},
    header::{AUTHORIZATION, CONNECTION, CONTENT_LENGTH, CONTENT_TYPE, HOST, HeaderValue, ORIGIN},
    service::service_fn,
};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    convert::Infallible,
    io::{self, Read},
    net::{Ipv4Addr, Ipv6Addr},
    pin::Pin,
    sync::Arc,
    task::{Context as TaskContext, Poll},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
    sync::mpsc,
    time::Sleep,
};

#[cfg(test)]
mod tests;

const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a client may leave a response unread before it is disconnected.
const WRITE_TIMEOUT: Duration = Duration::from_secs(300);
const CHUNK: usize = 64 * 1024;

type Body = BoxBody<Bytes, io::Error>;

fn full(bytes: impl Into<Bytes>) -> Body {
    Full::new(bytes.into())
        .map_err(|never| match never {})
        .boxed()
}

fn with_type(status: u16, media_type: &str, body: Body) -> Response<Body> {
    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::from_u16(status).unwrap();
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_str(media_type).unwrap());
    response
}

fn reply(status: u16, body: Value) -> Response<Body> {
    with_type(status, "application/json", full(body.to_string()))
}

fn fail(error: &Error) -> Response<Body> {
    let status = error.code.http_status().unwrap_or(500);
    reply(status, error.to_json())
}

fn closing(error: &Error) -> Response<Body> {
    let mut response = fail(error);
    response
        .headers_mut()
        .insert(CONNECTION, HeaderValue::from_static("close"));
    response
}

fn respond(result: Result<Value, Error>) -> Response<Body> {
    match result {
        Ok(body) => reply(200, body),
        Err(error) => fail(&error),
    }
}

fn not_found() -> Error {
    Error::new(Code::NotFound, "resource not found")
}

fn header(req: &Request<Incoming>, name: impl hyper::header::AsHeaderName) -> &str {
    req.headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
}

fn decode_path(path: &str) -> Option<String> {
    path.split('/')
        .map(|segment| {
            percent_encoding::percent_decode_str(segment)
                .decode_utf8()
                .ok()
                .filter(|s| !s.contains('/'))
        })
        .collect::<Option<Vec<_>>>()
        .map(|segments| segments.join("/"))
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(work).await.unwrap()
}

enum BodyError {
    TooLarge,
    Failed(io::Error),
}

fn body_error(error: io::Error, field: &str) -> Error {
    if error.kind() == io::ErrorKind::TimedOut {
        Error::new(Code::RequestTimeout, "request body timed out").at(field)
    } else {
        error.into()
    }
}

async fn next_chunk(body: &mut Incoming) -> Result<Option<Bytes>, io::Error> {
    loop {
        let frame = tokio::time::timeout(READ_TIMEOUT, body.frame())
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "request body timed out"))?;
        match frame {
            None => return Ok(None),
            Some(Err(error)) => return Err(io::Error::other(error)),
            Some(Ok(frame)) => {
                if let Ok(data) = frame.into_data() {
                    return Ok(Some(data));
                }
            }
        }
    }
}

fn declared_length(body: &Incoming) -> u64 {
    body.size_hint().lower()
}

async fn read_body(body: &mut Incoming, max: u64) -> Result<Vec<u8>, BodyError> {
    if declared_length(body) > max {
        return Err(BodyError::TooLarge);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = next_chunk(body).await.map_err(BodyError::Failed)? {
        if (bytes.len() + chunk.len()) as u64 > max {
            return Err(BodyError::TooLarge);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

struct ChannelBody {
    chunks: mpsc::Receiver<io::Result<Bytes>>,
    size: u64,
    /// Ends when hyper drops the body, which can be before its write buffer
    /// reaches a slow client.
    _transfer: Transfer,
}

impl hyper::body::Body for ChannelBody {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        self.chunks
            .poll_recv(cx)
            .map(|chunk| chunk.map(|chunk| chunk.map(Frame::data)))
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.size)
    }
}

#[derive(Default)]
struct Transfers(std::sync::Mutex<TransferCount>);

#[derive(Default)]
struct TransferCount {
    active: usize,
    started: u64,
    /// Transfers not yet accepted, which hold off closing but are not use.
    pending: usize,
    closed: bool,
}

struct Transfer {
    transfers: Arc<Transfers>,
    accepted: bool,
}

impl Transfers {
    fn begin(self: &Arc<Self>) -> Result<Transfer, Error> {
        let mut count = self.0.lock().unwrap();
        if count.closed {
            return Err(Error::stopping());
        }
        count.pending += 1;
        Ok(Transfer {
            transfers: self.clone(),
            accepted: false,
        })
    }

    fn count(&self) -> (usize, u64) {
        let count = self.0.lock().unwrap();
        (count.active, count.started)
    }

    /// Refuses transfers from now on if none started after the `started`th and `stop` succeeds.
    fn close_if(&self, started: u64, stop: impl FnOnce() -> bool) -> bool {
        let mut count = self.0.lock().unwrap();
        count.closed = count.closed
            || (count.active == 0 && count.pending == 0 && count.started == started && stop());
        count.closed
    }
}

struct Leases {
    ttl: Duration,
    state: std::sync::Mutex<LeaseState>,
}

#[derive(Default)]
struct LeaseState {
    expiries: HashMap<String, Instant>,
    renewed: u64,
    closed: bool,
}

impl LeaseState {
    fn live(&mut self) -> usize {
        let now = Instant::now();
        self.expiries.retain(|_, expiry| *expiry > now);
        self.expiries.len()
    }
}

impl Leases {
    fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            state: Default::default(),
        }
    }

    fn renew(&self, id: &str) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(Error::stopping());
        }
        state.live();
        state
            .expiries
            .insert(id.to_owned(), Instant::now() + self.ttl);
        state.renewed += 1;
        Ok(())
    }

    fn release(&self, id: &str) {
        self.state.lock().unwrap().expiries.remove(id);
    }

    /// The live leases, and the number of renewals ever made.
    fn count(&self) -> (usize, u64) {
        let mut state = self.state.lock().unwrap();
        (state.live(), state.renewed)
    }

    /// Refuses leases from now on if none is live or renewed after the `renewed`th and `stop` succeeds.
    fn close_if(&self, renewed: u64, stop: impl FnOnce() -> bool) -> bool {
        let mut state = self.state.lock().unwrap();
        state.closed = state.closed || (state.live() == 0 && state.renewed == renewed && stop());
        state.closed
    }
}

impl Transfer {
    fn accept(mut self) -> Self {
        let mut count = self.transfers.0.lock().unwrap();
        count.pending -= 1;
        count.active += 1;
        count.started += 1;
        drop(count);
        self.accepted = true;
        self
    }
}

impl Drop for Transfer {
    fn drop(&mut self) {
        let mut count = self.transfers.0.lock().unwrap();
        if self.accepted {
            count.active -= 1;
        } else {
            count.pending -= 1;
        }
    }
}

fn stream<R: Read + Send + 'static>(reader: R, size: u64, transfer: Transfer) -> Body {
    let (send, chunks) = mpsc::channel(4);
    tokio::spawn(async move {
        let mut reader = Some(reader);
        let mut buffer = vec![0; CHUNK];
        loop {
            let (r, b, read) = blocking(move || {
                let mut r: R = reader.unwrap();
                let read = r.read(&mut buffer);
                (r, buffer, read)
            })
            .await;
            (reader, buffer) = (Some(r), b);
            let chunk = match read {
                Ok(0) => break,
                Ok(n) => Ok(Bytes::copy_from_slice(&buffer[..n])),
                Err(error) => Err(error),
            };
            let failed = chunk.is_err();
            if send.send(chunk).await.is_err() || failed {
                break;
            }
        }
    });
    ChannelBody {
        chunks,
        size,
        _transfer: transfer,
    }
    .boxed()
}

pub struct Options {
    pub uploads: Uploads,
    pub jobs: Arc<Jobs>,
    pub backend: String,
    pub device: usize,
    pub api_key: Option<String>,
    pub loopback: bool,
    pub max_job_bytes: u64,
    pub lease_ttl: Duration,
    /// Whether leases and shutdown are served, with `--exit-when-unused`.
    pub leasing: bool,
    /// Called once `/v1/shutdown` is accepted.
    pub shutdown: Box<dyn Fn() + Send + Sync>,
}

pub struct Context {
    uploads: Uploads,
    jobs: Arc<Jobs>,
    backend: String,
    device: usize,
    key: Option<KeyDigest>,
    loopback: bool,
    max_job_bytes: u64,
    transfers: Arc<Transfers>,
    leases: Arc<Leases>,
    leasing: bool,
    shutdown: Box<dyn Fn() + Send + Sync>,
}

impl Context {
    pub fn new(options: Options) -> Self {
        Self {
            uploads: options.uploads,
            jobs: options.jobs,
            backend: options.backend,
            device: options.device,
            key: options.api_key.map(Sha256::digest),
            loopback: options.loopback,
            max_job_bytes: options.max_job_bytes,
            transfers: Arc::default(),
            leases: Arc::new(Leases::new(options.lease_ttl)),
            leasing: options.leasing,
            shutdown: options.shutdown,
        }
    }

    /// Sweeps expired uploads on a thread until the context is dropped.
    pub fn sweep_uploads(self: &Arc<Self>) {
        let sweeping = Arc::downgrade(self);
        std::thread::spawn(move || {
            while let Some(context) = sweeping.upgrade() {
                let interval = context.uploads.sweep();
                drop(context);
                std::thread::sleep(interval);
            }
        });
    }

    /// Stops unless something happened after `seen` or is still in use.
    fn close_if_unused(&self, (submitted, started, renewed): (u64, u64, u64)) -> bool {
        self.leases.close_if(renewed, || {
            self.transfers
                .close_if(started, || self.jobs.stop_if_idle(submitted))
        })
    }

    fn seen(&self) -> (u64, u64, u64) {
        (
            self.jobs.activity().1,
            self.transfers.count().1,
            self.leases.count().1,
        )
    }
}

impl Context {
    fn health(&self) -> Value {
        super::health(&self.backend, self.device, &self.jobs)
    }
}

fn query_value(query: &str, name: &str) -> Option<String> {
    url::form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

fn query_numbers(query: &str) -> Result<HashMap<String, u64>, Error> {
    url::form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| matches!(name.as_ref(), "since" | "waitMs" | "offset"))
        .map(|(name, value)| match value.parse() {
            Ok(number) => Ok((name.into_owned(), number)),
            Err(_) => {
                let message = format!("{name}: expected a non-negative integer");
                Err(Error::invalid(message).at(name))
            }
        })
        .collect()
}

async fn submit(mut req: Request<Incoming>, context: Arc<Context>, id: String) -> Response<Body> {
    let too_large = || {
        let error = Error::new(Code::PayloadTooLarge, "body exceeds --max-job-bytes");
        error.at("body")
    };
    let body = match read_body(req.body_mut(), context.max_job_bytes).await {
        Ok(body) => body,
        Err(BodyError::TooLarge) => return closing(&too_large()),
        Err(BodyError::Failed(error)) => return closing(&body_error(error, "body")),
    };
    let submission = blocking(move || {
        let body =
            serde_json::from_slice(&body).map_err(|e| Error::invalid(e.to_string()).at("body"))?;
        context
            .jobs
            .submit_with_uploads(&id, body, Some(&context.uploads))
    })
    .await;
    match submission {
        Ok(submission) => reply(if submission.created { 201 } else { 200 }, submission.job),
        Err(error) => fail(&error),
    }
}

async fn job_route(
    req: Request<Incoming>,
    context: Arc<Context>,
    id: String,
    suffix: String,
) -> Response<Body> {
    let numbers = match query_numbers(req.uri().query().unwrap_or("")) {
        Ok(numbers) => numbers,
        Err(error) => return fail(&error),
    };
    let number = |name: &str| numbers.get(name).copied();
    let jobs = context.jobs.clone();
    match (req.method().clone(), suffix.as_str()) {
        (Method::PUT, "") => submit(req, context, id).await,
        (Method::GET, "") => {
            let wait = number("waitMs").unwrap_or(0);
            respond(jobs.wait(&id, number("since"), wait).await)
        }
        (Method::POST, "cancel") => respond(blocking(move || jobs.cancel(&id)).await),
        (Method::DELETE, "") => {
            respond(blocking(move || jobs.delete(&id).map(|()| json!({}))).await)
        }
        (Method::GET, "log") => {
            let offset = number("offset").unwrap_or(0) as usize;
            respond(
                blocking(move || jobs.log(&id, offset))
                    .await
                    .map(|(records, next)| json!({"records": records, "nextOffset": next})),
            )
        }
        (Method::GET, suffix) => {
            let output = suffix
                .strip_prefix("outputs/")
                .and_then(|path| match path.split_once('/') {
                    None => Some((path.to_owned(), None)),
                    Some((name, index)) => index
                        .parse()
                        .ok()
                        .filter(|_| index.bytes().all(|b| b.is_ascii_digit()))
                        .map(|index| (name.to_owned(), Some(index))),
                })
                .ok_or_else(not_found);
            let transfer = match context.transfers.begin() {
                Ok(transfer) => transfer,
                Err(error) => return fail(&error),
            };
            let output = match output {
                Ok((name, index)) => blocking(move || jobs.output(&id, &name, index)).await,
                Err(error) => Err(error),
            };
            match output {
                Ok((reader, size, media_type)) => {
                    let body = stream(reader, size, transfer.accept());
                    let mut response = with_type(200, media_type, body);
                    response
                        .headers_mut()
                        .insert(CONTENT_LENGTH, HeaderValue::from(size));
                    response
                }
                Err(error) => fail(&error),
            }
        }
        _ => fail(&not_found()),
    }
}

async fn put_upload(
    mut req: Request<Incoming>,
    context: Arc<Context>,
    id: String,
) -> Response<Body> {
    let transfer = match context.transfers.begin() {
        Ok(transfer) => transfer,
        Err(error) => return closing(&error),
    };
    if declared_length(req.body()) > context.uploads.max_bytes() {
        return closing(&uploads::too_large());
    }
    let media = header(&req, CONTENT_TYPE).to_owned();
    let store = context.clone();
    let mut pending = match blocking(move || store.uploads.begin(&id, &media)).await {
        Ok(uploads::Started::New(pending)) => pending,
        Ok(uploads::Started::Existing(metadata)) => {
            let _transfer = transfer.accept();
            let mut response = reply(200, metadata);
            response
                .headers_mut()
                .insert(CONNECTION, HeaderValue::from_static("close"));
            return response;
        }
        Err(error) => return closing(&error),
    };
    let _transfer = transfer.accept();
    loop {
        let chunk = match next_chunk(req.body_mut()).await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(error) => return closing(&body_error(error, "upload")),
        };
        let written = blocking(move || pending.write(&chunk).map(|()| pending)).await;
        pending = match written {
            Ok(pending) => pending,
            Err(error) => return closing(&error),
        };
    }
    respond(blocking(move || context.uploads.finish(pending)).await)
}

async fn upload_route(req: Request<Incoming>, context: Arc<Context>, id: String) -> Response<Body> {
    match req.method().clone() {
        Method::PUT => put_upload(req, context, id).await,
        Method::HEAD => {
            let status = if context.uploads.metadata(&id).is_some() {
                StatusCode::OK
            } else {
                StatusCode::NOT_FOUND
            };
            let mut response = Response::new(full(Bytes::new()));
            *response.status_mut() = status;
            response
        }
        Method::DELETE if context.uploads.delete(&id) => reply(200, json!({})),
        Method::DELETE => fail(&Error::new(Code::NotFound, "upload not found")),
        _ => fail(&not_found()),
    }
}

/// A rebound DNS name reaches a loopback listener only with that name as Host.
fn local_host(host: &str) -> bool {
    if let Some(rest) = host.strip_prefix('[') {
        return rest
            .split_once(']')
            .is_some_and(|(ip, port)| ip.parse::<Ipv6Addr>().is_ok() && !port.contains(']'));
    }
    let name = host.split_once(':').map_or(host, |(name, _)| name);
    name.eq_ignore_ascii_case("localhost") || name.parse::<Ipv4Addr>().is_ok()
}

type KeyDigest = sha2::digest::Output<Sha256>;

/// Compares digests so that the time taken reveals neither the key's length nor its bytes.
fn same_secret(given: &str, key: &KeyDigest) -> bool {
    let given = Sha256::digest(given);
    let difference = given
        .iter()
        .zip(key.iter())
        .fold(0, |difference, (a, b)| difference | (a ^ b));
    std::hint::black_box(difference) == 0
}

async fn dispatch(req: Request<Incoming>, context: Arc<Context>) -> Response<Body> {
    if context.loopback && !local_host(header(&req, HOST)) {
        let message = "Host must be localhost or an IP address";
        return fail(&Error::new(Code::Unauthorized, message));
    }
    if context.loopback && req.headers().contains_key(ORIGIN) {
        let message = "a request from a web page is not accepted";
        return fail(&Error::new(Code::Unauthorized, message));
    }
    if context.key.as_ref().is_some_and(|key| {
        let token = header(&req, AUTHORIZATION).strip_prefix("Bearer ");
        !token.is_some_and(|token| same_secret(token, key))
    }) {
        return fail(&Error::new(Code::Unauthorized, "invalid bearer token"));
    }
    let Some(url) = decode_path(req.uri().path()) else {
        return fail(&not_found());
    };
    if let Some(path) = url.strip_prefix("/v1/jobs/") {
        let (id, suffix) = path.split_once('/').unwrap_or((path, ""));
        let (id, suffix) = (id.to_owned(), suffix.to_owned());
        return job_route(req, context, id, suffix).await;
    }
    if let Some(id) = url.strip_prefix("/v1/uploads/") {
        let id = id.to_owned();
        return upload_route(req, context, id).await;
    }
    if let Some(id) = url.strip_prefix("/v1/leases/")
        && context.leasing
    {
        return match *req.method() {
            Method::PUT => respond(
                context
                    .leases
                    .renew(id)
                    .map(|()| json!({"expiresInMs": context.leases.ttl.as_millis() as u64})),
            ),
            Method::DELETE => {
                context.leases.release(id);
                reply(200, json!({}))
            }
            _ => fail(&not_found()),
        };
    }
    match (req.method().clone(), url.as_str()) {
        (Method::GET, "/v1/health") => reply(200, blocking(move || context.health()).await),
        (Method::POST, "/v1/unload") => {
            respond(blocking(move || context.jobs.unload().map(|()| context.health())).await)
        }
        (Method::GET, "/v1/operations") => reply(200, operations()),
        (Method::GET, "/v1/jobs") => {
            let status = query_value(req.uri().query().unwrap_or(""), "status");
            respond(blocking(move || context.jobs.list(status.as_deref())).await)
        }
        (Method::GET, "/v1/uploads") => reply(200, context.uploads.list()),
        (Method::GET, "/v1/openapi.json") => reply(200, openapi().clone()),
        (Method::POST, "/v1/shutdown") if context.leasing => {
            let closed = {
                let context = context.clone();
                blocking(move || context.close_if_unused(context.seen())).await
            };
            if closed {
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    (context.shutdown)();
                });
                reply(202, json!({}))
            } else {
                let message = "a lease, a job or a transfer is in progress";
                fail(&Error::new(Code::JobConflict, message))
            }
        }
        _ => fail(&not_found()),
    }
}

/// A connection whose writes fail once none has progressed for `timeout`.
struct Connection {
    stream: TcpStream,
    timeout: Duration,
    stalled: Option<Pin<Box<Sleep>>>,
}

impl Connection {
    fn new(stream: TcpStream, timeout: Duration) -> Self {
        Self {
            stream,
            timeout,
            stalled: None,
        }
    }

    fn check(
        &mut self,
        cx: &mut TaskContext<'_>,
        written: Poll<io::Result<usize>>,
    ) -> Poll<io::Result<usize>> {
        if written.is_ready() {
            self.stalled = None;
            return written;
        }
        let timeout = self.timeout;
        self.stalled
            .get_or_insert_with(|| Box::pin(tokio::time::sleep(timeout)))
            .as_mut()
            .poll(cx)
            .map(|()| Err(io::ErrorKind::TimedOut.into()))
    }
}

impl AsyncRead for Connection {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_read(cx, buffer)
    }
}

impl AsyncWrite for Connection {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let written = Pin::new(&mut self.stream).poll_write(cx, bytes);
        self.check(cx, written)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        slices: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let written = Pin::new(&mut self.stream).poll_write_vectored(cx, slices);
        self.check(cx, written)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

pub async fn serve(listener: tokio::net::TcpListener, context: Arc<Context>) {
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(error) => {
                eprintln!("accept failed: {error}");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let context = context.clone();
        tokio::spawn(async move {
            let service = service_fn(move |req| {
                let context = context.clone();
                async move { Ok::<_, Infallible>(dispatch(req, context).await) }
            });
            let _ = hyper::server::conn::http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(READ_TIMEOUT)
                .half_close(true)
                .serve_connection(
                    TokioIo::new(Connection::new(stream, WRITE_TIMEOUT)),
                    service,
                )
                .await;
        });
    }
}

/// Tracks how long the server has gone unused, for `--exit-when-unused`.
#[derive(Default)]
pub struct Unused {
    since: Option<Instant>,
    seen: (u64, u64, u64),
}

impl Unused {
    /// Stops the server if it has been unused for at least `limit`.
    pub fn close_after(&mut self, limit: Duration, context: &Context) -> bool {
        self.for_at_least(limit, context) && context.close_if_unused(self.seen)
    }

    fn for_at_least(&mut self, limit: Duration, context: &Context) -> bool {
        let (busy, submitted) = context.jobs.activity();
        let (transferring, started) = context.transfers.count();
        let (leased, renewed) = context.leases.count();
        let seen = (submitted, started, renewed);
        let active = busy || transferring > 0 || leased > 0 || seen != self.seen;
        self.seen = seen;
        if active {
            self.since = None;
            return false;
        }
        self.since.get_or_insert_with(Instant::now).elapsed() >= limit
    }
}
