//! Dwellings, where a structure holds more than one. A dwelling is a share of a structure, such as
//! a floor, a room or a bed in a lodging house, with its floor area. A structure the document
//! gives no dwellings is divided into dwellings when a run is populated, to suit the households
//! placed in it. Dwellings lie inside city blocks, as the structures they are in do.

use serde::{Deserialize, Serialize};

use super::cadastre::{Cadastre, in_own_city_block};
use super::structures::{Structure, Structures};
use super::{Generations, RulesetKey, check_own_city_blocks, columns, id_of, resolve};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, Status, build_table,
};
use crate::table::{Handle, Remap, StaleReference};

/// The dwellings layer, and the kind of its rows.
pub struct Dwelling;

/// A dwelling as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DwellingRecord {
    /// The structure it is in.
    pub structure: Id,
    /// What share of the structure it is, such as a whole house, a floor, a room or a bed, as the
    /// ruleset declares it.
    pub share: RulesetKey,
    /// Its floor area, in square metres.
    pub floor_area: u32,
}

impl Layer for Dwelling {
    const SPEC: LayerSpec = LayerSpec {
        name: "dwellings",
        placement: Placement::CityBlocks,
    };
    type Record = DwellingRecord;
}

columns! {
    /// A dwelling in the place.
    pub struct DwellingRow in DwellingColumns {
        /// The structure it is in.
        pub structure: Handle<Structure>,
        /// What share of the structure it is.
        pub share: RulesetKey,
        /// Its floor area, in square metres.
        pub floor_area: u32,
    }
}

/// The table of dwellings.
pub type Dwellings = FeatureTable<Dwelling, DwellingColumns>;

/// Loads the dwellings, taking them from `document`.
///
/// # Errors
///
/// A record that does not match the schema, a structure that does not resolve, or a generated
/// dwelling from a generation its city block has not reached, or in a structure that lies in a
/// city block other than its scope.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
    structures: &Structures,
    cadastre: &Cadastre,
) -> Result<Dwellings, LoadError> {
    let features = generations.take::<Dwelling>(document)?;
    check_own_city_blocks(&features, |record| {
        let structure = structures.handle(record.structure.as_str())?;
        let (_, structure) = structures.get(structure)?;
        cadastre.city_block_of(structure.parcel).ok()
    })?;
    build_table(features, |_, record, _| {
        Ok(DwellingRow {
            structure: resolve(structures, &record.structure, "structure")?,
            share: record.share,
            floor_area: record.floor_area,
        })
    })
}

/// Adds every dwelling to `writer`.
///
/// # Errors
///
/// As [`Generations::save`], a dwelling in a structure no longer in the place, and a generated
/// dwelling in a structure that lies in a city block other than its scope.
pub(crate) fn save(
    dwellings: &Dwellings,
    generations: &Generations,
    writer: &mut DocumentWriter,
    structures: &Structures,
    cadastre: &Cadastre,
) -> Result<(), SaveError> {
    generations.save(dwellings, writer, |id, frame, row| {
        let structure = id_of(structures, row.structure, "structure")?;
        if frame.status == Status::Generated {
            let (_, in_structure) = structures
                .get(row.structure)
                .expect("the structure's identifier was found");
            in_own_city_block(
                id,
                frame.status,
                &cadastre.city_block_of(in_structure.parcel)?,
            )?;
        }
        Ok(DwellingRecord {
            structure,
            share: row.share,
            floor_area: row.floor_area,
        })
    })
}

/// Puts the dwellings in identifier order and rewrites their structures through `structures`.
///
/// # Errors
///
/// As [`PhysicalLayers::reorder`](super::PhysicalLayers::reorder).
pub(crate) fn reorder(
    dwellings: &mut Dwellings,
    structures: &Remap<Structure>,
) -> Result<Remap<Dwelling>, StaleReference> {
    let remap = dwellings.reorder_by_id();
    dwellings.rewrite(structures, |columns| &mut columns.1.structure)?;
    Ok(remap)
}
