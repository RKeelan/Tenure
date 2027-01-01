//! Which walls look into a yard and how far they can project over it.

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, cross, dot, edge, greatest, least, length, order, shift, sub,
};
use tenure_buildings::site::{CourtFace, Projection, Site};

use super::{Frontage, STREET, Side};
use crate::align::rounding_of;
use crate::effort::Effort;
use crate::layers::Structure;
use crate::lots::HOMES;

/// Least depth of yard that keeps a rear wall from facing an oblique street
const YARD_DEPTH: f64 = 4.0;

fn blank(edge: usize, start: f64, end: f64) -> Projection {
    Projection {
        edge,
        start,
        end,
        distance: [1.5; 2],
        above: 0.0,
        ground: None,
    }
}

impl Side {
    fn depth_at(&self, plot: &[Point], d: f64, effort: &mut Effort) -> Result<f64, Failure> {
        effort.spend(80, plot.len() as u64)?;
        let origin = shift(self.p, self.axis, d);
        let mut depth = f64::INFINITY;
        // Rounding can leave a wall a little out of square with the sides of the lot.
        let askew = |h: f64| 0.1 * rounding_of(self.axis) * (1.0 + h / self.size);
        for (i, &q) in plot.iter().enumerate() {
            let segment = edge(plot, i);
            let run = length(segment);
            let den = cross(self.out, segment);
            if den.abs() < 1e-8 + askew(run) {
                continue;
            }
            let v = sub(q, origin);
            let t = cross(v, self.out) / den;
            let h = cross(v, segment) / den;
            let slack = 1e-6 + askew(greatest(0.0, h)) / run;
            if t >= -slack && t <= 1.0 + slack && h >= -1e-6 {
                depth = least(depth, greatest(0.0, h));
            }
        }
        Ok(if depth.is_finite() { depth } else { 0.0 })
    }

    /// Where the lot ends at either corner of the rear wall, split the wall at the corners
    /// of the lot. Only the stretches with land behind them face it.
    fn rear(
        &self,
        site: &mut Site,
        level: f64,
        plot: &[Point],
        effort: &mut Effort,
    ) -> Result<(), Failure> {
        let margin = 0.1 * rounding_of(self.axis);
        let mut stops = vec![0.0, self.size];
        let ends = least(
            self.depth_at(plot, 0.0, effort)?,
            self.depth_at(plot, self.size, effort)?,
        ) <= 1e-6;
        if ends {
            for &q in plot {
                let d = dot(sub(q, self.p), self.axis);
                let behind = dot(sub(q, self.p), self.out);
                let near = 1e-3 + margin * (1.0 + greatest(0.0, behind) / self.size);
                if behind >= -margin - 1e-6 && d > near && d < self.size - near {
                    stops.push(d);
                }
            }
            stops.sort_by(|a, b| order(*a, *b));
        }
        let inner = if !ends {
            0.0
        } else if margin == 0.0 {
            1e-6
        } else {
            margin
        };
        let depth = |d: f64, effort: &mut Effort| -> Result<f64, Failure> {
            let h = self.depth_at(plot, d, effort)?;
            Ok(if h <= 1e-3 { 0.0 } else { h })
        };
        let mut face: Option<&mut CourtFace> = None;
        for pair in stops.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            let distance = [depth(start + inner, effort)?, depth(end - inner, effort)?];
            effort.hold(64, 1)?;
            let span = blank(self.edge, start, end);
            if distance == [0.0; 2] {
                site.projections.push(span);
                face = None;
                continue;
            }
            site.projections.push(Projection {
                distance,
                above: level,
                ground: Some(level),
                ..span
            });
            if let Some(wall) = &mut face {
                wall.end = end;
            } else {
                effort.hold(32, 1)?;
                site.court_faces.push(CourtFace {
                    edge: self.edge,
                    start,
                    end,
                    door_only: false,
                });
                face = site.court_faces.last_mut();
            }
        }
        Ok(())
    }
}

impl Frontage {
    pub(super) fn courts(
        &mut self,
        site: &mut Site,
        structure: &Structure,
        sides: &[Side],
        plot: &[Point],
        effort: &mut Effort,
    ) -> Result<(), Failure> {
        let first = site
            .entrances
            .first()
            .and_then(|e| e.door)
            .map_or(0, |d| d.street);
        let back = self.streets.get(first).map(|s| sides[s.edge].axis);
        let mut covered = vec![false; sides.len()];
        for s in &self.shared {
            covered[s.edge] = true;
        }
        if let Some(axis) = back
            && HOMES.contains(&site.kind.as_str())
        {
            // At a sharp corner a side street can face the rear wall across the yard. A street
            // door or shop there keeps it a street wall.
            let mut yard = vec![true; sides.len()];
            for (i, street) in self.streets.iter().enumerate() {
                if dot(sides[street.edge].axis, self.faced[i].run.axis).abs() >= 0.99 {
                    yard[street.edge] = false;
                }
            }
            for door in site.entrances.iter().filter_map(|e| e.door) {
                yard[self.streets[door.street].edge] = false;
            }
            for front in site.establishments.iter().filter_map(|e| e.frontage) {
                if let Some(value) = yard.get_mut(front.edge) {
                    *value = false;
                }
            }
            for s in sides {
                yard[s.edge] = yard[s.edge]
                    && !covered[s.edge]
                    && dot(s.axis, axis) < -0.99
                    && s.depth_at(plot, s.size / 2.0, effort)? + 0.1 * rounding_of(s.axis)
                        >= YARD_DEPTH;
            }
            if yard.contains(&true) {
                // Door matches still refer to the original order. No interval with a door is removed.
                let mut indices = Vec::with_capacity(self.streets.len());
                let mut next = 0;
                self.streets.retain(|street| {
                    indices.push(next);
                    let keep = !yard[street.edge];
                    if keep {
                        next += 1;
                    } else {
                        effort.release(STREET + street.segment.len() as u64, 1);
                    }
                    keep
                });
                for door in site.entrances.iter_mut().filter_map(|e| e.door.as_mut()) {
                    door.street = indices[door.street];
                }
            }
        }
        effort.hold(64, self.streets.len() as u64)?;
        for s in &self.streets {
            covered[s.edge] = true;
            site.projections.push(blank(s.edge, s.start, s.end));
        }
        let level = structure
            .court_level
            .unwrap_or(if site.kind == "mill" { -0.3 } else { 0.0 });
        for side in sides {
            if covered[side.edge] {
                continue;
            }
            if back.is_none_or(|axis| dot(side.axis, axis) >= -0.99) {
                effort.hold(64, 1)?;
                site.projections.push(blank(side.edge, 0.0, side.size));
            } else {
                side.rear(site, level, plot, effort)?;
            }
        }
        Ok(())
    }
}
