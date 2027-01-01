//! Objects and patches of ground, which are added to a town's works.

use tenure_buildings::catalogue::Vector;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, anticlockwise, cut, left, overlap, shift, sub, triangles, unit,
};
use tenure_town::town::{Area, Object, Work};

use crate::access::{Bounds, bounds};
use crate::effort::Effort;
use crate::tree::Tree;
use crate::{MOST_CORNERS, check_outline, faulty};

/// The most pieces that ponds can cut a patch into
const MOST_PIECES: usize = 10_000;
/// The most works that the list grows by at once. Doubling a long list would take more memory than
/// WebAssembly has.
const MOST_ADDED: usize = 2_000_000;

/// Adds outdoor works to a list.
pub struct Outdoors<'a> {
    works: &'a mut Vec<Work>,
    /// The number of works that come before those in the list, whose numbers follow it
    count: usize,
    /// Patches of ground have openings for these.
    ponds: &'a [Vec<Point>],
    by_pond: Tree,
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
            by_pond: Tree::new(ponds.iter().map(|pond| bounds(pond, 1e-3))),
        }
    }

    /// The works in the list so far
    pub(crate) fn works(&self) -> &[Work] {
        self.works
    }

    /// Removes some of the first works in the list. The numbers of later works don't change.
    pub(crate) fn remove(&mut self, places: &[usize]) {
        let mut next = places.iter().peekable();
        let mut place = 0;
        self.works.retain(|_| {
            let removed = next.next_if_eq(&&place).is_some();
            place += 1;
            !removed
        });
        self.count += places.len();
    }

    fn push(&mut self, work: Work) {
        if self.works.len() == self.works.capacity() {
            let more = self.works.len().clamp(64, MOST_ADDED);
            self.works.reserve_exact(more);
        }
        self.works.push(work);
    }

    /// The ponds that aren't apart from a box
    pub(crate) fn ponds_about(
        &self,
        area: &Bounds,
        effort: &mut Effort,
    ) -> Result<Vec<&'a [Point]>, Failure> {
        let near = effort.about(&self.by_pond, area)?.into_iter();
        Ok(near.map(|i| self.ponds[i].as_slice()).collect())
    }

    fn id(&self, name: &str) -> String {
        format!("{name}-{}", self.count as u64 + self.works.len() as u64)
    }

    /// Adds a part of the tileset.
    pub fn place(&mut self, part: &str, at: Point, stance: Stance) {
        let id = self.id(part);
        self.push(Work::Object(Object {
            id,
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

    /// Adds a patch of ground in the same way as [`patch`](Self::patch), and counts the work.
    pub(crate) fn cover(
        &mut self,
        kind: &str,
        ring: &[Point],
        height: f64,
        effort: &mut Effort,
    ) -> Result<usize, Failure> {
        check_outline(ring)?;
        let near = effort.about(&self.by_pond, &bounds(ring, 0.0))?;
        let corners = near.iter().map(|&i| self.ponds[i].len() as u64).sum();
        // Comparing a pond with the patch visits both outlines, even if no piece is cut.
        // A strip has four corners. A lot can take many strips' worth of comparisons.
        effort.compare(ring.len().div_ceil(4) as u64, corners)?;
        let pieces = self.dry(ring, &near, effort)?;
        let count = pieces.len();
        effort.add(count as u64)?;
        let points = pieces.iter().map(|piece| piece.len() as u64).sum();
        effort.hold(size_of::<Point>() as u64, points)?;
        for piece in pieces {
            let id = self.id(kind);
            self.push(Work::Area(Area {
                id,
                kind: kind.to_owned(),
                ring: piece,
                height,
                banks: false,
            }));
        }
        Ok(count)
    }

    /// Adds a patch of ground, in pieces if there are ponds in it, and gives how many there are.
    pub fn patch(&mut self, kind: &str, ring: &[Point], height: f64) -> Result<usize, Failure> {
        self.cover(kind, ring, height, &mut Effort::default())
    }

    /// Adds a strip of bare earth between two points.
    pub fn strip(&mut self, a: Point, b: Point, width: f64, height: f64) -> Result<(), Failure> {
        self.patch("earth", &corridor(a, b, width), height)?;
        Ok(())
    }

    /// The pieces of a ring that aren't in a pond
    fn dry(
        &self,
        ring: &[Point],
        near: &[usize],
        effort: &mut Effort,
    ) -> Result<Vec<Vec<Point>>, Failure> {
        let mut holes = Vec::new();
        let mut corners = 0;
        for &i in near {
            let pond = &self.ponds[i];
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
            // A later pond may cover every piece left by the earlier cuts.
            let strips = pieces.iter().map(|p| p.len().div_ceil(4) as u64).sum();
            effort.compare(strips, 1)?;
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
