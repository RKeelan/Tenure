//! Authored terrain: terraces, spot heights and breaklines. [`crate::height_grid`] bakes them into
//! the height grid, as `docs/specs/terrain.md` specifies.
//!
//! Positions are whole decimetres and heights whole centimetres, within
//! [`HEIGHT_LIMIT`](crate::height_grid::HEIGHT_LIMIT) of zero.
//!
//! In the city document each kind is a layer of its own, `terraces`, `spot-heights` and
//! `breaklines`, and [`TerrainLayers`] holds their tables. [`TerrainLayers::bake`] bakes them,
//! naming the features in its errors by their identifiers.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::{Generations, check_points, columns};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table, table_features,
};
use crate::geom::{Point, Rect};
use crate::height_grid::{BakeError, HeightGrid, TerrainFeature};
use crate::table::Columns;

/// A level platform: the ground inside `ring` is flat at `height`, and the ring is a breakline at
/// that height. The ring is a simple polygon in either winding, closed implicitly from its last
/// vertex to its first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terrace {
    /// The platform's edge.
    pub ring: Vec<Point>,
    /// The platform's height, in centimetres.
    pub height: i32,
}

/// The height of the ground at one point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpotHeight {
    /// Where the height is given.
    pub at: Point,
    /// The height, in centimetres.
    pub height: i32,
}

/// A line along which the ground's slope may change abruptly, such as a ridge, the top or foot of
/// a bank, or a riverbank. The ground follows the line, varying linearly between its vertices, and
/// interpolation never reaches across it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breakline {
    /// The vertices in order, each with the height of the ground there in centimetres. A breakline
    /// whose last vertex is its first is closed.
    pub vertices: Vec<(Point, i32)>,
}

/// The authored terrain of a city.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terrain {
    /// The terraces.
    pub terraces: Vec<Terrace>,
    /// The spot heights.
    pub spot_heights: Vec<SpotHeight>,
    /// The breaklines.
    pub breaklines: Vec<Breakline>,
}

impl Terrain {
    /// Whether there is no terrain at all.
    pub fn is_empty(&self) -> bool {
        self.terraces.is_empty() && self.spot_heights.is_empty() && self.breaklines.is_empty()
    }
}

/// The terraces layer, and the kind of its rows.
pub struct TerraceLayer;

/// The spot heights layer, and the kind of its rows.
pub struct SpotHeightLayer;

/// The breaklines layer, and the kind of its rows.
pub struct BreaklineLayer;

/// A terrace as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerraceRecord {
    /// The platform's height, in centimetres.
    pub height: i32,
    /// The platform's edge.
    pub ring: Vec<Point>,
}

/// A spot height as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpotHeightRecord {
    /// The height, in centimetres.
    pub height: i32,
    /// Where the height is given.
    pub at: Point,
}

/// A breakline as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreaklineRecord {
    /// The vertices in order, each with its height.
    pub vertices: Vec<HeightedPoint>,
}

/// A point with the height of the ground there, written as the JSON array `[x, y, height]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeightedPoint {
    /// The point.
    pub at: Point,
    /// The height, in centimetres.
    pub height: i32,
}

impl Serialize for HeightedPoint {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        [self.at.x, self.at.y, self.height].serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for HeightedPoint {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let [x, y, height] = <[i32; 3]>::deserialize(deserializer)?;
        Ok(Self {
            at: Point::new(x, y),
            height,
        })
    }
}

impl Layer for TerraceLayer {
    const SPEC: LayerSpec = LayerSpec {
        name: "terraces",
        placement: Placement::Plane,
    };
    type Record = TerraceRecord;
}

impl Layer for SpotHeightLayer {
    const SPEC: LayerSpec = LayerSpec {
        name: "spot-heights",
        placement: Placement::Plane,
    };
    type Record = SpotHeightRecord;
}

impl Layer for BreaklineLayer {
    const SPEC: LayerSpec = LayerSpec {
        name: "breaklines",
        placement: Placement::Plane,
    };
    type Record = BreaklineRecord;
}

columns! {
    /// A terrace in the place.
    pub struct TerraceRow in TerraceColumns {
        /// The platform's height, in centimetres.
        pub height: i32,
        /// The platform's edge.
        pub ring: Vec<Point>,
    }
}

columns! {
    /// A breakline in the place.
    pub struct BreaklineRow in BreaklineColumns {
        /// The vertices in order, each with its height in centimetres.
        pub vertices: Vec<(Point, i32)>,
    }
}

/// The table of terraces.
pub type Terraces = FeatureTable<TerraceLayer, TerraceColumns>;

/// The table of spot heights, with the point and the height of each.
pub type SpotHeights = FeatureTable<SpotHeightLayer, (Vec<Point>, Vec<i32>)>;

/// The table of breaklines.
pub type Breaklines = FeatureTable<BreaklineLayer, BreaklineColumns>;

/// The tables of the authored terrain.
#[derive(Clone)]
pub struct TerrainLayers {
    /// The terraces.
    pub terraces: Terraces,
    /// The spot heights.
    pub spot_heights: SpotHeights,
    /// The breaklines.
    pub breaklines: Breaklines,
}

/// Why the terrain of the city document cannot be baked: the bake's error, with the features it
/// names given by their identifiers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerrainError {
    /// The bake's error, which names features by kind and index in [`TerrainLayers::terrain`].
    pub error: BakeError,
    /// The error as text, naming features by their identifiers.
    pub message: String,
}

impl fmt::Display for TerrainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TerrainError {}

impl TerrainLayers {
    /// Loads the terraces, spot heights and breaklines, taking them from `document`.
    ///
    /// # Errors
    ///
    /// A record that does not match its layer's schema, a point beyond the coordinate limit, or
    /// a generated feature from a generation its city block has not reached.
    pub(crate) fn load(
        document: &mut ParsedDocument,
        generations: &Generations,
    ) -> Result<Self, LoadError> {
        let terraces = build_table(
            generations.take::<TerraceLayer>(document)?,
            |_, record, _| {
                check_points(&record.ring)?;
                Ok(TerraceRow {
                    height: record.height,
                    ring: record.ring,
                })
            },
        )?;
        let spot_heights = build_table(
            generations.take::<SpotHeightLayer>(document)?,
            |_, record, _| {
                check_points(&[record.at])?;
                Ok((record.at, record.height))
            },
        )?;
        let breaklines = build_table(
            generations.take::<BreaklineLayer>(document)?,
            |_, record, _| {
                let vertices: Vec<(Point, i32)> = record
                    .vertices
                    .into_iter()
                    .map(|vertex| (vertex.at, vertex.height))
                    .collect();
                let points: Vec<Point> = vertices.iter().map(|&(at, _)| at).collect();
                check_points(&points)?;
                Ok(BreaklineRow { vertices })
            },
        )?;
        Ok(Self {
            terraces,
            spot_heights,
            breaklines,
        })
    }

    /// Adds every terrace, spot height and breakline to `writer`.
    ///
    /// # Errors
    ///
    /// As [`Generations::save`].
    pub(crate) fn save(
        &self,
        generations: &Generations,
        writer: &mut DocumentWriter,
    ) -> Result<(), SaveError> {
        generations.save(&self.terraces, writer, |_, _, row| {
            Ok(TerraceRecord {
                height: row.height,
                ring: row.ring,
            })
        })?;
        generations.save(&self.spot_heights, writer, |_, _, (at, height)| {
            Ok(SpotHeightRecord { height, at })
        })?;
        generations.save(&self.breaklines, writer, |_, _, row| {
            Ok(BreaklineRecord {
                vertices: row
                    .vertices
                    .into_iter()
                    .map(|(at, height)| HeightedPoint { at, height })
                    .collect(),
            })
        })
    }

    /// The terrain to bake, with each kind of feature in identifier order, so that index `i` of
    /// a kind is the `i`th feature of that kind's table.
    #[must_use]
    pub fn terrain(&self) -> Terrain {
        Terrain {
            terraces: table_features(&self.terraces, |_, row| Terrace {
                ring: row.ring,
                height: row.height,
            })
            .map(|feature| feature.record)
            .collect(),
            spot_heights: table_features(&self.spot_heights, |_, (at, height)| SpotHeight {
                at,
                height,
            })
            .map(|feature| feature.record)
            .collect(),
            breaklines: table_features(&self.breaklines, |_, row| Breakline {
                vertices: row.vertices,
            })
            .map(|feature| feature.record)
            .collect(),
        }
    }

    /// The identifier of a feature of [`TerrainLayers::terrain`].
    ///
    /// # Panics
    ///
    /// If there is no such feature.
    #[must_use]
    pub fn id(&self, feature: TerrainFeature) -> &Id {
        match feature {
            TerrainFeature::Terrace(i) => nth_id(&self.terraces, i),
            TerrainFeature::SpotHeight(i) => nth_id(&self.spot_heights, i),
            TerrainFeature::Breakline(i) => nth_id(&self.breaklines, i),
        }
    }

    /// The ground of a city on `plane`: its terrain as [`bake`](Self::bake) makes it, or level
    /// ground at a height of 0 if it has none.
    ///
    /// # Errors
    ///
    /// As [`bake`](Self::bake).
    pub fn ground(&self, plane: Rect) -> Result<HeightGrid, TerrainError> {
        if !self.terrain().is_empty() {
            return self.bake(plane);
        }
        HeightGrid::flat(plane, 0).map_err(|error| TerrainError {
            error: BakeError::Plane(error),
            message: error.to_string(),
        })
    }

    /// Bakes the terrain into a height grid for `plane`, as [`HeightGrid::bake`] does.
    ///
    /// # Errors
    ///
    /// The bake's error, with the features it names given by their identifiers.
    pub fn bake(&self, plane: Rect) -> Result<HeightGrid, TerrainError> {
        HeightGrid::bake(plane, &self.terrain()).map_err(|error| {
            let name = |feature: TerrainFeature| {
                let kind = match feature {
                    TerrainFeature::Terrace(_) => "the terrace",
                    TerrainFeature::SpotHeight(_) => "the spot height",
                    TerrainFeature::Breakline(_) => "the breakline",
                };
                format!("{kind} `{}`", self.id(feature))
            };
            TerrainError {
                error,
                message: error.display_with(&name).to_string(),
            }
        })
    }
}

/// The identifier of the `i`th feature of a table, in identifier order.
fn nth_id<L, C: Columns + Clone>(table: &FeatureTable<L, C>, i: usize) -> &Id {
    table
        .index()
        .iter()
        .nth(i)
        .map(|(id, _)| id)
        .expect("the feature is in the table")
}
