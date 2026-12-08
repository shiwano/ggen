use std::fmt;

use serde::Deserialize;

pub use crate::kinds::Code;

/// One line of a job log.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LogRecord {
    pub level: String,
    pub message: String,
}

/// Every failure of this crate. A job whose future is dropped is cancelled and returns nothing.
#[derive(Clone, Debug)]
pub struct Error {
    pub code: Code,
    pub message: String,
    /// The request field that caused the error, such as `params.steps`.
    pub field: Option<String>,
    /// The log of a failed job.
    pub log: Vec<LogRecord>,
    /// The end of the process's stderr, for [`Code::ProcessExited`] and a failed `ggen bundle`.
    pub stderr: Option<String>,
}

/// The result of this crate's operations.
pub type Result<T, E = Error> = std::result::Result<T, E>;

impl Error {
    pub(crate) fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            field: None,
            log: Vec::new(),
            stderr: None,
        }
    }

    pub(crate) fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    pub(crate) fn with_stderr(mut self, stderr: String) -> Self {
        self.stderr = Some(stderr);
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ggen: {}: {}", self.code, self.message)
    }
}

impl std::error::Error for Error {}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Deserialize)]
pub(crate) struct ErrorDetail {
    code: String,
    message: String,
    field: Option<String>,
}

impl ErrorDetail {
    pub(crate) fn into_error(detail: Option<Self>) -> Error {
        match detail {
            Some(d) => Error {
                field: d.field,
                ..Error::new(Code::parse(&d.code), d.message)
            },
            None => Error::new(Code::Internal, "an error event without an error"),
        }
    }
}
