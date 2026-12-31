use super::{request::Prepared, weights::Sizes};
use crate::error::{Error, string_enum};
use crate::joblog::JobLog;
use crate::output::Artifact;
use crate::server::{
    media::Retained,
    progress::{Bytes, Segments},
};
use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Value, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

fn timestamp(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}
fn now() -> String {
    timestamp(Utc::now())
}

string_enum! { pub(super) enum StatusName {
    Downloading = "downloading",
    Queued = "queued",
    Loading = "loading",
    Running = "running",
    Succeeded = "succeeded",
    Failed = "failed",
    Cancelled = "cancelled",
} }
impl StatusName {
    fn terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }
}

/// Whether `status` is the name of a status that ends a job.
pub fn is_terminal(status: &Value) -> bool {
    StatusName::ALL
        .iter()
        .any(|name| name.terminal() && status == name.as_str())
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Stage {
    Downloading,
    Queued,
    Loading,
    Running,
}

pub(super) enum Status {
    Active(Stage),
    Finished(Finished),
}
impl Status {
    pub fn name(&self) -> StatusName {
        match self {
            Self::Active(Stage::Downloading) => StatusName::Downloading,
            Self::Active(Stage::Queued) => StatusName::Queued,
            Self::Active(Stage::Loading) => StatusName::Loading,
            Self::Active(Stage::Running) => StatusName::Running,
            Self::Finished(finished) => match finished.outcome {
                Outcome::Succeeded { .. } => StatusName::Succeeded,
                Outcome::Failed(_) => StatusName::Failed,
                Outcome::Cancelled => StatusName::Cancelled,
            },
        }
    }
}

pub(super) struct Finished {
    at: String,
    expires: Option<(Instant, String)>,
    outcome: Outcome,
}

pub(super) enum Outcome {
    Succeeded {
        outputs: Value,
        artifacts: Vec<Artifact>,
    },
    Failed(Error),
    Cancelled,
}
impl Outcome {
    /// The success of a job without outputs.
    pub fn done() -> Self {
        Self::Succeeded {
            outputs: json!([]),
            artifacts: Vec::new(),
        }
    }
}

const BATCH: Duration = Duration::from_millis(250);

pub(super) enum Tracker {
    Idle,
    Bytes(Bytes, Option<Sizes>),
    Segments(Segments),
}
impl Tracker {
    pub fn fraction(&self) -> Option<f64> {
        match self {
            Self::Idle => None,
            Self::Bytes(bytes, _) => bytes.fraction(),
            Self::Segments(segments) => segments.fraction(),
        }
    }
}

pub(super) struct Job {
    id: String,
    kind: String,
    pub original: Value,
    resolved: Value,
    pub request: Value,
    pub status: Status,
    pub revision: u64,
    bumped: Instant,
    pending: bool,
    /// The fraction and the log count as of the last revision.
    published: (Option<f64>, usize),
    queue_position: Option<usize>,
    pub tracker: Tracker,
    created_at: String,
    started_at: Option<String>,
    ttl: Duration,
    pub config: String,
    pub prepares: bool,
    pub fetch: bool,
    pub upscale_factor: i64,
    pub seq: u64,
    pub log: JobLog,
    pub uploads: Retained,
    pub waiters: Arc<tokio::sync::Notify>,
}
impl Job {
    pub fn new(
        id: &str,
        original: Value,
        prepared: Prepared,
        stage: Stage,
        seq: u64,
        ttl: Duration,
    ) -> Self {
        Self {
            id: id.into(),
            kind: prepared.kind,
            original,
            resolved: prepared.resolved,
            request: prepared.request,
            status: Status::Active(stage),
            revision: 1,
            bumped: Instant::now(),
            pending: false,
            published: (None, 0),
            queue_position: None,
            tracker: Tracker::Idle,
            created_at: now(),
            started_at: None,
            ttl,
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
    pub fn bump(&mut self) {
        self.revision += 1;
        self.bumped = Instant::now();
        self.pending = false;
        self.published = (self.tracker.fraction(), self.log.len());
        self.wake();
    }
    pub fn wake(&self) {
        self.waiters.notify_waiters();
    }
    /// Bumps the revision for a change of the fraction or the log, at most once per `BATCH`.
    /// Returns whether the rest now waits for a flush.
    pub fn touch(&mut self) -> bool {
        if self.bumped.elapsed() >= BATCH {
            self.bump();
            return false;
        }
        !std::mem::replace(&mut self.pending, true)
    }
    pub fn flush_at(&self) -> Option<Instant> {
        self.pending.then(|| self.bumped + BATCH)
    }
    pub fn finished(&self) -> Option<&Finished> {
        match &self.status {
            Status::Active(_) => None,
            Status::Finished(finished) => Some(finished),
        }
    }
    pub fn is(&self, stage: Stage) -> bool {
        matches!(self.status, Status::Active(current) if current == stage)
    }
    pub fn expires(&self) -> Option<Instant> {
        self.finished()?.expires.as_ref().map(|(at, _)| *at)
    }
    pub fn artifacts(&self) -> &[Artifact] {
        match self.finished().map(|finished| &finished.outcome) {
            Some(Outcome::Succeeded { artifacts, .. }) => artifacts,
            _ => &[],
        }
    }
    pub fn enter(&mut self, stage: Stage) {
        self.queue_position = None;
        self.tracker = Tracker::Idle;
        if stage == Stage::Running {
            self.tracker = Tracker::Segments(Segments::default());
            self.started_at.get_or_insert_with(now);
        }
        self.status = Status::Active(stage);
        self.bump();
    }
    /// Returns the uploads the job no longer needs, to be dropped unlocked.
    #[must_use]
    pub fn finish(&mut self, outcome: Outcome) -> Retained {
        match &outcome {
            Outcome::Failed(error) => self.log.fail(&error.message),
            _ => drop(self.log.end()),
        }
        self.queue_position = None;
        self.tracker = Tracker::Idle;
        let at = Utc::now();
        let expires = chrono::Duration::from_std(self.ttl)
            .ok()
            .and_then(|ttl| at.checked_add_signed(ttl))
            .map(|expires| (Instant::now() + self.ttl, timestamp(expires)));
        self.status = Status::Finished(Finished {
            at: timestamp(at),
            expires,
            outcome,
        });
        self.bump();
        std::mem::take(&mut self.uploads)
    }
    pub fn set_queue_position(&mut self, position: usize) {
        if self.queue_position != Some(position) {
            self.queue_position = Some(position);
            self.bump();
        }
    }
    pub fn summary(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "status": self.status.name().as_str(),
            "createdAt": self.created_at,
            "finishedAt": self.finished().map(|finished| &finished.at),
        })
    }
    pub fn info(&self) -> Value {
        let finished = self.finished();
        let (error, outputs) = match finished.map(|finished| &finished.outcome) {
            Some(Outcome::Succeeded { outputs, .. }) => (None, Some(outputs)),
            Some(Outcome::Failed(error)) => (Some(error.detail()), None),
            _ => (None, None),
        };
        json!({
            "id": self.id,
            "kind": self.kind,
            "request": self.resolved,
            "configId": self.config,
            "status": self.status.name().as_str(),
            "revision": self.revision,
            "logCount": self.published.1,
            "queuePosition": self.queue_position,
            "fraction": self.published.0,
            "createdAt": self.created_at,
            "startedAt": self.started_at,
            "finishedAt": finished.map(|finished| &finished.at),
            "expiresAt": finished.and_then(|f| f.expires.as_ref()).map(|(_, at)| at),
            "error": error,
            "outputs": outputs.unwrap_or(&json!([])),
        })
    }
}
