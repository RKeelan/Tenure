//! A helper that makes a regular grid of streets at an angle, as streets off the grid.

use tenure_core::geom::{Point, check_ring, ring_contains};

use super::{Error, Junction, Place, QuarterBlock, Stop, Street, Way};
use crate::line::{checked, round_div};

/// A regular grid of streets at a slope in whole numbers, such as 8 to 1. Its streets are made as
/// [`Way`]s, which meet at crossings that lie exactly on their lines.
///
/// The streets of the grid that run "east" go along the slope, and those that run "north" go square to it,
/// to the left. The place of a street, its `at`, is the distance from the grid's origin to its centreline,
/// along the streets that cross it. It is rounded to a whole number of steps of the slope, so to within
/// 4 dm for a slope of 8 to 1.
#[derive(Clone, Debug)]
pub struct SlopedGrid {
    /// Where the places of the streets are measured from.
    pub origin: Point,
    /// How far the streets that run east go to the east and to the north in one step. It is in its lowest
    /// terms, such as (8, 1) and not (16, 2), so that the streets are as near as can be to their places.
    pub slope: (i32, i32),
    /// The streets that run north, in order from west to east: at least two.
    pub north: Vec<Street>,
    /// The streets that run east, in order from south to north: at least two.
    pub east: Vec<Street>,
    /// The outline that its blocks lie inside, counter-clockwise, if it has one.
    pub outline: Option<Vec<Point>>,
    /// The ends of its streets that go on to junctions outside the grid.
    pub meets: Vec<Meeting>,
}

impl SlopedGrid {
    /// A grid with no streets, whose places are measured from `origin`, and whose streets running east go
    /// `slope.0` to the east for each `slope.1` to the north.
    #[must_use]
    pub fn new(origin: Point, slope: (i32, i32)) -> Self {
        Self {
            origin,
            slope,
            north: Vec::new(),
            east: Vec::new(),
            outline: None,
            meets: Vec::new(),
        }
    }

    /// The grid with the streets `north`, which run north.
    #[must_use]
    pub fn north(mut self, north: impl IntoIterator<Item = Street>) -> Self {
        self.north.extend(north);
        self
    }

    /// The grid with the streets `east`, which run east.
    #[must_use]
    pub fn east(mut self, east: impl IntoIterator<Item = Street>) -> Self {
        self.east.extend(east);
        self
    }

    /// The grid with only those of its blocks that are wholly inside `outline`, measured to the
    /// centrelines of their streets.
    #[must_use]
    pub fn within(mut self, outline: Vec<Point>) -> Self {
        self.outline = Some(outline);
        self
    }

    /// The grid with the end `end` of its street `street` going on, straight, to the junction `junction`
    /// of the town.
    #[must_use]
    pub fn meets(
        mut self,
        street: impl Into<String>,
        end: StreetEnd,
        junction: impl Into<String>,
    ) -> Self {
        self.meets.push(Meeting {
            street: street.into(),
            end,
            junction: junction.into(),
        });
        self
    }

    /// The streets of the grid, their crossings, and its blocks.
    ///
    /// A street runs along the blocks that are kept, from the first of its crossings beside one to the
    /// last, and one with none beside it is left out. The crossing of the streets `a`, running north, and
    /// `b`, running east, is the junction `<a>-x-<b>`. A work on one part of a street is on that stretch of
    /// the street that is made, counting an end that goes on. The block in the third column and the
    /// second row, counting from 1 at the origin, is named `3-2`.
    ///
    /// # Errors
    ///
    /// [`Error::Description`] if the streets are not in order with room between them, a street would be
    /// in two parts, or an end that goes on is not one of the grid's.
    pub fn lay(&self) -> Result<SlopedParts, Error> {
        let lattice = Lattice::new(self)?;
        let kept = lattice.kept(self)?;
        let mut parts = SlopedParts::default();
        for (i, column) in kept.iter().enumerate() {
            for (j, _) in column.iter().enumerate().filter(|&(_, &kept)| kept) {
                parts.blocks.push(QuarterBlock {
                    id: format!("{}-{}", i + 1, j + 1),
                    inside: lattice.middle(self, i, j)?,
                });
            }
        }
        if parts.blocks.is_empty() {
            return Err(fault("the sloped grid has no block inside its outline"));
        }
        let is_kept = |i: Option<usize>, j: Option<usize>| {
            let cell = i.zip(j);
            cell.is_some_and(|(i, j)| kept.get(i).and_then(|column| column.get(j)) == Some(&true))
        };
        let before = |n: usize| n.checked_sub(1);
        for i in 0..self.north.len() {
            for j in 0..self.east.len() {
                let columns = [before(i), Some(i)];
                let mut cells = columns.iter().flat_map(|&i| [(i, before(j)), (i, Some(j))]);
                if cells.any(|(i, j)| is_kept(i, j)) {
                    let at = Place::Point(lattice.point(i, j)?);
                    parts.junctions.push(Junction::new(self.crossing(i, j), at));
                }
            }
        }
        for i in 0..self.north.len() {
            let beside = |j| is_kept(before(i), Some(j)) || is_kept(Some(i), Some(j));
            let beside: Vec<bool> = (0..self.east.len() - 1).map(beside).collect();
            let way = self.way(&self.north[i], &beside, |j| self.crossing(i, j))?;
            parts.ways.extend(way);
        }
        for j in 0..self.east.len() {
            let beside = |i| is_kept(Some(i), before(j)) || is_kept(Some(i), Some(j));
            let beside: Vec<bool> = (0..self.north.len() - 1).map(beside).collect();
            let way = self.way(&self.east[j], &beside, |i| self.crossing(i, j))?;
            parts.ways.extend(way);
        }
        for (n, meeting) in self.meets.iter().enumerate() {
            let same =
                |other: &Meeting| (&other.street, other.end) == (&meeting.street, meeting.end);
            if self.meets[..n].iter().any(same) {
                return Err(fault(format!(
                    "the street `{}` of the sloped grid goes on to two junctions from one end",
                    meeting.street
                )));
            }
            if !parts.ways.iter().any(|way| way.id == meeting.street) {
                return Err(fault(format!(
                    "the street `{}`, which meets `{}`, is not one of the sloped grid with a block beside \
                     it",
                    meeting.street, meeting.junction
                )));
            }
        }
        Ok(parts)
    }

    /// The identifier of the junction where the street running north `i` crosses that running east `j`.
    fn crossing(&self, i: usize, j: usize) -> String {
        format!("{}-x-{}", self.north[i].id, self.east[j].id)
    }

    /// The junction that the end `end` of `street` goes on to, if it does.
    fn meeting(&self, street: &Street, end: StreetEnd) -> Option<Stop> {
        let mut meets = self.meets.iter();
        let meeting = meets.find(|meeting| meeting.street == street.id && meeting.end == end)?;
        Some(Stop::Junction(meeting.junction.clone()))
    }

    /// The street `street` as a street off the grid, if any of its parts is `beside` a block. Its
    /// `crossing`s are numbered from 0, as are the parts between them.
    fn way(
        &self,
        street: &Street,
        beside: &[bool],
        crossing: impl Fn(usize) -> String,
    ) -> Result<Option<Way>, Error> {
        let parts: Vec<usize> = (0..beside.len()).filter(|&n| beside[n]).collect();
        let (Some(&first), Some(&last)) = (parts.first(), parts.last()) else {
            return Ok(None);
        };
        if parts.len() != last - first + 1 {
            return Err(fault(format!(
                "the street `{}` of the sloped grid is in two parts inside the outline",
                street.id
            )));
        }
        let start = self.meeting(street, StreetEnd::Start);
        let end = self.meeting(street, StreetEnd::End);
        let crossings = (first..=last + 1).map(|n| Stop::Junction(crossing(n)));
        let mut stops = start.into_iter().chain(crossings).chain(end);
        let Some(begins) = stops.next() else {
            return Ok(None);
        };
        let mut way = Way::new(street.id.clone(), begins);
        for stop in stops {
            way = way.straight(stop, street.width, street.kind.clone());
        }
        way.rank.clone_from(&street.rank);
        way.name.clone_from(&street.name);
        way.mark = street.mark;
        way.works.clone_from(&street.works);
        Ok(Some(way))
    }
}

/// An end of a street of a [`SlopedGrid`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreetEnd {
    /// The southern end of a street that runs north, or the western end of one that runs east.
    Start,
    /// The northern or the eastern end.
    End,
}

/// An end of a street of a [`SlopedGrid`] that goes on to a junction outside the grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meeting {
    /// The street, by identifier.
    pub street: String,
    /// The end.
    pub end: StreetEnd,
    /// The junction, by identifier.
    pub junction: String,
}

/// The parts of a town that a [`SlopedGrid`] makes.
#[derive(Clone, Debug, Default)]
pub struct SlopedParts {
    /// Its streets.
    pub ways: Vec<Way>,
    /// Their crossings.
    pub junctions: Vec<Junction>,
    /// Its blocks, column by column from the west, each from the south.
    pub blocks: Vec<QuarterBlock>,
}

/// The error of a grid that cannot be laid out.
fn fault(message: impl Into<String>) -> Error {
    Error::Description(message.into())
}

/// The error of a grid that is partly beyond the coordinate limit.
fn beyond() -> Error {
    fault("the sloped grid lies beyond the coordinate limit")
}

/// The points at which the streets of a [`SlopedGrid`] cross.
struct Lattice {
    origin: Point,
    /// One step along the streets that run east.
    step: (i64, i64),
    /// The length of a step, in thousandths of a decimetre.
    long: i128,
    /// How many steps along those each street that runs north is, and how many steps along the streets that
    /// run north each street that runs east is.
    places: [Vec<i64>; 2],
}

impl Lattice {
    fn new(grid: &SlopedGrid) -> Result<Self, Error> {
        let (a, b) = (i64::from(grid.slope.0), i64::from(grid.slope.1));
        if (a, b) == (0, 0) {
            return Err(fault("the slope of the sloped grid has no direction"));
        }
        let square = i128::from(a).pow(2) + i128::from(b).pow(2);
        let long = (square * 1_000_000).isqrt();
        let places = |streets: &[Street], across: &str| -> Result<Vec<i64>, Error> {
            if streets.len() < 2 {
                return Err(fault(format!(
                    "the sloped grid has fewer than two streets running {across}"
                )));
            }
            let place = |street: &Street| round_div(i128::from(street.at) * 1000, long) as i64;
            let places: Vec<i64> = streets.iter().map(place).collect();
            for (streets, places) in streets.windows(2).zip(places.windows(2)) {
                let apart = i128::from(places[1] - places[0]) * long / 1000;
                let half = |street: &Street| i128::from(street.width.div_ceil(2));
                if apart <= half(&streets[0]) + half(&streets[1]) {
                    return Err(fault(format!(
                        "the streets `{}` and `{}` of the sloped grid are not in order with room for a \
                         block between them",
                        streets[0].id, streets[1].id
                    )));
                }
            }
            Ok(places)
        };
        Ok(Self {
            origin: grid.origin,
            step: (a, b),
            long,
            places: [places(&grid.north, "north")?, places(&grid.east, "east")?],
        })
    }

    /// Where the street running north `i` crosses that running east `j`.
    fn point(&self, i: usize, j: usize) -> Result<Point, Error> {
        let (along, across) = (self.places[0][i], self.places[1][j]);
        let part = |from: i32, by: [i64; 2]| {
            let by = i128::from(along) * i128::from(by[0]) + i128::from(across) * i128::from(by[1]);
            i32::try_from(i128::from(from) + by).ok()
        };
        let (dx, dy) = self.step;
        let x = part(self.origin.x, [dx, -dy]);
        let y = part(self.origin.y, [dy, dx]);
        let point = x.zip(y).map(|(x, y)| Point::new(x, y));
        point
            .filter(|point| point.is_within_limit())
            .ok_or_else(beyond)
    }

    /// The middle of the ground between the streets of `grid` round the block in the column `i` and the row
    /// `j`, clear of their widths.
    fn middle(&self, grid: &SlopedGrid, i: usize, j: usize) -> Result<Point, Error> {
        // Twice how far it is from the origin along the streets that the pair `streets` cross, in
        // thousandths of a decimetre.
        let twice = |streets: &[Street], places: &[i64]| {
            let half = |street: &Street| i128::from(street.width.div_ceil(2));
            let ground = half(&streets[0]) - half(&streets[1]);
            i128::from(places[0] + places[1]) * self.long + 1000 * ground
        };
        let along = twice(&grid.north[i..=i + 1], &self.places[0][i..=i + 1]);
        let across = twice(&grid.east[j..=j + 1], &self.places[1][j..=j + 1]);
        let (dx, dy) = (i128::from(self.step.0), i128::from(self.step.1));
        let x = round_div(along * dx - across * dy, 2 * self.long);
        let y = round_div(along * dy + across * dx, 2 * self.long);
        checked(i128::from(self.origin.x) + x, i128::from(self.origin.y) + y).ok_or_else(beyond)
    }

    /// Whether each block of `grid` is kept, by its column and row.
    fn kept(&self, grid: &SlopedGrid) -> Result<Vec<Vec<bool>>, Error> {
        if let Some(outline) = &grid.outline
            && check_ring(outline).is_err()
        {
            return Err(fault(
                "the outline of the sloped grid is not a simple ring, counter-clockwise",
            ));
        }
        let is_kept = |i: usize, j: usize| -> Result<bool, Error> {
            let Some(outline) = &grid.outline else {
                return Ok(true);
            };
            let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let ring = corners.into_iter().map(|(i, j)| self.point(i, j));
            Ok(ring_contains(
                outline,
                &ring.collect::<Result<Vec<_>, _>>()?,
            ))
        };
        let rows = self.places[1].len() - 1;
        (0..self.places[0].len() - 1)
            .map(|i| (0..rows).map(|j| is_kept(i, j)).collect())
            .collect()
    }
}
