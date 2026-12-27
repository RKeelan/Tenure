//! The ruleset: a directory, loaded from a path, that supplies the instances and parameters of
//! the simulation's fixed set of mechanisms. `docs/specs/ruleset.md` specifies the format.
//!
//! - [`manifest`] holds `ruleset.json`, which names the ruleset and gives its format number.
//! - [`number`] holds [`number::Number`], the form of every number a ruleset gives.
//! - [`calendar`] holds the calendar (M1).
//! - [`working_time`] holds working time (M2).
//! - [`switch`] holds switches (M3), and the forms by which any parameter or instance depends on
//!   one.
//! - [`money`] holds the section of money and obligations (M4 to M8), and [`money::UnitPrice`],
//!   the form of a price.
//! - [`obligation`] holds the terms of an obligation (M7), which every section that creates
//!   obligations shares.
//! - [`goods`] holds the section of goods (M9 to M12): goods and flow goods, needs and
//!   restrictions.
//! - [`production`] holds the section of production (M13): recipes and cuts.
//! - [`markets`] holds the section of markets, stocks and carriage (M17 to M22): groups of
//!   goods, forms of market, price rules, stockholding rules, kinds of store, carriage and kinds
//!   of route leg.
//! - [`society`] holds the section of society (M25 to M27): statuses, bonds, transitions,
//!   classes and dwelling shares.
//! - [`work`] holds the section of work (M30 to M32): labour groups, occupations, terms of hire
//!   and kinds of establishment.
//! - [`actors`] holds the section of corporate actors (M35 to M37): kinds of actor, with their
//!   offices and funds.
//! - [`holdings`] holds the section of holdings (M38 to M41): tenures, kinds of owner, the
//!   assessment, the price rule, first refusal, grants and the rules of succession.
//! - [`levies`] holds the section of levies and transfers (M42 to M47): levies, compulsory
//!   purchases and sales, monopolies, remittances, distributions, and gifts and offerings.
//! - [`credit`] holds the section of credit and deficit (M48 to M51): rules of security and
//!   default, kinds of loan, recourse lists, deficit rules and acts of remission.
//! - [`settlements`] holds the section of settlements and works (M52 to M59 and M65): the
//!   materials of roofs and walls, and the kinds of work, building types among them.
//! - [`exemption`] holds the exemptions and reduced rates that labour obligations and levies
//!   share.
//! - [`mechanisms`] holds the sections of the mechanisms, one file each, and the frame for the
//!   instances a ruleset declares.
//!
//! [`Ruleset::read_dir`] loads a ruleset directory, and [`schema`] gives the JSON Schema of the
//! format, which is checked in at `schema/ruleset-v1.json`.

pub mod actors;
pub mod calendar;
mod chains;
pub mod credit;
pub mod exemption;
pub mod generation;
pub mod goods;
pub mod holdings;
pub mod levies;
pub mod manifest;
pub mod markets;
pub mod mechanisms;
pub mod money;
pub mod number;
pub mod obligation;
mod ordered;
pub mod population;
pub mod production;
pub mod settlements;
pub mod society;
pub mod switch;
pub mod work;
pub mod working_time;

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use self::manifest::{FORMAT, FormatMismatch, MANIFEST_FILE, Manifest};
use self::mechanisms::Mechanisms;

/// A Tenure ruleset directory, as an object with one property for each of its files, named for
/// the file and holding the file's content. Other `.json` files are refused, and files that do
/// not end in `.json` are ignored.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema)]
#[schemars(title = "Tenure ruleset, format 1", deny_unknown_fields)]
pub struct Ruleset {
    /// The manifest, which names the ruleset and gives the format it is written for.
    #[schemars(rename = "ruleset.json")]
    pub manifest: Manifest,
    /// The mechanisms, one file for each section.
    #[schemars(flatten)]
    pub mechanisms: Mechanisms,
}

impl Ruleset {
    /// Reads and checks the ruleset in the directory `root`. Only the files directly in it whose
    /// names end in `.json` are read; other files and directories are left alone.
    ///
    /// # Errors
    ///
    /// A directory or file that cannot be read, or any error [`Ruleset::from_files`] reports.
    pub fn read_dir(root: &Path) -> Result<Self, LoadError> {
        let read_error = |file: &str, error: std::io::Error| LoadError::Read {
            file: file.to_owned(),
            message: error.to_string(),
        };
        if !root.is_dir() {
            return Err(LoadError::Read {
                file: ".".to_owned(),
                message: "the ruleset directory does not exist".to_owned(),
            });
        }
        let mut files = Vec::new();
        for entry in std::fs::read_dir(root).map_err(|error| read_error(".", error))? {
            let entry = entry.map_err(|error| read_error(".", error))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".json") || !entry.path().is_file() {
                continue;
            }
            let bytes = std::fs::read(entry.path()).map_err(|error| read_error(&name, error))?;
            files.push((name, bytes));
        }
        Self::from_files(files)
    }

    /// Reads and checks a ruleset from the contents of its files, each given with its name.
    ///
    /// # Errors
    ///
    /// The first of these found, in this order:
    ///
    /// - a missing manifest, one that is not a JSON object, or one whose format number is missing
    ///   or is not a whole number;
    /// - a format number other than [`FORMAT`], with a message that says what changed;
    /// - a file that is not a file of the format;
    /// - a file that is missing or does not match its schema, the manifest first and then the
    ///   sections in the order of [`mechanisms::FILES`];
    /// - a field that breaks a rule of its mechanism, section by section;
    /// - a reference from one section to a later one that does not resolve.
    pub fn from_files(
        files: impl IntoIterator<Item = (String, Vec<u8>)>,
    ) -> Result<Self, LoadError> {
        let files = Files(files.into_iter().collect());
        // The manifest's format number comes first, so that a ruleset of another format, which
        // may have other files, is refused for its number.
        check_format(&files.required(MANIFEST_FILE)?)?;
        if let Some(file) = files
            .0
            .keys()
            .find(|file| *file != MANIFEST_FILE && !mechanisms::FILES.contains(&file.as_str()))
        {
            return Err(LoadError::UnexpectedFile { file: file.clone() });
        }
        // Read the manifest from its text, so that a key given twice is refused as everywhere
        // else.
        let manifest: Manifest = files.required(MANIFEST_FILE)?;
        let mechanisms = Mechanisms::read(&files)?;
        mechanisms.validate()?;
        Ok(Self {
            manifest,
            mechanisms,
        })
    }

    /// The contents of the ruleset's files, by name, from which [`Ruleset::from_files`] makes an
    /// equal ruleset.
    ///
    /// They have the ruleset as it was loaded and not as its author laid it out: without
    /// whitespace, with the keys in the order of the format, and without a key whose value is
    /// what its absence means.
    #[must_use]
    pub fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let manifest = (MANIFEST_FILE, to_json(&self.manifest));
        let files = self.mechanisms.files().into_iter().chain([manifest]);
        files
            .map(|(name, bytes)| (name.to_owned(), bytes))
            .collect()
    }
}

/// The JSON text of a file of the ruleset.
fn to_json(content: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec(content).expect("every key of a ruleset is a string")
}

/// Checks the manifest's format number before anything else in it, so that a ruleset of another
/// format is refused for its format, whatever else in it differs.
fn check_format(manifest: &serde_json::Value) -> Result<(), LoadError> {
    let invalid = |message: &str| LoadError::Invalid {
        file: MANIFEST_FILE.to_owned(),
        field: "format".to_owned(),
        message: message.to_owned(),
    };
    let object = manifest.as_object().ok_or_else(|| LoadError::Json {
        file: MANIFEST_FILE.to_owned(),
        message: "the manifest is not a JSON object".to_owned(),
    })?;
    let format = object
        .get("format")
        .ok_or_else(|| invalid("it is missing"))?;
    let found = format.as_u64().ok_or_else(|| {
        invalid(&format!(
            "{format} is not a format number, a whole number from 1"
        ))
    })?;
    if found == u64::from(FORMAT) {
        Ok(())
    } else {
        Err(LoadError::Format(FormatMismatch { found }))
    }
}

/// The files of a ruleset directory, by name.
pub(crate) struct Files(BTreeMap<String, Vec<u8>>);

impl Files {
    /// Reads the file `file`, which the ruleset must have.
    pub(crate) fn required<T: DeserializeOwned>(&self, file: &str) -> Result<T, LoadError> {
        let bytes = self.0.get(file).ok_or_else(|| LoadError::Missing {
            file: file.to_owned(),
        })?;
        serde_json::from_slice(bytes).map_err(|error| LoadError::Json {
            file: file.to_owned(),
            message: error.to_string(),
        })
    }
}

/// A field of a file that breaks a rule of its mechanism.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    /// The field's path from the top of its file: keys joined by `.`, with an item of a list in
    /// brackets after the list, by its identifier if it has one and otherwise by its index from
    /// 0, as `calendar.marks[michaelmas].date.month`.
    pub field: String,
    /// What is wrong.
    pub message: String,
}

impl FieldError {
    /// An error in `field`, a path relative to wherever the caller is.
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }

    /// The error with the path of what holds the field put before its own.
    #[must_use]
    pub fn within(mut self, outer: &str) -> Self {
        self.field = if self.field.is_empty() {
            outer.to_owned()
        } else if self.field.starts_with('[') {
            format!("{outer}{}", self.field)
        } else {
            format!("{outer}.{}", self.field)
        };
        self
    }

    /// The error as the error of a field of the file `file`.
    #[must_use]
    pub fn in_file(self, file: &str) -> LoadError {
        LoadError::Invalid {
            file: file.to_owned(),
            field: self.field,
            message: self.message,
        }
    }
}

/// An error from loading a ruleset. Each names the file it is in, by its name in the ruleset
/// directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// The directory or a file could not be read.
    Read {
        /// The file, or `.` for the directory.
        file: String,
        /// The operating system's message.
        message: String,
    },
    /// A `.json` file is not a file of the format.
    UnexpectedFile {
        /// The file.
        file: String,
    },
    /// A file the format requires is missing.
    Missing {
        /// The file.
        file: String,
    },
    /// The ruleset is written for another format number.
    Format(FormatMismatch),
    /// A file is not JSON or does not match its schema; serde_json's message is given, with the
    /// line and column.
    Json {
        /// The file.
        file: String,
        /// What is wrong.
        message: String,
    },
    /// A field breaks a rule of its mechanism.
    Invalid {
        /// The file.
        file: String,
        /// The field's path in the file, as [`FieldError::field`] gives it.
        field: String,
        /// What is wrong.
        message: String,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { file, message } => write!(f, "{file}: cannot read: {message}"),
            Self::UnexpectedFile { file } => write!(
                f,
                "{file}: there is no such file in format {FORMAT} of a ruleset"
            ),
            Self::Missing { file } => write!(f, "{file}: the file is missing"),
            Self::Format(mismatch) => write!(f, "{MANIFEST_FILE}: {mismatch}"),
            Self::Json { file, message } => write!(f, "{file}: {message}"),
            Self::Invalid {
                file,
                field,
                message,
            } => write!(f, "{file}: {field}: {message}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// The JSON Schema of the ruleset format this build reads.
#[must_use]
pub fn schema() -> serde_json::Value {
    let mut schema = schemars::schema_for!(Ruleset).to_value();
    unwrap_descriptions(&mut schema);
    schema
}

/// Joins the lines of each paragraph of every description, which come from doc comments wrapped
/// to the width of the source.
fn unwrap_descriptions(json: &mut serde_json::Value) {
    match json {
        serde_json::Value::Object(object) => {
            for (key, value) in object.iter_mut() {
                match value {
                    serde_json::Value::String(text) if key == "description" => {
                        *text = text
                            .split("\n\n")
                            .map(|paragraph| paragraph.replace('\n', " "))
                            .collect::<Vec<_>>()
                            .join("\n\n");
                    }
                    _ => unwrap_descriptions(value),
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(unwrap_descriptions),
        _ => {}
    }
}

/// The JSON Schema as it is checked in at `schema/ruleset-v1.json`: indented by two spaces, with
/// the keys of each object in order and a line feed at the end.
#[must_use]
pub fn schema_text() -> String {
    let mut text = serde_json::to_string_pretty(&schema()).expect("a schema serialises to JSON");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests;
