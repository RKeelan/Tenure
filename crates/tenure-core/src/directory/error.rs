//! Errors from opening, checking and saving a city directory.

use std::fmt;
use std::io;

use super::lock::Holder;

/// The layer files that differ from what was loaded, each list sorted by path. Paths are relative
/// to the city directory, with `/` between their parts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Layer files that were not there when the directory was loaded.
    pub added: Vec<String>,
    /// Layer files whose contents are not what was loaded.
    pub modified: Vec<String>,
    /// Layer files that were loaded and are no longer there.
    pub removed: Vec<String>,
}

impl Changes {
    /// Whether no layer file has changed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.modified.is_empty() && self.removed.is_empty()
    }
}

impl fmt::Display for Changes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for (files, how) in [
            (&self.added, "added"),
            (&self.modified, "modified"),
            (&self.removed, "removed"),
        ] {
            for file in files {
                if !first {
                    write!(f, ", ")?;
                }
                first = false;
                write!(f, "{file} ({how})")?;
            }
        }
        Ok(())
    }
}

/// An error from opening, checking or saving a city directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DirectoryError {
    /// The city directory does not exist or is not a directory.
    NotADirectory,
    /// Another process has the directory open. The holder is what that process recorded about
    /// itself, if it could be read.
    Held(Option<Holder>),
    /// A file could not be read, written, renamed or removed.
    Io {
        /// The file's path relative to the city directory.
        file: String,
        /// The operating system's message.
        message: String,
    },
    /// The journal of an interrupted save cannot be read. Nothing was changed.
    Journal(String),
    /// The journal of an interrupted save cannot be finished, because a file is neither the
    /// saved file nor its temporary copy. Nothing more was changed.
    Recovery {
        /// The file's path relative to the city directory.
        file: String,
        /// What was found.
        message: String,
    },
    /// Layer files changed on disk since the directory was loaded, so the save was refused.
    Changed(Changes),
    /// A file given to save is not a layer file of the document.
    NotLayerFile(String),
    /// The save is committed but a file could not be put in place. The journal finishes it when
    /// the directory is next checked, saved or opened.
    Unfinished {
        /// The file's path relative to the city directory.
        file: String,
        /// The operating system's message.
        message: String,
    },
}

impl DirectoryError {
    /// A function that makes an [`DirectoryError::Io`] for `file`.
    pub(crate) fn io(file: &str) -> impl FnOnce(io::Error) -> Self + '_ {
        move |error| Self::Io {
            file: file.to_owned(),
            message: error.to_string(),
        }
    }
}

impl fmt::Display for DirectoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotADirectory => write!(f, "the city directory does not exist"),
            Self::Held(Some(holder)) => write!(f, "the city directory is open in {holder}"),
            Self::Held(None) => write!(f, "the city directory is open in another process"),
            Self::Io { file, message } => write!(f, "{file}: {message}"),
            Self::Journal(message) => {
                write!(
                    f,
                    "the journal of an interrupted save cannot be read: {message}"
                )
            }
            Self::Recovery { file, message } => write!(
                f,
                "{file}: the interrupted save cannot be finished: {message}"
            ),
            Self::Changed(changes) => write!(f, "files changed on disk: {changes}"),
            Self::NotLayerFile(file) => write!(f, "{file}: this is not a layer file"),
            Self::Unfinished { file, message } => write!(
                f,
                "{file}: the save is committed but this file could not be put in place: \
                 {message}; it will be finished when the directory is next checked, saved or \
                 opened"
            ),
        }
    }
}

impl std::error::Error for DirectoryError {}
