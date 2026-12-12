//! The lock that keeps a second process from opening a city directory, and the record of which
//! process holds it.

use std::fmt;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::error::DirectoryError;
use super::fs::join;
use super::{HOLDER_FILE, LOCK_FILE};

/// What the process that holds a city directory records about itself, so that another process
/// can say which it is and where to reach it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holder {
    /// The holder's process identifier.
    pub pid: u32,
    /// When it took the lock, in whole seconds since the Unix epoch.
    pub since: u64,
    /// The address of its server, if it serves the city.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
}

impl fmt::Display for Holder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "process {}", self.pid)?;
        if let Some(server) = &self.server {
            write!(f, ", served at {server}")?;
        }
        Ok(())
    }
}

/// A held lock on a city directory. Dropping it removes the holder file and releases the lock.
pub(crate) struct Lock {
    /// The lock file, locked for as long as it is open.
    _file: File,
    holder: PathBuf,
}

impl Lock {
    /// Locks the city directory at `root`, whose state directory exists, and records this
    /// process as the holder.
    pub(crate) fn acquire(root: &Path, server: Option<String>) -> Result<Self, DirectoryError> {
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(join(root, LOCK_FILE))
            .map_err(DirectoryError::io(LOCK_FILE))?;
        let holder = join(root, HOLDER_FILE);
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let recorded = std::fs::read(&holder)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice(&bytes).ok());
                return Err(DirectoryError::Held(recorded));
            }
            Err(TryLockError::Error(error)) => return Err(DirectoryError::io(LOCK_FILE)(error)),
        }
        let record = Holder {
            pid: std::process::id(),
            since: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            server,
        };
        let mut bytes = serde_json::to_vec(&record).expect("a holder serialises");
        bytes.push(b'\n');
        std::fs::write(&holder, bytes).map_err(DirectoryError::io(HOLDER_FILE))?;
        Ok(Self {
            _file: file,
            holder,
        })
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // The lock is still held here, so no other process has written the holder file.
        let _ = std::fs::remove_file(&self.holder);
    }
}
