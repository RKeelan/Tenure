//! Writing the sections of a snapshot.

use std::io::{self, Write};

use super::{BLOCK, END, FORMAT, MAGIC, MOST_ROWS, Value, WIDEST};

/// The hashes of the parts of one stream, which the end of the file repeats.
#[derive(Clone, Debug, Default)]
pub struct Hashes(Vec<blake3::Hash>);

/// Writes one of the two streams of a snapshot: the first, which begins the file, or that of the
/// tables.
pub struct Writer<W> {
    out: W,
    hashes: Hashes,
}

impl<W: Write> Writer<W> {
    /// Begins the first stream with the start of the file. `game` is the version of the game.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If `game` is empty, longer than 255 bytes or not ASCII.
    pub fn start(mut out: W, game: &str) -> io::Result<Self> {
        let mut bytes = MAGIC.to_vec();
        FORMAT.put(&mut bytes);
        put_name(&mut bytes, game);
        out.write_all(&bytes)?;
        let hashes = Hashes(vec![blake3::hash(&bytes)]);
        Ok(Self { out, hashes })
    }

    /// Begins the stream of the tables, which follows the first in the file.
    #[must_use]
    pub fn tables(out: W) -> Self {
        let hashes = Hashes::default();
        Self { out, hashes }
    }

    /// Begins a section. [`SectionWriter::finish`] ends it, and without that the file cannot be
    /// read.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If `name` is empty, longer than 255 bytes or not ASCII.
    pub fn section(&mut self, name: &str, version: u32) -> io::Result<SectionWriter<'_, W>> {
        let mut start = Vec::new();
        put_name(&mut start, name);
        version.put(&mut start);
        let mut section = SectionWriter {
            writer: self,
            hasher: blake3::Hasher::new(),
            block: Vec::with_capacity(BLOCK + WIDEST),
            rows: 0,
            columns: 0,
        };
        section.emit(&start)?;
        Ok(section)
    }

    /// Ends the stream, and returns what it was written to and its hashes.
    ///
    /// # Errors
    ///
    /// Any from flushing the output.
    pub fn finish(mut self) -> io::Result<(W, Hashes)> {
        self.out.flush()?;
        Ok((self.out, self.hashes))
    }
}

/// Writes the end of a file, whose two streams have these hashes.
///
/// # Errors
///
/// Any from writing.
pub fn write_end(out: &mut impl Write, first: &Hashes, tables: &Hashes) -> io::Result<()> {
    let mut writer = Writer::tables(out);
    let (name, version) = END;
    let mut section = writer.section(name, version)?;
    for hash in first.0.iter().chain(&tables.0) {
        section.write_all(hash.as_bytes())?;
    }
    section.finish()?;
    writer.finish()?;
    Ok(())
}

/// Writes the body of a section, either as bytes or as a table. It holds one block at a time.
#[must_use = "a section is not complete until it is finished"]
pub struct SectionWriter<'a, W> {
    writer: &'a mut Writer<W>,
    hasher: blake3::Hasher,
    /// What has not been written yet, which is less than a block between calls.
    block: Vec<u8>,
    /// The number of rows of the table.
    rows: u32,
    /// The number of columns of the table that are still to be written.
    columns: u16,
}

impl<W: Write> SectionWriter<'_, W> {
    /// Writes a value.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub fn value<T: Value>(&mut self, value: T) -> io::Result<()> {
        value.put(&mut self.block);
        if self.block.len() >= BLOCK {
            self.write_block(BLOCK)?;
        }
        Ok(())
    }

    /// Begins a table, whose columns are to be written next.
    ///
    /// # Errors
    ///
    /// If there are more than [`MOST_ROWS`], or any from writing.
    pub fn table(&mut self, rows: u32, columns: u16) -> io::Result<()> {
        if rows > MOST_ROWS {
            let message = "a table of the run has more rows than a snapshot takes";
            return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        }
        self.rows = rows;
        self.columns = columns;
        self.value(rows)?;
        self.value(columns)
    }

    /// Writes the next column of the table, with the value of each row.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If the table has no more columns or another number of rows, or if `name` is empty, longer
    /// than 255 bytes or not ASCII.
    pub fn column<T: Value>(
        &mut self,
        name: &str,
        values: impl IntoIterator<Item = T>,
    ) -> io::Result<()> {
        assert!(self.columns > 0, "the table has no column `{name}`");
        self.columns -= 1;
        let mut start = Vec::new();
        put_name(&mut start, name);
        T::WIDTH.put(&mut start);
        self.write_all(&start)?;
        let mut rows = 0_u64;
        for value in values {
            self.value(value)?;
            rows += 1;
        }
        assert!(
            rows == u64::from(self.rows),
            "column `{name}` has {rows} rows and its table {}",
            self.rows
        );
        Ok(())
    }

    /// Ends the section.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If its table has columns that were not written.
    pub fn finish(mut self) -> io::Result<()> {
        assert!(self.columns == 0, "{} columns are missing", self.columns);
        if !self.block.is_empty() {
            self.write_block(self.block.len())?;
        }
        self.emit(&0_u32.to_le_bytes())?;
        let hash = self.hasher.finalize();
        self.writer.out.write_all(hash.as_bytes())?;
        self.writer.hashes.0.push(hash);
        Ok(())
    }

    /// Writes the first `length` bytes that are held, as a block.
    fn write_block(&mut self, length: usize) -> io::Result<()> {
        let mut block = std::mem::take(&mut self.block);
        let size = u32::try_from(length).expect("a block is at most 65,536 bytes");
        self.emit(&size.to_le_bytes())?;
        self.emit(&block[..length])?;
        block.drain(..length);
        self.block = block;
        Ok(())
    }

    /// Writes bytes that the section's hash covers.
    fn emit(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.hasher.update(bytes);
        self.writer.out.write_all(bytes)
    }
}

impl<W: Write> Write for SectionWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let taken = bytes.len().min(BLOCK - self.block.len());
        self.block.extend_from_slice(&bytes[..taken]);
        if self.block.len() == BLOCK {
            self.write_block(BLOCK)?;
        }
        Ok(taken)
    }

    /// Does nothing, since only the last block of a section may be short.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Adds a name to `bytes`, with its length.
fn put_name(bytes: &mut Vec<u8>, name: &str) {
    assert!(
        !name.is_empty() && name.is_ascii(),
        "the name `{name}` is empty or is not ASCII"
    );
    let length = u8::try_from(name.len()).expect("a name is at most 255 bytes");
    length.put(bytes);
    bytes.extend_from_slice(name.as_bytes());
}
