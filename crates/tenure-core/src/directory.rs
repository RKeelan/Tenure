//! Safe access to a city directory: the multi-file transaction, with its journal and the recovery
//! of an interrupted transaction on open; the lock file that keeps a second process from opening
//! the directory; and change detection, which compares the size and modification time of every
//! layer file with what was loaded and hashes the files that differ. `docs/specs/directory.md`
//! specifies them.
//!
//! A [`CityDirectory`] is the one way the program reads and writes a city's layer files:
//!
//! * [`CityDirectory::open`] locks the directory and finishes or undoes an interrupted save.
//! * [`CityDirectory::load`] reads every layer file, for
//!   [`ParsedDocument::from_files`](crate::document::ParsedDocument::from_files), and records what
//!   it read. Loading again is the reload offered when files have changed.
//! * [`CityDirectory::check`] reports the layer files that changed since they were loaded. It is
//!   called before every edit and at the start of every run, export and assessment.
//! * [`CityDirectory::save`] checks, then writes the files
//!   [`DocumentWriter::finish`](crate::document::DocumentWriter::finish) gives as one
//!   transaction, removing the layer files that are not among them.
//!
//! The lock is released when the [`CityDirectory`] is dropped.
//!
//! # Example
//!
//! ```
//! use std::collections::BTreeMap;
//! use tenure_core::directory::CityDirectory;
//!
//! # let root = std::env::temp_dir().join(format!("tenure-directory-doc-{}", std::process::id()));
//! # let _ = std::fs::remove_dir_all(&root);
//! std::fs::create_dir_all(&root).unwrap();
//! let mut city = CityDirectory::open(&root, None).unwrap();
//! assert!(city.load().unwrap().is_empty());
//!
//! let files = BTreeMap::from([("authored/wells.jsonl".to_owned(), b"{}\n".to_vec())]);
//! city.save(&files).unwrap();
//! assert!(city.check().unwrap().is_empty());
//!
//! // A second opening is refused while the first holds the lock.
//! assert!(CityDirectory::open(&root, None).is_err());
//! # drop(city);
//! # std::fs::remove_dir_all(&root).unwrap();
//! ```

mod error;
mod fs;
mod journal;
mod lock;
mod manifest;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub use error::{Changes, DirectoryError};
pub use journal::Recovered;
pub use lock::Holder;

use fs::{Fs, RealFs, join};
use manifest::Manifest;

/// The directory, at the root of a city directory, that holds the lock and the journal.
pub(crate) const STATE_DIR: &str = ".tenure";
/// The lock file.
pub(crate) const LOCK_FILE: &str = ".tenure/lock";
/// The file that says which process holds the lock.
pub(crate) const HOLDER_FILE: &str = ".tenure/holder";
/// The journal of a committed save that has not been finished.
pub(crate) const JOURNAL_FILE: &str = ".tenure/journal";
/// The journal while it is being written, before the save is committed.
pub(crate) const JOURNAL_TEMP_FILE: &str = ".tenure/journal.tmp";
/// What a save appends to a layer file's path to name the file it writes the new contents to.
pub(crate) const TEMP_SUFFIX: &str = ".tenure-new";
/// The file that keeps git from tracking the state directory.
const GITIGNORE_FILE: &str = ".tenure/.gitignore";

/// The layer files of a city directory, as the document places them.
mod layer_files {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::DirectoryError;
    use super::fs::{Fs, join};
    use crate::document::{AUTHORED_DIR, CITY_BLOCKS_DIR, EXTENSION, GENERATED_DIR};

    /// The directories that hold layer files.
    pub(crate) const DIRS: [&str; 3] = [AUTHORED_DIR, GENERATED_DIR, CITY_BLOCKS_DIR];

    /// Whether `name`, a file's name, is that of a layer file: it ends in `.jsonl` and has no
    /// `\` or `:`, which Windows would read as part of a path rather than of a name.
    pub(crate) fn is_name(name: &str) -> bool {
        name.ends_with(EXTENSION) && !name.contains(['\\', ':'])
    }

    /// Whether `file`, a path relative to the city directory, is that of a layer file: a name
    /// [`is_name`] accepts in one of the directories that hold layer files. The files the
    /// directory lists, saves and names in a journal all pass this test.
    pub(crate) fn is_layer_file(file: &str) -> bool {
        file.rsplit_once('/')
            .is_some_and(|(dir, name)| DIRS.contains(&dir) && is_name(name))
    }

    /// Every layer file in the directories that hold layer files.
    pub(crate) fn list(fs: &dyn Fs, root: &Path) -> Result<BTreeSet<String>, DirectoryError> {
        let mut files = BTreeSet::new();
        for dir in DIRS {
            let names = fs
                .files(&join(root, dir))
                .map_err(DirectoryError::io(dir))?;
            files.extend(
                names
                    .into_iter()
                    .filter(|name| is_name(name))
                    .map(|name| format!("{dir}/{name}")),
            );
        }
        Ok(files)
    }
}

use layer_files::is_layer_file;

/// An open city directory: the lock on it, and what was loaded from its layer files.
pub struct CityDirectory {
    root: PathBuf,
    fs: Box<dyn Fs>,
    manifest: Manifest,
    recovered: Recovered,
    _lock: lock::Lock,
}

impl CityDirectory {
    /// Opens the city directory at `root`: creates its state directory if needed, takes the lock,
    /// recording `server` as where this process serves the city, and finishes or undoes a save
    /// that was interrupted. Nothing is loaded yet.
    ///
    /// # Errors
    ///
    /// * [`DirectoryError::NotADirectory`] if `root` is not a directory.
    /// * [`DirectoryError::Held`] if another process, or another [`CityDirectory`] in this one,
    ///   has the directory open.
    /// * [`DirectoryError::Journal`] or [`DirectoryError::Recovery`] if an interrupted save can
    ///   be neither finished nor undone.
    /// * [`DirectoryError::Io`] if a file cannot be read or written.
    pub fn open(root: &Path, server: Option<String>) -> Result<Self, DirectoryError> {
        Self::open_with(root, server, Box::new(RealFs))
    }

    fn open_with(
        root: &Path,
        server: Option<String>,
        fs: Box<dyn Fs>,
    ) -> Result<Self, DirectoryError> {
        if !root.is_dir() {
            return Err(DirectoryError::NotADirectory);
        }
        std::fs::create_dir_all(join(root, STATE_DIR)).map_err(DirectoryError::io(STATE_DIR))?;
        let gitignore = join(root, GITIGNORE_FILE);
        if !gitignore.exists() {
            std::fs::write(&gitignore, "*\n").map_err(DirectoryError::io(GITIGNORE_FILE))?;
        }
        let lock = lock::Lock::acquire(root, server)?;
        let (recovered, _) = journal::recover(fs.as_ref(), root)?;
        Ok(Self {
            root: root.to_path_buf(),
            fs,
            manifest: Manifest::default(),
            recovered,
            _lock: lock,
        })
    }

    /// The city directory.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// What opening the directory found of an interrupted save.
    #[must_use]
    pub fn recovered(&self) -> Recovered {
        self.recovered
    }

    /// Reads every layer file, by path relative to the city directory, and records what was read
    /// as the state that [`CityDirectory::check`] compares with.
    ///
    /// # Errors
    ///
    /// [`DirectoryError::Io`] if a file cannot be read.
    pub fn load(&mut self) -> Result<BTreeMap<String, Vec<u8>>, DirectoryError> {
        self.finish_interrupted()?;
        let (manifest, contents) = Manifest::load(self.fs.as_ref(), &self.root)?;
        self.manifest = manifest;
        Ok(contents)
    }

    /// The layer files that differ from what was last loaded or saved. Called before every edit
    /// and at the start of every run, export and assessment, which are refused if anything has
    /// changed.
    ///
    /// # Errors
    ///
    /// [`DirectoryError::Io`] if a file cannot be read, and as [`CityDirectory::open`] if a save
    /// this directory committed but could not finish still cannot be finished.
    pub fn check(&mut self) -> Result<Changes, DirectoryError> {
        self.finish_interrupted()?;
        self.manifest.check(self.fs.as_ref(), &self.root)
    }

    /// Saves the document: `files` is the complete set of layer files by path relative to the
    /// city directory, as [`DocumentWriter::finish`](crate::document::DocumentWriter::finish)
    /// gives it. Files whose contents are as loaded are left alone, the others are written, and
    /// layer files not in the set are removed, all as one transaction.
    ///
    /// # Errors
    ///
    /// * [`DirectoryError::NotLayerFile`] if a path in `files` is not a layer file. Nothing is
    ///   written.
    /// * [`DirectoryError::Changed`] if a layer file changed on disk since it was loaded. Nothing
    ///   is written.
    /// * [`DirectoryError::Io`] if the save fails before it is committed. Nothing is changed.
    /// * [`DirectoryError::Unfinished`] if the save fails after it is committed. The next check,
    ///   save or opening finishes it.
    pub fn save(&mut self, files: &BTreeMap<String, Vec<u8>>) -> Result<(), DirectoryError> {
        if let Some(file) = files.keys().find(|file| !is_layer_file(file)) {
            return Err(DirectoryError::NotLayerFile(file.clone()));
        }
        let changes = self.check()?;
        if !changes.is_empty() {
            return Err(DirectoryError::Changed(changes));
        }
        let writes: BTreeMap<String, Vec<u8>> = files
            .iter()
            .filter(|(file, bytes)| self.manifest.hash(file) != Some(blake3::hash(bytes)))
            .map(|(file, bytes)| (file.clone(), bytes.clone()))
            .collect();
        let removes: BTreeSet<String> = self
            .manifest
            .files()
            .filter(|file| !files.contains_key(*file))
            .map(str::to_owned)
            .collect();
        if writes.is_empty() && removes.is_empty() {
            return Ok(());
        }
        journal::commit(self.fs.as_ref(), &self.root, &writes, &removes)?;
        for (file, bytes) in &writes {
            self.manifest
                .saved(self.fs.as_ref(), &self.root, file, blake3::hash(bytes));
        }
        for file in &removes {
            self.manifest.removed(file);
        }
        Ok(())
    }

    /// Finishes a save this directory committed but could not finish, and records its files as
    /// saved.
    fn finish_interrupted(&mut self) -> Result<(), DirectoryError> {
        let fs = self.fs.as_ref();
        if journal::read(fs, &self.root)?.is_none() {
            return Ok(());
        }
        if let (_, Some(journal)) = journal::recover(fs, &self.root)? {
            for written in &journal.write {
                let hash = blake3::Hash::from_hex(&written.hash)
                    .map_err(|error| DirectoryError::Journal(error.to_string()))?;
                self.manifest.saved(fs, &self.root, &written.file, hash);
            }
            for file in &journal.remove {
                self.manifest.removed(file);
            }
        }
        Ok(())
    }
}
