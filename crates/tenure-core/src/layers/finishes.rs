//! The town's mix of finishes, by which two towns drawn with the same tileset look different. Each
//! feature gives the factor by which the town multiplies the weights of one finish in the plans of
//! its tileset (`docs/specs/tileset.md`). The document knows a finish only by its name, since
//! nothing that reads the document loads a tileset.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Generations, columns};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};

/// The greatest factor a town can give a finish, in per cent.
pub const MOST_FACTOR: u32 = 1000;

/// The layer of finishes, and the kind of its rows.
pub struct Finish;

/// A finish's factor as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishRecord {
    /// The finish's name in the library of the tileset.
    pub finish: Id,
    /// The factor, in per cent, at most [`MOST_FACTOR`]. A finish with a factor of 0 is left out
    /// of the town.
    pub factor: u32,
}

impl Layer for Finish {
    const SPEC: LayerSpec = LayerSpec {
        name: "finishes",
        placement: Placement::Plane,
    };
    type Record = FinishRecord;
}

columns! {
    /// A finish's factor in the place.
    pub struct FinishRow in FinishColumns {
        /// The finish's name.
        pub finish: Id,
        /// The factor, in per cent.
        pub factor: u32,
    }
}

/// The table of the town's finishes.
pub type Finishes = FeatureTable<Finish, FinishColumns>;

/// The feature that gives each finish given so far, to find a finish given twice.
#[derive(Default)]
struct Given(BTreeMap<Id, Id>);

impl Given {
    /// Checks the record of the feature `id`, and notes the finish it gives.
    fn check(&mut self, id: &Id, record: &FinishRecord) -> Result<(), String> {
        let FinishRecord { finish, factor } = record;
        if *factor > MOST_FACTOR {
            return Err(format!(
                "its factor is {factor}, and the most is {MOST_FACTOR}"
            ));
        }
        match self.0.insert(finish.clone(), id.clone()) {
            Some(earlier) => Err(format!(
                "the finish `{finish}` is already given by `{earlier}`"
            )),
            None => Ok(()),
        }
    }
}

/// Loads the finishes, taking them from `document`.
///
/// # Errors
///
/// A record that does not match the schema, a factor above [`MOST_FACTOR`], a finish given twice,
/// or a generated feature from a generation its city block has not reached.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
) -> Result<Finishes, LoadError> {
    let mut given = Given::default();
    build_table(generations.take::<Finish>(document)?, |id, record, _| {
        given.check(id, &record)?;
        let FinishRecord { finish, factor } = record;
        Ok(FinishRow { finish, factor })
    })
}

/// Adds every finish to `writer`.
///
/// # Errors
///
/// As [`Generations::save`], a factor above [`MOST_FACTOR`], and a finish given twice.
pub(crate) fn save(
    finishes: &Finishes,
    generations: &Generations,
    writer: &mut DocumentWriter,
) -> Result<(), SaveError> {
    let mut given = Given::default();
    generations.save(finishes, writer, |id, _, row| {
        let FinishRow { finish, factor } = row;
        let record = FinishRecord { finish, factor };
        given.check(id, &record)?;
        Ok(record)
    })
}
