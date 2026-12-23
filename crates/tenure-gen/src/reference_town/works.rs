//! The parts of a description beyond the streets and blocks: walls and gates, water, works, and
//! the region.

use tenure_core::geom::Point;
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::position::Side;
use tenure_core::layers::region::{
    ChannelRecord, RouteLegRecord, RouteRecord, RuralUnitRecord, TractRecord,
};

use super::{Authored, Face, Mark};

/// A kind of work on a street, such as paving, a drain or a bridge.
#[derive(Clone, Debug)]
pub struct StreetWork {
    /// Its kind, a kind of work of the ruleset that stands on a street segment.
    pub kind: String,
    /// The number of the part of the street it is on, counting from 1: a part between two
    /// neighbouring crossings of a street of the grid, or a stretch of a street off it. A part has
    /// more than one segment if there are junctions on it. It is `None` for the whole street, out to
    /// its gates.
    pub segment: Option<usize>,
}

/// A wall around the grid, a rectangle outside the outer streets, with its towers and gates.
#[derive(Clone, Debug)]
pub struct Wall {
    /// The wall's identifier, from which its sides' and towers' identifiers are made, and the
    /// identifier of its name in the gazetteer.
    pub id: String,
    /// Its kind.
    pub kind: String,
    /// The open ground between the outer streets' edges and its inner face, in decimetres.
    pub distance: u32,
    /// Its width, in decimetres.
    pub width: u32,
    /// Its towers, if it has any.
    pub towers: Option<Towers>,
    /// Its gates.
    pub gates: Vec<Gate>,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
}

/// The towers of a wall, one at each corner and the rest spaced evenly along each side.
#[derive(Clone, Debug)]
pub struct Towers {
    /// Their kind.
    pub kind: String,
    /// The most there is between one tower and the next, in decimetres.
    pub spacing: u32,
}

impl Wall {
    /// The wall `id` of the kind `kind`, `distance` decimetres outside the outer streets and
    /// `width` decimetres wide, with no towers or gates.
    pub fn new(id: impl Into<String>, kind: impl Into<String>, distance: u32, width: u32) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            distance,
            width,
            towers: None,
            gates: Vec::new(),
            mark: None,
            name: None,
            external: None,
        }
    }

    /// The wall with towers of the kind `kind`, no more than `spacing` decimetres apart.
    #[must_use]
    pub fn towers(mut self, kind: impl Into<String>, spacing: u32) -> Self {
        self.towers = Some(Towers {
            kind: kind.into(),
            spacing,
        });
        self
    }

    /// The wall with `gate` in it.
    #[must_use]
    pub fn gate(mut self, gate: Gate) -> Self {
        self.gates.push(gate);
        self
    }

    /// The wall with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The wall with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The wall with the external reference `external`.
    #[must_use]
    pub fn external(mut self, external: impl Into<String>) -> Self {
        self.external = Some(external.into());
        self
    }
}

/// A gate in the wall, where the street passes through it.
pub type Gate = StreetEnd;

/// A gateway of the region, at the gate at its street's end, or at the street's outermost crossing
/// where there is no gate.
pub type Gateway = StreetEnd;

/// A feature at the end of a street: a [`Gate`] or a [`Gateway`].
#[derive(Clone, Debug)]
pub struct StreetEnd {
    /// The feature's identifier, if not the one made from its street's.
    pub id: Option<String>,
    /// The identifier of the street, which is one of the grid.
    pub street: String,
    /// The end of the street it is at, by the side of the grid: north or south for a street
    /// running north, and east or west for a street running east.
    pub side: Face,
    /// Its kind.
    pub kind: String,
    /// Its mark, if not its wall's, for a gate, or its town's, for a gateway.
    pub mark: Option<Mark>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
}

impl StreetEnd {
    /// A feature of the kind `kind` at the end of the street `street` on the side `side`.
    pub fn new(street: impl Into<String>, side: Face, kind: impl Into<String>) -> Self {
        Self {
            id: None,
            street: street.into(),
            side,
            kind: kind.into(),
            mark: None,
            name: None,
            external: None,
        }
    }

    /// The feature with the identifier `id`.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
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

/// A point on a lot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    /// The distance along the street from the lot's western or southern side, in decimetres.
    pub along: u32,
    /// The distance back from the street, in decimetres.
    pub back: u32,
}

/// A work at a point on a lot, such as a cesspit.
#[derive(Clone, Debug)]
pub struct PointWork {
    /// Its kind, a kind of work of the ruleset that stands at a point.
    pub kind: String,
    /// Where it is.
    pub at: Spot,
}

/// Where a feature of water that is not on a lot lies.
#[derive(Clone, Debug)]
pub enum WaterSite {
    /// A point on a street, such as a fountain at the kerb.
    Street {
        /// The identifier of the street, which is one of the grid.
        street: String,
        /// The distance along the street from its first crossing, in decimetres.
        offset: u32,
        /// The side of the street, looking along it: just inside its edge on the left or the
        /// right, or on its centreline.
        side: Side,
    },
    /// A point of the plane, such as a well on open ground.
    Point(Point),
    /// A line, such as a channel or a river.
    Line {
        /// The line along its centre, in the direction it flows.
        line: Vec<Point>,
        /// Its width, in decimetres.
        width: u32,
    },
}

/// A feature of water: a well, a fountain or a channel, at a [`WaterSite`] or a [`Spot`] on a lot.
#[derive(Clone, Debug)]
pub struct Water<S> {
    /// Its identifier, if not the one made for it.
    pub id: Option<String>,
    /// Its kind, a kind of water of the ruleset.
    pub kind: String,
    /// Where it is.
    pub site: S,
    /// The kinds of work that stand on it.
    pub works: Vec<String>,
    /// The identifiers of the water that feeds it.
    pub fed_by: Vec<String>,
    /// Its mark, if not that of the town or lot it is in.
    pub mark: Option<Mark>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
}

impl<S> Water<S> {
    /// Water of the kind `kind` at `site`, with no works on it and nothing feeding it.
    pub fn new(kind: impl Into<String>, site: S) -> Self {
        Self {
            id: None,
            kind: kind.into(),
            site,
            works: Vec::new(),
            fed_by: Vec::new(),
            mark: None,
            name: None,
            external: None,
        }
    }

    /// The water with the identifier `id`.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The water with a work of the kind `kind` on it.
    #[must_use]
    pub fn work(mut self, kind: impl Into<String>) -> Self {
        self.works.push(kind.into());
        self
    }

    /// The water fed by the water `feeder`.
    #[must_use]
    pub fn fed_by(mut self, feeder: impl Into<String>) -> Self {
        self.fed_by.push(feeder.into());
        self
    }

    /// The water with the mark `mark`.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The water with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The water with the external reference `external`.
    #[must_use]
    pub fn external(mut self, external: impl Into<String>) -> Self {
        self.external = Some(external.into());
        self
    }
}

/// The region beyond the plane: gateways at the ends of streets, and the rest given whole.
#[derive(Clone, Debug, Default)]
pub struct Region {
    /// The rural units.
    pub rural_units: Vec<Authored<RuralUnitRecord>>,
    /// The gateways.
    pub gateways: Vec<Gateway>,
    /// The route legs.
    pub route_legs: Vec<Authored<RouteLegRecord>>,
    /// The routes from the rural units to the gateways.
    pub routes: Vec<Authored<RouteRecord>>,
    /// The channels beyond the plane.
    pub channels: Vec<Authored<ChannelRecord>>,
    /// The flood tracts.
    pub tracts: Vec<Authored<TractRecord>>,
    /// The holdings of the rural units and their land.
    pub holdings: Vec<Authored<HoldingRecord>>,
}
