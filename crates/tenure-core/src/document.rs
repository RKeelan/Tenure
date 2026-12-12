//! The city document's frame: features with their kebab-case identifiers, status (canon,
//! placeholder or generated) and optional external reference; the JSON Lines layer files, sorted by
//! identifier, with authored and generated features in separate files; the scheme that derives a
//! generated feature's identifier; and loading the features into the tables of a
//! [`crate::place`]. `docs/specs/document.md` specifies the format.
//!
//! The frame knows nothing of any one layer's fields. A layer is a type that implements [`Layer`],
//! naming the layer, saying whether its features lie inside city blocks, and giving the record its
//! features carry beyond the envelope. A city block here is a block of the cadastre; the storage
//! blocks of [`crate::place`] are a different thing.
//!
//! # Loading
//!
//! [`ParsedDocument::read_dir`] reads every layer file of a city directory, checks each line's
//! envelope, the order of each file and the uniqueness of every identifier, and holds each
//! layer's features with their records untyped. [`ParsedDocument::take`] types one layer's records
//! and gives its features in identifier order, and [`build_table`] turns them into a
//! [`FeatureTable`], resolving references through the tables of the layers beneath and, for
//! references within the layer, through the [`LayerHandles`] the rows will have.
//!
//! # Saving
//!
//! [`table_features`] gives a table's features back, and a [`DocumentWriter`] puts each in the
//! file where it belongs and gives the contents of every file. Writing the files to disk safely
//! is [`crate::directory`]'s concern.
//!
//! # Example
//!
//! ```
//! use serde::{Deserialize, Serialize};
//! use tenure_core::document::{
//!     DocumentWriter, Layer, LayerSpec, ParsedDocument, Placement, build_table, table_features,
//! };
//!
//! struct Well;
//!
//! #[derive(Serialize, Deserialize)]
//! #[serde(deny_unknown_fields)]
//! struct WellRecord {
//!     depth: u32,
//! }
//!
//! impl Layer for Well {
//!     const SPEC: LayerSpec = LayerSpec { name: "wells", placement: Placement::Plane };
//!     type Record = WellRecord;
//! }
//!
//! let text = "{\"id\":\"old-well\",\"status\":\"canon\",\"depth\":12}\n\
//!             {\"id\":\"town-well\",\"status\":\"placeholder\",\"depth\":30}\n";
//! let files = [("authored/wells.jsonl".to_owned(), text.as_bytes().to_vec())];
//! let mut document = ParsedDocument::from_files(files, &[Well::SPEC]).unwrap();
//!
//! // Load: the wells' depths become a column of the place.
//! let features = document.take::<Well>().unwrap();
//! let wells = build_table::<Well, _, Vec<u32>>(features, |_, record, _| Ok(record.depth)).unwrap();
//! let town_well = wells.handle("town-well").unwrap();
//! assert_eq!(wells.get(town_well).unwrap().1, 30);
//!
//! // Save: the same bytes come back.
//! let mut writer = DocumentWriter::new();
//! writer.add_all::<Well>(table_features(&wells, |_, depth| WellRecord { depth })).unwrap();
//! let files = writer.finish().unwrap();
//! assert_eq!(files["authored/wells.jsonl"], text.as_bytes());
//! ```

mod error;
mod feature;
mod files;
mod id;
mod line;

#[cfg(test)]
mod tests;

pub use error::{LineError, LoadError, Location, SaveError};
pub use feature::{
    Feature, FeatureTable, Frame, FrameColumns, Layer, LayerFeatures, LayerHandles, LayerSpec,
    Placement, Status, build_table, table_features,
};
pub use files::{
    AUTHORED_DIR, CITY_BLOCKS_DIR, DocumentWriter, EXTENSION, GENERATED_DIR, ParsedDocument,
    authored_file, city_block_file, generated_file,
};
pub use id::{GeneratedParts, Id, IdError, MAX_ID_LEN};
pub use line::ENVELOPE_KEYS;
