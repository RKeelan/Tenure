//! The streets, doors, shared walls and court faces of a building on its lot.

mod courts;
mod fronts;
mod lines;
#[cfg(test)]
mod tests;

use std::ptr;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, at, cross, dot, edge, greatest, inside, least, left, length, order, right, shift, sub,
    unit,
};
use tenure_buildings::numbers::round;
use tenure_buildings::site::{Door, Entrance, Shared, Site, Stop, StopSide, Street, StreetSide};

use crate::align::rounding_of;
use crate::effort::Effort;
use crate::layers::{self, Parcel, Structure, metres};

use fronts::{Front, matches_side};
use lines::Line;
pub(crate) use lines::Lines;

/// A side of the building in metres, in the direction of the footprint
#[derive(Clone, Copy)]
struct Side {
    edge: usize,
    p: Point,
    axis: Point,
    out: Point,
    size: f64,
}

impl Side {
    fn new(ring: &[Point], i: usize) -> Self {
        let d = edge(ring, i);
        let axis = unit(d);
        Self {
            edge: i,
            p: ring[i],
            axis,
            out: right(axis),
            size: length(d),
        }
    }

    /// Where the wall of another building, running the other way, touches this side
    fn shared(
        &self,
        other: &Structure,
        same_lot: bool,
        walls: &mut Vec<Shared>,
        effort: &mut Effort,
    ) -> Result<(), Failure> {
        // Buildings on one lot can meet away from its sides, where the walls can be as far
        // apart as rounding leaves them.
        let slack = 1e-6
            + if same_lot {
                0.1 * rounding_of(self.axis)
            } else {
                0.0
            };
        for (j, &q) in other.footprint.iter().enumerate() {
            let a = sub(metres(q), self.p);
            let b = sub(metres(*at(&other.footprint, j + 1)), self.p);
            let start = greatest(0.0, dot(b, self.axis));
            let end = least(self.size, dot(a, self.axis));
            if end <= start + slack || start.is_nan() || end.is_nan() {
                continue;
            }
            let run = dot(sub(a, b), self.axis);
            let off = |d| {
                cross(
                    self.axis,
                    shift(b, sub(a, b), (d - dot(b, self.axis)) / run),
                )
            };
            let gaps = if slack > 1e-6 {
                [off(start), off(end)]
            } else {
                [cross(self.axis, a), cross(self.axis, b)]
            };
            if gaps.iter().any(|gap| gap.abs() > slack) {
                continue;
            }
            effort.hold(40, 1)?;
            walls.push(Shared {
                edge: self.edge,
                start,
                end,
                top: Some(other.height / 100.0),
            });
        }
        Ok(())
    }
}

/// What the building can see from each side, in order of the lot's claims to streets
#[derive(Default)]
struct Frontage {
    shared: Vec<Shared>,
    streets: Vec<Street>,
    /// One for each street interval, until its doors have been found
    faced: Vec<Front>,
}

type Wall = [Point; 2];

/// The walls that block the view from the street. A dwelling behind another can share its claim
/// to the street, but only the walls visible from there count as fronts.
struct View<'a> {
    plot: &'a [Point],
    walls: Vec<Wall>,
}

impl View<'_> {
    fn blocked(&self, mid: Point, ray: Point, distance: f64) -> bool {
        self.walls.iter().any(|&[p, q]| {
            let delta = sub(q, p);
            let den = cross(ray, delta);
            if den.abs() < 1e-7 {
                return false;
            }
            let v = sub(p, mid);
            let t = cross(v, delta) / den;
            let u = cross(v, ray) / den;
            t > 1e-6 && t <= distance + 1e-6 && (0.0..=1.0).contains(&u)
        })
    }

    /// Split a wall where the corners of other walls project onto it.
    fn cuts(
        &self,
        side: &Side,
        r: &Front,
        sign: f64,
        effort: &mut Effort,
    ) -> Result<Vec<f64>, Failure> {
        let offset = dot(sub(side.p, r.run.a), r.run.axis);
        let a = (r.lo - offset) / sign;
        let b = (r.hi - offset) / sign;
        let start = greatest(0.0, least(a, b));
        let end = least(side.size, greatest(a, b));
        // A repeated corner or a run rounded to zero can project every cut to NaN.
        // The client's set then has only one entry and gives no interval.
        let span = end - start;
        if span.is_nan() || span < 1e-6 {
            return Ok(Vec::new());
        }
        let mut cuts = vec![start, end];
        let apart = 0.1 * rounding_of(side.axis) / sign.abs();
        effort.spend(30, self.walls.len() as u64)?;
        for &[p, _] in &self.walls {
            let t = dot(sub(p, side.p), r.run.axis) / sign;
            if t <= start + 1e-6 || t >= end - 1e-6 {
                continue;
            }
            // Keep the first of two corners that rounding may have parted.
            if apart > 0.0 {
                effort.spend(3, cuts.len() as u64)?;
                if cuts.iter().any(|&c| (t - c).abs() <= apart) {
                    continue;
                }
            }
            cuts.push(t);
        }
        effort.spend(50, cuts.len() as u64)?;
        cuts.sort_by(|a, b| order(*a, *b));
        cuts.dedup();
        Ok(cuts)
    }
}

/// The bytes of a front kept for matching doors
const FRONT: u64 = 120;
/// The bytes of a street interval, besides the name of its street
const STREET: u64 = 104;

impl Frontage {
    fn face(
        &mut self,
        view: &View<'_>,
        side: &Side,
        claim: StopSide,
        line: &Line<'_>,
        r: Front,
        effort: &mut Effort,
    ) -> Result<(), Failure> {
        let width = line.road.width / 10.0;
        let axis = side.axis;
        let sign = dot(axis, r.run.axis);
        // Rounding can turn a side wall a little towards the street.
        let askew = 0.1 * rounding_of(axis) * (1.0 / side.size + 1.0 / r.run.size);
        if sign.abs() < 1e-7 + askew || !matches_side(claim, sign > 0.0) {
            return Ok(());
        }
        let cuts = view.cuts(side, &r, sign, effort)?;
        let edge = side.edge;
        let normal = left(r.run.axis);
        for pair in cuts.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            let halfway = (start + end) / 2.0;
            effort.spend(5, self.shared.len() as u64)?;
            if self
                .shared
                .iter()
                .any(|w| w.edge == edge && w.start < halfway && w.end > halfway)
            {
                continue;
            }
            let mid = shift(side.p, axis, halfway);
            let distance = dot(sub(mid, r.run.a), normal) * sign.signum() - width / 2.0;
            if distance < -1e-6 {
                continue;
            }
            if distance > 1e-6 {
                let ray = shift([0.0; 2], normal, -sign.signum());
                effort.spend(30, view.walls.len() as u64 + view.plot.len() as u64)?;
                if view.blocked(mid, ray, distance)
                    || !inside(view.plot, shift(mid, ray, distance - 1e-6), true)
                {
                    continue;
                }
            }
            let gap = greatest(0.0, distance) + r.gap;
            let near = greatest(0.0, gap) / sign.abs();
            let margins = [near, near + (width + least(0.0, gap)) / sign.abs()];
            if let Some(prior) = self.streets.last_mut()
                && prior.segment == line.road.id
                && prior.piece == r.piece
                && prior.edge == edge
                && prior.end == start
                && (prior.margins[0] - near).abs() < 1e-6 + 0.2 * rounding_of(axis)
            {
                prior.end = end;
            } else {
                effort.hold(FRONT + STREET + line.road.id.len() as u64, 1)?;
                self.faced.push(r);
                self.streets.push(Street {
                    edge,
                    start,
                    end,
                    segment: line.road.id.clone(),
                    side: if sign > 0.0 {
                        StreetSide::Left
                    } else {
                        StreetSide::Right
                    },
                    piece: r.piece,
                    margins,
                    paving: line.paved.then_some(margins),
                });
            }
        }
        Ok(())
    }

    /// Where a front wall stands a little past the front of its lot, the street can reach
    /// the end of the wall, provided no other interval is in the way.
    fn extend(&mut self, sides: &[Side], effort: &mut Effort) -> Result<(), Failure> {
        for i in 0..self.streets.len() {
            let street = &self.streets[i];
            let edge = street.edge;
            let side = sides[edge];
            let least = 0.1 * rounding_of(side.axis);
            let free = |d: f64, effort: &mut Effort| -> Result<bool, Failure> {
                effort.spend(5, self.streets.len() as u64 + self.shared.len() as u64)?;
                let covers = |e, a, b| e == edge && a <= d && d <= b;
                Ok(!self
                    .streets
                    .iter()
                    .enumerate()
                    .any(|(j, s)| j != i && covers(s.edge, s.start, s.end))
                    && !self.shared.iter().any(|s| covers(s.edge, s.start, s.end)))
            };
            let start = street.start <= least && free(street.start / 2.0, effort)?;
            let end =
                side.size - street.end <= least && free((street.end + side.size) / 2.0, effort)?;
            if start {
                self.streets[i].start = 0.0;
            }
            if end {
                self.streets[i].end = side.size;
            }
        }
        Ok(())
    }

    fn entrance(
        &self,
        stop: &layers::Stop,
        sides: &[Side],
        lines: &Lines<'_>,
        effort: &mut Effort,
    ) -> Result<Entrance, Failure> {
        let mut best = f64::INFINITY;
        let mut door: Option<Door> = None;
        effort.spend(150, self.streets.len() as u64)?;
        for (i, s) in self.streets.iter().enumerate() {
            if s.segment != stop.along || !matches_side(stop.side, s.side == StreetSide::Left) {
                continue;
            }
            let front = self.faced[i];
            if stop.offset < front.stops[0] || stop.offset > front.stops[1] {
                continue;
            }
            let r = front.run;
            let point = shift(
                r.a,
                r.axis,
                ((stop.offset - r.from) * r.size) / (r.to - r.from),
            );
            let centre = point.map(|n| round(n * 10.0) / 10.0);
            let offset = match stop.side {
                StopSide::Centre => 0.0,
                StopSide::Left => lines.line(&s.segment)?.road.width / 20.0,
                StopSide::Right => -lines.line(&s.segment)?.road.width / 20.0,
            };
            let origin = shift(centre, left(r.axis), offset);
            let side = sides[s.edge];
            let distance = least(
                s.end,
                greatest(s.start, dot(sub(origin, side.p), side.axis)),
            );
            effort.spend(5, self.shared.len() as u64)?;
            if self
                .shared
                .iter()
                .any(|w| w.edge == s.edge && distance > w.start && distance < w.end)
            {
                continue;
            }
            let gap = length(sub(shift(side.p, side.axis, distance), origin));
            if gap < best
                || gap == best && door.is_some_and(|d| s.edge < self.streets[d.street].edge)
            {
                best = gap;
                door = Some(Door {
                    street: i,
                    distance,
                });
            }
        }
        effort.hold(64 + stop.along.len() as u64, 1)?;
        Ok(Entrance {
            stop: Stop {
                segment: stop.along.clone(),
                side: stop.side,
                offset: stop.offset / 10.0,
            },
            door,
        })
    }
}

impl Lines<'_> {
    pub(crate) fn project_lot(
        &self,
        site: &mut Site,
        structure: &Structure,
        lot: &Parcel,
        neighbours: &[&Structure],
        effort: &mut Effort,
    ) -> Result<(), Failure> {
        let mut frontage = Frontage::default();
        let plot: Vec<_> = lot.ring.iter().copied().map(metres).collect();
        let sides: Vec<_> = (0..site.ring.len())
            .map(|i| Side::new(&site.ring, i))
            .collect();
        let mut view = View {
            plot: &plot,
            walls: Vec::new(),
        };
        // Each obstacle has two ends. The cuts and their sort need temporary room too.
        const WALL: u64 = 64;
        effort.hold(WALL, site.ring.len() as u64)?;
        for (i, &p) in site.ring.iter().enumerate() {
            view.walls.push([p, *at(&site.ring, i + 1)]);
        }
        for &other in neighbours {
            if ptr::eq(other, structure) || other.footprint.is_empty() || sides.is_empty() {
                continue;
            }
            let same = other.parcel == structure.parcel;
            effort.cross(sides.len() as u64, other.footprint.len() as u64)?;
            for side in &sides {
                side.shared(other, same, &mut frontage.shared, effort)?;
            }
            if other.parcel == lot.id {
                effort.hold(WALL, other.footprint.len() as u64)?;
                for (i, &p) in other.footprint.iter().enumerate() {
                    view.walls
                        .push([metres(p), metres(*at(&other.footprint, i + 1))]);
                }
            }
        }
        effort.spend(150, lot.frontage.len() as u64)?;
        for span in &lot.frontage {
            let line = self.line(&span.along)?;
            let count = line.pieces.len() as u64 + 2 * plot.len() as u64;
            effort.hold(FRONT, count)?;
            for r in line.fronts(&plot, span, effort)? {
                effort.spend(80, sides.len() as u64)?;
                for side in &sides {
                    frontage.face(&view, side, span.side, line, r, effort)?;
                }
            }
            effort.release(FRONT, count);
        }
        effort.release(WALL, view.walls.len() as u64);
        drop(view);
        frontage.extend(&sides, effort)?;
        effort.spend(100, structure.entrances.len() as u64)?;
        for stop in &structure.entrances {
            site.entrances
                .push(frontage.entrance(stop, &sides, self, effort)?);
        }
        frontage.courts(site, structure, &sides, &plot, effort)?;
        effort.release(FRONT, frontage.faced.len() as u64);
        // Most sites keep just a street or two. Give back the spare room of the growing lists.
        frontage.streets.shrink_to_fit();
        frontage.shared.shrink_to_fit();
        site.entrances.shrink_to_fit();
        site.projections.shrink_to_fit();
        site.court_faces.shrink_to_fit();
        site.streets = frontage.streets;
        site.shared = frontage.shared;
        Ok(())
    }
}
