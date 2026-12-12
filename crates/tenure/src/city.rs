//! Reading a city directory for a command that only reads it, such as a query or an export.
//!
//! Such a command does not open the directory through `tenure_core::directory`, whose lock would
//! make it fail while a server holds the city, and whose opening writes the state directory. It
//! reads the layer files without the lock, and refuses the city while a save is unfinished: from
//! the moment the save's journal is committed until it is removed, the layer files are a mix of
//! old and new. The journal is checked before and after the files are read. A save that commits
//! and finishes entirely while the files are being read is not detected, so a city saved by a
//! server at that moment can still be read as a mix of old and new files; only the lock would
//! prevent that.

use std::path::Path;

use tenure_core::document::ParsedDocument;
use tenure_core::layers::{LAYERS, Layers, PhysicalLayers};

use crate::error::{Error, ErrorKind};

/// The journal of a committed save that has not been finished, relative to the city directory.
const JOURNAL: &str = ".tenure/journal";

/// Checks that no save of the city directory at `root` is unfinished.
fn check_journal(root: &Path) -> Result<(), Error> {
    if root.join(JOURNAL).exists() {
        Err(Error::new(
            ErrorKind::InvalidCity,
            format!(
                "{JOURNAL}: a save is in progress or was interrupted; open the city to finish it"
            ),
        ))
    } else {
        Ok(())
    }
}

/// The physical layers of the city directory at `root`, read without taking its lock. Every
/// layer is loaded, so a city whose upper layers are invalid is refused.
pub fn load(root: &Path) -> Result<PhysicalLayers, Error> {
    Ok(load_layers(root)?.physical)
}

/// Every layer of the city directory at `root`, read without taking its lock.
pub fn load_layers(root: &Path) -> Result<Layers, Error> {
    check_journal(root)?;
    let mut document = ParsedDocument::read_dir(root, &LAYERS).map_err(Error::invalid_city)?;
    check_journal(root)?;
    Layers::load(&mut document).map_err(Error::invalid_city)
}
