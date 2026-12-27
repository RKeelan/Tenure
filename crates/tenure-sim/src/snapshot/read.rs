//! Reading the sections of a snapshot.

use std::io::{self, Read};
use std::ops::Range;

use super::{BLOCK, END, FORMAT, MAGIC, MOST_ROWS, Problem, SnapshotError, Value, WIDEST};

/// Reads a snapshot, section by section.
///
/// Nothing that it gives may be relied on until [`Reader::end`] succeeds.
pub struct Reader<R> {
    input: Input<R>,
    game: String,
    /// The hashes of the start of the file and of each section read.
    hashes: Vec<blake3::Hash>,
}

impl<R: Read> Reader<R> {
    /// Reads the start of a file, of which at most `limit` bytes are read in all.
    ///
    /// # Errors
    ///
    /// If the file does not begin as a snapshot does, or has another format than [`FORMAT`]. The
    /// second error has the version of the game that wrote the file.
    pub fn open(input: R, limit: u64) -> Result<Self, SnapshotError> {
        let unknown = |problem| SnapshotError {
            game: None,
            section: None,
            column: None,
            row: None,
            problem,
        };
        let mut input = Input {
            input,
            left: limit,
            hasher: blake3::Hasher::new(),
        };
        let magic = input.array::<{ MAGIC.len() }>().map_err(unknown)?;
        if magic != MAGIC {
            return Err(unknown(Problem::NotASnapshot));
        }
        let format = input.array().map(u32::from_le_bytes).map_err(unknown)?;
        let game = input.name().map_err(unknown)?;
        let hashes = vec![input.hasher.finalize()];
        let reader = Self {
            input,
            game,
            hashes,
        };
        if format != FORMAT {
            return Err(reader.error(None, Problem::Format(format)));
        }
        Ok(reader)
    }

    /// The version of the game that wrote the file.
    #[must_use]
    pub fn game(&self) -> &str {
        &self.game
    }

    /// Begins to read the next section, which must have this name and version.
    /// [`SectionReader::finish`] ends it.
    ///
    /// # Errors
    ///
    /// If the next section is another, or the file ends.
    pub fn section(
        &mut self,
        name: &'static str,
        version: u32,
    ) -> Result<SectionReader<'_, R>, SnapshotError> {
        self.input.hasher.reset();
        let start = self.input.name().and_then(|found| {
            if found != name {
                return Err(Problem::UnexpectedSection(found));
            }
            let found = self.input.array().map(u32::from_le_bytes)?;
            if found != version {
                return Err(Problem::Version(found));
            }
            Ok(())
        });
        start.map_err(|problem| self.error(Some(name), problem))?;
        Ok(SectionReader {
            reader: self,
            name,
            block: Vec::new(),
            at: 0,
            state: State::Full,
            left: u64::MAX,
            rows: 0,
        })
    }

    /// Reads the end of the file, and checks that it is that of the sections read and that nothing
    /// follows it.
    ///
    /// # Errors
    ///
    /// If any of this is not so.
    pub fn end(mut self) -> Result<(), SnapshotError> {
        let hashes = self.hashes.clone();
        let (name, version) = END;
        let mut section = self.section(name, version)?;
        for hash in hashes {
            if hash != section.hash()? {
                return Err(section.error(None, Problem::Hash));
            }
        }
        section.finish()?;
        let nothing_left = self.input.check_end();
        nothing_left.map_err(|problem| self.error(Some(name), problem))
    }

    /// The error of a problem in a section.
    pub(super) fn error(&self, section: Option<&'static str>, problem: Problem) -> SnapshotError {
        SnapshotError {
            game: Some(self.game.clone()),
            section,
            column: None,
            row: None,
            problem,
        }
    }
}

/// Reads the body of a section, which is read in the order in which it was written.
///
/// What it gives has not been checked against the section's hash, so nothing may be relied on until
/// [`SectionReader::finish`] succeeds.
#[must_use = "a section is not checked until it is finished"]
pub struct SectionReader<'a, R> {
    reader: &'a mut Reader<R>,
    name: &'static str,
    /// The block being read.
    block: Vec<u8>,
    /// How much of the block has been given.
    at: usize,
    state: State,
    /// How many bytes the rest of the body may have.
    left: u64,
    /// The number of rows that the table says it has.
    rows: u32,
}

/// What may follow the blocks read so far.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// Another block or the end of the body, since every block so far was full.
    Full,
    /// Only the end of the body, since the last block was not full.
    Short,
    /// Nothing, since the body has ended.
    Ended,
}

impl<R: Read> SectionReader<'_, R> {
    /// Refuses a body of more than `most` bytes. It is to be called before any is read.
    pub(super) fn limit(&mut self, most: u64) {
        self.left = most;
    }

    /// The error of a value in this section that breaks a rule, which `message` says.
    pub(super) fn invalid(&self, message: impl Into<String>) -> SnapshotError {
        self.error(None, Problem::Invalid(message.into()))
    }

    /// Reads a hash, as [`SectionReader::value`] does a value.
    pub(super) fn hash(&mut self) -> Result<blake3::Hash, SnapshotError> {
        let mut bytes = [0; blake3::OUT_LEN];
        let filled = self.fill(&mut bytes);
        filled.map_err(|problem| self.error(None, problem))?;
        Ok(blake3::Hash::from_bytes(bytes))
    }

    /// Reads a value. It may not be relied on until [`SectionReader::finish`] succeeds.
    ///
    /// # Errors
    ///
    /// If the body ends first, or cannot be read.
    pub fn value<T: Value>(&mut self) -> Result<T, SnapshotError> {
        let value = self.next_value();
        value.map_err(|problem| self.error(None, problem))
    }

    /// Reads `length` bytes, making room for them only as they come. They may not be relied on
    /// until [`SectionReader::finish`] succeeds.
    ///
    /// # Errors
    ///
    /// If the body ends first, or cannot be read.
    pub fn bytes(&mut self, length: u64) -> Result<Vec<u8>, SnapshotError> {
        let mut bytes = Vec::new();
        let mut left = length;
        while left > 0 {
            let chunk = self.chunk(usize::try_from(left).unwrap_or(usize::MAX));
            let chunk = chunk.map_err(|problem| self.error(None, problem))?;
            bytes.extend_from_slice(&self.block[chunk.clone()]);
            left -= chunk.len() as u64;
        }
        Ok(bytes)
    }

    /// Reads the start of a table, which must have this number of columns, and returns the number
    /// of rows that it says it has. No room may be made for that many until a column has been read.
    ///
    /// # Errors
    ///
    /// If the table has more than [`MOST_ROWS`] or another number of columns, or the body ends or
    /// cannot be read.
    pub fn table(&mut self, columns: u16) -> Result<u32, SnapshotError> {
        self.rows = self.value()?;
        if self.rows > MOST_ROWS {
            return Err(self.error(None, Problem::TooManyRows(self.rows)));
        }
        let found = self.value()?;
        if found != columns {
            return Err(self.error(None, Problem::ColumnCount(found)));
        }
        Ok(self.rows)
    }

    /// Reads the next column of the table, which must have this name and the width of `T`, making
    /// room for the values only as they come. They may not be relied on until
    /// [`SectionReader::finish`] succeeds.
    ///
    /// # Errors
    ///
    /// If the next column is another, or the body ends or cannot be read.
    pub fn column<T: Value>(&mut self, name: &'static str) -> Result<Vec<T>, SnapshotError> {
        let values = self.next_column(name);
        values.map_err(|problem| self.error(Some(name), problem))
    }

    /// Ends the section, checking that nothing is left in it and that it matches its hash.
    ///
    /// # Errors
    ///
    /// If either is not so, or the file cannot be read.
    pub fn finish(mut self) -> Result<(), SnapshotError> {
        let finished = self.check_finished();
        finished.map_err(|problem| self.error(None, problem))
    }

    fn check_finished(&mut self) -> Result<(), Problem> {
        if self.at < self.block.len() || self.next_block()? {
            return Err(Problem::LeftOver);
        }
        let hash = self.reader.input.hasher.finalize();
        if hash != self.reader.input.array::<{ blake3::OUT_LEN }>()? {
            return Err(Problem::Hash);
        }
        self.reader.hashes.push(hash);
        Ok(())
    }

    fn next_column<T: Value>(&mut self, name: &str) -> Result<Vec<T>, Problem> {
        let length = self.next_value::<u8>()?;
        let mut found = vec![0; length.into()];
        self.fill(&mut found)?;
        let found = name_of(found)?;
        if found != name {
            return Err(Problem::UnexpectedColumn(found));
        }
        let width = self.next_value()?;
        if width != T::WIDTH {
            return Err(Problem::Width(width));
        }
        let mut values = Vec::new();
        for _ in 0..self.rows {
            values.push(self.next_value()?);
        }
        Ok(values)
    }

    fn next_value<T: Value>(&mut self) -> Result<T, Problem> {
        let width = usize::from(T::WIDTH);
        if let Some(bytes) = self.block.get(self.at..self.at + width) {
            self.at += width;
            return Ok(T::get(bytes));
        }
        let mut bytes = [0; WIDEST];
        self.fill(&mut bytes[..width])?;
        Ok(T::get(&bytes[..width]))
    }

    /// Reads as many bytes as `bytes` has room for.
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Problem> {
        let mut filled = 0;
        while filled < bytes.len() {
            let chunk = self.chunk(bytes.len() - filled)?;
            let end = filled + chunk.len();
            bytes[filled..end].copy_from_slice(&self.block[chunk]);
            filled = end;
        }
        Ok(())
    }

    /// Where in the block the next bytes are, at least one and at most `most` of them, reading
    /// another block if this one has been given.
    fn chunk(&mut self, most: usize) -> Result<Range<usize>, Problem> {
        if self.at == self.block.len() && !self.next_block()? {
            return Err(Problem::CutOff);
        }
        let start = self.at;
        self.at += most.min(self.block.len() - start);
        Ok(start..self.at)
    }

    /// Reads the next block in place of this one, and returns whether there was one.
    fn next_block(&mut self) -> Result<bool, Problem> {
        self.block.clear();
        self.at = 0;
        if self.state == State::Ended {
            return Ok(false);
        }
        let length = self.reader.input.array().map(u32::from_le_bytes)?;
        if length == 0 {
            self.state = State::Ended;
            return Ok(false);
        }
        let length = usize::try_from(length).unwrap_or(usize::MAX);
        if self.state == State::Short || length > BLOCK {
            return Err(Problem::BadBlock);
        }
        if length < BLOCK {
            self.state = State::Short;
        }
        let left = self.left.checked_sub(length as u64);
        self.left = left.ok_or(Problem::TooLong)?;
        self.block.resize(length, 0);
        self.reader.input.fill(&mut self.block)?;
        Ok(true)
    }

    /// The error of a problem in this section.
    fn error(&self, column: Option<&'static str>, problem: Problem) -> SnapshotError {
        SnapshotError {
            column,
            ..self.reader.error(Some(self.name), problem)
        }
    }
}

/// The stream, with how much of it may still be read and the hash of what has been.
struct Input<R> {
    input: R,
    left: u64,
    hasher: blake3::Hasher,
}

impl<R: Read> Input<R> {
    /// Reads as many bytes as `bytes` has room for.
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Problem> {
        let allowed = usize::try_from(self.left).unwrap_or(usize::MAX);
        let allowed = allowed.min(bytes.len());
        let mut filled = 0;
        while filled < allowed {
            match self.read(&mut bytes[filled..allowed])? {
                0 => return Err(Problem::CutOff),
                read => filled += read,
            }
        }
        self.left -= filled as u64;
        if filled < bytes.len() {
            // There is no more to read, or no more that may be.
            self.check_end()?;
            return Err(Problem::CutOff);
        }
        self.hasher.update(bytes);
        Ok(())
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Problem> {
        let mut bytes = [0; N];
        self.fill(&mut bytes)?;
        Ok(bytes)
    }

    fn name(&mut self) -> Result<String, Problem> {
        let [length] = self.array()?;
        let mut name = vec![0; length.into()];
        self.fill(&mut name)?;
        name_of(name)
    }

    /// Checks that the stream has ended.
    fn check_end(&mut self) -> Result<(), Problem> {
        match self.read(&mut [0])? {
            0 => Ok(()),
            _ if self.left == 0 => Err(Problem::TooLong),
            _ => Err(Problem::LeftOver),
        }
    }

    /// Reads some bytes, or none if the stream has ended.
    fn read(&mut self, bytes: &mut [u8]) -> Result<usize, Problem> {
        loop {
            match self.input.read(bytes) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                read => return read.map_err(Problem::Read),
            }
        }
    }
}

/// The name that `bytes` spell.
fn name_of(bytes: Vec<u8>) -> Result<String, Problem> {
    if bytes.is_empty() || !bytes.is_ascii() {
        return Err(Problem::BadName);
    }
    String::from_utf8(bytes).map_err(|_| Problem::BadName)
}
