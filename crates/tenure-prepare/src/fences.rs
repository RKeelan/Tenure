//! The fences of a town's lots, which are open where a path crosses them.

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, area, clip, dot, greatest, least, left, length, order, shift, sub, triangles, unit,
};
use tenure_buildings::site::Site;

use crate::access::{Contact, PANEL, POST, RIM, Segment, Strip, bounds, meeting};
use crate::align::rounding_of;
use crate::effort::Effort;
use crate::index::Index;
use crate::layers::metres;
use crate::lots::Lot;
use crate::outdoors::{Outdoors, Stance};
use crate::routes::{Notice, Paths, report};
use crate::tree::Tree;

/// A part of a fence, as distances along it
pub type Span = [f64; 2];

/// Where paths meet a fence
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Openings {
    /// The openings for the paths that go through it
    pub open: Vec<Span>,
    /// The parts with a path too close beside them, outside those openings
    pub tight: Vec<Span>,
}

/// Finds where paths open a fence. One that only ends at the fence does if `touching` says so, given
/// its place in the list. An error of `touching` is given back.
pub fn openings<'a>(
    line: Segment,
    paths: impl IntoIterator<Item = &'a Strip>,
    mut touching: impl FnMut(usize) -> Result<bool, Failure>,
) -> Result<Openings, Failure> {
    let Openings {
        mut open,
        mut tight,
    } = Openings::default();
    for (i, path) in paths.into_iter().enumerate() {
        let Some(found) = meeting(path, line) else {
            continue;
        };
        if found.how == Contact::Beside {
            tight.push([found.from, found.to]);
        } else if found.how == Contact::Crosses || touching(i)? {
            let half = greatest(POST, (found.to - found.from) / 2.0 + 0.06);
            let middle = (found.from + found.to) / 2.0;
            open.push([middle - half, middle + half]);
        }
    }
    // For the openings from the first to each one, where the last of them ends
    let known = open
        .iter()
        .filter(|[from, to]| !from.is_nan() && !to.is_nan());
    let mut reach: Vec<_> = known.copied().collect();
    reach.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let mut last = f64::NEG_INFINITY;
    for [_, to] in &mut reach {
        last = last.max(*to);
        *to = last;
    }
    tight.retain(|[a, b]| {
        let before = reach.partition_point(|[from, _]| from <= a);
        !(before > 0 && reach[before - 1][1] >= *b)
    });
    Ok(Openings { open, tight })
}

/// Lays the surveyed fences, then the inferred ones around them.
pub fn lay_fences(
    lots: &[Lot],
    sites: &[Site],
    index: &Index,
    paths: &Paths,
    outdoors: &mut Outdoors,
    notices: &mut Vec<Notice>,
    effort: &mut Effort,
) -> Result<(), Failure> {
    let surveyed = lots.iter().flat_map(|lot| {
        let lines = lot.survey.fences.iter().map(|line| line.map(metres));
        let lines = lines.filter(|&[a, b]| length(sub(b, a)) > 1e-6);
        lines.map(move |line| (lot, line, "fence", true))
    });
    let inferred = lots.iter().flat_map(|lot| {
        let fences = lot.fences.iter();
        fences.map(move |fence| (lot, fence.line, fence.kind, false))
    });
    let fences: Vec<_> = surveyed.chain(inferred).collect();
    let mut layout = Layout {
        sites,
        index,
        paths,
        by_path: Tree::new(paths.reserved.iter().map(|r| r.bounds)),
        by_gate: Tree::new(paths.gates.iter().map(|gate| bounds(&[gate.at], 0.0))),
        by_line: Tree::new(fences.iter().map(|(_, line, ..)| bounds(line, PANEL))),
        lines: fences.iter().map(|&(_, line, ..)| line).collect(),
        outdoors,
        notices,
        effort,
    };
    for (i, (lot, _, kind, surveyed)) in fences.into_iter().enumerate() {
        layout.lay(i, kind, &lot.parcel.id, surveyed)?;
    }
    Ok(())
}

struct Layout<'t, 'o> {
    sites: &'t [Site],
    index: &'t Index<'t>,
    paths: &'t Paths,
    by_path: Tree,
    by_gate: Tree,
    /// Every line of fence, in the order that they are laid
    lines: Vec<Segment>,
    by_line: Tree,
    outdoors: &'t mut Outdoors<'o>,
    notices: &'t mut Vec<Notice>,
    effort: &'t mut Effort,
}

impl Layout<'_, '_> {
    /// Whether there is a gate at an end of a path
    fn gated(&mut self, path: &Strip) -> Result<bool, Failure> {
        for end in path.line {
            let mut near = self
                .effort
                .search(&self.by_gate, &bounds(&[end], 0.01))?
                .into_iter();
            if near.any(|i| length(sub(self.paths.gates[i].at, end)) < 1e-3) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Lays the fence at a place in the list, around those before it.
    fn lay(&mut self, place: usize, kind: &str, lot: &str, surveyed: bool) -> Result<(), Failure> {
        let line @ [a, b] = self.lines[place];
        let (size, axis) = (length(sub(b, a)), unit(sub(b, a)));
        let extent = bounds(&line, PANEL + RIM);
        let along = |p: Point| dot(sub(p, a), axis);
        let across = |p: Point| dot(sub(p, a), left(axis));
        let Paths { reserved, gates } = self.paths;
        let near = self.effort.search(&self.by_path, &extent)?.into_iter();
        let near: Vec<_> = near.map(|i| &reserved[i]).collect();
        self.effort.cross(1, near.len() as u64)?;
        // A path that only ends at this line opens another lot's fence if it has a gate there.
        let Openings { open, tight } = openings(line, near.iter().map(|r| &r.strip), |i| {
            Ok(surveyed || near[i].lot.as_deref() == Some(lot) || self.gated(&near[i].strip)?)
        })?;
        if !tight.is_empty() {
            let message = "Fence left out beside a path".to_owned();
            report(self.notices, lot, message, self.effort)?;
        }
        let mut gaps = open;
        gaps.extend(tight);
        // Rounding can part two records of one slanted boundary.
        let same = greatest(0.05, 0.11 * rounding_of(axis));
        let laid = self.effort.search(&self.by_line, &extent)?;
        for i in laid.into_iter().take_while(|&i| i < place) {
            let other = self.lines[i];
            if other.iter().all(|&p| across(p).abs() < same) {
                let [p, q] = other.map(along);
                gaps.push([least(p, q), greatest(p, q)]);
            }
        }
        if !surveyed {
            for i in self.effort.search(&self.index.by_building, &extent)? {
                let ring = &self.sites[i].ring;
                self.effort.compare(1, ring.len() as u64)?;
                gaps.extend(shadows(ring, across, along));
            }
            // The fence keeps clear of the wells, and of the opening of any gate beside it.
            // Those further along the line make no difference to it.
            let extent = bounds(&line, 2.0 * RIM);
            let wells = self.index.wells_in(&extent, self.effort)?.into_iter();
            let wells = wells.map(|well| (well.point, RIM + PANEL));
            let near = self.effort.about(&self.by_gate, &extent)?.into_iter();
            let gates = near.map(|i| (gates[i].at, POST));
            for (p, r) in wells.chain(gates) {
                let d = across(p).abs();
                if d >= r - 1e-6 {
                    continue;
                }
                let half = (r * r - d * d).sqrt();
                gaps.push([along(p) - half, along(p) + half]);
            }
        }
        gaps.sort_by(|p, q| order(p[0], q[0]));
        gaps.push([size, size]);
        let mut start = 0.0;
        for [from, to] in gaps {
            let end = least(from, size);
            if end - start > 0.1 + 1e-6 {
                self.run(a, axis, [start, end], kind)?;
            }
            start = greatest(start, to);
        }
        Ok(())
    }

    /// Places the panels of an unbroken part of a fence, and the post at its end.
    fn run(
        &mut self,
        a: Point,
        axis: Point,
        [start, end]: Span,
        kind: &str,
    ) -> Result<(), Failure> {
        let panels = ((end - start) / 2.0 - 1e-6).ceil();
        let half = (end - start) / (2.0 * panels);
        self.effort.add((panels as u64).saturating_add(1))?;
        for i in 0..panels as usize {
            let stance = Stance {
                axis,
                scale: Some([half, 1.0, 1.0]),
                ..Stance::default()
            };
            let middle = start + (2 * i + 1) as f64 * half;
            self.outdoors.place(kind, shift(a, axis, middle), stance);
        }
        let stance = Stance {
            axis,
            ..Stance::default()
        };
        self.outdoors.place("end-post", shift(a, axis, end), stance);
        Ok(())
    }
}

/// The parts of a fence that would be in a building
fn shadows(
    ring: &[Point],
    across: impl Fn(Point) -> f64,
    along: impl Fn(Point) -> f64,
) -> Vec<Span> {
    let parts = triangles(ring).into_iter().filter_map(|corners| {
        let part = clip(&corners.map(|i| ring[i]), |p| PANEL + across(p));
        let part = clip(&part, |p| PANEL - across(p));
        if part.len() < 3 || area(&part).abs() < 1e-6 {
            return None;
        }
        let (start, end) = (f64::INFINITY, f64::NEG_INFINITY);
        let span = part.iter().fold([start, end], |[start, end], &p| {
            [least(start, along(p)), greatest(end, along(p))]
        });
        Some(span)
    });
    parts.collect()
}
