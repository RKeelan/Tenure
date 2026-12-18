//! Findings, the one format in which static validation and the simulation report: a severity, a
//! code, the features a finding concerns, its numbers, and a message written for an agent to act
//! on. `docs/specs/validation.md` specifies the format.

use std::collections::BTreeMap;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::document::Id;

/// How serious a finding is.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The city is wrong: it breaks a rule of the document, or something that reads the document
    /// cannot use the features concerned.
    Error,
    /// The city may be wrong, or is unlikely, and should be looked at.
    Warning,
}

impl Severity {
    /// The severity as it is written in JSON and text: `error` or `warning`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One thing found wrong with a city.
///
/// In JSON it is an object with the keys `severity`, `code`, `features`, `numbers` and `message`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// How serious it is.
    pub severity: Severity,
    /// What was found, as a kebab-case code that does not change from one release to the next,
    /// such as `ring-clockwise`, so that an agent can act on it without reading the message.
    pub code: &'static str,
    /// The identifiers of the features it concerns, the feature it was found in first.
    pub features: Vec<Id>,
    /// The numbers it rests on, by name, such as the index of a vertex or a coordinate.
    pub numbers: BTreeMap<&'static str, i64>,
    /// What is wrong and how it might be put right, in a sentence or two.
    pub message: String,
}

impl Finding {
    /// A finding with no numbers.
    #[must_use]
    pub fn new(
        severity: Severity,
        code: &'static str,
        features: Vec<Id>,
        message: impl Into<String>,
    ) -> Self {
        Finding {
            severity,
            code,
            features,
            numbers: BTreeMap::new(),
            message: message.into(),
        }
    }

    /// The finding with the number `value` named `name`.
    #[must_use]
    pub fn with(mut self, name: &'static str, value: impl Into<i64>) -> Self {
        self.numbers.insert(name, value.into());
        self
    }
}

/// A finding is written for people on one line: its severity, its code, its features and its
/// message, as `error ring-clockwise house-17: The footprint of …`.
impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.severity, self.code)?;
        for (i, id) in self.features.iter().enumerate() {
            f.write_str(if i == 0 { " " } else { ", " })?;
            f.write_str(id.as_str())?;
        }
        write!(f, ": {}", self.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    #[test]
    fn a_finding_serialises_with_its_numbers_by_name() {
        let finding = Finding::new(
            Severity::Error,
            "ring-self-intersection",
            vec![id("house-17")],
            "The footprint crosses itself.",
        )
        .with("second", 3)
        .with("first", 1_u32);
        assert_eq!(
            serde_json::to_value(&finding).unwrap(),
            serde_json::json!({
                "severity": "error",
                "code": "ring-self-intersection",
                "features": ["house-17"],
                "numbers": {"first": 1, "second": 3},
                "message": "The footprint crosses itself.",
            })
        );
    }

    #[test]
    fn a_finding_is_written_on_one_line_for_people() {
        let finding = Finding::new(
            Severity::Warning,
            "some-code",
            vec![id("ward"), id("town")],
            "Look at it.",
        );
        assert_eq!(
            finding.to_string(),
            "warning some-code ward, town: Look at it."
        );
        let alone = Finding::new(Severity::Error, "other", vec![], "Nothing.");
        assert_eq!(alone.to_string(), "error other: Nothing.");
        assert_eq!(Severity::Error.as_str(), "error");
    }
}
