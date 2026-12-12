//! The file system operations the directory uses, behind a trait so that tests can count reads and
//! stop a save or a recovery at any step.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The size and modification time of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stat {
    pub size: u64,
    pub modified: SystemTime,
}

/// The file system operations of a city directory. Every path is absolute.
pub(crate) trait Fs: Send + Sync {
    /// The size and modification time of a file, or `None` if there is no file at `path`.
    fn stat(&self, path: &Path) -> io::Result<Option<Stat>>;
    /// The contents of a file.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    /// The names of the files in a directory, following symbolic links, that are UTF-8, or none
    /// if the directory does not exist.
    fn files(&self, dir: &Path) -> io::Result<Vec<String>>;
    /// Creates or replaces a file with `bytes` and flushes it to the disk.
    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    /// Renames a file, replacing any file at `to`.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Removes a file. A file that is not there is not an error.
    fn remove(&self, path: &Path) -> io::Result<()>;
    /// Creates a directory and its parents.
    fn create_dir_all(&self, path: &Path) -> io::Result<()>;
    /// Flushes a directory's entries to the disk, where the platform needs it.
    fn sync_dir(&self, path: &Path) -> io::Result<()>;
}

/// The real file system.
pub(crate) struct RealFs;

impl Fs for RealFs {
    fn stat(&self, path: &Path) -> io::Result<Option<Stat>> {
        match std::fs::metadata(path) {
            Ok(metadata) if metadata.is_file() => Ok(Some(Stat {
                size: metadata.len(),
                modified: metadata.modified()?,
            })),
            Ok(_) => Err(io::Error::other("this is not a file")),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn files(&self, dir: &Path) -> io::Result<Vec<String>> {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry?;
            // A name that is not UTF-8 cannot be a layer file's. A symbolic link to a file counts
            // as a file, as it does when the document is read.
            if let Ok(name) = entry.file_name().into_string()
                && entry.path().is_file()
            {
                names.push(name);
            }
        }
        Ok(names)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut file = std::fs::File::create(path)?;
        file.write_all(bytes)?;
        file.sync_all()
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        match std::fs::remove_file(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        std::fs::create_dir_all(path)
    }

    /// On Unix a file's name is durable only once its directory is flushed. Windows has no way
    /// to flush a directory through the standard library, and NTFS journals renames itself.
    fn sync_dir(&self, path: &Path) -> io::Result<()> {
        #[cfg(unix)]
        std::fs::File::open(path)?.sync_all()?;
        #[cfg(not(unix))]
        let _ = path;
        Ok(())
    }
}

/// The absolute path of `file`, a path relative to `root` with `/` between its parts. The empty
/// path is `root` itself.
pub(crate) fn join(root: &Path, file: &str) -> PathBuf {
    file.split('/')
        .filter(|part| !part.is_empty())
        .fold(root.to_path_buf(), |path, part| path.join(part))
}
