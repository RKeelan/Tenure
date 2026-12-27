//! What can be wrong with a snapshot.

use std::error::Error;
use std::fmt;
use std::io;

/// Why a snapshot was not read, and where in it the reader was.
#[derive(Debug)]
pub struct SnapshotError {
    /// The version of the game that wrote the file, once that has been read. The file says so
    /// itself, so in a damaged one it may be anything.
    pub game: Option<String>,
    /// The section.
    pub section: Option<&'static str>,
    /// The column of the section's table.
    pub column: Option<&'static str>,
    /// The row of the table, from 0.
    pub row: Option<u32>,
    /// What is wrong.
    pub problem: Problem,
}

/// What is wrong with a snapshot.
#[derive(Debug)]
pub enum Problem {
    /// The stream could not be read.
    Read(io::Error),
    /// The file does not begin as a snapshot does.
    NotASnapshot,
    /// The file, or the body of a section, ends too soon.
    CutOff,
    /// The file is longer than the host allows, or the body of a section than it may be.
    TooLong,
    /// The file has a format that this build does not read.
    Format(u32),
    /// The section has a version that this build does not read.
    Version(u32),
    /// Another section stands where this one should.
    UnexpectedSection(String),
    /// The table has more rows than a table may have.
    TooManyRows(u32),
    /// The table has another number of columns.
    ColumnCount(u16),
    /// Another column stands where this one should.
    UnexpectedColumn(String),
    /// The values of the column have another number of bytes.
    Width(u8),
    /// A block is longer than blocks are, or follows one that is not full.
    BadBlock,
    /// A name is empty or has something other than ASCII in it.
    BadName,
    /// There is more after the last thing that should be there.
    LeftOver,
    /// What was read does not match its hash.
    Hash,
    /// A value breaks a rule of the run state, which the text says.
    Invalid(String),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(section) = self.section {
            write!(f, "section `{section}`")?;
            if let Some(column) = self.column {
                write!(f, ", column `{column}`")?;
            }
            if let Some(row) = self.row {
                write!(f, ", row {row}")?;
            }
            f.write_str(": ")?;
        }
        self.problem.fmt(f)?;
        // The text is the file's own, so whatever would not print is escaped.
        match &self.game {
            Some(game) => write!(
                f,
                " (written by version {} of the game)",
                game.escape_debug()
            ),
            None => Ok(()),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => write!(f, "the snapshot could not be read: {error}"),
            Self::NotASnapshot => f.write_str("the file is not a snapshot"),
            Self::CutOff => f.write_str("the data ends too soon"),
            Self::TooLong => f.write_str("the data is longer than is allowed"),
            Self::Format(found) => write!(f, "file format {found} is not supported"),
            Self::Version(found) => write!(f, "version {found} is not supported"),
            Self::UnexpectedSection(found) => {
                write!(f, "found section `{}` instead", found.escape_debug())
            }
            Self::TooManyRows(found) => write!(f, "{found} rows are too many"),
            Self::ColumnCount(found) => write!(f, "{found} columns is the wrong number"),
            Self::UnexpectedColumn(found) => {
                write!(f, "found column `{}` instead", found.escape_debug())
            }
            Self::Width(found) => write!(f, "{found} bytes to a value is the wrong number"),
            Self::BadBlock => f.write_str("a block has the wrong length"),
            Self::BadName => f.write_str("a name is empty or is not ASCII"),
            Self::LeftOver => f.write_str("there is data after the end"),
            Self::Hash => f.write_str("the data does not match its hash"),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl Error for SnapshotError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.problem {
            Problem::Read(error) => Some(error),
            _ => None,
        }
    }
}
