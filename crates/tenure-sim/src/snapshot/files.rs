//! The ruleset and the place in a snapshot, each as a set of files.

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::io::{self, Read, Write};

use tenure_core::document::{DocumentWriter, ParsedDocument, SaveError};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::ruleset::Ruleset;

use super::{Problem, Reader, SnapshotError, Writer};

/// The contents of files by path.
pub type FileSet = BTreeMap<String, Vec<u8>>;

/// The name and the version of the ruleset's section.
const RULESET: (&str, u32) = ("ruleset", 1);

/// The name and the version of the place's section.
const PLACE: (&str, u32) = ("place", 1);

/// The most bytes that the files of a ruleset take, as [`size`] counts them.
pub const RULESET_LIMIT: u64 = 4 << 20;

/// The layer files of a place, all of which are held at once.
///
/// # Errors
///
/// As [`Layers::save`] and [`DocumentWriter::finish`]. A place that was loaded, and any that edits
/// made from it, has none of these.
pub fn place_files(place: &Layers) -> Result<FileSet, SaveError> {
    let mut writer = DocumentWriter::new();
    place.save(&mut writer)?;
    writer.finish()
}

/// The hash of a set of files.
#[must_use]
pub fn hash(files: &FileSet) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new();
    let Ok(()) = put(files, |bytes| {
        hasher.update(bytes);
        Ok::<_, Infallible>(())
    });
    hasher.finalize()
}

/// The number of bytes that a set of files takes in a snapshot, without the lengths of the blocks.
#[must_use]
pub fn size(files: &FileSet) -> u64 {
    let mut size = 0;
    let Ok(()) = put(files, |bytes| {
        size += bytes.len() as u64;
        Ok::<_, Infallible>(())
    });
    size
}

/// Gives the bytes of a set of files to `put`, a part at a time.
fn put<E>(files: &FileSet, mut put: impl FnMut(&[u8]) -> Result<(), E>) -> Result<(), E> {
    let count = u32::try_from(files.len()).expect("there are fewer than 2^32 files");
    put(&count.to_le_bytes())?;
    for (path, contents) in files {
        let length = u16::try_from(path.len()).expect("a path is shorter than 65,536 bytes");
        put(&length.to_le_bytes())?;
        put(path.as_bytes())?;
        put(&(contents.len() as u64).to_le_bytes())?;
        put(contents)?;
    }
    Ok(())
}

impl<W: Write> Writer<W> {
    /// Writes the ruleset, given as [`Ruleset::files`].
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub fn ruleset(&mut self, files: &FileSet) -> io::Result<()> {
        self.files(RULESET, files)
    }

    /// Writes the place, given as [`place_files`].
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub fn place(&mut self, files: &FileSet) -> io::Result<()> {
        self.files(PLACE, files)
    }

    fn files(&mut self, (name, version): (&str, u32), files: &FileSet) -> io::Result<()> {
        let mut section = self.section(name, version)?;
        put(files, |bytes| section.write_all(bytes))?;
        section.finish()
    }
}

impl<R: Read> Reader<R> {
    /// Reads the ruleset, and checks it as [`Ruleset::from_files`] does.
    ///
    /// # Errors
    ///
    /// If the next section is not a ruleset, takes more than [`RULESET_LIMIT`] or does not load.
    pub fn ruleset(&mut self) -> Result<Ruleset, SnapshotError> {
        let files = self.files(RULESET, RULESET_LIMIT)?;
        Ruleset::from_files(files).map_err(|error| self.does_not_load(RULESET, &error))
    }

    /// Reads the place, and checks it as [`Layers::load`] does.
    ///
    /// # Errors
    ///
    /// If the next section is not a place, or does not load.
    pub fn place(&mut self) -> Result<Layers, SnapshotError> {
        let files = self.files(PLACE, u64::MAX)?;
        ParsedDocument::from_files(files, &LAYERS)
            .and_then(|mut document| Layers::load(&mut document))
            .map_err(|error| self.does_not_load(PLACE, &error))
    }

    /// Reads a set of files, of at most `limit` bytes, and checks it against its hash.
    fn files(
        &mut self,
        (name, version): (&'static str, u32),
        limit: u64,
    ) -> Result<FileSet, SnapshotError> {
        let mut section = self.section(name, version)?;
        section.limit(limit);
        let mut files = FileSet::new();
        for _ in 0..section.value::<u32>()? {
            let length = section.value::<u16>()?;
            let path = section.bytes(length.into())?;
            let path = String::from_utf8(path);
            let path = path.map_err(|_| section.invalid("a path is not UTF-8"))?;
            if files
                .last_key_value()
                .is_some_and(|(last, _)| *last >= path)
            {
                return Err(section.invalid(format!("the file {path:?} is out of order")));
            }
            let length = section.value()?;
            let contents = section.bytes(length)?;
            files.insert(path, contents);
        }
        section.finish()?;
        Ok(files)
    }

    fn does_not_load(
        &self,
        (name, _): (&'static str, u32),
        error: &impl ToString,
    ) -> SnapshotError {
        self.error(Some(name), Problem::Invalid(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tenure_core::ruleset::number::Text;

    use super::*;
    use crate::fixtures::town_run;
    use crate::snapshot::tests::file_of;

    /// Reads a file whose one section is a set of files.
    fn read(file: &[u8], limit: u64) -> Result<FileSet, SnapshotError> {
        let mut reader = Reader::open(file, u64::MAX)?;
        let files = reader.files(PLACE, limit)?;
        reader.end()?;
        Ok(files)
    }

    /// Reads the section `place` that has the bytes `body`.
    fn problem(body: &[u8]) -> String {
        let file = file_of(|writer| {
            let mut section = writer.section("place", 1).unwrap();
            section.write_all(body).unwrap();
            section.finish().unwrap();
        });
        read(&file, u64::MAX).unwrap_err().problem.to_string()
    }

    #[test]
    fn a_ruleset_and_a_place_come_back_with_every_edit() {
        let mut run = town_run();
        let before = (run.document_hash, run.ruleset_hash);
        assert_eq!(before.0, hash(&place_files(&run.place).unwrap()));
        let command = json!({ "command": "edit-streets", "edits": [{
            "edit": "add-street-node", "id": "new-node", "status": "canon",
            "record": { "at": [700, 1100] },
        }] });
        run.queue(serde_json::from_value(command).unwrap()).unwrap();
        let mut outcomes = Vec::new();
        run.apply_queued(&mut outcomes);
        assert!(outcomes[0].refusal.is_none());
        let place = place_files(&run.place).unwrap();
        assert_ne!(hash(&place), before.0);
        // What the run started from is not what it has become.
        assert_eq!((run.document_hash, run.ruleset_hash), before);

        let ruleset = run.ruleset.files();
        assert_eq!(hash(&ruleset), before.1);
        let file = file_of(|writer| {
            writer.ruleset(&ruleset).unwrap();
            writer.place(&place).unwrap();
        });
        let mut reader = Reader::open(&file[..], u64::MAX).unwrap();
        assert!(reader.ruleset().unwrap() == *run.ruleset);
        let loaded = reader.place().unwrap();
        reader.end().unwrap();
        assert!(place_files(&loaded).unwrap() == place);
    }

    #[test]
    fn a_set_of_files_has_the_bytes_that_are_specified() {
        let files = [("a", "xy"), ("b/c", "")];
        let files = files.map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()));
        let files = FileSet::from(files);
        let body = b"\x02\0\0\0\x01\0a\x02\0\0\0\0\0\0\0xy\x03\0b/c\0\0\0\0\0\0\0\0";
        assert_eq!(hash(&files), blake3::hash(body));
        assert_eq!(size(&files), body.len() as u64);
        let file = file_of(|writer| writer.place(&files).unwrap());
        assert!(file.windows(body.len()).any(|bytes| bytes == body));
        // The files may take as much as the limit and no more.
        assert_eq!(read(&file, size(&files)).unwrap(), files);
        let error = read(&file, size(&files) - 1).unwrap_err();
        assert!(matches!(error.problem, Problem::TooLong));
    }

    #[test]
    fn a_set_of_files_that_is_not_as_written_is_refused() {
        let twice = b"\x02\0\0\0\x01\0a\0\0\0\0\0\0\0\0\x01\0a\0\0\0\0\0\0\0\0";
        assert_eq!(problem(twice), "the file \"a\" is out of order");
        let back = b"\x02\0\0\0\x01\0b\0\0\0\0\0\0\0\0\x01\0a\0\0\0\0\0\0\0\0";
        assert_eq!(problem(back), "the file \"a\" is out of order");
        assert_eq!(problem(b"\x01\0\0\0\x01\0\xff"), "a path is not UTF-8");
        let endless = b"\xff\xff\xff\xff\x01\0a\xff\xff\xff\xff\xff\xff\xff\xffxy";
        assert_eq!(problem(endless), "the data ends too soon");
        assert_eq!(problem(b"\0\0\0\0x"), "there is data after the end");
    }

    #[test]
    fn a_ruleset_or_a_place_that_does_not_load_is_refused() {
        let files = FileSet::from([("notes.txt".to_owned(), Vec::new())]);
        let file = file_of(|writer| writer.ruleset(&files).unwrap());
        let mut reader = Reader::open(&file[..], u64::MAX).unwrap();
        let error = reader.ruleset().unwrap_err();
        assert_eq!(error.section, Some("ruleset"));
        assert!(matches!(error.problem, Problem::Invalid(_)));
        let file = file_of(|writer| writer.place(&files).unwrap());
        let mut reader = Reader::open(&file[..], u64::MAX).unwrap();
        let error = reader.place().err().unwrap();
        assert_eq!(error.section, Some("place"));
        assert!(matches!(error.problem, Problem::Invalid(_)));
    }

    #[test]
    fn a_ruleset_may_be_as_large_as_the_limit_and_no_larger() {
        let mut ruleset = Ruleset::clone(&town_run().ruleset);
        ruleset.manifest.name = Text::new("a").unwrap();
        let room = usize::try_from(RULESET_LIMIT - size(&ruleset.files())).unwrap();
        for (length, fits) in [(room + 1, true), (room + 2, false)] {
            ruleset.manifest.name = Text::new(&"a".repeat(length)).unwrap();
            let files = ruleset.files();
            assert_eq!(size(&files) <= RULESET_LIMIT, fits);
            let file = file_of(|writer| writer.ruleset(&files).unwrap());
            let mut reader = Reader::open(&file[..], u64::MAX).unwrap();
            match reader.ruleset() {
                Ok(read) => assert!(fits && read == ruleset),
                Err(error) => assert!(!fits && matches!(error.problem, Problem::TooLong)),
            }
        }
    }
}
