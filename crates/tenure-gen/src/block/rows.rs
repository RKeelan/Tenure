//! Cutting a block into rows of lots along its streets, and the rows into lots.
//!
//! Every cut is a change of a [`Partition`], which stays a division of the block whatever is tried.
//! The rules here only choose which cuts to try, and what to do with a piece that no cut makes into a
//! lot.

use std::cmp::Reverse;

use tenure_core::geom::{
    Location, Orientation, Point, SegmentIntersection, locate, orient, segment_intersection,
    squared_distance, squared_distance_to_segment, twice_area,
};
use tenure_core::layers::position::Side;
use tenure_core::random::Stream;

use super::listed::{AS_DEEP, List};
use super::lot::{Lot, is_buildable};
use super::partition::{Partition, straightened};
use super::shape::{cross, dot, edges, is_gentle, left, length, moved, shoot, unit};
use super::{Kind, Report, What};
use crate::line::{Line, Vector, between, checked};
use crate::strip::{LEAST_SIZE, LONGEST_STEP, nearest_step};

/// The least depth of a row, in decimetres.
const LEAST_ROW: u32 = 60;

/// The least depth of the open ground in the middle of a block, in decimetres. Where rows would leave
/// less, they take it.
const LEAST_MIDDLE: u32 = 100;

/// The least area of the open ground in the middle of a block, in square decimetres.
const LEAST_GARDEN: i128 = 10_000;

/// The width of the passage from a street to the open ground in the middle of a block, in decimetres.
pub(super) const PASSAGE: u32 = 30;

/// The least width of the inner end of a passage, in decimetres.
const PASSAGE_END: u64 = 20;

/// The least distance between a corner and another point on the same edge, in decimetres. A nearer
/// point moves to the corner.
pub(super) const CORNER: u32 = 5;

/// How far to either side of its place the side of a lot is tried, in decimetres.
const NUDGES: [i64; 7] = [0, 10, -10, 20, -20, 35, -35];

/// How far from its place the side of a lot moves to a point at which the street bends away from the
/// lots, in decimetres.
const BEND_REACH: u32 = 25;

/// The same where the lots are listed, and must stay about as wide as they are described.
const LISTED_BEND_REACH: u32 = 10;

/// What a piece of a block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Use {
    /// Ground that no row has taken.
    Ground,
    /// A row along a side of the block, not divided into lots, and its place among the rows of the
    /// list, if the block is cut from one.
    Row { side: usize, listed: usize },
    /// A lot of a row along a side of the block.
    Lot {
        side: usize,
        kind: usize,
        depth: u32,
    },
    /// Open ground.
    Open,
}

/// The quarters of a front at which the depth of the ground behind it is measured.
const SAMPLES: [u32; 3] = [1, 2, 3];

impl Partition<'_> {
    /// The path that divides the piece `n` at the distance `at` along its front `front`, whose line is
    /// `line`: back from the street in whole-number steps, as square to it as they can be, to the far
    /// edge of the piece. The last part of it, shorter than about two steps, leads to the nearest
    /// whole point to that edge.
    pub(super) fn path_back(
        &self,
        n: usize,
        front: &[Point],
        line: &Line,
        at: u32,
    ) -> Option<Vec<Point>> {
        let from = line.beside(at, Side::Centre, 0)?;
        let near = |p: &&Point| squared_distance_to_segment(**p, from, from).is_within(CORNER);
        let from = front.iter().find(near).copied().unwrap_or(from);
        let (x, y) = line.heading(at);
        let (x, y) = nearest_step((-y, x), LONGEST_STEP);
        let step = (i128::from(x), i128::from(y));
        let piece = &self.pieces[n];
        let hit = shoot(piece, from, step)?;
        let (times, over) = hit.times;
        if times % over == 0 {
            return Some(vec![from, hit.at]);
        }
        let mut steps = times / over;
        // The point at the last step keeps 3 dm from the edge.
        let rest = times - steps * over;
        if rest * rest * dot(step, step) < 9 * over * over {
            steps -= 1;
        }
        let mut path = vec![from];
        if steps > 0 {
            path.push(checked(
                i128::from(from.x) + step.0 * steps,
                i128::from(from.y) + step.1 * steps,
            )?);
        }
        path.push(at_corner(piece, hit.at));
        Some(path)
    }
}

/// The corner of `ring` that is within [`CORNER`] of `p`, or `p` if none is.
fn at_corner(ring: &[Point], p: Point) -> Point {
    let near = |q: &Point| squared_distance_to_segment(*q, p, p).is_within(CORNER);
    let corners = ring.iter().copied().filter(near);
    corners
        .min_by_key(|&q| (squared_distance(p, q), q))
        .unwrap_or(p)
}

/// The ends of the longest edge of the line `front`.
fn longest_edge(front: &[Point]) -> Option<(Point, Point)> {
    front
        .windows(2)
        .map(|w| (w[0], w[1]))
        .max_by_key(|&(a, b)| (squared_distance(a, b), Reverse(a)))
}

/// The part of the line `line` from the distance `from` along it to the distance `to`.
pub(super) fn part_of(line: &Line, from: u32, to: u32) -> Option<Vec<Point>> {
    let mut part = vec![line.beside(from, Side::Centre, 0)?];
    for bend in line.bends(from, to) {
        part.push(line.beside(bend, Side::Centre, 0)?);
    }
    part.push(line.beside(to, Side::Centre, 0)?);
    Some(part)
}

/// Twice the area of a row `long` and `deep`, with room for its ends to slant.
fn twice_room(long: u32, deep: u32) -> i128 {
    let (long, deep) = (i128::from(long), i128::from(deep));
    4 * (long * deep + deep * deep)
}

/// Whether the ground within `ring` is broad enough to be open ground of its own.
fn is_broad(ring: &[Point]) -> bool {
    let round: u64 = edges(ring)
        .map(|(a, b)| squared_distance(a, b).isqrt())
        .sum();
    let twice = twice_area(ring);
    // A square of the least depth has four times its area for its depth and its perimeter.
    twice >= 2 * LEAST_GARDEN && 2 * twice >= i128::from(LEAST_ROW) * i128::from(round)
}

/// The cutting of a block.
pub(super) struct Cutter<'a, 's> {
    pub(super) partition: Partition<'a>,
    /// What each piece is.
    pub(super) uses: Vec<Use>,
    mix: &'s [Kind],
    /// The lots that it is cut into in place of a mix, if they are listed.
    pub(super) list: Option<List<'s>>,
    stream: &'s mut Stream,
    pub(super) reports: Vec<Report>,
}

impl<'a, 's> Cutter<'a, 's> {
    pub(super) fn new(partition: Partition<'a>, mix: &'s [Kind], stream: &'s mut Stream) -> Self {
        Self {
            uses: vec![Use::Ground; partition.pieces.len()],
            partition,
            mix,
            list: None,
            stream,
            reports: Vec::new(),
        }
    }

    /// Cuts the block, and gives its lots.
    pub(super) fn cut(&mut self) -> Vec<Lot> {
        // Without a mix or a list there is nothing to cut it into.
        if !self.mix.is_empty() || self.list.is_some() {
            for side in self.sides() {
                self.row(side);
            }
            self.leftovers();
            for n in 0..self.uses.len() {
                if let Use::Row { side, listed } = self.uses[n] {
                    self.lots(n, side, listed);
                }
            }
            self.mend();
            self.set_back();
        }
        let has_lots = self.uses.iter().any(|of| matches!(of, Use::Lot { .. }));
        if !has_lots || !self.reach_streets() {
            // Nothing can be built on any part of it, or some part cannot be reached.
            // It starts again from the ring as it was given, which the cuts can have moved.
            let ring = straightened(&self.partition.given, &[]);
            if let Some(whole) = Partition::whole(&ring, self.partition.streets) {
                self.partition = whole;
                self.uses = vec![Use::Open];
            }
            self.reports.clear();
            self.report(What::Whole, 0);
        } else {
            self.report_sides();
        }
        (0..self.uses.len())
            .map(|n| {
                let (side, kind) = match self.uses[n] {
                    Use::Lot { side, kind, .. } => (Some(side), Some(kind)),
                    _ => (None, None),
                };
                let front = match side {
                    Some(_) => self.partition.front(n, side),
                    None => self.partition.front_of_open(n),
                };
                let streets = self.partition.streets;
                Lot::new(&self.partition.pieces[n], front, streets, kind)
            })
            .collect()
    }

    fn report(&mut self, what: What, n: usize) {
        if let Some(&at) = self.partition.pieces[n].first() {
            self.reports.push(Report { what, at });
        }
    }

    /// Reports each side along a street that no lot was cut for, unless it is too short for one.
    fn report_sides(&mut self) {
        for (side, front) in self.partition.front_sides() {
            let long: u64 = front
                .iter()
                .map(|&(a, b)| squared_distance(a, b).isqrt())
                .sum();
            let has_lot = |of: &Use| matches!(of, Use::Lot { side: along, .. } if *along == side);
            if long >= u64::from(LEAST_SIZE) && !self.uses.iter().any(has_lot) {
                self.reports.push(Report {
                    what: What::NoRow,
                    at: front[0].0,
                });
            }
        }
    }

    /// Joins the piece `b` to the piece `a`, which stays what it is, if they share an unbroken stretch
    /// of edge.
    fn merge(&mut self, a: usize, b: usize) -> bool {
        let is_merged = self.partition.merge(a, b);
        if is_merged {
            self.uses.remove(b);
        }
        is_merged
    }

    /// The sides of the block that lie along a street, that with the widest street first, and of
    /// those with streets as wide, the longest first. The street of a side with several is the one that
    /// it is beside for the longest.
    fn sides(&self) -> Vec<usize> {
        let mut sides: Vec<(u32, u64, usize)> = self
            .partition
            .front_sides()
            .into_iter()
            .map(|(side, front)| {
                let long = |&(a, b): &(Point, Point)| squared_distance(a, b).isqrt();
                let width = self.partition.width_beside(&front);
                (width, front.iter().map(long).sum(), side)
            })
            .collect();
        sides.sort_by_key(|&(width, long, side)| (Reverse((width, long)), side));
        sides.into_iter().map(|(_, _, side)| side).collect()
    }

    /// Draws a kind of lot from the mix, by weight, and the width and depth of one.
    fn draw(&mut self) -> (usize, u32, u32) {
        let total: u64 = self.mix.iter().map(|kind| u64::from(kind.weight)).sum();
        let mut left = self.stream.below(total.max(1));
        let mut drawn = 0;
        for (n, kind) in self.mix.iter().enumerate() {
            if left < u64::from(kind.weight) {
                drawn = n;
                break;
            }
            left -= u64::from(kind.weight);
        }
        let mut within = |(least, most): (u32, u32)| {
            let range = u64::from(most.saturating_sub(least)) + 1;
            least.saturating_add(self.stream.below(range) as u32)
        };
        let kind = self.mix[drawn];
        let (width, depth) = (within(kind.width), within(kind.depth));
        (drawn, width.max(LEAST_SIZE), depth.max(LEAST_SIZE))
    }

    /// Cuts a row off the ground along each stretch of the side `side` that is still open.
    fn row(&mut self, side: usize) {
        let mut tried: Vec<(Point, Point)> = Vec::new();
        loop {
            let ground = (0..self.uses.len()).filter(|&n| self.uses[n] == Use::Ground);
            let next = ground
                .flat_map(|n| {
                    let fronts = self.partition.fronts(n).into_iter();
                    fronts
                        .filter(move |&(of, _)| of == side)
                        .map(move |(_, front)| (n, front))
                })
                .find_map(|(n, front)| {
                    let edge = longest_edge(&front)?;
                    (!tried.contains(&edge)).then_some((n, front, edge))
                });
            let Some((n, front, edge)) = next else {
                return;
            };
            tried.push(edge);
            self.row_along(n, side, &front);
        }
    }

    /// The depth of the ground of the piece `n` behind the front with the line `line`, and whether a
    /// street is on its far side: the middle one of three measures.
    pub(super) fn room(&self, n: usize, line: &Line) -> Option<(u32, bool)> {
        let piece = &self.partition.pieces[n];
        let all: Vec<(Point, Point)> = edges(piece).collect();
        let mut rooms: Vec<(u32, bool)> = SAMPLES
            .iter()
            .filter_map(|&quarter| {
                let at = line.length() / 4 * quarter;
                let from = line.beside(at, Side::Centre, 0)?;
                let (x, y) = line.heading(at);
                let hit = shoot(piece, from, left((i128::from(x), i128::from(y))))?;
                let (a, b) = all[hit.edge];
                let is_street = self.partition.front_side(a, b).is_some();
                Some((length(between(from, hit.at)), is_street))
            })
            .collect();
        rooms.sort_unstable();
        rooms.get(rooms.len() / 2).copied()
    }

    /// Cuts a row off the piece `n` along its front `front`, on the side `side`. Nothing changes if
    /// there is no way to.
    fn row_along(&mut self, n: usize, side: usize, front: &[Point]) {
        let Some(line) = Line::new(front).filter(|line| line.length() >= LEAST_SIZE) else {
            return;
        };
        if self.list.is_some() {
            self.listed_row(n, side, front, &line);
        } else if let Some(room) = self.room(n, &line) {
            // The deepest of a few lots, since the shallower ones can give up ground behind them.
            let drawn = (0..3).map(|_| self.draw().2).max().unwrap_or(LEAST_ROW);
            self.row_of_depth(n, side, front, drawn, room);
        }
    }

    /// Cuts a row `drawn` deep off the piece `n` along `front`, on the side `side`, and gives whether
    /// there is a way to. The ground there is `room` deep, and `is_street` says that room is left for a
    /// row along a street on its far side.
    pub(super) fn row_of_depth(
        &mut self,
        n: usize,
        side: usize,
        front: &[Point],
        drawn: u32,
        (room, is_street): (u32, bool),
    ) -> bool {
        let (Some(line), Some(edge)) = (Line::new(front), longest_edge(front)) else {
            return false;
        };
        let drawn = drawn.max(LEAST_ROW);
        // Whether the lots are listed with a depth, which a row has if it leaves room for another.
        let is_listed = self.list.is_some() && drawn < AS_DEEP;
        let takes_all = if is_street {
            room < 2 * LEAST_ROW
        } else {
            room < drawn.saturating_add(LEAST_MIDDLE)
        };
        if takes_all {
            let is_cut = self.whole_row(n, side, front, &line, edge, room);
            if is_cut && is_listed && room < drawn {
                let row = self.uses.iter().position(|&of| of == self.as_row(side));
                self.report(What::Shallower, row.unwrap_or(n));
            }
            return is_cut;
        }
        let least = if is_listed {
            drawn.saturating_add(LEAST_ROW)
        } else {
            drawn.saturating_mul(2).saturating_add(LEAST_MIDDLE)
        };
        let depth = if is_street && room < least {
            room / 2
        } else {
            drawn
        };
        let long = line.length();
        let shorter = [(long / 6, long - long / 6), (long / 3, long - long / 3)];
        // Lots that are listed do not give way to a shorter row.
        let shorter = shorter.iter().filter(|_| self.list.is_none());
        let shorter = shorter.map(|&(from, to)| part_of(&line, from, to));
        let parts: Vec<_> = std::iter::once(Some(front.to_vec()))
            .chain(shorter)
            .collect();
        for (shortened, part) in parts.into_iter().enumerate() {
            let Some(part) = part else { continue };
            for quarters in [4, 3, 2] {
                let deep = depth / 4 * quarters;
                if deep < LEAST_ROW {
                    break;
                }
                for detail in [Detail::All, Detail::Ends] {
                    if !self.cut_row(n, side, &part, deep, detail, shortened > 0) {
                        continue;
                    }
                    if shortened > 0 {
                        self.report(What::Shortened, n);
                    } else if quarters < 4 || (is_listed && depth < drawn) {
                        self.report(What::Shallower, n);
                    }
                    return true;
                }
            }
        }
        false
    }

    /// The use of a new row along the side `side`.
    fn as_row(&self, side: usize) -> Use {
        let listed = self.list.as_ref().map_or(0, |list| list.rows.len());
        Use::Row { side, listed }
    }

    /// Takes the whole of the ground behind the front `front` of the piece `n` as a row, up to a side
    /// at each end of the front that is not at a corner of the block. It gives whether it does.
    fn whole_row(
        &mut self,
        n: usize,
        side: usize,
        front: &[Point],
        line: &Line,
        edge: (Point, Point),
        room: u32,
    ) -> bool {
        let mut next = self.partition.clone();
        let mut at = n;
        for (at_start, offset) in [(true, 0), (false, line.length())] {
            if meets_corner(&next.pieces[at], front, at_start) {
                continue;
            }
            let Some(path) = next.path_back(at, front, line, offset) else {
                continue;
            };
            if let Some(new) = next.split(at, &path) {
                // The new piece is on the left of the path, where the front starts.
                let row = if at_start { at } else { new };
                at = next.piece_on(edge.0, edge.1).unwrap_or(row);
            }
        }
        let is_row = twice_area(&next.pieces[at]) <= twice_room(line.length(), room);
        if is_row {
            self.partition = next;
            self.uses.resize(self.partition.pieces.len(), Use::Ground);
            self.uses[at] = self.as_row(side);
        }
        is_row
    }

    /// Cuts the row `deep` along `front` off the piece `n`, if that leaves the row a front and no more
    /// ground than a row that deep has. `is_part` says that both ends of `front` are part-way along
    /// the front of the piece.
    fn cut_row(
        &mut self,
        n: usize,
        side: usize,
        front: &[Point],
        deep: u32,
        detail: Detail,
        is_part: bool,
    ) -> bool {
        let piece = &self.partition.pieces[n];
        let Some(path) = rear(piece, front, deep, detail, is_part) else {
            return false;
        };
        let mut next = self.partition.clone();
        // The path runs the way the front does, with the row on its right.
        let Some(rest) = next.split(n, &path) else {
            return false;
        };
        let long = Line::new(front).map_or(0, |line| line.length());
        let has_front = |n: usize| next.fronts(n).iter().any(|&(of, _)| of == side);
        if !has_front(n) || twice_area(&next.pieces[n]) > twice_room(long, deep) {
            return false;
        }
        debug_assert_eq!(rest, self.uses.len());
        self.partition = next;
        self.uses[n] = self.as_row(side);
        self.uses.push(Use::Ground);
        true
    }

    /// Settles what becomes of the ground that no row has taken: it is a row if it has a front and is
    /// about as deep as one; open ground if it is broad enough; and otherwise part of the row that it
    /// shares the most edge with. Where the lots are listed they have all their rows already.
    fn leftovers(&mut self) {
        while let Some(n) = self.uses.iter().position(|&of| of == Use::Ground) {
            let front = self.partition.longest_front(n, None);
            let piece = &self.partition.pieces[n];
            let long = Line::new(&front).map_or(0, |line| line.length());
            let deepest = self.mix.iter().map(|kind| kind.depth.1).max();
            let deepest = deepest.unwrap_or_default().max(LEAST_ROW);
            let is_row = self.list.is_none()
                && long >= LEAST_SIZE
                && twice_area(piece) >= i128::from(long) * i128::from(LEAST_ROW)
                && twice_area(piece) <= twice_room(long, deepest.saturating_add(LEAST_MIDDLE));
            let side = longest_edge(&front).and_then(|(a, b)| self.partition.front_side(a, b));
            if let Some(side) = side.filter(|_| is_row) {
                self.uses[n] = self.as_row(side);
                continue;
            }
            if is_broad(piece) {
                self.uses[n] = Use::Open;
                if long >= LEAST_SIZE {
                    // It takes up some of a street that a row should have.
                    self.report(What::Open, n);
                }
                continue;
            }
            let mut rows = self.beside(n, |of| matches!(of, Use::Row { .. }));
            rows.extend(self.beside(n, |of| matches!(of, Use::Ground | Use::Open)));
            let at = self.partition.pieces[n][0];
            if rows.into_iter().any(|row| self.merge(row, n)) {
                self.reports.push(Report {
                    what: What::Joined,
                    at,
                });
            } else {
                self.uses[n] = Use::Open;
                self.report(What::Open, n);
            }
        }
    }

    /// The pieces beside the piece `n` whose use `is_wanted` accepts, that with the longest shared edge
    /// first.
    fn beside(&self, n: usize, is_wanted: impl Fn(Use) -> bool) -> Vec<usize> {
        let wanted = (0..self.uses.len()).filter(|&m| m != n && is_wanted(self.uses[m]));
        let mut beside: Vec<(u64, usize)> = wanted
            .map(|m| (self.partition.shared(n, m), m))
            .filter(|&(shared, _)| shared > 0)
            .collect();
        beside.sort_by_key(|&(shared, m)| (Reverse(shared), m));
        beside.into_iter().map(|(_, m)| m).collect()
    }

    /// Draws lots to fill a front `long`: the place along it at which each ends, and its kind and
    /// depth.
    fn drawn_lots(&mut self, long: u32) -> Vec<(u32, usize, u32)> {
        let mut drawn = Vec::new();
        let mut sum = 0;
        while sum < u64::from(long) {
            let (kind, width, depth) = self.draw();
            let over = (sum + u64::from(width)).saturating_sub(u64::from(long));
            // One that would be mostly past the end is left out, and the others are wider.
            if over > u64::from(width / 2) && !drawn.is_empty() {
                break;
            }
            sum += u64::from(width);
            drawn.push((sum, kind, depth));
        }
        drawn
            .into_iter()
            .map(|(end, kind, depth)| {
                let end = (end * u64::from(long) + sum / 2) / sum.max(1);
                (end as u32, kind, depth)
            })
            .collect()
    }

    /// Divides the row `n` along the side `side` into lots, which are those of the row `listed` of the
    /// list if there is one.
    fn lots(&mut self, n: usize, side: usize, listed: usize) {
        let front = self.partition.longest_front(n, Some(side));
        let Some(line) = Line::new(&front) else {
            self.uses[n] = Use::Open;
            self.report(What::Open, n);
            return;
        };
        let long = line.length();
        let drawn = match &self.list {
            Some(list) => list.lots(listed, long),
            None => self.drawn_lots(long),
        };
        // Where the front bends inwards, so that a lot across it would have a hollow front.
        let vertices: Vec<u32> = line.bends(0, long).collect();
        let bends: Vec<u32> = front
            .windows(3)
            .zip(vertices)
            .filter(|(w, _)| orient(w[0], w[1], w[2]) == Orientation::Clockwise)
            .map(|(_, offset)| offset)
            .collect();
        let reach = match self.list {
            Some(_) => LISTED_BEND_REACH,
            None => BEND_REACH,
        };
        let (mut start, mut last) = (0, None);
        for (i, &(end, kind, depth)) in drawn.iter().enumerate() {
            last = Some((kind, depth));
            if i + 1 == drawn.len() {
                break;
            }
            let near = bends.iter().filter(|&&bend| bend.abs_diff(end) <= reach);
            let mut places: Vec<u32> = near.copied().collect();
            places.sort_by_key(|bend| bend.abs_diff(end));
            places.extend(
                NUDGES
                    .iter()
                    .filter_map(|&nudge| u32::try_from(i64::from(end) + nudge).ok()),
            );
            let cut = places.into_iter().find_map(|at| {
                let fits = at >= start + LEAST_SIZE && at + LEAST_SIZE <= long;
                let is_last = i + 2 == drawn.len();
                let next = fits.then(|| self.lot_cut(n, side, &front, &line, at, is_last))??;
                Some((next, at))
            });
            let Some((next, at)) = cut else {
                self.report(What::Joined, n);
                continue;
            };
            self.partition = next;
            // The new piece is on the left of the path back from the street, where the front starts.
            self.uses.push(Use::Lot { side, kind, depth });
            start = at;
        }
        if let Some((kind, depth)) = last {
            self.uses[n] = Use::Lot { side, kind, depth };
        }
    }

    /// The block with a lot cut off the start of the row `n` at the distance `at` along its front as it
    /// was, `front`, whose line is `line`. It is `None` if the lot would have no room for a building, or
    /// if the rest would not, when that `is_last`, or if either would have no frontage.
    fn lot_cut(
        &self,
        n: usize,
        side: usize,
        front: &[Point],
        line: &Line,
        at: u32,
        is_last: bool,
    ) -> Option<Partition<'a>> {
        let mut next = self.partition.clone();
        let path = next.path_back(n, front, line, at)?;
        let new = next.split(n, &path)?;
        let is_right = |m: usize, needs_room: bool| {
            let front = next.longest_front(m, Some(side));
            !front.is_empty()
                && next.is_on_street(m)
                && (!needs_room || is_buildable(&next.pieces[m], &front))
        };
        (is_right(new, true) && is_right(n, is_last)).then_some(next)
    }

    /// Joins each lot that has no frontage, or no room for a building, to one beside it that has both
    /// then, or leaves it as open ground.
    fn mend(&mut self) {
        let is_right = |cutter: &Self, n: usize| {
            let front = cutter.partition.front(n, None);
            cutter.partition.is_on_street(n) && is_buildable(&cutter.partition.pieces[n], &front)
        };
        while let Some(n) = (0..self.uses.len())
            .find(|&n| matches!(self.uses[n], Use::Lot { .. }) && !is_right(self, n))
        {
            let at = self.partition.pieces[n][0];
            let lots = self.beside(n, |of| matches!(of, Use::Lot { .. }));
            let joined = lots.into_iter().any(|m| {
                let before = (self.partition.clone(), self.uses.clone());
                if self.merge(m, n) && is_right(self, if n < m { m - 1 } else { m }) {
                    return true;
                }
                (self.partition, self.uses) = before;
                false
            });
            if joined {
                self.reports.push(Report {
                    what: What::Joined,
                    at,
                });
            } else {
                self.uses[n] = Use::Open;
                self.report(What::Open, n);
            }
        }
    }

    /// Gives the ground behind each lot that is deeper than it was drawn to the open ground there, if
    /// there is some. Ground along a street, as behind a lot at a corner, stays with the lot.
    fn set_back(&mut self) {
        for n in 0..self.uses.len() {
            let Use::Lot { side, depth, .. } = self.uses[n] else {
                continue;
            };
            let Some(&open) = self.beside(n, |of| of == Use::Open).first() else {
                continue;
            };
            let front = self.partition.front(n, Some(side));
            let path = super::lot::line_across(&self.partition.pieces[n], &front, depth);
            let Some(path) = path else { continue };
            let mut next = self.partition.clone();
            // The path runs from the end of the front to its start, with the lot on its left.
            let Some(new) = next.split(n, &path) else {
                continue;
            };
            next.pieces.swap(n, new);
            // The ground behind is the last piece, so joining it moves no other.
            if next.fronts(new).is_empty()
                && is_buildable(&next.pieces[n], &front)
                && next.is_on_street(n)
                && next.pieces[n].contains(&front[0])
                && next.merge(open, new)
            {
                self.partition = next;
            }
        }
    }

    /// Gives every piece that is on no street a way to one: a passage along the side of a lot beside
    /// it, or, if no lot can spare one, that lot itself, which it is joined to. Ground with no such lot
    /// beside it is joined to the open ground there. It gives whether every piece has frontage in the
    /// end.
    fn reach_streets(&mut self) -> bool {
        while let Some(n) = (0..self.uses.len()).find(|&n| !self.partition.is_on_street(n)) {
            let mut lots = self.beside(n, |of| matches!(of, Use::Lot { .. }));
            // The widest can best spare a passage, and one at a corner would have it along a street.
            lots.sort_by_cached_key(|&m| {
                let front = Line::new(&self.partition.longest_front(m, None));
                let long = front.map_or(0, |front| front.length());
                (self.partition.fronts(m).len(), Reverse(long), m)
            });
            let next = lots
                .iter()
                .find_map(|&m| Some((m, self.with_passage(n, m)?)));
            if let Some((m, next)) = next {
                if let (Some(list), Use::Lot { kind, .. }) = (&mut self.list, self.uses[m]) {
                    list.passed.push(kind);
                }
                self.partition = next;
                continue;
            }
            let at = self.partition.pieces[n][0];
            let is_joined = lots.into_iter().any(|m| {
                let before = (self.partition.clone(), self.uses.clone());
                if self.merge(m, n) {
                    let m = if n < m { m - 1 } else { m };
                    let front = self.partition.front(m, None);
                    if is_buildable(&self.partition.pieces[m], &front)
                        && self.partition.is_on_street(m)
                    {
                        return true;
                    }
                }
                (self.partition, self.uses) = before;
                false
            });
            let is_joined = is_joined || {
                let open = self.beside(n, |of| of == Use::Open);
                open.into_iter().any(|m| self.merge(m, n))
            };
            if !is_joined {
                return false;
            }
            self.reports.push(Report {
                what: What::Joined,
                at,
            });
        }
        true
    }

    /// The block with a passage to the piece `n` along one side of the lot `m`, if that leaves the lot
    /// room for a building and gives both frontage.
    fn with_passage(&self, n: usize, m: usize) -> Option<Partition<'a>> {
        let Use::Lot { side, .. } = self.uses[m] else {
            return None;
        };
        let front = self.partition.longest_front(m, Some(side));
        let line = Line::new(&front)?;
        let last = line.length().checked_sub(PASSAGE)?;
        [(PASSAGE, true), (last, false)]
            .into_iter()
            .find_map(|(at, at_start)| {
                let mut next = self.partition.clone();
                let path = next.path_back(m, &front, &line, at)?;
                // The new piece is at the start of the front.
                let new = next.split(m, &path)?;
                if !at_start {
                    next.pieces.swap(m, new);
                }
                // The passage is the last piece, so joining it moves no other.
                let is_right = next.shared(n, new) >= PASSAGE_END
                    && next.merge(n, new)
                    && is_buildable(&next.pieces[m], &next.front(m, Some(side)))
                    && next.is_on_street(m)
                    && next.is_on_street(n);
                is_right.then_some(next)
            })
    }
}

/// How closely the rear of a row follows its front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Detail {
    /// At each of its points.
    All,
    /// Straight between its ends.
    Ends,
}

/// Whether the piece with the ring `piece` turns in by more than 30° at the start of its front
/// `front`, or at its end.
fn meets_corner(piece: &[Point], front: &[Point], at_start: bool) -> bool {
    let n = piece.len();
    let corner = if at_start {
        front.first()
    } else {
        front.last()
    };
    let Some(i) = corner.and_then(|&corner| piece.iter().position(|&p| p == corner)) else {
        return false;
    };
    let (u, v) = (
        between(piece[(i + n - 1) % n], piece[i]),
        between(piece[i], piece[(i + 1) % n]),
    );
    cross(u, v) > 0 && !is_gentle(u, v)
}

/// The path along the rear of a row `deep` behind the front `front` of the ground `piece`, from the
/// start of the front to its end. At a corner of the ground it runs straight on to the edge there.
/// Elsewhere, and if that is too far, it comes back to the end of the front along a side in
/// whole-number steps.
fn rear(
    piece: &[Point],
    front: &[Point],
    deep: u32,
    detail: Detail,
    is_part: bool,
) -> Option<Vec<Point>> {
    let (&start, &end) = (front.first()?, front.last()?);
    let ways: Vec<Vector> = match detail {
        Detail::All => front
            .windows(2)
            .map(|w| unit(between(w[0], w[1])))
            .collect(),
        Detail::Ends => vec![unit(between(start, end))],
    };
    let (longest, _) = longest_edge(front)?;
    let by = i128::from(deep);
    let back = |p: Point, way: Vector| moved(p, left(way), by);
    let is_clear = |a: Point, b: Point| {
        locate(b, piece) == Location::Inside
            && edges(piece)
                .all(|(c, d)| segment_intersection(a, b, c, d) == SegmentIntersection::Disjoint)
    };
    // The points behind the front, each with the direction of the front on either side of it, and the
    // place among them of the one behind the middle of its longest edge.
    let mut points: Vec<(Point, Vector)> = vec![(back(start, ways[0])?, ways[0])];
    let mut middle = 0;
    let corners: &[Point] = match detail {
        Detail::All => front,
        Detail::Ends => &[start, end],
    };
    for (i, w) in corners.windows(2).enumerate() {
        if detail == Detail::Ends || w[0] == longest {
            let half = Point::new(
                w[0].x + (w[1].x - w[0].x) / 2,
                w[0].y + (w[1].y - w[0].y) / 2,
            );
            middle = points.len();
            points.push((back(half, ways[i])?, ways[i]));
        }
        let way = ways.get(i + 1).map_or(ways[i], |&next| {
            unit((ways[i].0 + next.0, ways[i].1 + next.1))
        });
        points.push((back(w[1], way)?, ways[i]));
    }
    if locate(points[middle].0, piece) != Location::Inside {
        return None;
    }
    // From the middle to each end, as many of the points as can be reached in turn.
    let reach = |towards_end: bool| {
        let mut kept: Vec<Point> = Vec::new();
        let mut last = points[middle].0;
        let mut way = points[middle].1;
        let order: Vec<usize> = if towards_end {
            (middle + 1..points.len()).collect()
        } else {
            (0..middle).rev().collect()
        };
        let mut is_whole = true;
        for i in order {
            let (p, of) = points[i];
            let forward = if towards_end { of } else { (-of.0, -of.1) };
            way = of;
            if dot(between(last, p), forward) <= 0 {
                continue;
            }
            if !is_clear(last, p) {
                is_whole = false;
                break;
            }
            kept.push(p);
            last = p;
        }
        let out = if towards_end { way } else { (-way.0, -way.1) };
        let corner = if towards_end { end } else { start };
        let furthest = 2 * deep;
        if !is_whole || (!is_part && meets_corner(piece, front, !towards_end)) {
            // Rounding can put the point behind a square corner on the edge already.
            let is_there =
                edges(piece).any(|(a, b)| squared_distance_to_segment(last, a, b).is_within(1));
            let at = if is_there {
                last
            } else {
                shoot(piece, last, out)?.at
            };
            let at = at_corner(piece, at);
            if !is_whole || length(between(last, at)) <= furthest {
                kept.push(at);
                return Some(kept);
            }
        }
        // A side from the end of the front, in place of the point behind it.
        let (x, y) = left(way);
        let (x, y) = nearest_step((x as i64, y as i64), LONGEST_STEP);
        let steps = (i64::from(deep) / i64::from((x * x + y * y).isqrt().max(1))).max(1);
        let at = checked(
            i128::from(corner.x) + i128::from(i64::from(x) * steps),
            i128::from(corner.y) + i128::from(i64::from(y) * steps),
        )?;
        kept.pop();
        kept.extend([at, corner]);
        Some(kept)
    };
    let (before, after) = (reach(false)?, reach(true)?);
    let mut path: Vec<Point> = before.into_iter().rev().collect();
    path.push(points[middle].0);
    path.extend(after);
    path.dedup();
    Some(path)
}

#[cfg(test)]
mod tests {
    use tenure_core::random::{Purpose, Seed};

    use super::super::Street;
    use super::*;

    fn points(points: &[(i32, i32)]) -> Vec<Point> {
        points.iter().map(|&(x, y)| Point::new(x, y)).collect()
    }

    /// The square whose sides are 300 dm long, with its south-west corner at `x` and `y`.
    fn square(x: i32, y: i32) -> Vec<Point> {
        points(&[(x, y), (x + 300, y), (x + 300, y + 300), (x, y + 300)])
    }

    #[test]
    fn a_lot_at_a_corner_keeps_the_ground_behind_it_along_the_other_street() {
        let ring = points(&[(0, 0), (900, 0), (900, 600), (0, 600)]);
        let street = |line| Street { line, width: 60 };
        let streets = [
            street(points(&[(-30, -30), (900, -30)])),
            street(points(&[(-30, -30), (-30, 600)])),
        ];
        // Two lots on the street along the south, and open ground behind them and beside the second.
        let open = [
            (600, 0),
            (900, 0),
            (900, 600),
            (0, 600),
            (0, 300),
            (600, 300),
        ];
        let pieces = [square(0, 0), square(300, 0), points(&open)];
        let partition = Partition::of(&ring, &pieces, &streets).unwrap();
        let side = partition.front_side(Point::new(0, 0), Point::new(300, 0));
        let lot = Use::Lot {
            side: side.unwrap(),
            kind: 0,
            depth: 200,
        };
        let mut stream = Stream::new(Seed(1), 0, 0, Purpose(20));
        let mut cutter = Cutter::new(partition, &[], &mut stream);
        cutter.uses = vec![lot, lot, Use::Open];
        cutter.set_back();
        let areas = [0, 1].map(|n| twice_area(&cutter.partition.pieces[n]) / 2);
        assert_eq!(areas, [300 * 300, 300 * 200]);
    }

    #[test]
    fn ground_beside_no_lot_is_joined_to_the_open_ground_there() {
        let ring = [
            (0, 0),
            (600, 0),
            (600, 600),
            (300, 600),
            (300, 300),
            (0, 300),
        ];
        let streets = [Street {
            line: points(&[(0, -30), (600, -30)]),
            width: 60,
        }];
        // The last piece touches the lot, the first, only at a corner.
        let pieces = [square(0, 0), square(300, 0), square(300, 300)];
        let partition = Partition::of(&points(&ring), &pieces, &streets).unwrap();
        let (&side, _) = partition.front_sides().first_key_value().unwrap();
        let mut stream = Stream::new(Seed(1), 0, 0, Purpose(20));
        let mut cutter = Cutter::new(partition, &[], &mut stream);
        let (kind, depth) = (0, 300);
        cutter.uses = vec![Use::Lot { side, kind, depth }, Use::Open, Use::Open];
        assert!(cutter.reach_streets());
        assert_eq!(cutter.uses[1..], [Use::Open]);
        assert_eq!(cutter.partition.at(Point::new(450, 450)), Some(1));
        assert_eq!(cutter.reports.len(), 1);
        assert_eq!(cutter.reports[0].what, What::Joined);
    }
}
