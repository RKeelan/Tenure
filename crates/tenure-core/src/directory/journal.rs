//! The multi-file transaction: writing new layer files beside the old, committing the set in a
//! journal, putting them in place, and finishing or undoing an interrupted transaction.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::error::DirectoryError;
use super::fs::{Fs, join};
use super::{JOURNAL_FILE, JOURNAL_TEMP_FILE, STATE_DIR, TEMP_SUFFIX, is_layer_file, layer_files};

/// The version of the journal's format.
const VERSION: u32 = 1;

/// A transaction's journal: the files it writes, with the size and hash of each, and the files it
/// removes.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Journal {
    version: u32,
    pub write: Vec<Written>,
    pub remove: Vec<String>,
}

/// A file a transaction writes.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Written {
    pub file: String,
    pub size: u64,
    pub hash: String,
}

/// What recovery found when the directory was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovered {
    /// No save had been interrupted.
    Nothing,
    /// A save had been interrupted after it was committed, and was finished: the directory holds
    /// the files it saved.
    Finished,
    /// A save had been interrupted before it was committed, and its temporary files were
    /// removed: the directory holds the files as they were before it.
    Undone,
}

/// The temporary file a transaction writes `file` to.
fn temp(file: &str) -> String {
    format!("{file}{TEMP_SUFFIX}")
}

/// The parent of a relative path, `""` for a file at the root.
fn parent(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// The directories holding `files` and every directory above them, deepest first, ending with the
/// root.
fn dirs<'a>(files: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut dirs = BTreeSet::new();
    for file in files {
        let mut dir = parent(file);
        while dirs.insert(dir) && !dir.is_empty() {
            dir = parent(dir);
        }
    }
    let mut dirs: Vec<&str> = dirs.into_iter().collect();
    dirs.sort_by_key(|dir| {
        std::cmp::Reverse(if dir.is_empty() {
            0
        } else {
            dir.split('/').count()
        })
    });
    dirs
}

fn sync_dirs<'a>(
    fs: &dyn Fs,
    root: &Path,
    files: impl IntoIterator<Item = &'a str>,
) -> Result<(), DirectoryError> {
    for dir in dirs(files) {
        fs.sync_dir(&join(root, dir))
            .map_err(DirectoryError::io(if dir.is_empty() { "." } else { dir }))?;
    }
    Ok(())
}

/// Writes `writes` and removes `removes` as one transaction: afterwards the directory holds
/// either every new file or, if this fails before the journal is committed, every old one. Every
/// path is a layer file, and no path is both written and removed.
pub(crate) fn commit(
    fs: &dyn Fs,
    root: &Path,
    writes: &BTreeMap<String, Vec<u8>>,
    removes: &BTreeSet<String>,
) -> Result<(), DirectoryError> {
    let journal = Journal {
        version: VERSION,
        write: writes
            .iter()
            .map(|(file, bytes)| Written {
                file: file.clone(),
                size: bytes.len() as u64,
                hash: blake3::hash(bytes).to_hex().to_string(),
            })
            .collect(),
        remove: removes.iter().cloned().collect(),
    };
    if let Err(error) = prepare(fs, root, writes, &journal) {
        // Undo what was written, as recovery would. If this fails too, recovery does it.
        for file in writes.keys() {
            let _ = fs.remove(&join(root, &temp(file)));
        }
        let _ = fs.remove(&join(root, JOURNAL_TEMP_FILE));
        return Err(error);
    }
    // The transaction is committed: from here on, recovery finishes it, so every failure is
    // reported as unfinished and nothing is undone.
    fs.sync_dir(&join(root, STATE_DIR))
        .map_err(DirectoryError::io(STATE_DIR))
        .and_then(|()| apply(fs, root, &journal))
        .map_err(|error| match error {
            DirectoryError::Io { file, message } => DirectoryError::Unfinished { file, message },
            error => error,
        })
}

/// Writes every new file and the journal, up to and including the commit, which is the rename of
/// the journal into place.
fn prepare(
    fs: &dyn Fs,
    root: &Path,
    writes: &BTreeMap<String, Vec<u8>>,
    journal: &Journal,
) -> Result<(), DirectoryError> {
    let parents: BTreeSet<&str> = writes.keys().map(|file| parent(file)).collect();
    for dir in parents {
        fs.create_dir_all(&join(root, dir))
            .map_err(DirectoryError::io(dir))?;
    }
    for (file, bytes) in writes {
        let temp = temp(file);
        fs.write(&join(root, &temp), bytes)
            .map_err(DirectoryError::io(&temp))?;
    }
    sync_dirs(fs, root, writes.keys().map(String::as_str))?;
    let mut bytes = serde_json::to_vec(journal).expect("a journal serialises");
    bytes.push(b'\n');
    fs.write(&join(root, JOURNAL_TEMP_FILE), &bytes)
        .map_err(DirectoryError::io(JOURNAL_TEMP_FILE))?;
    fs.rename(&join(root, JOURNAL_TEMP_FILE), &join(root, JOURNAL_FILE))
        .map_err(DirectoryError::io(JOURNAL_FILE))
}

/// Puts a committed transaction's files in place and removes its journal. Each step can be
/// repeated, so this finishes a transaction however far it got.
fn apply(fs: &dyn Fs, root: &Path, journal: &Journal) -> Result<(), DirectoryError> {
    for written in &journal.write {
        let temp = temp(&written.file);
        let temp_path = join(root, &temp);
        let file_path = join(root, &written.file);
        if fs
            .stat(&temp_path)
            .map_err(DirectoryError::io(&temp))?
            .is_some()
        {
            fs.rename(&temp_path, &file_path)
                .map_err(DirectoryError::io(&written.file))?;
        }
    }
    for file in &journal.remove {
        fs.remove(&join(root, file))
            .map_err(DirectoryError::io(file))?;
    }
    sync_dirs(
        fs,
        root,
        journal
            .write
            .iter()
            .map(|written| written.file.as_str())
            .chain(journal.remove.iter().map(String::as_str)),
    )?;
    fs.remove(&join(root, JOURNAL_FILE))
        .map_err(DirectoryError::io(JOURNAL_FILE))
}

/// Checks that every file the journal writes is either its temporary copy, with the size and hash
/// the journal records, or already in place with them.
fn verify(fs: &dyn Fs, root: &Path, journal: &Journal) -> Result<(), DirectoryError> {
    for written in &journal.write {
        let temp = temp(&written.file);
        let found = match fs
            .stat(&join(root, &temp))
            .map_err(DirectoryError::io(&temp))?
        {
            Some(_) => fs
                .read(&join(root, &temp))
                .map_err(DirectoryError::io(&temp))?,
            None => match fs
                .stat(&join(root, &written.file))
                .map_err(DirectoryError::io(&written.file))?
            {
                Some(_) => fs
                    .read(&join(root, &written.file))
                    .map_err(DirectoryError::io(&written.file))?,
                None => {
                    return Err(DirectoryError::Recovery {
                        file: written.file.clone(),
                        message: "neither the file nor its temporary copy is there".to_owned(),
                    });
                }
            },
        };
        if found.len() as u64 != written.size
            || blake3::hash(&found).to_hex().as_str() != written.hash
        {
            return Err(DirectoryError::Recovery {
                file: written.file.clone(),
                message: "neither the file nor its temporary copy is the one that was saved"
                    .to_owned(),
            });
        }
    }
    Ok(())
}

/// Reads the journal, or `None` if there is none.
pub(crate) fn read(fs: &dyn Fs, root: &Path) -> Result<Option<Journal>, DirectoryError> {
    let path = join(root, JOURNAL_FILE);
    if fs
        .stat(&path)
        .map_err(DirectoryError::io(JOURNAL_FILE))?
        .is_none()
    {
        return Ok(None);
    }
    let bytes = fs.read(&path).map_err(DirectoryError::io(JOURNAL_FILE))?;
    let journal: Journal = serde_json::from_slice(&bytes)
        .map_err(|error| DirectoryError::Journal(error.to_string()))?;
    if journal.version != VERSION {
        return Err(DirectoryError::Journal(format!(
            "version {} is not version {VERSION}",
            journal.version
        )));
    }
    let files = journal
        .write
        .iter()
        .map(|written| &written.file)
        .chain(&journal.remove);
    if let Some(file) = files.clone().find(|file| !is_layer_file(file)) {
        return Err(DirectoryError::Journal(format!(
            "{file} is not a layer file"
        )));
    }
    if files.collect::<BTreeSet<_>>().len() != journal.write.len() + journal.remove.len() {
        return Err(DirectoryError::Journal("a file is named twice".to_owned()));
    }
    Ok(Some(journal))
}

/// Finishes or undoes an interrupted transaction. A committed transaction, one whose journal is
/// in place, is finished, and the journal is given back; otherwise any temporary files are
/// removed. Each step can be repeated, so a recovery that is itself interrupted is finished by the
/// next.
pub(crate) fn recover(
    fs: &dyn Fs,
    root: &Path,
) -> Result<(Recovered, Option<Journal>), DirectoryError> {
    let journal = read(fs, root)?;
    if let Some(journal) = &journal {
        verify(fs, root, journal)?;
    }
    let keep: BTreeSet<String> = journal
        .iter()
        .flat_map(|journal| &journal.write)
        .map(|written| temp(&written.file))
        .collect();
    let mut temps = vec![JOURNAL_TEMP_FILE.to_owned()];
    for dir in layer_files::DIRS {
        let names = fs
            .files(&join(root, dir))
            .map_err(DirectoryError::io(dir))?;
        temps.extend(
            names
                .into_iter()
                .filter(|name| name.ends_with(TEMP_SUFFIX))
                .map(|name| format!("{dir}/{name}"))
                .filter(|file| !keep.contains(file)),
        );
    }
    let mut undone = false;
    for file in temps {
        let path = join(root, &file);
        if fs.stat(&path).map_err(DirectoryError::io(&file))?.is_some() {
            fs.remove(&path).map_err(DirectoryError::io(&file))?;
            undone = true;
        }
    }
    Ok(match journal {
        Some(journal) => {
            apply(fs, root, &journal)?;
            (Recovered::Finished, Some(journal))
        }
        None if undone => (Recovered::Undone, None),
        None => (Recovered::Nothing, None),
    })
}
