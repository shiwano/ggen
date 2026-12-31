use super::{request::Prepared, weights::Sizes};
use crate::error::{Error, string_enum};
use crate::joblog::JobLog;
use crate::output::Artifact;
use crate::server::{
    media::Retained,
    progress::{Bytes, Segments},
};
use chrono::{SecondsFormat, Utc};
use serde_json::{Value, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

pub(super) fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

string_enum! { pub(super) enum Status {
    Downloading = "downloading",
    Queued = "queued",
    Loading = "loading",
    Running = "running",
    Succeeded = "succeeded",
    Failed = "failed",
    Cancelled = "cancelled",
} }
impl Status {
    pub(super) fn terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }
}

const BATCH: Duration = Duration::from_millis(250);

pub(super) enum Tracker {
    Idle,
    Bytes(Bytes, Option<Sizes>),
    Segments(Segments),
}
impl Tracker {
    pub(super) fn fraction(&self) -> Option<f64> {
        match self {
            Self::Idle => None,
            Self::Bytes(bytes, _) => bytes.fraction(),
            Self::Segments(segments) => segments.fraction(),
        }
    }
}

pub(super) struct Job {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) original: Value,
    pub(super) resolved: Value,
    pub(super) request: Value,
    pub(super) status: Status,
    pub(super) revision: u64,
    pub(super) bumped: Instant,
    pub(super) pending: bool,
    /// The fraction and the log count as of the last revision.
    pub(super) published: (Option<f64>, usize),
    pub(super) queue_position: Option<usize>,
    pub(super) tracker: Tracker,
    pub(super) created_at: String,
    pub(super) started_at: Option<String>,
    pub(super) finished_at: Option<String>,
    pub(super) expires: Option<(Instant, String)>,
    pub(super) ttl: Duration,
    pub(super) error: Option<Error>,
    pub(super) outputs: Value,
    pub(super) artifacts: Vec<Artifact>,
    pub(super) config: String,
    pub(super) prepares: bool,
    pub(super) fetch: bool,
    pub(super) upscale_factor: i64,
    pub(super) seq: u64,
    pub(super) log: JobLog,
    pub(super) uploads: Retained,
    pub(super) waiters: Arc<tokio::sync::Notify>,
}
impl Job {
    pub(super) fn new(
        id: &str,
        original: Value,
        prepared: Prepared,
        seq: u64,
        ttl: Duration,
    ) -> Self {
        Self {
            id: id.into(),
            kind: prepared.kind,
            original,
            resolved: prepared.resolved,
            request: prepared.request,
            status: Status::Queued,
            revision: 1,
            bumped: Instant::now(),
            pending: false,
            published: (None, 0),
            queue_position: None,
            tracker: Tracker::Idle,
            created_at: now(),
            started_at: None,
            finished_at: None,
            expires: None,
            ttl,
            error: None,
            outputs: json!([]),
            artifacts: vec![],
            config: prepared.config,
            prepares: prepared.prepares,
            fetch: prepared.fetch,
            upscale_factor: prepared.upscale_factor,
            seq,
            log: JobLog::default(),
            uploads: prepared.retained,
            waiters: Arc::default(),
        }
    }
    pub(super) fn bump(&mut self) {
        self.revision += 1;
        self.bumped = Instant::now();
        self.pending = false;
        self.published = (self.tracker.fraction(), self.log.len());
        self.waiters.notify_waiters();
    }
    /// Bumps the revision for a change of the fraction or the log, at most once per `BATCH`.
    /// Returns whether to notify, for a bump or for the flush to wake.
    pub(super) fn touch(&mut self) -> bool {
        if self.bumped.elapsed() >= BATCH {
            self.bump();
            return true;
        }
        !std::mem::replace(&mut self.pending, true)
    }
    pub(super) fn flush_at(&self) -> Option<Instant> {
        self.pending.then(|| self.bumped + BATCH)
    }
    /// Returns the uploads a terminal status releases, for the caller to drop after unlocking.
    pub(super) fn change(&mut self, status: Status) -> Retained {
        self.status = status;
        self.queue_position = None;
        self.tracker = if status == Status::Running {
            Tracker::Segments(Segments::default())
        } else {
            Tracker::Idle
        };
        self.bump();
        if status == Status::Running && self.started_at.is_none() {
            self.started_at = Some(now());
        }
        if status.terminal() {
            let finished = Utc::now();
            let expires = chrono::Duration::from_std(self.ttl)
                .ok()
                .and_then(|ttl| finished.checked_add_signed(ttl));
            self.finished_at = Some(finished.to_rfc3339_opts(SecondsFormat::Millis, true));
            self.expires = expires.map(|at| {
                let at = at.to_rfc3339_opts(SecondsFormat::Millis, true);
                (Instant::now() + self.ttl, at)
            });
            return std::mem::take(&mut self.uploads);
        }
        Default::default()
    }
    pub(super) fn fail(&mut self, error: Error) -> Retained {
        self.log.fail(&error.message);
        self.error = Some(error);
        self.change(Status::Failed)
    }
    pub(super) fn set_queue_position(&mut self, position: usize) {
        if self.queue_position != Some(position) {
            self.queue_position = Some(position);
            self.bump();
        }
    }
    pub(super) fn summary(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "status": self.status.as_str(),
            "createdAt": self.created_at,
            "finishedAt": self.finished_at,
        })
    }
    pub(super) fn info(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "request": self.resolved,
            "configId": self.config,
            "status": self.status.as_str(),
            "revision": self.revision,
            "logCount": self.published.1,
            "queuePosition": self.queue_position,
            "fraction": self.published.0,
            "createdAt": self.created_at,
            "startedAt": self.started_at,
            "finishedAt": self.finished_at,
            "expiresAt": self.expires.as_ref().map(|(_, at)| at),
            "error": self.error.as_ref().map(Error::detail),
            "outputs": self.outputs,
        })
    }
}
