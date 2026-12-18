//! The cadastre: city blocks, the land enclosed by streets, and the parcels they are divided into.
//!
//! A city block is the scope of the generator: it stores its generation counter, and the features
//! generated inside it, of every layer inside city blocks, are stored in its own file. A parcel
//! lies in one city block and records its frontage, the stretches of street it faces.

use serde::{Deserialize, Serialize};

use super::position::Span;
use super::streets::{StreetSegment, Streets};
use super::{Generations, RulesetKey, check_points, columns, id_of, is_default, resolve};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerFeatures, LayerSpec, LoadError, ParsedDocument,
    Placement, SaveError, Status, build_table,
};
use crate::geom::Point;
use crate::table::Handle;

/// The city blocks layer, and the kind of its rows.
pub struct CityBlock;

/// The parcels layer, and the kind of its rows.
pub struct Parcel;

/// A city block as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CityBlockRecord {
    /// The number of the city block's latest generation, 0 until it is first generated.
    #[serde(default, skip_serializing_if = "is_default")]
    pub generation: u32,
    /// The city block's edge.
    pub ring: Vec<Point>,
}

/// A parcel as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParcelRecord {
    /// The city block it lies in.
    pub city_block: Id,
    /// The stretches of street segments it faces.
    #[serde(default, skip_serializing_if = "is_default")]
    pub frontage: Vec<Span<Id>>,
    /// The parcel's edge.
    pub ring: Vec<Point>,
    /// The works placed at points on the parcel.
    #[serde(default, skip_serializing_if = "is_default")]
    pub points: Vec<PointWork>,
}

/// A work placed at a point on a parcel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointWork {
    /// A kind of work of the point form.
    pub kind: RulesetKey,
    /// Its position on the parcel.
    pub at: Point,
}

impl Layer for CityBlock {
    const SPEC: LayerSpec = LayerSpec {
        name: "city-blocks",
        placement: Placement::Plane,
    };
    type Record = CityBlockRecord;
}

impl Layer for Parcel {
    const SPEC: LayerSpec = LayerSpec {
        name: "parcels",
        placement: Placement::CityBlocks,
    };
    type Record = ParcelRecord;
}

columns! {
    /// A city block in the place.
    pub struct CityBlockRow in CityBlockColumns {
        /// The number of its latest generation.
        pub generation: u32,
        /// Its edge.
        pub ring: Vec<Point>,
    }
}

columns! {
    /// A parcel in the place.
    pub struct ParcelRow in ParcelColumns {
        /// The city block it lies in.
        pub city_block: Handle<CityBlock>,
        /// The stretches of street segments it faces.
        pub frontage: Vec<Span<Handle<StreetSegment>>>,
        /// Its edge.
        pub ring: Vec<Point>,
        /// The works placed at points on the parcel.
        pub points: Vec<PointWork>,
    }
}

/// The table of city blocks.
pub type CityBlocks = FeatureTable<CityBlock, CityBlockColumns>;

/// The table of parcels.
pub type Parcels = FeatureTable<Parcel, ParcelColumns>;

/// The tables of the cadastre.
#[derive(Clone)]
pub struct Cadastre {
    /// The city blocks.
    pub city_blocks: CityBlocks,
    /// The parcels.
    pub parcels: Parcels,
}

impl Cadastre {
    /// Loads the city blocks, from their features already taken from `document`, and the
    /// parcels, taking them from `document`.
    ///
    /// # Errors
    ///
    /// A record that does not match its layer's schema, a point beyond the coordinate limit, a
    /// reference that does not resolve, a generated feature from a generation its city block has
    /// not reached, or a generated parcel that names a city block other than the one that
    /// generated it.
    pub(crate) fn load(
        document: &mut ParsedDocument,
        generations: &Generations,
        city_blocks: LayerFeatures<CityBlockRecord>,
        streets: &Streets,
    ) -> Result<Self, LoadError> {
        generations.check_features::<CityBlock>(&city_blocks)?;
        let city_blocks: CityBlocks = build_table(city_blocks, |_, record, _| {
            check_points(&record.ring)?;
            Ok(CityBlockRow {
                generation: record.generation,
                ring: record.ring,
            })
        })?;
        let parcels = generations.take::<Parcel>(document)?;
        for (at, feature) in &parcels {
            in_own_city_block(&feature.id, feature.status, &feature.record.city_block).map_err(
                |message| LoadError::Record {
                    at: at.clone(),
                    id: feature.id.clone(),
                    message,
                },
            )?;
        }
        let parcels = build_table(parcels, |_, record, _| {
            check_points(&record.ring)?;
            for point in &record.points {
                check_points(std::slice::from_ref(&point.at))?;
            }
            let frontage = record
                .frontage
                .into_iter()
                .map(|span| span.try_map(|id| resolve(&streets.segments, &id, "street segment")))
                .collect::<Result<_, _>>()?;
            Ok(ParcelRow {
                city_block: resolve(&city_blocks, &record.city_block, "city block")?,
                frontage,
                ring: record.ring,
                points: record.points,
            })
        })?;
        Ok(Self {
            city_blocks,
            parcels,
        })
    }

    /// Adds every city block and parcel to `writer`.
    ///
    /// # Errors
    ///
    /// As [`Generations::save`], and a generated parcel that names a city block other than its
    /// scope.
    pub(crate) fn save(
        &self,
        generations: &Generations,
        writer: &mut DocumentWriter,
        streets: &Streets,
    ) -> Result<(), SaveError> {
        generations.save(&self.city_blocks, writer, |_, _, row| {
            Ok(CityBlockRecord {
                generation: row.generation,
                ring: row.ring,
            })
        })?;
        generations.save(&self.parcels, writer, |id, frame, row| {
            let city_block = id_of(&self.city_blocks, row.city_block, "city block")?;
            in_own_city_block(id, frame.status, &city_block)?;
            Ok(ParcelRecord {
                city_block,
                frontage: row
                    .frontage
                    .into_iter()
                    .map(|span| {
                        span.try_map(|along| id_of(&streets.segments, along, "street segment"))
                    })
                    .collect::<Result<_, _>>()?,
                ring: row.ring,
                points: row.points,
            })
        })
    }
}

impl Cadastre {
    /// The identifier of the city block the parcel `parcel` lies in, or an error if the parcel or
    /// its city block is no longer in the place.
    pub(crate) fn city_block_of(&self, parcel: Handle<Parcel>) -> Result<Id, String> {
        let (_, row) = self
            .parcels
            .get(parcel)
            .ok_or_else(|| "it refers to a parcel that is not in the place".to_owned())?;
        id_of(&self.city_blocks, row.city_block, "city block")
    }
}

/// Checks that a generated feature lies in the city block that generated it, which is its
/// identifier's scope.
pub(crate) fn in_own_city_block(id: &Id, status: Status, city_block: &Id) -> Result<(), String> {
    match id.generated_parts() {
        Some(parts) if status == Status::Generated && parts.scope != city_block.as_str() => {
            Err(format!(
                "it was generated by the city block `{}` but lies in `{city_block}`",
                parts.scope
            ))
        }
        _ => Ok(()),
    }
}
