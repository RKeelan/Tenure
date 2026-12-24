//! The layers of the city document. Each layer is a collection of features of one kind with a
//! fixed schema, and a feature refers only to its own layer and the layers beneath it.
//!
//! The physical layers, from the bottom, are districts, terrain, water, fortifications, streets,
//! the cadastre of city blocks and parcels, and structures. `docs/specs/layers.md` specifies their
//! records. Above them are the upper layers: the region, dwellings, actors, holdings,
//! establishments, the gazetteer and the town's finishes, which `docs/specs/upper-layers.md`
//! specifies.
//!
//! Each module of a layer defines its layers: a marker type that implements [`Layer`] and names
//! the layer's rows, the record as it is written in a layer file, the columns of its table in the
//! place, and the functions that load the table from a [`ParsedDocument`] and save it to a
//! [`DocumentWriter`]. [`PhysicalLayers`] holds every physical layer's table and loads and saves
//! them together, and [`Layers`] does the same for every layer of the document.

// The physical layers, and the positions along their linear features.
pub mod cadastre;
pub mod districts;
pub mod fortifications;
pub mod position;
pub mod streets;
pub mod structures;
pub mod terrain;
pub mod water;

// The upper layers, from the bottom: the region, dwellings, actors, holdings, establishments,
// the gazetteer and the town's finishes.
pub mod actors;
pub mod dwellings;
pub mod establishments;
pub mod finishes;
pub mod gazetteer;
pub mod holdings;
pub mod region;

use std::collections::BTreeMap;

use crate::document::{
    DocumentWriter, Feature, FeatureTable, Frame, Id, Layer, LayerFeatures, LayerHandles,
    LayerSpec, LoadError, ParsedDocument, Placement, SaveError, Status,
};
use crate::geom::{COORD_LIMIT, Point};
use crate::table::{Columns, Handle, Remap, StaleReference};

/// A reference to something the ruleset declares, such as a kind of street segment, a street
/// rank or a building type. It is kebab-case, as an identifier is, but names a declaration of the
/// ruleset rather than a feature, so it need not be unique in the document. The document stores
/// it unresolved; resolving it against a ruleset is the ruleset's concern.
pub type RulesetKey = Id;

/// Positions of the first repeated kind in a feature's list of works.
pub(crate) fn repeated_work(works: &[RulesetKey]) -> Option<(usize, usize)> {
    let mut seen = std::collections::BTreeMap::new();
    works
        .iter()
        .enumerate()
        .find_map(|(index, kind)| seen.insert(kind, index).map(|first| (first, index)))
}

/// Checks the list of works without resolving its keys.
fn check_works(works: &[RulesetKey]) -> Result<(), String> {
    if let Some((first, _)) = repeated_work(works) {
        return Err(format!("it gives `{}` twice in `works`", works[first]));
    }
    Ok(())
}

/// Defines a row struct and the columns of a layer's table, one `Vec` for each field of the row.
macro_rules! columns {
    (
        $(#[$row_meta:meta])*
        pub struct $row:ident in $columns:ident {
            $($(#[$field_meta:meta])* pub $field:ident: $ty:ty,)+
        }
    ) => {
        $(#[$row_meta])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $row {
            $($(#[$field_meta])* pub $field: $ty,)+
        }

        #[doc = concat!("The columns of a table of [`", stringify!($row), "`]s, one for each field.")]
        #[derive(Clone, Debug, Default)]
        pub struct $columns {
            $(#[doc = concat!("Each row's `", stringify!($field), "`.")] pub $field: Vec<$ty>,)+
        }

        impl $crate::table::Columns for $columns {
            type Row = $row;

            fn put(&mut self, slot: usize, row: $row) {
                $($crate::layers::put(&mut self.$field, slot, row.$field);)+
            }

            fn row(&self, slot: usize) -> $row {
                $row { $($field: self.$field[slot].clone(),)+ }
            }

            fn gather(&mut self, order: &[usize]) {
                $(self.$field = $crate::layers::gather(&self.$field, order);)+
            }
        }
    };
}

pub(crate) use columns;

/// Writes `value` at `slot` of a column, overwriting or appending.
pub(crate) fn put<V>(column: &mut Vec<V>, slot: usize, value: V) {
    if slot == column.len() {
        column.push(value);
    } else {
        column[slot] = value;
    }
}

/// The values of a column at the slots in `order`.
pub(crate) fn gather<V: Clone>(column: &[V], order: &[usize]) -> Vec<V> {
    order.iter().map(|&slot| column[slot].clone()).collect()
}

/// Whether a value is its type's default, for omitting default fields from a record.
pub(crate) fn is_default<V: Default + PartialEq>(value: &V) -> bool {
    *value == V::default()
}

/// Checks that every point is within the coordinate limit of the geometry module.
pub(crate) fn check_points(points: &[Point]) -> Result<(), String> {
    match points.iter().find(|p| !p.is_within_limit()) {
        Some(p) => Err(format!(
            "the point [{}, {}] is beyond the coordinate limit of {COORD_LIMIT} dm",
            p.x, p.y
        )),
        None => Ok(()),
    }
}

/// The handle of the feature `id` of a layer beneath, or an error naming it as a `what`.
pub(crate) fn resolve<L, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
    id: &Id,
    what: &str,
) -> Result<Handle<L>, String> {
    table
        .handle(id)
        .ok_or_else(|| format!("there is no {what} `{id}`"))
}

/// The handle of the feature `id` of the layer being loaded, or an error naming it as a `what`.
pub(crate) fn resolve_within<L>(
    handles: &LayerHandles<'_, L>,
    id: &Id,
    what: &str,
) -> Result<Handle<L>, String> {
    handles
        .handle(id.as_str())
        .ok_or_else(|| format!("there is no {what} `{id}`"))
}

/// Checks that a feature does not name itself in its field `field`.
pub(crate) fn not_itself(feature: &Id, reference: &Id, field: &str) -> Result<(), String> {
    if feature == reference {
        Err(format!("it names itself in `{field}`"))
    } else {
        Ok(())
    }
}

/// The identifier of the feature a reference in the place resolves to, or an error, for saving,
/// if the reference is to a `what` no longer in the place.
pub(crate) fn id_of<L, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
    handle: Handle<L>,
    what: &str,
) -> Result<Id, String> {
    table
        .id(handle)
        .cloned()
        .ok_or_else(|| format!("it refers to a {what} that is not in the place"))
}

/// The latest generation of each city block, which bounds the generated features whose scope it
/// is.
pub(crate) struct Generations(BTreeMap<Id, u32>);

impl Generations {
    /// The generations of the city blocks of `features`.
    pub(crate) fn of_features(features: &LayerFeatures<cadastre::CityBlockRecord>) -> Self {
        Self(
            features
                .iter()
                .map(|(_, feature)| (feature.id.clone(), feature.record.generation))
                .collect(),
        )
    }

    /// The generations of the city blocks of a table.
    pub(crate) fn of_table(city_blocks: &cadastre::CityBlocks) -> Self {
        let mut generations = BTreeMap::new();
        for (block, ids) in city_blocks.blocks() {
            let (_, columns) = block.columns();
            for local in (0..block.slot_count()).filter(|&local| block.is_live(local)) {
                generations.insert(ids[local].clone(), columns.generation[local]);
            }
        }
        Self(generations)
    }

    /// Whether `id` is a city block.
    pub(crate) fn contains(&self, id: &str) -> bool {
        self.0.contains_key(id)
    }

    /// Checks a feature of a layer placed as `placement`. A generated feature whose scope is a
    /// city block must come from a generation the city block has reached, so that a later
    /// generation cannot make its identifier again, and a generated feature of a layer inside
    /// city blocks must have a city block as its scope.
    pub(crate) fn check(
        &self,
        id: &Id,
        status: Status,
        placement: Placement,
    ) -> Result<(), String> {
        if status != Status::Generated {
            return Ok(());
        }
        // A generated identifier without the generated form is the writer's error to report.
        let Some(parts) = id.generated_parts() else {
            return Ok(());
        };
        match self.0.get(parts.scope) {
            Some(&latest) if parts.generation > latest => Err(format!(
                "it is from generation {} of the city block `{}`, whose latest generation is \
                 {latest}",
                parts.generation, parts.scope
            )),
            None if placement == Placement::CityBlocks => {
                Err(format!("there is no city block `{}`", parts.scope))
            }
            _ => Ok(()),
        }
    }

    /// Checks every feature of layer `L`, as [`Generations::check`] does.
    pub(crate) fn check_features<L: Layer>(
        &self,
        features: &LayerFeatures<L::Record>,
    ) -> Result<(), LoadError> {
        for (at, feature) in features {
            self.check(&feature.id, feature.status, L::SPEC.placement)
                .map_err(|message| LoadError::Record {
                    at: at.clone(),
                    id: feature.id.clone(),
                    message,
                })?;
        }
        Ok(())
    }

    /// Takes the features of layer `L` from `document` and checks them.
    pub(crate) fn take<L: Layer>(
        &self,
        document: &mut ParsedDocument,
    ) -> Result<LayerFeatures<L::Record>, LoadError> {
        let features = document.take::<L>()?;
        self.check_features::<L>(&features)?;
        Ok(features)
    }

    /// Adds every feature of a table of layer `L` to `writer`, each with the record `record`
    /// makes from its row, after checking it as [`Generations::check`] does.
    pub(crate) fn save<L: Layer, C: Columns + Clone>(
        &self,
        table: &FeatureTable<L, C>,
        writer: &mut DocumentWriter,
        mut record: impl FnMut(&Id, &Frame, C::Row) -> Result<L::Record, String>,
    ) -> Result<(), SaveError> {
        for (id, handle) in table.index().iter() {
            let (frame, row) = table.get(handle).expect("the index holds only live rows");
            let fail = |message| SaveError::Record {
                id: id.clone(),
                message,
            };
            self.check(id, frame.status, L::SPEC.placement)
                .map_err(fail)?;
            let record = record(id, &frame, row).map_err(fail)?;
            writer.add::<L>(&Feature {
                id: id.clone(),
                status: frame.status,
                external: frame.external,
                record,
            })?;
        }
        Ok(())
    }
}

/// Checks that every generated feature of `features` lies in the city block that generated it,
/// where `city_block` gives the city block a record lies in, or `None` if a reference on the way
/// does not resolve, which building the table reports.
pub(crate) fn check_own_city_blocks<R>(
    features: &LayerFeatures<R>,
    mut city_block: impl FnMut(&R) -> Option<Id>,
) -> Result<(), LoadError> {
    for (at, feature) in features {
        if feature.status != Status::Generated {
            continue;
        }
        if let Some(lies_in) = city_block(&feature.record) {
            cadastre::in_own_city_block(&feature.id, feature.status, &lies_in).map_err(
                |message| LoadError::Record {
                    at: at.clone(),
                    id: feature.id.clone(),
                    message,
                },
            )?;
        }
    }
    Ok(())
}

/// The shape of a feature that may be a point, a line or an area.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A point, such as a well.
    Point(Point),
    /// A line of a width, such as a channel or a wall, given by its centreline.
    Line {
        /// The centreline's vertices, in order.
        line: Vec<Point>,
        /// The width, in decimetres.
        width: u32,
    },
    /// An area, such as a pond or a tower, given by its edge as a ring.
    Area(Vec<Point>),
}

/// The fields of a record that give its [`Shape`]: exactly one of `at`, `line` with `width`, and
/// `ring`. A record holds them as fields of its own, in this order, each omitted when absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ShapeFields {
    pub at: Option<Point>,
    pub line: Option<Vec<Point>>,
    pub width: Option<u32>,
    pub ring: Option<Vec<Point>>,
}

impl ShapeFields {
    /// Whether no field of a shape is given.
    pub(crate) fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The shape the fields give.
    pub(crate) fn shape(self) -> Result<Shape, String> {
        let shape = match self {
            Self {
                at: Some(at),
                line: None,
                width: None,
                ring: None,
            } => Shape::Point(at),
            Self {
                at: None,
                line: Some(line),
                width: Some(width),
                ring: None,
            } => Shape::Line { line, width },
            Self {
                at: None,
                line: None,
                width: None,
                ring: Some(ring),
            } => Shape::Area(ring),
            _ => {
                return Err(
                    "the shape must be given by exactly one of `at`, `line` with `width`, and \
                     `ring`"
                        .to_owned(),
                );
            }
        };
        check_points(shape.points())?;
        Ok(shape)
    }

    /// The fields that give `shape`.
    pub(crate) fn of(shape: Shape) -> Self {
        match shape {
            Shape::Point(at) => Self {
                at: Some(at),
                ..Self::default()
            },
            Shape::Line { line, width } => Self {
                line: Some(line),
                width: Some(width),
                ..Self::default()
            },
            Shape::Area(ring) => Self {
                ring: Some(ring),
                ..Self::default()
            },
        }
    }
}

impl Shape {
    /// The shape's vertices.
    #[must_use]
    pub fn points(&self) -> &[Point] {
        match self {
            Shape::Point(at) => std::slice::from_ref(at),
            Shape::Line { line, .. } => line,
            Shape::Area(ring) => ring,
        }
    }
}

/// The physical layers, from the bottom, as the frame needs to know them.
pub const PHYSICAL_LAYERS: [LayerSpec; 11] = [
    districts::District::SPEC,
    terrain::TerraceLayer::SPEC,
    terrain::SpotHeightLayer::SPEC,
    terrain::BreaklineLayer::SPEC,
    water::Water::SPEC,
    fortifications::Fortification::SPEC,
    streets::StreetNode::SPEC,
    streets::StreetSegment::SPEC,
    cadastre::CityBlock::SPEC,
    cadastre::Parcel::SPEC,
    structures::Structure::SPEC,
];

/// The tables of the physical layers of a city.
#[derive(Clone)]
pub struct PhysicalLayers {
    /// The districts.
    pub districts: districts::Districts,
    /// The authored terrain.
    pub terrain: terrain::TerrainLayers,
    /// The water.
    pub water: water::Waters,
    /// The fortifications.
    pub fortifications: fortifications::Fortifications,
    /// The street graph.
    pub streets: streets::Streets,
    /// The city blocks and parcels.
    pub cadastre: cadastre::Cadastre,
    /// The structures.
    pub structures: structures::Structures,
}

impl PhysicalLayers {
    /// Loads the physical layers of a document, from the bottom, taking their features from it.
    /// The document must have been read with every layer of [`PHYSICAL_LAYERS`].
    ///
    /// # Errors
    ///
    /// The first error found, layer by layer from the bottom: a record that does not match its
    /// layer's schema, a reference that does not resolve or that a feature makes to itself, a
    /// point beyond the coordinate limit, a shape given wrongly, a kind given twice in `works`,
    /// a city block's generated file for a city block the document does not have, a generated
    /// feature from a generation its city block has not reached, or a generated parcel or
    /// structure that lies in a city block other than the one that generated it. Each names the
    /// feature or file.
    pub fn load(document: &mut ParsedDocument) -> Result<Self, LoadError> {
        let city_blocks = document.take::<cadastre::CityBlock>()?;
        let generations = Generations::of_features(&city_blocks);
        if let Some(id) = document
            .city_blocks()
            .iter()
            .find(|id| !generations.contains(id.as_str()))
        {
            return Err(LoadError::UnexpectedFile {
                file: crate::document::city_block_file(id.as_str()),
                message: format!("there is no city block `{id}`"),
            });
        }
        let districts = districts::load(document, &generations)?;
        let terrain = terrain::TerrainLayers::load(document, &generations)?;
        let water = water::load(document, &generations)?;
        let fortifications = fortifications::load(document, &generations)?;
        let streets = streets::Streets::load(document, &generations, &fortifications)?;
        let cadastre = cadastre::Cadastre::load(document, &generations, city_blocks, &streets)?;
        let structures = structures::load(document, &generations, &streets, &cadastre)?;
        Ok(Self {
            districts,
            terrain,
            water,
            fortifications,
            streets,
            cadastre,
            structures,
        })
    }

    /// Adds every feature of the physical layers to `writer`, after checking what loading
    /// checks of generated features, so that what is saved loads again.
    ///
    /// # Errors
    ///
    /// As [`DocumentWriter::add`], and [`SaveError::Record`] naming a feature that refers to a
    /// feature no longer in the place, a generated feature whose scope is a city block that has
    /// not reached its generation, a generated feature of a layer inside city blocks whose scope
    /// is not a city block, or a generated parcel or structure that lies in a city block other
    /// than its scope.
    pub fn save(&self, writer: &mut DocumentWriter) -> Result<(), SaveError> {
        let generations = Generations::of_table(&self.cadastre.city_blocks);
        districts::save(&self.districts, &generations, writer)?;
        self.terrain.save(&generations, writer)?;
        water::save(&self.water, &generations, writer)?;
        fortifications::save(&self.fortifications, &generations, writer)?;
        self.streets
            .save(&generations, writer, &self.fortifications)?;
        self.cadastre.save(&generations, writer, &self.streets)?;
        structures::save(
            &self.structures,
            &generations,
            writer,
            &self.streets,
            &self.cadastre,
        )
    }

    /// Puts every table in identifier order, as a load does after edits have freed and reused
    /// slots, and rewrites every reference through the reorders.
    ///
    /// # Errors
    ///
    /// If a row refers to a row that is no longer in the place, as
    /// [`KeyedBlockTable::rewrite`](crate::place::KeyedBlockTable::rewrite) reports it. The
    /// references of the tables rewritten before it are then rewritten and the rest are not, so
    /// the place should be discarded.
    pub fn reorder(&mut self) -> Result<(), StaleReference> {
        self.reorder_tables().map(|_| ())
    }

    /// Reorders the tables as [`PhysicalLayers::reorder`] does, and returns the reorders, through
    /// which the layers above rewrite their references.
    pub(crate) fn reorder_tables(&mut self) -> Result<PhysicalRemaps, StaleReference> {
        let remaps = PhysicalRemaps {
            districts: self.districts.reorder_by_id(),
            terraces: self.terrain.terraces.reorder_by_id(),
            spot_heights: self.terrain.spot_heights.reorder_by_id(),
            breaklines: self.terrain.breaklines.reorder_by_id(),
            water: self.water.reorder_by_id(),
            fortifications: self.fortifications.reorder_by_id(),
            street_nodes: self.streets.nodes.reorder_by_id(),
            street_segments: self.streets.segments.reorder_by_id(),
            city_blocks: self.cadastre.city_blocks.reorder_by_id(),
            parcels: self.cadastre.parcels.reorder_by_id(),
            structures: self.structures.reorder_by_id(),
        };
        let PhysicalRemaps {
            districts,
            water,
            fortifications,
            street_nodes: nodes,
            street_segments: segments,
            city_blocks,
            parcels,
            ..
        } = &remaps;

        self.districts
            .rewrite_optional(districts, |columns| &mut columns.1.within)?;
        self.water.rewrite_nested(
            water,
            |columns| &mut columns.1.fed_by,
            |fed_by, rewrite| {
                fed_by.iter_mut().for_each(&mut *rewrite);
            },
        )?;
        self.fortifications.rewrite_nested(
            fortifications,
            |columns| &mut columns.1.shape,
            |shape, rewrite| {
                if let fortifications::FortificationShape::On(on) = shape {
                    rewrite(&mut on.along);
                }
            },
        )?;
        self.streets
            .nodes
            .rewrite_optional(fortifications, |columns| &mut (columns.1).1)?;
        self.streets
            .segments
            .rewrite(nodes, |columns| &mut columns.1.from)?;
        self.streets
            .segments
            .rewrite(nodes, |columns| &mut columns.1.to)?;
        let parcel_table = &mut self.cadastre.parcels;
        parcel_table.rewrite(city_blocks, |columns| &mut columns.1.city_block)?;
        parcel_table.rewrite_nested(
            segments,
            |columns| &mut columns.1.frontage,
            |frontage, rewrite| {
                frontage
                    .iter_mut()
                    .for_each(|span| rewrite(&mut span.along))
            },
        )?;
        self.structures
            .rewrite(parcels, |columns| &mut columns.1.parcel)?;
        self.structures.rewrite_nested(
            segments,
            |columns| &mut columns.1.entrances,
            |entrances, rewrite| {
                entrances
                    .iter_mut()
                    .for_each(|entrance| rewrite(&mut entrance.along));
            },
        )?;
        Ok(remaps)
    }
}

/// The reorders of the physical layers' tables, through which references to them are rewritten.
pub(crate) struct PhysicalRemaps {
    pub districts: Remap<districts::District>,
    pub terraces: Remap<terrain::TerraceLayer>,
    pub spot_heights: Remap<terrain::SpotHeightLayer>,
    pub breaklines: Remap<terrain::BreaklineLayer>,
    pub water: Remap<water::Water>,
    pub fortifications: Remap<fortifications::Fortification>,
    pub street_nodes: Remap<streets::StreetNode>,
    pub street_segments: Remap<streets::StreetSegment>,
    pub city_blocks: Remap<cadastre::CityBlock>,
    pub parcels: Remap<cadastre::Parcel>,
    pub structures: Remap<structures::Structure>,
}

/// Every layer of the document, from the bottom, as the frame needs to know them: the physical
/// layers of [`PHYSICAL_LAYERS`], then the upper layers.
pub const LAYERS: [LayerSpec; 25] = [
    districts::District::SPEC,
    terrain::TerraceLayer::SPEC,
    terrain::SpotHeightLayer::SPEC,
    terrain::BreaklineLayer::SPEC,
    water::Water::SPEC,
    fortifications::Fortification::SPEC,
    streets::StreetNode::SPEC,
    streets::StreetSegment::SPEC,
    cadastre::CityBlock::SPEC,
    cadastre::Parcel::SPEC,
    structures::Structure::SPEC,
    region::RuralUnit::SPEC,
    region::Gateway::SPEC,
    region::RouteLeg::SPEC,
    region::Route::SPEC,
    region::Channel::SPEC,
    region::Tract::SPEC,
    dwellings::Dwelling::SPEC,
    actors::Actor::SPEC,
    actors::Household::SPEC,
    actors::Person::SPEC,
    holdings::Holding::SPEC,
    establishments::Establishment::SPEC,
    gazetteer::Name::SPEC,
    finishes::Finish::SPEC,
];

/// The tables of every layer of a city.
#[derive(Clone)]
pub struct Layers {
    /// The physical layers.
    pub physical: PhysicalLayers,
    /// The region.
    pub region: region::Region,
    /// The dwellings.
    pub dwellings: dwellings::Dwellings,
    /// The actors and authored households.
    pub actors: actors::Actors,
    /// The holdings.
    pub holdings: holdings::Holdings,
    /// The establishments.
    pub establishments: establishments::Establishments,
    /// The gazetteer.
    pub gazetteer: gazetteer::Gazetteer,
    /// The town's finishes.
    pub finishes: finishes::Finishes,
}

impl Layers {
    /// Loads every layer of a document, from the bottom, taking their features from it. The
    /// document must have been read with every layer of [`LAYERS`].
    ///
    /// # Errors
    ///
    /// The first error found, layer by layer from the bottom: those of [`PhysicalLayers::load`],
    /// and for the upper layers a record that does not match its layer's schema, a reference that
    /// does not resolve or that a feature makes to itself, a rural unit that gives a kind of land
    /// twice, a route leg with a kind given twice in `works`, a route with no legs, a tract with
    /// no members or a repeated reference in a field, an actor that gives a place twice or is
    /// authorised without an overlord, a household with the fields of both an institutional and
    /// an ordinary household or a size of 0, a person who gives a dimension of status twice, a
    /// head of a household with a relation, a member of an institutional household who is not a
    /// dependant, a household with two heads, a holding or an establishment that
    /// gives its object, place, holder or operator wrongly, an entry of the gazetteer with an
    /// empty name or naming no feature, a feature named twice, a finish given twice or
    /// with too great a factor, a generated feature from a generation its city block has not
    /// reached, or a generated dwelling or establishment in a city block other than its scope. Each
    /// names the feature.
    pub fn load(document: &mut ParsedDocument) -> Result<Self, LoadError> {
        let physical = PhysicalLayers::load(document)?;
        let generations = Generations::of_table(&physical.cadastre.city_blocks);
        let region = region::Region::load(document, &generations, &physical)?;
        let dwellings = dwellings::load(
            document,
            &generations,
            &physical.structures,
            &physical.cadastre,
        )?;
        let places = actors::Places {
            districts: &physical.districts,
            city_blocks: &physical.cadastre.city_blocks,
            region: &region,
        };
        let actors = actors::Actors::load(document, &generations, places)?;
        let objects = holdings::Objects {
            parcels: &physical.cadastre.parcels,
            dwellings: &dwellings,
            region: &region,
            actors: &actors,
        };
        let holdings = holdings::load(document, &generations, objects)?;
        let sites = establishments::Sites {
            structures: &physical.structures,
            cadastre: &physical.cadastre,
            actors: &actors,
        };
        let establishments = establishments::load(document, &generations, sites)?;
        let beneath = gazetteer::Beneath {
            physical: &physical,
            region: &region,
            dwellings: &dwellings,
            actors: &actors,
            holdings: &holdings,
            establishments: &establishments,
        };
        let gazetteer = gazetteer::load(document, &generations, beneath)?;
        let finishes = finishes::load(document, &generations)?;
        Ok(Self {
            physical,
            region,
            dwellings,
            actors,
            holdings,
            establishments,
            gazetteer,
            finishes,
        })
    }

    /// Adds every feature of every layer to `writer`, after checking what loading checks of
    /// generated features, of the gazetteer and of the finishes, so that what is saved loads
    /// again.
    ///
    /// # Errors
    ///
    /// As [`PhysicalLayers::save`], and [`SaveError::Record`] naming a feature of an upper layer
    /// that refers to a feature no longer in the place, an actor, household or person that
    /// loading would refuse, a holding held of itself, an entry of the gazetteer that names a
    /// feature another entry names, a finish given twice or with too great a factor, a
    /// generated feature whose scope is a city block that has not reached its generation, of a
    /// layer inside city blocks whose scope is not a city block, or a generated dwelling or
    /// establishment in a city block other than its scope.
    pub fn save(&self, writer: &mut DocumentWriter) -> Result<(), SaveError> {
        self.physical.save(writer)?;
        let generations = Generations::of_table(&self.physical.cadastre.city_blocks);
        self.region.save(&generations, writer, &self.physical)?;
        dwellings::save(
            &self.dwellings,
            &generations,
            writer,
            &self.physical.structures,
            &self.physical.cadastre,
        )?;
        self.actors.save(&generations, writer, self.places())?;
        holdings::save(&self.holdings, &generations, writer, self.objects())?;
        establishments::save(&self.establishments, &generations, writer, self.sites())?;
        gazetteer::save(&self.gazetteer, &generations, writer, self.beneath())?;
        finishes::save(&self.finishes, &generations, writer)
    }

    /// Puts every table in identifier order, as a load does after edits have freed and reused
    /// slots, and rewrites every reference through the reorders.
    ///
    /// # Errors
    ///
    /// As [`PhysicalLayers::reorder`]. The place should then be discarded.
    pub fn reorder(&mut self) -> Result<(), StaleReference> {
        let physical = self.physical.reorder_tables()?;
        let region = self.region.reorder(&physical)?;
        let dwellings = dwellings::reorder(&mut self.dwellings, &physical.structures)?;
        let actors = self.actors.reorder(&physical, &region)?;
        let holdings =
            holdings::reorder(&mut self.holdings, &physical, &dwellings, &region, &actors)?;
        let establishments = establishments::reorder(&mut self.establishments, &physical, &actors)?;
        self.finishes.reorder_by_id();
        gazetteer::reorder(
            &mut self.gazetteer,
            &gazetteer::Remaps {
                physical: &physical,
                region: &region,
                dwellings: &dwellings,
                actors: &actors,
                holdings: &holdings,
                establishments: &establishments,
            },
        )
    }

    /// The layers in which the places of an actor's jurisdiction lie.
    fn places(&self) -> actors::Places<'_> {
        actors::Places {
            districts: &self.physical.districts,
            city_blocks: &self.physical.cadastre.city_blocks,
            region: &self.region,
        }
    }

    /// The layers a holding's object and holder are in.
    fn objects(&self) -> holdings::Objects<'_> {
        holdings::Objects {
            parcels: &self.physical.cadastre.parcels,
            dwellings: &self.dwellings,
            region: &self.region,
            actors: &self.actors,
        }
    }

    /// The layers an establishment's premises and operator are in.
    fn sites(&self) -> establishments::Sites<'_> {
        establishments::Sites {
            structures: &self.physical.structures,
            cadastre: &self.physical.cadastre,
            actors: &self.actors,
        }
    }

    /// The layers beneath the gazetteer.
    #[must_use]
    pub fn beneath(&self) -> gazetteer::Beneath<'_> {
        gazetteer::Beneath {
            physical: &self.physical,
            region: &self.region,
            dwellings: &self.dwellings,
            actors: &self.actors,
            holdings: &self.holdings,
            establishments: &self.establishments,
        }
    }

    /// The name the gazetteer gives each named feature, by the feature's identifier.
    #[must_use]
    pub fn names(&self) -> gazetteer::NameIndex {
        gazetteer::NameIndex::new(&self.gazetteer, self.beneath())
    }
}

#[cfg(test)]
mod tests;
