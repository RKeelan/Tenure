//! Change detection: what was loaded from each layer file, and the comparison of the directory
//! with it.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::error::{Changes, DirectoryError};
use super::fs::{Fs, Stat, join};
use super::layer_files;

/// How close to the time it was observed a file's modification time may be and still leave it in
/// doubt. A write in the same tick of the file system's clock as an earlier one leaves the
/// modification time unchanged, and the coarsest clock Tenure expects, FAT's, ticks every two
/// seconds.
pub(crate) const RACY: Duration = Duration::from_secs(2);

/// What is known of one layer file: its size and modification time, the time just before they
/// were read, and the hash of its contents. The size and time are `None` if they could not be
/// read after a save, which leaves the record in doubt.
#[derive(Clone, Debug)]
struct Record {
    stat: Option<Stat>,
    observed: SystemTime,
    hash: blake3::Hash,
}

impl Record {
    /// Whether the file is known to be as recorded if its size and modification time are `stat`:
    /// they are as recorded, and the file could not have been written again since it was
    /// observed without its modification time changing.
    fn settled(&self, stat: Stat) -> bool {
        self.stat == Some(stat)
            && stat
                .modified
                .checked_add(RACY)
                .is_some_and(|settled| settled <= self.observed)
    }
}

/// What was loaded from each layer file of a city directory.
#[derive(Debug, Default)]
pub(crate) struct Manifest {
    files: BTreeMap<String, Record>,
}

impl Manifest {
    /// Reads every layer file of the directory, recording what is read.
    pub(crate) fn load(
        fs: &dyn Fs,
        root: &Path,
    ) -> Result<(Self, BTreeMap<String, Vec<u8>>), DirectoryError> {
        let mut manifest = Self::default();
        let mut contents = BTreeMap::new();
        for file in layer_files::list(fs, root)? {
            let observed = SystemTime::now();
            let path = join(root, &file);
            let Some(stat) = fs.stat(&path).map_err(DirectoryError::io(&file))? else {
                continue;
            };
            let bytes = fs.read(&path).map_err(DirectoryError::io(&file))?;
            let hash = blake3::hash(&bytes);
            manifest.files.insert(
                file.clone(),
                Record {
                    stat: Some(stat),
                    observed,
                    hash,
                },
            );
            contents.insert(file, bytes);
        }
        Ok((manifest, contents))
    }

    /// The hash of a file's contents as last loaded or saved.
    pub(crate) fn hash(&self, file: &str) -> Option<blake3::Hash> {
        self.files.get(file).map(|record| record.hash)
    }

    /// The files loaded or saved.
    pub(crate) fn files(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// Records that `file` now holds contents with `hash`, as the directory saved them. If its
    /// size and modification time cannot be read, the record is in doubt, and the next check
    /// reads the file.
    pub(crate) fn saved(&mut self, fs: &dyn Fs, root: &Path, file: &str, hash: blake3::Hash) {
        let observed = SystemTime::now();
        let stat = fs.stat(&join(root, file)).ok().flatten();
        self.files.insert(
            file.to_owned(),
            Record {
                stat,
                observed,
                hash,
            },
        );
    }

    /// Records that `file` was removed.
    pub(crate) fn removed(&mut self, file: &str) {
        self.files.remove(file);
    }

    /// Compares the directory with what was loaded. A file whose size and modification time are
    /// as recorded, and were not in doubt when recorded, is unchanged without being read. A file
    /// whose size differs has changed. Any other file is read and hashed, and if its hash is as
    /// recorded it is unchanged and its new modification time is recorded, so that it is not
    /// read again.
    pub(crate) fn check(&mut self, fs: &dyn Fs, root: &Path) -> Result<Changes, DirectoryError> {
        let present = layer_files::list(fs, root)?;
        let mut changes = Changes::default();
        for (file, record) in &mut self.files {
            if !present.contains(file) {
                changes.removed.push(file.clone());
                continue;
            }
            let observed = SystemTime::now();
            let path = join(root, file);
            let Some(stat) = fs.stat(&path).map_err(DirectoryError::io(file))? else {
                changes.removed.push(file.clone());
                continue;
            };
            if record
                .stat
                .is_some_and(|recorded| recorded.size != stat.size)
            {
                changes.modified.push(file.clone());
                continue;
            }
            if record.settled(stat) {
                continue;
            }
            let bytes = fs.read(&path).map_err(DirectoryError::io(file))?;
            if blake3::hash(&bytes) == record.hash {
                *record = Record {
                    stat: Some(stat),
                    observed,
                    hash: record.hash,
                };
            } else {
                changes.modified.push(file.clone());
            }
        }
        changes.added = present
            .into_iter()
            .filter(|file| !self.files.contains_key(file))
            .collect();
        Ok(changes)
    }
}
