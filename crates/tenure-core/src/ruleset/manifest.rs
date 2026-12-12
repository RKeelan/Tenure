//! The ruleset's manifest: its name, the number of the ruleset format it is written for, its
//! opaque tileset reference, and the refusal of a ruleset written for another format number with
//! an error that says what changed.

use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use super::number::Text;

/// The file of the ruleset directory that holds the manifest.
pub const MANIFEST_FILE: &str = "ruleset.json";

/// The number of the ruleset format this build reads.
pub const FORMAT: u32 = 1;

/// What changed in one format number from the number before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatChange {
    /// The format number.
    pub format: u32,
    /// What changed from the number before, in a sentence or two that tell an author what to do
    /// to a ruleset written for the number before.
    pub change: &'static str,
}

/// What changed in each format number after the first, in order of number. There is an entry for
/// every number from 2 to [`FORMAT`].
pub const CHANGES: &[FormatChange] = &[];

/// The manifest, `ruleset.json`: what names the ruleset and the format it is written for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The number of the ruleset format the ruleset is written for. A build of the game reads
    /// one format number and refuses any other.
    #[schemars(schema_with = "format_schema")]
    pub format: u32,
    /// The ruleset's name, as reports and the client show it.
    pub name: Text,
    /// The tileset to draw with. The game stores it and passes it to the client, which finds the
    /// tileset by it; the game does not interpret it.
    pub tileset: Text,
}

fn format_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "description": "The number of the ruleset format the ruleset is written for. A build of \
            the game reads one format number and refuses any other.",
        "type": "integer",
        "const": FORMAT,
    })
}

/// A ruleset written for a format number other than [`FORMAT`]. Its message says what changed
/// between the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatMismatch {
    /// The format number the ruleset is written for.
    pub found: u64,
}

impl FormatMismatch {
    /// What changed in each format number after the ruleset's, up to [`FORMAT`]. It is empty
    /// for a ruleset written for a later number than this build reads, or for no format.
    #[must_use]
    pub fn changes(&self) -> Vec<FormatChange> {
        changes_since(self.found, CHANGES)
    }
}

/// The changes in `table` to the formats after `found`.
fn changes_since(found: u64, table: &[FormatChange]) -> Vec<FormatChange> {
    table
        .iter()
        .filter(|change| u64::from(change.format) > found)
        .copied()
        .collect()
}

/// The message for a ruleset written for format `found` read by a build that reads format
/// `current`, whose table of changes is `table`.
fn message(found: u64, current: u32, table: &[FormatChange]) -> String {
    if found == 0 {
        return format!(
            "there is no ruleset format 0; formats are numbered from 1, and this build of Tenure \
             reads format {current}"
        );
    }
    if found > u64::from(current) {
        return format!(
            "the ruleset is written for format {found}, which is newer than format {current}, \
             the one this build of Tenure reads; it needs a newer build"
        );
    }
    let mut message = format!(
        "the ruleset is written for format {found}, and this build of Tenure reads format \
         {current}."
    );
    for change in changes_since(found, table) {
        message.push_str(&format!(" Format {}: {}", change.format, change.change));
    }
    message
}

impl fmt::Display for FormatMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&message(self.found, FORMAT, CHANGES))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn there_is_a_change_for_every_format_after_the_first() {
        let formats: Vec<u32> = CHANGES.iter().map(|change| change.format).collect();
        let expected: Vec<u32> = (1..FORMAT).map(|format| format + 1).collect();
        assert_eq!(formats, expected);
        assert!(CHANGES.iter().all(|change| !change.change.is_empty()));
    }

    #[test]
    fn a_manifest_reads_and_writes_back() {
        let json = json!({"format": 1, "name": "High Medieval France", "tileset": "medieval"});
        let manifest: Manifest = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(manifest.format, 1);
        assert_eq!(manifest.name.as_str(), "High Medieval France");
        assert_eq!(serde_json::to_value(&manifest).unwrap(), json);
    }

    #[test]
    fn an_empty_tileset_or_an_unknown_field_is_refused() {
        for json in [
            json!({"format": 1, "name": "A", "tileset": ""}),
            json!({"format": 1, "name": "A", "tileset": "t", "author": "B"}),
            json!({"format": 1, "name": "A"}),
        ] {
            assert!(serde_json::from_value::<Manifest>(json).is_err());
        }
    }

    #[test]
    fn a_later_format_needs_a_newer_build() {
        let mismatch = FormatMismatch { found: 7 };
        assert!(mismatch.changes().is_empty());
        assert_eq!(
            mismatch.to_string(),
            "the ruleset is written for format 7, which is newer than format 1, the one this \
             build of Tenure reads; it needs a newer build"
        );
    }

    #[test]
    fn format_zero_does_not_exist() {
        assert_eq!(
            FormatMismatch { found: 0 }.to_string(),
            "there is no ruleset format 0; formats are numbered from 1, and this build of Tenure \
             reads format 1"
        );
    }

    #[test]
    fn an_earlier_format_lists_what_changed_since() {
        let table = [
            FormatChange {
                format: 2,
                change: "Goods give their unit as a symbol.",
            },
            FormatChange {
                format: 3,
                change: "The calendar moved to calendar.json.",
            },
        ];
        assert_eq!(
            message(2, 3, &table),
            "the ruleset is written for format 2, and this build of Tenure reads format 3. \
             Format 3: The calendar moved to calendar.json."
        );
        assert_eq!(
            message(1, 3, &table),
            "the ruleset is written for format 1, and this build of Tenure reads format 3. \
             Format 2: Goods give their unit as a symbol. Format 3: The calendar moved to \
             calendar.json."
        );
        assert_eq!(FormatMismatch { found: 1 }.changes(), CHANGES.to_vec());
    }
}
