//! The error every command returns when it fails.

use std::fmt;

use serde::Serialize;
use tenure_core::document::LoadError;
use tenure_core::query::QueryError;

/// What kind of failure an [`Error`] is, so that an agent can act on it without parsing the
/// message. It is written in kebab-case in JSON, such as `invalid-city`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorKind {
    /// The city directory could not be read or loaded.
    InvalidCity,
    /// The ruleset directory could not be read or loaded.
    InvalidRuleset,
    /// The tileset couldn't be read, or can't draw the town.
    InvalidTileset,
    /// An argument names something that is not in the city.
    UnknownFeature,
    /// An argument is of the right form but cannot be used, such as a feature of the wrong layer
    /// or an offset beyond the end of a street.
    InvalidArgument,
    /// The city has no street to measure along or to walk to.
    NoStreet,
    /// No way along the streets joins two places.
    Unreachable,
    /// A file the command writes could not be written.
    Write,
    /// The page a sheet needs at the scale asked for is too large.
    PageTooLarge,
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

    /// The error for a city directory that could not be read or loaded.
    pub fn invalid_city(error: LoadError) -> Self {
        Self::new(ErrorKind::InvalidCity, error.to_string())
    }

    /// The error for a ruleset directory that could not be read or loaded.
    pub fn invalid_ruleset(error: &tenure_core::ruleset::LoadError) -> Self {
        Self::new(ErrorKind::InvalidRuleset, error.to_string())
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

impl From<QueryError> for Error {
    fn from(error: QueryError) -> Self {
        let kind = match error {
            QueryError::UnknownFeature(_) => ErrorKind::UnknownFeature,
            QueryError::NoStreet => ErrorKind::NoStreet,
            QueryError::Unreachable => ErrorKind::Unreachable,
            QueryError::PointBeyondLimit(_)
            | QueryError::WrongLayer { .. }
            | QueryError::NoAccess { .. }
            | QueryError::NotWalked { .. }
            | QueryError::BeyondEnd { .. } => ErrorKind::InvalidArgument,
        };
        Self::new(kind, error.to_string())
    }
}
