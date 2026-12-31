use serde_json::{Value, json};
use std::{fmt, io};

macro_rules! string_enum {
    ($visibility:vis enum $type:ident { $($variant:ident = $name:literal,)* }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        $visibility enum $type {
            $($variant,)*
        }

        impl $type {
            #[allow(dead_code)]
            $visibility const ALL: &[Self] = &[$(Self::$variant,)*];

            $visibility fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }
        }
    };
}
pub(crate) use string_enum;

string_enum! { pub enum Code {
    InputInvalid = "INPUT_INVALID",
    Unsupported = "UNSUPPORTED",
    ModelUnavailable = "MODEL_UNAVAILABLE",
    NotFound = "NOT_FOUND",
    JobConflict = "JOB_CONFLICT",
    Unauthorized = "UNAUTHORIZED",
    PayloadTooLarge = "PAYLOAD_TOO_LARGE",
    RequestTimeout = "REQUEST_TIMEOUT",
    OutOfMemory = "OUT_OF_MEMORY",
    Cancelled = "CANCELLED",
    VersionMismatch = "VERSION_MISMATCH",
    ProviderFailed = "PROVIDER_FAILED",
    ServerStopping = "SERVER_STOPPING",
    Internal = "INTERNAL",
} }

impl Code {
    pub fn http_status(self) -> Option<u16> {
        match self {
            Self::InputInvalid | Self::Unsupported | Self::ModelUnavailable => Some(422),
            Self::NotFound => Some(404),
            Self::JobConflict => Some(409),
            Self::Unauthorized => Some(401),
            Self::PayloadTooLarge => Some(413),
            Self::RequestTimeout => Some(408),
            Self::Internal => Some(500),
            Self::ServerStopping => Some(503),
            Self::OutOfMemory | Self::Cancelled | Self::VersionMismatch | Self::ProviderFailed => {
                None
            }
        }
    }

    pub fn returned_in(self) -> &'static str {
        match self {
            Self::InputInvalid | Self::ModelUnavailable | Self::Internal => "response, job",
            Self::Unsupported
            | Self::NotFound
            | Self::JobConflict
            | Self::Unauthorized
            | Self::PayloadTooLarge
            | Self::RequestTimeout
            | Self::ServerStopping => "response",
            Self::OutOfMemory => "job",
            Self::Cancelled => "job (only when the server stops)",
            Self::VersionMismatch => "session (only with `--url`)",
            Self::ProviderFailed => "session (only with `--runpod-gpu`), `ggen instances`",
        }
    }

    pub fn table() -> String {
        let mut table = String::from("| code | HTTP | returned in |\n| --- | --- | --- |\n");
        for code in Self::ALL {
            let status = code.http_status().map_or("—".into(), |s| s.to_string());
            table += &format!("| `{code}` | {status} | {} |\n", code.returned_in());
        }
        table
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, PartialEq)]
pub struct Error {
    pub code: Code,
    pub message: String,
    pub field: Option<String>,
}

impl Error {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            field: None,
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(Code::InputInvalid, message)
    }

    pub fn rejected_after_load(message: impl Into<String>) -> Self {
        Self::invalid(message)
    }

    pub fn unavailable(message: impl Into<String>) -> Self {
        Self::new(Code::ModelUnavailable, message)
    }

    /// An error of reading or writing a model dir.
    pub fn model_io(error: io::Error) -> Self {
        Self::unavailable(error.to_string())
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(Code::Internal, message)
    }

    pub fn out_of_memory(message: impl Into<String>) -> Self {
        Self::new(Code::OutOfMemory, message)
    }

    pub fn stopping() -> Self {
        Self::new(Code::ServerStopping, "the server is stopping")
    }

    pub fn cancelled() -> Self {
        Self::new(Code::Cancelled, "cancelled")
    }

    pub fn at(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    /// Says in the message what the error is about.
    pub fn about(mut self, subject: &str) -> Self {
        self.message = format!("{subject}: {}", self.message);
        self
    }

    pub fn from_json(body: &Value) -> Option<Self> {
        Self::from_detail(&body["error"])
    }

    pub fn from_detail(error: &Value) -> Option<Self> {
        let code = Code::ALL
            .iter()
            .copied()
            .find(|code| error["code"] == code.as_str())?;
        let mut parsed = Self::new(code, error["message"].as_str().unwrap_or_default());
        parsed.field = error["field"].as_str().map(Into::into);
        Some(parsed)
    }

    pub fn detail(&self) -> Value {
        let mut detail = json!({"code": self.code.as_str(), "message": self.message});
        if let Some(field) = &self.field {
            detail["field"] = json!(field);
        }
        detail
    }

    pub fn to_json(&self) -> Value {
        json!({ "error": self.detail() })
    }

    pub fn event(&self) -> Value {
        json!({"type": "error", "error": self.detail()})
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::internal(error.to_string())
    }
}

impl From<hound::Error> for Error {
    fn from(error: hound::Error) -> Self {
        Self::internal(error.to_string())
    }
}

#[test]
fn field_is_reported_only_when_set() {
    assert_eq!(
        Error::invalid("bad").at("inputs.steps").to_json(),
        json!({"error": {"code": "INPUT_INVALID", "message": "bad", "field": "inputs.steps"}})
    );
    assert_eq!(
        Error::cancelled().to_json(),
        json!({"error": {"code": "CANCELLED", "message": "cancelled"}})
    );
    let error = Error::invalid("bad").at("inputs.prompt");
    assert_eq!(Error::from_json(&error.to_json()), Some(error));
    assert_eq!(
        Error::invalid("bad").at("id").event(),
        json!({"type": "error", "error": {"code": "INPUT_INVALID", "message": "bad", "field": "id"}})
    );
}
