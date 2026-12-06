//! The error every command returns when it fails.

use std::fmt;

use serde::Serialize;

/// What kind of failure an [`Error`] is, so that an agent can act on it without parsing the
/// message. It is written in kebab-case in JSON, such as `not-implemented`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorKind {
    /// The command exists but does nothing yet.
    NotImplemented,
}

/// A failed command. In JSON it is printed as `{"error":{"kind":...,"message":...}}`.
#[derive(Debug, Serialize)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// The error for a subcommand that exists but does nothing yet.
    pub fn not_implemented(command: &str) -> Self {
        Self::new(
            ErrorKind::NotImplemented,
            format!("tenure {command} is not implemented yet"),
        )
    }

    /// The error as one line of JSON.
    pub fn to_json(&self) -> String {
        #[derive(Serialize)]
        struct Envelope<'a> {
            error: &'a Error,
        }
        serde_json::to_string(&Envelope { error: self }).expect("an error serialises to JSON")
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
