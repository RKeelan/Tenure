//! The parts of the description that can lie anywhere: streets that follow any line, the junctions
//! at which they meet, and the strips of lots along streets.

use tenure_core::geom::Point;
use tenure_core::layers::position::Side;

use super::{Lot, Mark, StreetWork};

/// A place where streets meet. It is a street node.
///
/// The streets that stop at the junction, by its identifier, meet there. One that lies along another
/// street is on that street too.
#[derive(Clone, Debug)]
pub struct Junction {
    /// Its identifier, which is that of its street node.
    pub id: String,
    /// Where it is.
    pub place: Place,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
}

impl Junction {
    /// The junction `id` at `place`.
    pub fn new(id: impl Into<String>, place: Place) -> Self {
        Self {
            id: id.into(),
            place,
            mark: None,
        }
    }

    /// The junction `id` on the street `street`, `offset` decimetres along it.
    pub fn along(id: impl Into<String>, street: impl Into<String>, offset: u32) -> Self {
        let street = street.into();
        Self::new(id, Place::Along { street, offset })
    }
}

/// Where a [`Junction`] is.
#[derive(Clone, Debug)]
pub enum Place {
    /// A point of the plane. One on the road from the grid to a gate is on that street.
    Point(Point),
    /// Part-way along a street, which gets a node there.
    Along {
        /// The street, of the grid or off it, by identifier.
        street: String,
        /// The distance along it in decimetres, from its first crossing if it is of the grid, and
        /// otherwise from its start, as it is before its junctions of this kind are added.
        offset: u32,
    },
}

/// A point that a [`Way`] passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A point of its own.
    Point(Point),
    /// A [`Junction`], or a crossing of two streets of the grid, by the identifier of its street
    /// node. The street has a node there.
    Junction(String),
}

impl From<Point> for Stop {
    fn from(point: Point) -> Self {
        Stop::Point(point)
    }
}

impl From<&str> for Stop {
    fn from(junction: &str) -> Self {
        Stop::Junction(junction.into())
    }
}

impl From<String> for Stop {
    fn from(junction: String) -> Self {
        Stop::Junction(junction)
    }
}

impl From<&String> for Stop {
    fn from(junction: &String) -> Self {
        Stop::Junction(junction.clone())
    }
}

/// A street that follows any line, in stretches from one point to the next. Each stretch is a
/// street segment, or several if there are junctions on it.
#[derive(Clone, Debug)]
pub struct Way {
    /// The street's identifier, from which its nodes' and segments' identifiers are made, and the
    /// identifier of its name in the gazetteer.
    pub id: String,
    /// Where it starts.
    pub start: Stop,
    /// Its stretches, in order from its start. There is at least one.
    pub stretches: Vec<Stretch>,
    /// Its rank, if it has one.
    pub rank: Option<String>,
    /// The works on it, such as paving. A work on one segment is on the whole of the stretch with
    /// that number.
    pub works: Vec<StreetWork>,
    /// Its bridges, one for each time it crosses a line of open water.
    pub bridges: Vec<Bridge>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
}

impl Way {
    /// A street with the identifier `id` that starts at `start`, with no stretches, rank or name.
    pub fn new(id: impl Into<String>, start: impl Into<Stop>) -> Self {
        Self {
            id: id.into(),
            start: start.into(),
            stretches: Vec::new(),
            rank: None,
            works: Vec::new(),
            bridges: Vec::new(),
            name: None,
            mark: None,
        }
    }

    /// The street with a further stretch, `width` decimetres wide and of the kind `kind`, straight
    /// to `to`.
    #[must_use]
    pub fn straight(self, to: impl Into<Stop>, width: u32, kind: impl Into<String>) -> Self {
        self.stretch(Course::Straight(to.into()), width, kind)
    }

    /// The street with a further stretch, `width` decimetres wide and of the kind `kind`, that
    /// curves through `points` and ends at the last.
    #[must_use]
    pub fn curve(
        self,
        points: impl IntoIterator<Item = impl Into<Stop>>,
        width: u32,
        kind: impl Into<String>,
    ) -> Self {
        self.stretch(
            Course::Curve(points.into_iter().map(Into::into).collect()),
            width,
            kind,
        )
    }

    fn stretch(mut self, course: Course, width: u32, kind: impl Into<String>) -> Self {
        self.stretches.push(Stretch {
            course,
            width,
            kind: kind.into(),
        });
        self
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

    /// The street with `bridge` on it.
    #[must_use]
    pub fn bridge(mut self, bridge: Bridge) -> Self {
        self.bridges.push(bridge);
        self
    }

    /// The street with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// A bridge that carries a [`Way`] over a line of open water. It is a street segment of its own, straight
/// from bank to bank, with a work on it.
#[derive(Clone, Debug)]
pub struct Bridge {
    /// The water it crosses, by identifier.
    pub water: String,
    /// Which of the street's crossings of that water it is at, counting from 1 at the street's start.
    pub crossing: usize,
    /// Its kind, a kind of work of the ruleset that stands on a street segment.
    pub kind: String,
}

impl Bridge {
    /// A bridge of the kind `kind` where its street first crosses the water `water`.
    pub fn new(water: impl Into<String>, kind: impl Into<String>) -> Self {
        Self {
            water: water.into(),
            crossing: 1,
            kind: kind.into(),
        }
    }

    /// The bridge at the crossing numbered `crossing`.
    #[must_use]
    pub fn crossing(mut self, crossing: usize) -> Self {
        self.crossing = crossing;
        self
    }
}

/// A stretch of a [`Way`], from the end of the stretch before it.
#[derive(Clone, Debug)]
pub struct Stretch {
    /// The line it follows.
    pub course: Course,
    /// Its width, in decimetres.
    pub width: u32,
    /// Its kind, a kind of leg of the ruleset.
    pub kind: String,
}

/// The line a stretch of a street follows.
#[derive(Clone, Debug)]
pub enum Course {
    /// Straight to a point.
    Straight(Stop),
    /// A smooth curve through some points, ending at the last.
    Curve(Vec<Stop>),
}

/// A row of lots along one side of a [`Way`], with no other row behind it. It is a city block.
///
/// A strip gives way to the streets it does not front, to the wall, to water, to the blocks of the
/// grid and to the strips before it. Its longest part that is clear of them, and no further into its own street
/// than validation allows, is kept, as [`Town::shortened`](super::Town::shortened) reports.
#[derive(Clone, Debug)]
pub struct Strip {
    /// The block's identifier, from which its lots' identifiers are made.
    pub id: String,
    /// The street it fronts, by identifier.
    pub way: String,
    /// The side of the street it lies on, left or right.
    pub side: Side,
    /// Where it starts and ends along the street's line, in decimetres from the start of a street off the
    /// grid or the first crossing of one of the grid.
    pub along: (u32, u32),
    /// The depth of its lots, in decimetres.
    pub depth: u32,
    /// Its lots, in order along the street.
    pub lots: Vec<Lot>,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
}

impl Strip {
    /// The strip `id` on the side `side` of the street `way`, between the distances `along`, `depth`
    /// decimetres deep and with no lots.
    pub fn new(
        id: impl Into<String>,
        way: impl Into<String>,
        side: Side,
        along: (u32, u32),
        depth: u32,
    ) -> Self {
        Self {
            id: id.into(),
            way: way.into(),
            side,
            along,
            depth,
            lots: Vec::new(),
            mark: None,
            external: None,
        }
    }

    /// The strip with the lots `lots`.
    #[must_use]
    pub fn lots(mut self, lots: Vec<Lot>) -> Self {
        self.lots = lots;
        self
    }
}

/// A lot of a [`Strip`] that was made narrower or left out because something else is on its land.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortened {
    /// The strip.
    pub strip: String,
    /// The identifier of the lot's parcel.
    pub lot: String,
    /// The width of the lot along the street in decimetres, or `None` if it was left out.
    pub width: Option<u32>,
}
