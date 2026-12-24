//! The reference-town builder, which lays out a town deterministically from a short description
//! and writes it as a city directory. It is behind the `test-support` feature so that other
//! crates' tests can build reference towns.
//!
//! A [`Town`] describes a grid of streets, the city blocks between them, how each block is
//! divided into lots, streets that follow any line with [`Strip`]s of lots beside them, blocks
//! between streets of any shape cut into lots from a mix ([`Plots`]), groups of such blocks that share
//! out one list of lots ([`Quarter`]), and what stands on each lot: a list of buildings, each of a
//! building type with its dwellings and establishments, and the holdings of the lot and its dwellings.
//! It can also have a [`Wall`] with towers and gates, [`Water`], works on its streets and lots, and a
//! [`Region`]. It carries the authored actors, households and persons the holdings and establishments
//! name. [`SlopedGrid`] makes regular streets at an angle for it.
//! Building it gives every layer file of the city document, each feature marked canon or
//! placeholder, and the same description always gives the same bytes.
//! `docs/specs/reference-towns.md` specifies the description and the layout rules. [`towns`] holds
//! the reference towns checked in as city directories.
//!
//! # Example
//!
//! ```
//! use tenure_gen::reference_town::{
//!     Block, Building, Face, Holder, Layout, Lot, Street, Tenancy, Town,
//! };
//!
//! // Four houses in a row, facing the street to the south of their block.
//! let house = Lot::new()
//!     .held(Tenancy::new("burgage", Holder::open("owner-occupier")))
//!     .building(Building::new("house", 600));
//! let town = Town {
//!     north_south: vec![
//!         Street::new("west-lane", 0, 40, "road"),
//!         Street::new("east-lane", 400, 40, "road"),
//!     ],
//!     east_west: vec![
//!         Street::new("south-row", 0, 60, "road"),
//!         Street::new("north-row", 300, 60, "road"),
//!     ],
//!     blocks: vec![Block::new(
//!         "block-1",
//!         0,
//!         0,
//!         Layout::Row { face: Face::South, lots: vec![house; 4] },
//!     )],
//!     ..Town::default()
//! };
//! let files = town.build().unwrap();
//! assert!(files.contains_key("authored/parcels.jsonl"));
//! ```

mod layout;
mod plots;
mod quarters;
mod sloped;
pub mod towns;
mod ways;
mod works;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use tenure_core::directory::{CityDirectory, DirectoryError};
use tenure_core::document::{LoadError, ParsedDocument, SaveError, Status};
use tenure_core::layers::actors::{ActorRecord, HouseholdRecord, PersonRecord};
use tenure_core::layers::{LAYERS, Layers};

pub use plots::{CutReport, PlotKind, PlotLot, Plots};
pub use quarters::{Filler, In, Quarter, QuarterBlock, QuarterLots, QuarterReport};
pub use sloped::{Meeting, SlopedGrid, SlopedParts, StreetEnd};
pub use ways::{Bridge, Course, Junction, Place, Shortened, Stop, Stretch, Strip, Way};
pub use works::{
    Centreline, CentrelinePart, Gate, GatePlace, Gateway, GatewayPlace, OnStreet, PointWork,
    Region, Spot, StreetWork, Towers, Wall, WallCourse, Water, WaterSite,
};

/// Whether an authored feature is canon, true of the setting, or a placeholder that stands in
/// until something better is known. A reference town has no generated features.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    /// Canon: authored and true of the setting.
    Canon,
    /// A placeholder: authored to stand in until something better is known.
    #[default]
    Placeholder,
}

impl Mark {
    /// The status a feature with this mark has in the document.
    #[must_use]
    pub const fn status(self) -> Status {
        match self {
            Mark::Canon => Status::Canon,
            Mark::Placeholder => Status::Placeholder,
        }
    }
}

/// A town: a grid of streets, its city blocks and what stands in them, streets off the grid and the
/// strips of lots along them, and the authored actors, households and persons. A town with streets
/// off the grid can be without a grid.
///
/// Every part of the description with a `mark` of `None` takes the mark of the part that contains
/// it, and the town's mark is the default for the rest.
#[derive(Clone, Debug, Default)]
pub struct Town {
    /// The mark of every feature that is not given one.
    pub mark: Mark,
    /// The identifier of a district covering the grid, from the outer streets' centrelines, if
    /// the town has one. In a town without a grid it covers what the wall goes round.
    pub district: Option<String>,
    /// The streets that run from south to north, in order from west to east: at least two, or
    /// none in a town without a grid.
    pub north_south: Vec<Street>,
    /// The streets that run from west to east, in order from south to north: at least two, or
    /// none in a town without a grid.
    pub east_west: Vec<Street>,
    /// The city blocks, each in a cell of the grid. A cell without a block is open ground.
    pub blocks: Vec<Block>,
    /// The places where streets off the grid meet other streets.
    pub junctions: Vec<Junction>,
    /// The streets that are not of the grid. The streets of a town are all joined, by its junctions
    /// and the crossings of its grid.
    pub ways: Vec<Way>,
    /// The blocks between streets of any shape, on the grid or off it, that are cut into lots from a
    /// mix or a list.
    pub plots: Vec<Plots>,
    /// The groups of such blocks that share out one list of lots.
    pub quarters: Vec<Quarter>,
    /// The strips of lots along those streets.
    pub strips: Vec<Strip>,
    /// The town's wall, if it has one.
    pub wall: Option<Wall>,
    /// The water that is not on a lot, such as street wells and fountains, rivers and channels.
    pub water: Vec<Water<WaterSite>>,
    /// The corporate actors.
    pub actors: Vec<Authored<ActorRecord>>,
    /// The authored households.
    pub households: Vec<Authored<HouseholdRecord>>,
    /// The persons of the authored households.
    pub persons: Vec<Authored<PersonRecord>>,
    /// The region that feeds the town.
    pub region: Region,
}

/// A street of the grid, the full length of the grid, divided into a street segment between each
/// pair of neighbouring cross streets.
#[derive(Clone, Debug)]
pub struct Street {
    /// The street's identifier, from which its nodes' and segments' identifiers are made, and the
    /// identifier of its name in the gazetteer.
    pub id: String,
    /// Where its centreline is, in decimetres: the x of a street running north, the y of a street
    /// running east.
    pub at: i32,
    /// Its width, in decimetres.
    pub width: u32,
    /// The kind of its segments, a kind of leg of the ruleset.
    pub kind: String,
    /// Its rank, if it has one.
    pub rank: Option<String>,
    /// The works on it, such as paving.
    pub works: Vec<StreetWork>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
}

impl Street {
    /// A street with the identifier `id`, its centreline at `at`, `width` decimetres wide and of
    /// the kind `kind`, with no rank or name.
    pub fn new(id: impl Into<String>, at: i32, width: u32, kind: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            at,
            width,
            kind: kind.into(),
            rank: None,
            works: Vec::new(),
            name: None,
            mark: None,
        }
    }

    /// The street with the rank `rank`.
    #[must_use]
    pub fn rank(mut self, rank: impl Into<String>) -> Self {
        self.rank = Some(rank.into());
        self
    }

    /// The street with a work of the kind `kind` along the whole of it.
    #[must_use]
    pub fn work(mut self, kind: impl Into<String>) -> Self {
        self.works.push(StreetWork {
            kind: kind.into(),
            segment: None,
        });
        self
    }

    /// The street with a work of the kind `kind` on its part `segment`, as [`StreetWork`] counts
    /// them.
    #[must_use]
    pub fn work_on(mut self, kind: impl Into<String>, segment: usize) -> Self {
        self.works.push(StreetWork {
            kind: kind.into(),
            segment: Some(segment),
        });
        self
    }

    /// The street with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The street with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }
}

/// The side of a city block a row of lots faces, which is the street it fronts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// The street to the north of the block.
    North,
    /// The street to the south of the block.
    South,
    /// The street to the east of the block.
    East,
    /// The street to the west of the block.
    West,
}

impl Face {
    /// The side's name, as identifiers and messages give it.
    const fn name(self) -> &'static str {
        match self {
            Face::North => "north",
            Face::South => "south",
            Face::East => "east",
            Face::West => "west",
        }
    }

    /// The ends of the road from `grid`, the end of a street of the grid on this side, to `gate`, its
    /// gate there, in order. Every segment of the grid runs east or north, so one to a western or a
    /// southern gate starts at the gate.
    fn road<T>(self, grid: T, gate: T) -> [T; 2] {
        match self {
            Face::North | Face::East => [grid, gate],
            Face::South | Face::West => [gate, grid],
        }
    }

    /// The opposite side.
    #[must_use]
    pub const fn opposite(self) -> Face {
        match self {
            Face::North => Face::South,
            Face::South => Face::North,
            Face::East => Face::West,
            Face::West => Face::East,
        }
    }
}

/// How a city block is divided into lots.
#[derive(Clone, Debug)]
pub enum Layout {
    /// One row of lots along the face, each the full depth of the block.
    Row {
        /// The side the lots face.
        face: Face,
        /// The lots, from west to east along a north or south face and from south to north along
        /// an east or west face.
        lots: Vec<Lot>,
    },
    /// Two rows of lots back to back: one along the face, `depth` decimetres deep, and one along
    /// the opposite side, taking the rest of the block.
    BackToBack {
        /// The side the first row faces.
        face: Face,
        /// The depth of the first row, in decimetres.
        depth: u32,
        /// The lots of the first row, in order as for [`Layout::Row`].
        lots: Vec<Lot>,
        /// The lots of the row along the opposite side, in order as for [`Layout::Row`].
        back: Vec<Lot>,
    },
}

/// A city block, in one cell of the grid.
#[derive(Clone, Debug)]
pub struct Block {
    /// The block's identifier, from which its lots' identifiers are made.
    pub id: String,
    /// Its cell's column, counting from 0 between the two westernmost streets running north.
    pub column: usize,
    /// Its cell's row, counting from 0 between the two southernmost streets running east.
    pub row: usize,
    /// How it is divided into lots.
    pub layout: Layout,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
}

impl Block {
    /// The block `id` in the cell at `column` and `row`, divided as `layout` says.
    pub fn new(id: impl Into<String>, column: usize, row: usize, layout: Layout) -> Self {
        Self {
            id: id.into(),
            column,
            row,
            layout,
            mark: None,
            external: None,
        }
    }

    /// The block with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The block with the external reference `external`.
    #[must_use]
    pub fn external(mut self, external: impl Into<String>) -> Self {
        self.external = Some(external.into());
        self
    }
}

/// A lot: one parcel of a row, and what stands and is held on it.
#[derive(Clone, Debug, Default)]
pub struct Lot {
    /// The parcel's identifier, if not the one made from its block's.
    pub id: Option<String>,
    /// Its width along the street, in decimetres, or `None` for a share of what the row's other
    /// lots leave.
    pub width: Option<u32>,
    /// Its depth in decimetres, if not that of its strip or row. A lot of a [`Block`] gives
    /// none.
    pub depth: Option<u32>,
    /// Its mark, if not its block's or its strip's.
    pub mark: Option<Mark>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
    /// The holding of the parcel, if it has one.
    pub holding: Option<Tenancy>,
    /// The kind of open ground that covers it, such as a market place, if any does.
    pub ground: Option<String>,
    /// The buildings on it, which do not overlap. There is a way from the street to each of them, past
    /// the others.
    pub buildings: Vec<Building>,
    /// The water on it, such as a well in its yard.
    pub water: Vec<Water<Spot>>,
    /// The works at points on it, such as cesspits.
    pub points: Vec<PointWork>,
    /// The establishments on its open ground.
    pub establishments: Vec<Establishment>,
}

impl Lot {
    /// An empty lot, sharing what the row's other lots leave.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The lot with the identifier `id`.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The lot `width` decimetres wide.
    #[must_use]
    pub fn width(mut self, width: u32) -> Self {
        self.width = Some(width);
        self
    }

    /// The lot `depth` decimetres deep.
    #[must_use]
    pub fn depth(mut self, depth: u32) -> Self {
        self.depth = Some(depth);
        self
    }

    /// The lot with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The lot with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The lot with the external reference `external`.
    #[must_use]
    pub fn external(mut self, external: impl Into<String>) -> Self {
        self.external = Some(external.into());
        self
    }

    /// The lot with its parcel held on `tenancy`.
    #[must_use]
    pub fn held(mut self, tenancy: Tenancy) -> Self {
        self.holding = Some(tenancy);
        self
    }

    /// The lot covered by open ground of the kind `kind`.
    #[must_use]
    pub fn ground(mut self, kind: impl Into<String>) -> Self {
        self.ground = Some(kind.into());
        self
    }

    /// The lot with `building` as the only building on it.
    #[must_use]
    pub fn building(self, building: Building) -> Self {
        self.buildings([building])
    }

    /// The lot with `buildings` on it, and no others.
    #[must_use]
    pub fn buildings(mut self, buildings: impl Into<Vec<Building>>) -> Self {
        self.buildings = buildings.into();
        self
    }

    /// The lot with `water` on it.
    #[must_use]
    pub fn water(mut self, water: Water<Spot>) -> Self {
        self.water.push(water);
        self
    }

    /// The lot with a work of the kind `kind` at the point `at`.
    #[must_use]
    pub fn point(mut self, kind: impl Into<String>, at: Spot) -> Self {
        self.points.push(PointWork {
            kind: kind.into(),
            at,
        });
        self
    }

    /// The lot with `establishment` on its open ground.
    #[must_use]
    pub fn establishment(mut self, establishment: Establishment) -> Self {
        self.establishments.push(establishment);
        self
    }
}

/// A building on a lot: a structure the width of the lot, standing at the street, unless it says
/// otherwise.
#[derive(Clone, Debug)]
pub struct Building {
    /// Its building type.
    pub kind: String,
    /// Its height, in centimetres.
    pub height: u32,
    /// Its depth, in decimetres, or `None` for the rest of the depth of the lot.
    pub depth: Option<u32>,
    /// Its width along the street, in decimetres, or `None` for the rest of the width of the lot.
    pub width: Option<u32>,
    /// Where it starts along the street, in decimetres from the side of the lot that a [`Spot`] is
    /// measured from. The ground beside it can be the way to a building behind it.
    pub along: u32,
    /// Its distance back from the street, in decimetres.
    pub back: u32,
    /// The corners of its footprint, in order round it either way, if it is not to have four corners.
    /// Each is measured as a point on the lot is, but is not moved if it is off the lot. A building with
    /// these gives no depth, width or distances.
    pub footprint: Option<Vec<Spot>>,
    /// Its mark, if not its lot's.
    pub mark: Option<Mark>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
    /// Its dwellings.
    pub dwellings: Vec<Dwelling>,
    /// The establishments in it.
    pub establishments: Vec<Establishment>,
}

impl Building {
    /// A building of the type `kind`, `height` centimetres high, the width and the depth of its
    /// lot.
    pub fn new(kind: impl Into<String>, height: u32) -> Self {
        Self {
            kind: kind.into(),
            height,
            depth: None,
            width: None,
            along: 0,
            back: 0,
            footprint: None,
            mark: None,
            name: None,
            external: None,
            dwellings: Vec::new(),
            establishments: Vec::new(),
        }
    }

    /// The building `depth` decimetres deep.
    #[must_use]
    pub fn depth(mut self, depth: u32) -> Self {
        self.depth = Some(depth);
        self
    }

    /// The building `width` decimetres wide.
    #[must_use]
    pub fn width(mut self, width: u32) -> Self {
        self.width = Some(width);
        self
    }

    /// The building starting `along` decimetres along the street.
    #[must_use]
    pub fn along(mut self, along: u32) -> Self {
        self.along = along;
        self
    }

    /// The building standing `back` decimetres back from the street.
    #[must_use]
    pub fn back(mut self, back: u32) -> Self {
        self.back = back;
        self
    }

    /// The building with a footprint whose corners are at `corners`.
    #[must_use]
    pub fn footprint(mut self, corners: impl Into<Vec<Spot>>) -> Self {
        self.footprint = Some(corners.into());
        self
    }

    /// Whether the building is the width of its lot and stands at the street.
    fn is_whole_width(&self) -> bool {
        let is_at_street = self.along == 0 && self.back == 0;
        is_at_street && self.width.is_none() && self.footprint.is_none()
    }

    /// The building with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The building with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The building with the external reference `external`.
    #[must_use]
    pub fn external(mut self, external: impl Into<String>) -> Self {
        self.external = Some(external.into());
        self
    }

    /// The building with `dwelling` in it.
    #[must_use]
    pub fn dwelling(mut self, dwelling: Dwelling) -> Self {
        self.dwellings.push(dwelling);
        self
    }

    /// The building with `establishment` in it.
    #[must_use]
    pub fn establishment(mut self, establishment: Establishment) -> Self {
        self.establishments.push(establishment);
        self
    }
}

/// The floor area of a dwelling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorArea {
    /// One storey of its building: the area of the footprint in square metres, rounded down.
    Storey,
    /// A number of square metres.
    SquareMetres(u32),
}

/// A dwelling in a building.
#[derive(Clone, Debug)]
pub struct Dwelling {
    /// The share of the building it is, a dwelling share of the ruleset.
    pub share: String,
    /// Its floor area.
    pub floor_area: FloorArea,
    /// Its mark, if not its building's.
    pub mark: Option<Mark>,
    /// The holding of the dwelling, if it has one.
    pub holding: Option<Tenancy>,
}

impl Dwelling {
    /// A dwelling that is the share `share` of its building, with the floor area `floor_area`.
    pub fn new(share: impl Into<String>, floor_area: FloorArea) -> Self {
        Self {
            share: share.into(),
            floor_area,
            mark: None,
            holding: None,
        }
    }

    /// The dwelling with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The dwelling held on `tenancy`.
    #[must_use]
    pub fn held(mut self, tenancy: Tenancy) -> Self {
        self.holding = Some(tenancy);
        self
    }
}

/// The holding of a parcel or a dwelling: its tenure and its holder.
#[derive(Clone, Debug)]
pub struct Tenancy {
    /// The tenure it is held on.
    pub tenure: String,
    /// Who holds it.
    pub holder: Holder,
    /// Its mark, if not that of what it holds.
    pub mark: Option<Mark>,
    /// The holding it is held of, by identifier. If none, a lot is held of no one, and a dwelling
    /// of its lot's holding.
    pub held_of: Option<String>,
}

impl Tenancy {
    /// A holding on the tenure `tenure`, held by `holder`.
    pub fn new(tenure: impl Into<String>, holder: Holder) -> Self {
        Self {
            tenure: tenure.into(),
            holder,
            mark: None,
            held_of: None,
        }
    }

    /// The holding with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The holding held of the holding `superior`.
    #[must_use]
    pub fn held_of(mut self, superior: impl Into<String>) -> Self {
        self.held_of = Some(superior.into());
        self
    }
}

/// The holder of a holding.
#[derive(Clone, Debug)]
pub enum Holder {
    /// An actor or an authored household, by identifier.
    Party(String),
    /// An open holding, left for populating a run to assign to ordinary households.
    Open {
        /// The kind of owner.
        owner_kind: String,
        /// The class of the households it is assigned to, if the description says.
        class: Option<String>,
    },
}

impl Holder {
    /// The actor or authored household `id`.
    pub fn party(id: impl Into<String>) -> Self {
        Holder::Party(id.into())
    }

    /// An open holding with the kind of owner `owner_kind` and no class.
    pub fn open(owner_kind: impl Into<String>) -> Self {
        Holder::Open {
            owner_kind: owner_kind.into(),
            class: None,
        }
    }

    /// An open holding with the kind of owner `owner_kind`, assigned to households of the class
    /// `class`.
    pub fn open_to(owner_kind: impl Into<String>, class: impl Into<String>) -> Self {
        Holder::Open {
            owner_kind: owner_kind.into(),
            class: Some(class.into()),
        }
    }
}

/// An establishment, in a building or on a lot's open ground.
#[derive(Clone, Debug)]
pub struct Establishment {
    /// Its kind.
    pub kind: String,
    /// Who runs it.
    pub operator: Operator,
    /// Its mark, if not that of the building or lot it is in.
    pub mark: Option<Mark>,
}

impl Establishment {
    /// An establishment of the kind `kind`, run by `operator`.
    pub fn new(kind: impl Into<String>, operator: Operator) -> Self {
        Self {
            kind: kind.into(),
            operator,
            mark: None,
        }
    }

    /// The establishment with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }
}

/// The operator of an establishment.
#[derive(Clone, Debug)]
pub enum Operator {
    /// An actor or an authored household, by identifier.
    Party(String),
    /// An open operator, an ordinary household that populating a run assigns.
    Open {
        /// The tenure on which it has the premises.
        tenure: String,
        /// The kind of owner.
        owner_kind: String,
    },
}

impl Operator {
    /// The actor or authored household `id`.
    pub fn party(id: impl Into<String>) -> Self {
        Operator::Party(id.into())
    }

    /// An open operator that has the premises on the tenure `tenure` from the kind of owner
    /// `owner_kind`.
    pub fn open(tenure: impl Into<String>, owner_kind: impl Into<String>) -> Self {
        Operator::Open {
            tenure: tenure.into(),
            owner_kind: owner_kind.into(),
        }
    }
}

/// An authored feature given whole: an actor, a household or a person, with its record as the
/// document has it.
#[derive(Clone, Debug)]
pub struct Authored<R> {
    /// Its identifier.
    pub id: String,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
    /// Its name in the gazetteer, if it has one.
    pub name: Option<String>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
    /// Its record.
    pub record: R,
}

impl<R> Authored<R> {
    /// The feature `id` with the record `record`.
    pub fn new(id: impl Into<String>, record: R) -> Self {
        Self {
            id: id.into(),
            mark: None,
            name: None,
            external: None,
            record,
        }
    }

    /// The feature with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The feature with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The feature with the external reference `external`.
    #[must_use]
    pub fn external(mut self, external: impl Into<String>) -> Self {
        self.external = Some(external.into());
        self
    }
}

/// Why a town could not be built, loaded or written.
#[derive(Debug)]
pub enum Error {
    /// The description cannot be laid out: what is wrong with it.
    Description(String),
    /// The features cannot be written as layer files.
    Save(SaveError),
    /// The layer files do not load.
    Load(LoadError),
    /// The city directory cannot be opened, read or saved.
    Directory(DirectoryError),
    /// The city directory cannot be created.
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Description(message) => write!(f, "the town cannot be laid out: {message}"),
            Error::Save(error) => write!(f, "the town cannot be written: {error}"),
            Error::Load(error) => write!(f, "the town does not load: {error}"),
            Error::Directory(error) => write!(f, "the city directory cannot be saved: {error}"),
            Error::Io(error) => write!(f, "the city directory cannot be created: {error}"),
        }
    }
}

impl std::error::Error for Error {}

impl Town {
    /// Lays the town out and gives the contents of every layer file of its city document, by
    /// path relative to the city directory, as [`CityDirectory::save`] takes them.
    ///
    /// # Errors
    ///
    /// [`Error::Description`] if the description cannot be laid out, or if another feature names a
    /// building, or a feature of a lot or a building, that is left out because it has no room, and
    /// [`Error::Save`] if two features have one identifier.
    pub fn build(&self) -> Result<BTreeMap<String, Vec<u8>>, Error> {
        let laid_out = layout::lay_out(self)?;
        let files = laid_out.writer.finish().map_err(Error::Save)?;
        if laid_out.left_out.is_empty() {
            return Ok(files);
        }
        // The files load only if every feature that another names is there.
        let loaded = ParsedDocument::from_files(files.clone(), &LAYERS)
            .and_then(|mut document| Layers::load(&mut document));
        if let Err(LoadError::Record { id, message, .. }) = &loaded
            && message.starts_with("there is no ")
            && let Some((feature, place)) = laid_out
                .left_out
                .iter()
                .find(|(feature, _)| message.ends_with(&format!("`{feature}`")))
        {
            return Err(Error::Description(format!(
                "there is no room for {place}, but `{id}` names its feature `{feature}`"
            )));
        }
        Ok(files)
    }

    /// The lots of the town's strips that are narrower than their description says, or left out,
    /// because other streets, the wall, water, blocks or other strips are in their way, or they
    /// reach too far into their own street. A lot is also left out if it is parted from the rest of its strip
    /// by one of those, or if what is left of it would not hold its dwellings.
    ///
    /// # Errors
    ///
    /// [`Error::Description`] if the description cannot be laid out.
    pub fn shortened(&self) -> Result<Vec<Shortened>, Error> {
        Ok(layout::lay_out(self)?.shortened)
    }

    /// What was done in the town's blocks between streets of any shape where they could not be cut as
    /// the rules would have it. A town whose lots should all be as they are described has none.
    ///
    /// # Errors
    ///
    /// [`Error::Description`] if the description cannot be laid out.
    pub fn cut_reports(&self) -> Result<Vec<CutReport>, Error> {
        Ok(layout::lay_out(self)?.cut_reports)
    }

    /// The identifiers of the buildings that are left out because their lots, in blocks between
    /// streets of any shape, have no room for them beside the lot's other buildings and the ways to
    /// those. The first building of a lot is never left out.
    ///
    /// # Errors
    ///
    /// [`Error::Description`] if the description cannot be laid out.
    pub fn buildings_left_out(&self) -> Result<Vec<String>, Error> {
        Ok(layout::lay_out(self)?.buildings_left_out)
    }

    /// What each block of the town's quarters was given, in the order of the description.
    ///
    /// # Errors
    ///
    /// [`Error::Description`] if the description cannot be laid out.
    pub fn quarter_reports(&self) -> Result<Vec<QuarterReport>, Error> {
        Ok(layout::lay_out(self)?.quarter_reports)
    }

    /// Lays the town out and loads it into the layers of a place.
    ///
    /// # Errors
    ///
    /// As [`Town::build`], and [`Error::Load`] if the layer files do not load.
    pub fn layers(&self) -> Result<Layers, Error> {
        let mut document =
            ParsedDocument::from_files(self.build()?, &LAYERS).map_err(Error::Load)?;
        Layers::load(&mut document).map_err(Error::Load)
    }

    /// Lays the town out and saves it as the city directory at `root`, creating the directory if
    /// it is missing. Layer files of the directory that the town does not have are removed, and
    /// files whose contents are unchanged are left alone.
    ///
    /// # Errors
    ///
    /// As [`Town::build`], [`Error::Io`] if the directory cannot be created, and
    /// [`Error::Directory`] if it cannot be opened, read or saved.
    pub fn write(&self, root: &Path) -> Result<(), Error> {
        let files = self.build()?;
        std::fs::create_dir_all(root).map_err(Error::Io)?;
        let mut directory = CityDirectory::open(root, None).map_err(Error::Directory)?;
        directory.load().map_err(Error::Directory)?;
        directory.save(&files).map_err(Error::Directory)
    }
}
