//! The parts of the description that lie off the grid: streets that follow any line, and the
//! strips of lots along them.

use tenure_core::geom::Point;
use tenure_core::layers::position::Side;

use super::{Lot, Mark, StreetWork};

/// A street that follows any line, in stretches from one point to the next. Each stretch is a
/// street segment.
#[derive(Clone, Debug)]
pub struct Way {
    /// The street's identifier, from which its nodes' and segments' identifiers are made, and the
    /// identifier of its name in the gazetteer.
    pub id: String,
    /// Where it starts.
    pub start: Point,
    /// Its stretches, in order from its start. There is at least one.
    pub stretches: Vec<Stretch>,
    /// Its rank, if it has one.
    pub rank: Option<String>,
    /// The works on it, such as paving.
    pub works: Vec<StreetWork>,
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
}

impl Way {
    /// A street with the identifier `id` that starts at `start`, with no stretches, rank or name.
    pub fn new(id: impl Into<String>, start: Point) -> Self {
        Self {
            id: id.into(),
            start,
            stretches: Vec::new(),
            rank: None,
            works: Vec::new(),
            name: None,
            mark: None,
        }
    }

    /// The street with a further stretch, `width` decimetres wide and of the kind `kind`, straight
    /// to `to`.
    #[must_use]
    pub fn straight(self, to: Point, width: u32, kind: impl Into<String>) -> Self {
        self.stretch(Course::Straight(to), width, kind)
    }

    /// The street with a further stretch, `width` decimetres wide and of the kind `kind`, that
    /// curves through `points` and ends at the last.
    #[must_use]
    pub fn curve(
        self,
        points: impl IntoIterator<Item = Point>,
        width: u32,
        kind: impl Into<String>,
    ) -> Self {
        self.stretch(Course::Curve(points.into_iter().collect()), width, kind)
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

    /// The street with the name `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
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
    Straight(Point),
    /// A smooth curve through some points, ending at the last.
    Curve(Vec<Point>),
}

/// A row of lots along one side of a [`Way`], with no other row behind it. It is a city block.
#[derive(Clone, Debug)]
pub struct Strip {
    /// The block's identifier, from which its lots' identifiers are made.
    pub id: String,
    /// The street it fronts, by identifier.
    pub way: String,
    /// The side of the street it lies on, left or right.
    pub side: Side,
    /// Where it starts and ends along the street's line, in decimetres from the street's start.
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
    /// The strip `id` on the side `side` of the street `way`, between the distances `along` from
    /// its start, `depth` decimetres deep and with no lots.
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
