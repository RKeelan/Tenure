//! Errors from reading and writing the city document.

use std::fmt;

use super::id::{Id, IdError};

/// A line of a file in the city document: the file's path relative to the city directory, with
/// `/` between its parts, and the line's number, from 1.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Location {
    /// The file's path relative to the city directory.
    pub file: String,
    /// The line's number, from 1.
    pub line: usize,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} line {}", self.file, self.line)
    }
}

/// What is wrong with one line of a layer file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineError {
    /// The file is not UTF-8 from this line on.
    NotUtf8,
    /// The line is empty.
    Blank,
    /// The line is not a JSON object; serde_json's message is given.
    Json(String),
    /// A key appears twice in the object.
    RepeatedKey(String),
    /// A field the envelope needs is missing.
    Missing(&'static str),
    /// A field of the envelope is not a string.
    NotAString(&'static str),
    /// The identifier breaks a rule.
    BadId(String, IdError),
    /// The status is not `canon`, `placeholder` or `generated`.
    BadStatus(String),
    /// The external reference is empty.
    EmptyExternal,
    /// The identifier does not sort after the one on the line before.
    Unsorted {
        /// This line's identifier.
        id: Id,
        /// The identifier on the line before.
        previous: Id,
    },
    /// An authored file holds a generated feature.
    GeneratedInAuthored,
    /// A generated file holds a feature that is not generated.
    AuthoredInGenerated,
    /// A generated feature's identifier is not of the generated form.
    NotGeneratedForm(Id),
    /// A city block's generated file holds a feature generated for another scope.
    OtherCityBlock {
        /// The feature's identifier.
        id: Id,
        /// The city block the file is for.
        city_block: Id,
    },
    /// A city block's generated file holds a feature without a `layer`.
    MissingLayer,
    /// A feature names its layer in a file that is not a city block's generated file.
    UnexpectedLayer,
    /// A feature names a layer that is not in the document.
    UnknownLayer(String),
    /// A city block's generated file holds a feature of a layer that is not inside city blocks.
    NotInCityBlocks(&'static str),
    /// The fields of the feature's layer are wrong; serde_json's message is given.
    Record(String),
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUtf8 => write!(f, "the text is not UTF-8"),
            Self::Blank => write!(f, "the line is blank"),
            Self::Json(message) => write!(f, "the line is not a JSON object: {message}"),
            Self::RepeatedKey(key) => write!(f, "the key `{key}` appears twice"),
            Self::Missing(key) => write!(f, "`{key}` is missing"),
            Self::NotAString(key) => write!(f, "`{key}` is not a string"),
            Self::BadId(text, error) => write!(f, "{text:?} is not a valid identifier: {error}"),
            Self::BadStatus(text) => write!(
                f,
                "the status {text:?} is not canon, placeholder or generated"
            ),
            Self::EmptyExternal => write!(f, "`external` is empty"),
            Self::Unsorted { id, previous } => write!(
                f,
                "`{id}` is out of order: it does not sort after `{previous}` on the line before"
            ),
            Self::GeneratedInAuthored => {
                write!(f, "a generated feature is in a file of authored features")
            }
            Self::AuthoredInGenerated => write!(
                f,
                "a feature that is not generated is in a file of generated features"
            ),
            Self::NotGeneratedForm(id) => write!(
                f,
                "the generated feature `{id}` does not have a generated identifier, \
                 <scope>-g<generation>-<index>"
            ),
            Self::OtherCityBlock { id, city_block } => write!(
                f,
                "`{id}` was not generated for the city block `{city_block}` whose file it is in"
            ),
            Self::MissingLayer => write!(f, "`layer` is missing"),
            Self::UnexpectedLayer => write!(
                f,
                "`layer` belongs only in the generated file of a city block"
            ),
            Self::UnknownLayer(name) => write!(f, "there is no layer {name:?}"),
            Self::NotInCityBlocks(name) => write!(
                f,
                "the layer `{name}` is not inside city blocks, so its generated features belong \
                 in generated/{name}.jsonl"
            ),
            Self::Record(message) => write!(f, "{message}"),
        }
    }
}

/// An error from reading the city document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// A file could not be read.
    Read {
        /// The file's path relative to the city directory.
        file: String,
        /// The operating system's message.
        message: String,
    },
    /// A file is not where any file of the document belongs. The message says why.
    UnexpectedFile {
        /// The file's path relative to the city directory.
        file: String,
        /// Why it does not belong.
        message: String,
    },
    /// A line of a layer file is wrong.
    Line {
        /// The line.
        at: Location,
        /// What is wrong with it.
        error: LineError,
    },
    /// Two features have the same identifier.
    Duplicate {
        /// The identifier.
        id: Id,
        /// The first feature with it, in order of file and line.
        first: Location,
        /// The second.
        second: Location,
    },
    /// A feature's record could not be made into a row of the place, for instance because it
    /// refers to a feature that does not exist.
    Record {
        /// The feature's line.
        at: Location,
        /// The feature.
        id: Id,
        /// What is wrong.
        message: String,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { file, message } => write!(f, "{file}: cannot read: {message}"),
            Self::UnexpectedFile { file, message } => write!(f, "{file}: {message}"),
            Self::Line { at, error } => write!(f, "{at}: {error}"),
            Self::Duplicate { id, first, second } => write!(
                f,
                "{second}: the identifier `{id}` is already used at {first}"
            ),
            Self::Record { at, id, message } => write!(f, "{at}: `{id}`: {message}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// An error from writing the city document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// Two features have the same identifier.
    Duplicate(Id),
    /// A generated feature's identifier is not of the generated form.
    NotGeneratedForm(Id),
    /// A feature's external reference is empty.
    EmptyExternal(Id),
    /// A feature's record did not serialise to a JSON object of the layer's own fields.
    Record {
        /// The feature.
        id: Id,
        /// What is wrong.
        message: String,
    },
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(id) => write!(f, "`{id}`: two features have this identifier"),
            Self::NotGeneratedForm(id) => write!(
                f,
                "`{id}`: a generated feature needs a generated identifier, \
                 <scope>-g<generation>-<index>"
            ),
            Self::EmptyExternal(id) => write!(f, "`{id}`: the external reference is empty"),
            Self::Record { id, message } => write!(f, "`{id}`: {message}"),
        }
    }
}

impl std::error::Error for SaveError {}
