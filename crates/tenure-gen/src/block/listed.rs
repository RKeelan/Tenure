//! Cutting a block into the lots of a list, each of them once.
//!
//! The rows are those that a mix would have, but the lots of a row are planned before it is cut, so
//! that it is as long and as deep as they need.

use std::collections::{BTreeMap, VecDeque};

use tenure_core::geom::{
    Location, Point, RingError, SquaredDistance, check_ring, locate, squared_distance_to_segment,
};
use tenure_core::query::nearest_offset;
use tenure_core::random::{Seed, Stream};

use super::lot::frontage;
use super::partition::{Partition, straightened};
use super::rows::{Cutter, PASSAGE, Use, part_of};
use super::shape::length;
use super::{Cut, LOTS, Street};
use crate::line::{Line, between};
use crate::strip::LEAST_SIZE;

/// The scales, in hundredths, at which the widths of the lots are tried. The first at which every lot
/// has a place is kept, so the lots are as near as they can be to the widths described.
const SCALES: [u64; 10] = [100, 105, 95, 110, 90, 115, 85, 120, 80, 125];

/// The depth of a lot that is as deep as its row, in decimetres: more than any row is.
pub(super) const AS_DEEP: u32 = 100_000;

/// A lot that a block must have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wanted<'s> {
    /// Its width, in decimetres. It is made up to a fifth narrower or up to half wider to fit its row.
    pub width: u32,
    /// Its depth, in decimetres, or `None` if it is as deep as its row.
    pub depth: Option<u32>,
    /// A point that it must hold, if it has a given place. It fronts the street nearest to there.
    pub at: Option<Point>,
    /// Streets, by their places among those of the block, one of which it must front, if it is tied to
    /// some.
    pub along: Option<&'s [usize]>,
}

/// Why a block cannot be cut into the lots of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListFault {
    /// Its ring is not one that [`cut`](super::cut) takes.
    Ring(RingError),
    /// It has no place for some of the lots, which are given by their places in the list.
    NoPlace(Vec<usize>),
}

/// Cuts the block with the ring `ring` into the lots `wanted`, each of them once, along the streets
/// `streets`. The [`kind`](super::Lot::kind) of a lot is its place in the list, and ground that no lot
/// needs is open.
///
/// The sides of the block have rows in the same order as in [`cut`](super::cut). A row has the lots with
/// a place on it, and between them those without one, in the order of the list, until it is full. A lot
/// that is tied to some streets is passed over by the rows along others, and those along its own keep
/// room for it.
///
/// # Errors
///
/// A [`ListFault`] with the lots that have no place, or what is wrong with the ring.
pub fn cut_listed(
    ring: &[Point],
    streets: &[Street],
    wanted: &[Wanted<'_>],
) -> Result<Cut, ListFault> {
    check_ring(ring).map_err(ListFault::Ring)?;
    let whole = Partition::whole(ring, streets);
    let whole = whole.ok_or(ListFault::Ring(RingError::TooFewVertices))?;
    // Nothing is drawn from it.
    let mut stream = Stream::new(Seed(0), 0, 0, LOTS);
    let mut fewest: Option<Vec<usize>> = None;
    for scale in SCALES {
        let mut wider: Vec<usize> = Vec::new();
        loop {
            let mut cutter = Cutter::new(whole.clone(), &[], &mut stream);
            cutter.list = Some(List {
                wanted,
                scale,
                wider: wider.clone(),
                passed: Vec::new(),
                queue: (0..wanted.len()).collect(),
                rows: Vec::new(),
            });
            let lots = cutter.cut();
            let misfits = cutter.misfits(wanted);
            if misfits.is_empty() {
                return Ok(Cut {
                    ring: cutter.partition.ring(),
                    lots,
                    reports: cutter.reports,
                });
            }
            // A lot that is too narrow because it gave up a passage is tried again with room for one.
            let passed = cutter.list.map(|list| list.passed).unwrap_or_default();
            let before = wider.len();
            for lot in passed {
                if misfits.contains(&lot) && !wider.contains(&lot) {
                    wider.push(lot);
                }
            }
            if fewest.as_ref().is_none_or(|few| misfits.len() < few.len()) {
                fewest = Some(misfits);
            }
            if wider.len() == before {
                break;
            }
        }
    }
    Err(ListFault::NoPlace(fewest.unwrap_or_default()))
}

/// The least width that a lot described as `width` wide can have.
fn narrowest(width: u32) -> u64 {
    (4 * u64::from(width)).div_ceil(5)
}

/// The greatest width that a lot described as `width` wide can have.
fn widest(width: u32) -> u64 {
    3 * u64::from(width) / 2
}

/// How far `at` is from the line `front`.
fn away(front: &[Point], at: Point) -> Option<SquaredDistance> {
    let edges = front.windows(2);
    edges
        .map(|w| squared_distance_to_segment(at, w[0], w[1]))
        .min()
}

/// A list of lots that is being divided between the rows of a block.
pub(super) struct List<'s> {
    wanted: &'s [Wanted<'s>],
    /// The scale of the widths, in hundredths.
    scale: u64,
    /// The lots that are planned wider by a passage to the open ground, which they give up.
    wider: Vec<usize>,
    /// The lots that have given up a passage.
    pub(super) passed: Vec<usize>,
    /// The lots that no row has yet, in order.
    queue: Vec<usize>,
    /// The lots of each row: how far along the row each ends, its place in the list, and its depth.
    pub(super) rows: Vec<Vec<(u32, usize, u32)>>,
}

impl List<'_> {
    /// The least width that the lot `lot` can be planned with, its width at the scale of the list, and
    /// the greatest.
    fn widths(&self, lot: usize) -> (u64, u64, u64) {
        let width = self.wanted[lot].width;
        let passage = if self.wider.contains(&lot) {
            u64::from(PASSAGE)
        } else {
            0
        };
        let least = narrowest(width).max(u64::from(LEAST_SIZE));
        let scaled = (u64::from(width) * self.scale / 100).max(least);
        let most = widest(width).max(least);
        (least + passage, scaled + passage, most + passage)
    }

    /// Takes lots from the start of `free` to fill the length `gap`, and gives how far along it each
    /// ends. They stop short of its end if they would have to be too wide to reach it.
    fn fill(&self, free: &mut VecDeque<usize>, gap: u64) -> Vec<(u64, usize)> {
        let mut lots = Vec::new();
        let (mut sum, mut least, mut most) = (0, 0, 0);
        while let Some(&lot) = free.front() {
            let (narrowest, width, widest) = self.widths(lot);
            let over = (sum + width).saturating_sub(gap);
            least += narrowest;
            if over > width / 2 || least > gap {
                break;
            }
            free.pop_front();
            sum += width;
            most += widest;
            lots.push((sum, lot));
        }
        let long = if gap <= most { gap } else { sum };
        for (end, _) in &mut lots {
            *end = (*end * long + sum / 2) / sum;
        }
        lots
    }

    /// The lots that a row `long` can have between those with a place on it, `placed`, in order. `here`
    /// are those that are tied to the street that the whole row is along. If there are any, there are no
    /// more of the others than leave room for them.
    fn free(&self, placed: &[(u64, usize)], long: u64, here: &[usize]) -> VecDeque<usize> {
        let is_tied = |lot: usize| self.wanted[lot].along.is_some();
        let can_be_here = |lot: usize| !is_tied(lot) || here.contains(&lot);
        let free = self.queue.iter().copied();
        let free = free.filter(|&lot| self.wanted[lot].at.is_none() && can_be_here(lot));
        let mut free: VecDeque<usize> = free.collect();
        if !here.is_empty() {
            let tied = free.iter().copied().filter(|&lot| is_tied(lot));
            let kept = placed.iter().map(|&(_, lot)| lot).chain(tied);
            let kept: u64 = kept.map(|lot| self.widths(lot).1).sum();
            let mut room = long.saturating_sub(kept);
            free.retain(|&lot| {
                let width = self.widths(lot).1;
                let fits = is_tied(lot) || width <= room;
                if !is_tied(lot) {
                    room = if fits { room - width } else { 0 };
                }
                fits
            });
        }
        free
    }

    /// The lots of a row along a front `long`: where the first starts, and where each ends. `placed`
    /// are those with a place on it, in order, each after how far along the front that is, and `free`
    /// are the others that it can have. The row ends before a gap that the lots cannot fill, and the lots
    /// after it are for another row.
    fn row(
        &self,
        placed: &[(u64, usize)],
        mut free: VecDeque<usize>,
        long: u64,
    ) -> (u64, Vec<(u64, usize)>) {
        let mut lots: Vec<(u64, usize)> = Vec::new();
        let (mut start, mut from) = (0, 0);
        for &(offset, lot) in placed {
            let (_, width, widest) = self.widths(lot);
            let width = width.min(long);
            let at = offset.saturating_sub(width / 2);
            let at = at.min(long - width).max(from);
            let before = self.fill(&mut free, at - from);
            let filled = before.last().map_or(0, |&(end, _)| end);
            let gap = at - from - filled;
            if !lots.is_empty() && gap + width > widest {
                lots.extend(before.into_iter().map(|(end, lot)| (from + end, lot)));
                return (start, lots);
            }
            // A lot takes a gap that is too small to leave.
            if lots.is_empty() && (filled > 0 || gap > width / 5) {
                start = gap;
            }
            lots.extend(
                before
                    .into_iter()
                    .map(|(end, lot)| (at - filled + end, lot)),
            );
            from = (at + width).min(long);
            lots.push((from, lot));
        }
        let after = self.fill(&mut free, long - from);
        if let Some(last) = lots.last_mut()
            && after.is_empty()
            && long - from <= self.widths(last.1).1 / 5
        {
            last.0 = long;
        }
        lots.extend(after.into_iter().map(|(end, lot)| (from + end, lot)));
        (start, lots)
    }

    /// The lots of the row `row`, which is `long` once it has been cut.
    pub(super) fn lots(&self, row: usize, long: u32) -> Vec<(u32, usize, u32)> {
        let lots = &self.rows[row];
        let planned = lots.last().map_or(1, |&(end, _, _)| u64::from(end.max(1)));
        let end_of = |end: u32| (u64::from(end) * u64::from(long) + planned / 2) / planned;
        lots.iter()
            .map(|&(end, lot, depth)| (end_of(end) as u32, lot, depth))
            .collect()
    }
}

impl Cutter<'_, '_> {
    /// Cuts a row off the piece `n` along its front `front`, on the side `side`, for the next lots of
    /// the list. `line` is the line of the front. Nothing changes if there are none, or no way to.
    pub(super) fn listed_row(&mut self, n: usize, side: usize, front: &[Point], line: &Line) {
        let Some(list) = &self.list else { return };
        let piece = &self.partition.pieces[n];
        // A side can have several stretches of street, and a lot is at the nearest to its place.
        let fronts = self.partition.fronts(n).into_iter();
        let fronts: Vec<Vec<Point>> = fronts
            .filter(|&(of, _)| of == side)
            .map(|(_, front)| front)
            .collect();
        let placed = list.queue.iter().filter_map(|&lot| {
            let at = list.wanted[lot].at?;
            let is_here = locate(at, piece) != Location::Outside
                && self.side_at(at) == Some(side)
                && fronts.iter().all(|of| away(front, at) <= away(of, at));
            let (offset, _) = nearest_offset(front, at).filter(|_| is_here)?;
            Some((offset, lot))
        });
        let mut placed: Vec<(u64, usize)> = placed.collect();
        let long = line.length();
        let here = self.tied(list, front, u64::from(long), &mut placed);
        placed.sort_unstable();
        let free = list.free(&placed, u64::from(long), &here);
        let (start, lots) = list.row(&placed, free, u64::from(long));
        let Some(&(end, _)) = lots.last() else { return };
        let (start, end) = (start as u32, end as u32);
        let part = if (start, end) == (0, long) {
            Some(front.to_vec())
        } else {
            part_of(line, start, end)
        };
        let Some(part) = part else { return };
        let Some((room, is_street)) = Line::new(&part).and_then(|line| self.room(n, &line)) else {
            return;
        };
        let depths = lots.iter().filter_map(|&(_, lot)| list.wanted[lot].depth);
        let deepest = depths.max().unwrap_or(AS_DEEP);
        // The last row leaves no room for another.
        let is_street = is_street && lots.len() < list.queue.len();
        let lots: Vec<(u32, usize, u32)> = lots
            .into_iter()
            .map(|(end, lot)| {
                let depth = list.wanted[lot].depth.unwrap_or(AS_DEEP);
                (end as u32 - start, lot, depth)
            })
            .collect();
        if self.row_of_depth(n, side, &part, deepest, (room, is_street))
            && let Some(list) = &mut self.list
        {
            list.queue
                .retain(|&lot| lots.iter().all(|&(_, of, _)| of != lot));
            list.rows.push(lots);
        }
    }

    /// The lots of `list` that are tied to a street that the whole of `front`, which is `long`, is along. Those
    /// tied to a street that is beside only a part of it are added to `placed`, in order from the start of that
    /// part, while there is room for them there.
    fn tied(
        &self,
        list: &List<'_>,
        front: &[Point],
        long: u64,
        placed: &mut Vec<(u64, usize)>,
    ) -> Vec<usize> {
        let mut here = Vec::new();
        // How far each part has been filled.
        let mut filled: BTreeMap<(u64, u64), u64> = BTreeMap::new();
        for &lot in &list.queue {
            let Wanted { along, at, .. } = list.wanted[lot];
            let Some(along) = along.filter(|_| at.is_none()) else {
                continue;
            };
            let Some((from, to)) = self.stretch_beside(front, along) else {
                continue;
            };
            let least = u64::from(LEAST_SIZE);
            if from < least && to + least > long {
                here.push(lot);
                continue;
            }
            let start = filled.entry((from, to)).or_insert(from);
            let width = list.widths(lot).1;
            if *start + width <= to {
                placed.push((*start + width / 2, lot));
                *start += width;
            }
        }
        here
    }

    /// Where the part of `front` that lies beside the streets `along` starts and ends, if it is long enough
    /// for a lot.
    fn stretch_beside(&self, front: &[Point], along: &[usize]) -> Option<(u64, u64)> {
        let (mut start, mut part) = (0, None);
        for w in front.windows(2) {
            for &street in along {
                for (from, to) in self.partition.streets[street].beside(w[0], w[1], 0) {
                    let (from, to) = (start + u64::from(from), start + u64::from(to));
                    let (first, last) = part.unwrap_or((from, to));
                    part = Some((from.min(first), to.max(last)));
                }
            }
            start += u64::from(length(between(w[0], w[1])));
        }
        part.filter(|&(from, to)| to - from >= u64::from(LEAST_SIZE))
    }

    /// The side of the block along a street that is nearest to `at`.
    fn side_at(&self, at: Point) -> Option<usize> {
        let sides = self.partition.front_sides().into_iter();
        let edges = sides.flat_map(|(side, front)| {
            front
                .into_iter()
                .map(move |(a, b)| (squared_distance_to_segment(at, a, b), side))
        });
        edges.min().map(|(_, side)| side)
    }

    /// The lots of `wanted` that the block, once cut, does not have as they must be: each there, as wide
    /// as it can be, holding its place, and on a street that it is tied to.
    fn misfits(&self, wanted: &[Wanted<'_>]) -> Vec<usize> {
        let fits = |lot: usize| {
            let wanted = &wanted[lot];
            let found = self.uses.iter().enumerate().find_map(|(n, of)| match *of {
                Use::Lot { side, kind, .. } if kind == lot => Some((n, side)),
                _ => None,
            });
            let Some((n, side)) = found else { return false };
            let front = Line::new(&self.partition.front(n, Some(side)));
            let width = front.map_or(0, |front| u64::from(front.length()));
            let piece = &self.partition.pieces[n];
            let is_on = |along: &[usize]| {
                let fronts = frontage(&straightened(piece, &[]), self.partition.streets);
                fronts.iter().any(|front| along.contains(&front.street))
            };
            (narrowest(wanted.width)..=widest(wanted.width)).contains(&width)
                && wanted
                    .at
                    .is_none_or(|at| locate(at, piece) != Location::Outside)
                && wanted.along.is_none_or(is_on)
        };
        (0..wanted.len()).filter(|&lot| !fits(lot)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_scale_makes_a_lot_narrower_than_it_can_be() {
        for width in 30..200 {
            let wanted = [Wanted {
                width,
                ..Wanted::default()
            }];
            for scale in SCALES {
                let list = List {
                    wanted: &wanted,
                    scale,
                    wider: Vec::new(),
                    passed: Vec::new(),
                    queue: vec![0],
                    rows: Vec::new(),
                };
                let (least, scaled, most) = list.widths(0);
                assert!(least >= narrowest(width) && least <= scaled && scaled <= most);
            }
        }
    }
}
