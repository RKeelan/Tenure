//! Objects and patches of ground, which are added to a town's works.

use tenure_buildings::catalogue::Vector;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, anticlockwise, cut, left, overlap, shift, sub, triangles, unit,
};
use tenure_town::town::{Area, Object, Work};

use crate::{MOST_CORNERS, check_outline, faulty};

/// The most pieces that ponds can cut a patch into
const MOST_PIECES: usize = 10_000;

/// Adds outdoor works to a list.
#[derive(Debug)]
pub struct Outdoors<'a> {
    works: &'a mut Vec<Work>,
    /// The number of works that come before those in the list, whose numbers follow it
    count: usize,
    /// Patches of ground have openings for these.
    ponds: &'a [Vec<Point>],
}

/// How an object stands
#[derive(Clone, Debug, PartialEq)]
pub struct Stance {
    /// The direction that its right is in
    pub axis: Point,
    pub scale: Option<Vector>,
    pub height: f64,
    /// The group whose market days it is out on, if it isn't always out
    pub market: Option<String>,
}

impl Default for Stance {
    /// On level ground, facing south, at its own size
    fn default() -> Self {
        Self {
            axis: [1.0, 0.0],
            scale: None,
            height: 0.0,
            market: None,
        }
    }
}

impl<'a> Outdoors<'a> {
    pub fn new(works: &'a mut Vec<Work>, count: usize, ponds: &'a [Vec<Point>]) -> Self {
        Self {
            works,
            count,
            ponds,
        }
    }

    fn id(&self, name: &str) -> String {
        format!("{name}-{}", self.count + self.works.len())
    }

    /// Adds a part of the tileset.
    pub fn place(&mut self, part: &str, at: Point, stance: Stance) {
        self.works.push(Work::Object(Object {
            id: self.id(part),
            kind: "decoration".to_owned(),
            position: [at[0], at[1], stance.height],
            axis: stance.axis,
            part: Some(part.to_owned()),
            market: stance.market,
            scale: stance.scale,
            length: 0.0,
            width: 0.0,
        }));
    }

    /// Adds a patch of ground, in pieces if there are ponds in it.
    pub fn patch(&mut self, kind: &str, ring: &[Point], height: f64) -> Result<(), Failure> {
        for piece in self.dry(ring)? {
            self.works.push(Work::Area(Area {
                id: self.id(kind),
                kind: kind.to_owned(),
                ring: piece,
                height,
                banks: false,
            }));
        }
        Ok(())
    }

    /// Adds a strip of bare earth between two points.
    pub fn strip(&mut self, a: Point, b: Point, width: f64, height: f64) -> Result<(), Failure> {
        self.patch("earth", &corridor(a, b, width), height)
    }

    /// The pieces of a ring that aren't in a pond
    fn dry(&self, ring: &[Point]) -> Result<Vec<Vec<Point>>, Failure> {
        check_outline(ring)?;
        let mut holes = Vec::new();
        let mut corners = 0;
        for pond in self.ponds {
            check_outline(pond)?;
            if overlap(pond, ring) {
                corners += pond.len();
                if corners > MOST_CORNERS {
                    return Err(faulty("Too many corners of ponds in a patch"));
                }
                holes.extend(divide(pond));
            }
        }
        if corners == 0 {
            return Ok(vec![ring.to_vec()]);
        }
        let mut pieces = divide(ring);
        for hole in &holes {
            let mut next = Vec::new();
            for piece in pieces {
                next.extend(cut(&[piece], hole));
                if next.len() > MOST_PIECES {
                    return Err(faulty("Too many pieces of a patch"));
                }
            }
            pieces = next;
        }
        Ok(pieces)
    }
}

/// A ring in triangles, all anticlockwise
fn divide(ring: &[Point]) -> Vec<Vec<Point>> {
    let corners = triangles(ring).into_iter();
    corners
        .map(|corners| anticlockwise(&corners.map(|i| ring[i])))
        .collect()
}

/// The strip between two points. It has no direction, and so no corners that are numbers, if they are
/// one point.
pub fn corridor(a: Point, b: Point, width: f64) -> [Point; 4] {
    let n = left(unit(sub(b, a)));
    [
        shift(a, n, -width / 2.0),
        shift(b, n, -width / 2.0),
        shift(b, n, width / 2.0),
        shift(a, n, width / 2.0),
    ]
}
