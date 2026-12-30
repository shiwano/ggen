use serde_json::{Value, json};
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// The size at which a log stops growing, counting each record's own size.
const MAX_BYTES: usize = 4 << 20;

/// The records of one job, one per line.
#[derive(Default)]
pub struct JobLog {
    bytes: usize,
    truncated: bool,
    records: Vec<(Level, String)>,
    partial: String,
    level: Option<Level>,
}

impl JobLog {
    /// Appends `text` at `level`, or to the line in progress when `level` is `None`. Returns whether a record was added.
    pub fn write(&mut self, level: Option<Level>, text: &str) -> bool {
        let before = self.records.len();
        if let Some(level) = level {
            self.end();
            self.level = Some(level);
        }
        for line in text.split_inclusive('\n') {
            if self.truncated {
                break;
            }
            if self.bytes + self.partial.len() + line.len() > MAX_BYTES {
                self.partial = String::new();
                self.truncated = true;
                self.level = Some(Level::Warn);
                self.push("The log is truncated here.");
                break;
            }
            self.partial.push_str(line);
            if line.ends_with('\n') {
                self.end();
            }
        }
        self.records.len() > before
    }

    /// Ends the line in progress. Returns whether a record was added.
    pub fn end(&mut self) -> bool {
        let before = self.records.len();
        let line = std::mem::take(&mut self.partial);
        self.push(&line);
        self.records.len() > before
    }

    /// Ends the log with `message`, whatever its size.
    pub fn fail(&mut self, message: &str) {
        self.end();
        self.level = Some(Level::Error);
        message.lines().for_each(|line| self.push(line));
    }

    fn push(&mut self, line: &str) {
        let message = line.trim_end_matches(['\n', '\r']);
        if !message.trim().is_empty() {
            let level = self.level.unwrap_or(Level::Info);
            self.bytes += message.len() + size_of::<(Level, String)>();
            self.records.push((level, message.into()));
        }
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// The records from `start` as `LogRecord`s.
    pub fn records(&self, start: usize) -> Vec<Value> {
        self.records[start.min(self.records.len())..]
            .iter()
            .map(|(level, message)| json!({"level": level.as_str(), "message": message}))
            .collect()
    }
}

#[test]
fn a_full_log_takes_only_the_failure() {
    let mut log = JobLog::default();
    let line = "x".repeat(MAX_BYTES / 4) + "\n";
    for _ in 0..3 {
        assert!(log.write(Some(Level::Info), &line));
    }
    assert!(!log.write(Some(Level::Info), "in progress"));
    assert!(log.write(None, &line));
    assert!(!log.write(Some(Level::Info), "dropped\n"));
    assert!(!log.end());
    log.fail("broken");
    assert_eq!(
        log.records(3),
        [
            json!({"level": "warn", "message": "The log is truncated here."}),
            json!({"level": "error", "message": "broken"}),
        ]
    );

    let mut log = JobLog::default();
    let endless = "x".repeat(MAX_BYTES / 2);
    assert!(!log.write(Some(Level::Info), &endless));
    assert!(!log.write(None, &endless));
    assert!(log.write(None, "x"));
    assert!(log.partial.is_empty());
}

pub type Sink<'a> = dyn Fn(Option<Level>, &str) + Sync + 'a;

thread_local! {
    static SINK: Cell<Option<*const Sink<'static>>> = const { Cell::new(None) };
}

/// Runs `f`, sending what the engines and [`write`] on this thread log meanwhile to `sink`.
pub fn capture<R>(sink: &Sink<'_>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<*const Sink<'static>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SINK.set(self.0);
        }
    }
    let sink: *const Sink<'_> = sink;
    let sink = unsafe { std::mem::transmute::<*const Sink<'_>, *const Sink<'static>>(sink) };
    let _restore = Restore(SINK.replace(Some(sink)));
    #[cfg(feature = "native")]
    let _engines = unsafe { crate::ffi::LogCapture::start(sink) };
    f()
}

pub fn write(level: Level, text: &str) {
    if let Some(sink) = SINK.get() {
        unsafe { (*sink)(Some(level), text) };
    }
}

#[test]
fn lines_become_records_and_continuations_join_the_line_in_progress() {
    let mut log = JobLog::default();
    assert!(log.write(Some(Level::Info), "one\ntwo\r\n"));
    assert!(!log.write(Some(Level::Warn), "thr"));
    assert!(!log.write(None, "ee"));
    assert!(log.write(Some(Level::Debug), "\n \nfour"));
    assert!(log.end());
    assert!(!log.end());
    assert_eq!(
        log.records(1),
        [
            json!({"level": "info", "message": "two"}),
            json!({"level": "warn", "message": "three"}),
            json!({"level": "debug", "message": "four"}),
        ]
    );
}
