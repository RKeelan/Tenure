//! What stops a building from being drawn.

use std::fmt;

/// Why a plan doesn't suit a site. The generator goes on to the next candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection(pub String);

/// Fails with a reason unless a condition holds.
pub(crate) fn require_fit(condition: bool, reason: &str) -> Result<(), Rejection> {
    if condition {
        Ok(())
    } else {
        Err(Rejection(reason.to_owned()))
    }
}

/// Why a step gave no result
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The plan doesn't suit the site.
    Rejected(Rejection),
    /// The package is faulty, and no building can be drawn from it.
    Faulty(String),
}

impl Failure {
    /// For a list in a package that has to have an item
    pub(crate) fn empty() -> Self {
        Failure::Faulty("Empty sequence".to_owned())
    }
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Failure::Rejected(rejection) => rejection.fmt(f),
            Failure::Faulty(fault) => f.write_str(fault),
        }
    }
}

impl std::error::Error for Rejection {}
impl std::error::Error for Failure {}

impl From<Rejection> for Failure {
    fn from(rejection: Rejection) -> Self {
        Failure::Rejected(rejection)
    }
}
