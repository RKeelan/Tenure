//! Lanes behind the houses of a row, which lead to the well that their yards share.

use std::collections::BTreeMap;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, dot, frame, greatest, least, length, order, snap, sub, unit,
};
use tenure_buildings::site::Site;

use crate::access::{PANEL, REACH, Reason, Strip, WALK, approach, hits, obstruction, reach, strip};
use crate::effort::Effort;
use crate::index::Index;
use crate::infer::{LANE_ASIDE, lane_depths};
use crate::lots::{Home, Lane, Lot};
use crate::plot::Plot;

/// Gives neighbouring yards that share a well a lane on one line, which is the one that connects the
/// most yards to the well. Then it fences the sides of the open yards. Gives the lanes.
pub fn lay_lanes(
    lots: &mut [Lot],
    sites: &[Site],
    index: &Index,
    effort: &mut Effort,
) -> Result<Vec<Strip>, Failure> {
    let mut lanes = Vec::new();
    for row in rows(lots, effort)? {
        let row = Row::new(row, lots);
        match row.best(lots, sites, index, effort)? {
            Some(option) => option.apply(&row, lots, &mut lanes),
            None => {
                for &i in &row.lots {
                    lots[i].reason = Some("Yard too shallow for a lane");
                }
            }
        }
    }
    for lot in lots {
        let Some(home) = lot.homes.first() else {
            continue;
        };
        if lot.open && lot.regular && lot.survey.fences.is_empty() {
            let lane = lot.lane.map_or(0.0, |lane| lane.v);
            let from = snap(greatest(3.0, lane + 0.8));
            lot.fences.extend(home.side_fences(from));
        }
    }
    Ok(lanes)
}

/// The rear corners of a lot, as they are recorded
fn rear(home: &Home) -> [Point; 2] {
    [0.0, home.plot.frame.along].map(|u| home.plot.point(u, 0.0))
}

/// A row of yards, seen from the rear. On a slant, rounding turns each lot a little, so it is seen
/// along the line between the corners that are furthest apart.
fn behind<'a>(homes: impl Iterator<Item = &'a Home> + Clone) -> Option<Plot> {
    let first = homes.clone().next()?;
    if homes.clone().all(|home| home.slack == 0.0) {
        return Some(first.plot);
    }
    let [mut a, mut b] = [rear(first)[0]; 2];
    for p in homes.flat_map(rear) {
        if dot(sub(p, a), first.axis) < 0.0 {
            a = p;
        }
        if dot(sub(p, b), first.axis) >= 0.0 {
            b = p;
        }
    }
    Some(frame(&[a, b], unit(sub(b, a))).into())
}

/// The regular yards on open ground, in rows that share a well
fn rows(lots: &[Lot], effort: &mut Effort) -> Result<Vec<Vec<usize>>, Failure> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    // The places of the rows round each well
    let mut sharing: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, lot) in lots.iter().enumerate() {
        let Some(home) = lot.homes.first() else {
            continue;
        };
        if !lot.open || !lot.regular {
            continue;
        }
        let Some(well) = lot.well else {
            rows.push(vec![i]);
            continue;
        };
        let near = sharing.entry(well).or_default();
        let mut found = None;
        for &j in &*near {
            effort.spend(50, rows[j].len() as u64)?;
            if in_line(&rows[j], i, home, lots) {
                found = Some(j);
                break;
            }
        }
        if let Some(j) = found {
            rows[j].push(i);
        } else {
            near.push(rows.len());
            rows.push(vec![i]);
        }
    }
    Ok(rows)
}

/// Whether the rear of a yard is in line with those of a row
fn in_line(row: &[usize], lot: usize, home: &Home, lots: &[Lot]) -> bool {
    let first = &lots[row[0]].homes[0];
    let turn = dot(first.axis, home.axis);
    if home.slack == 0.0 && first.slack == 0.0 {
        return turn > 1.0 - 1e-6 && first.plot.v(home.plot.point(0.0, 0.0)).abs() < 0.05;
    }
    let all = row.iter().chain([&lot]).map(|&i| &lots[i].homes[0]);
    let straight = |plot: Plot| {
        all.clone().all(|home| {
            let near = |p| plot.v(p).abs() < home.slack + 0.05;
            rear(home).into_iter().all(near)
        })
    };
    turn > 0.99 && behind(all.clone()).is_some_and(straight)
}

struct Row {
    lots: Vec<usize>,
    plot: Plot,
    /// How much of the size of a yard rounding can hide
    slack: f64,
    /// Where each yard starts and ends along the row
    spans: Vec<[f64; 2]>,
    /// The depth of the deepest yard
    depth: f64,
}

/// A line for the lane of a row
struct Choice {
    v: f64,
    /// What is in the way in each yard
    obstacles: Vec<Option<Reason>>,
    runs: Vec<Run>,
    /// The yards that the lane connects to the well
    reached: usize,
    /// The yards with nothing in the way
    clear: usize,
}

/// Neighbouring yards that the lane goes through without a break
struct Run {
    from: f64,
    to: f64,
    /// Places in the list of lots
    lots: Vec<usize>,
    /// Where to leave the lane for the well
    end: Option<Point>,
}

impl Row {
    fn new(row: Vec<usize>, lots: &[Lot]) -> Self {
        let homes = row.iter().map(|&i| &lots[i].homes[0]);
        let plot = behind(homes.clone()).unwrap_or(lots[row[0]].homes[0].plot);
        let slack = homes.clone().map(|home| home.slack);
        let slack = slack.fold(f64::NEG_INFINITY, greatest);
        let spans = homes.clone().map(|Home { plot: own, .. }| {
            let u = plot.u(own.point(0.0, 0.0));
            let along = own.frame.along;
            let end = if slack == 0.0 {
                u + along
            } else {
                plot.u(own.point(along, 0.0))
            };
            [u, end]
        });
        let depths = homes.clone().map(|home| home.depth);
        Self {
            spans: spans.collect(),
            depth: depths.fold(f64::NEG_INFINITY, greatest),
            lots: row,
            plot,
            slack,
        }
    }

    /// The line that connects the most yards to the well, then the one with the most clear yards, then
    /// the first. It is `None` if the yards are too shallow for any.
    fn best(
        &self,
        lots: &[Lot],
        sites: &[Site],
        index: &Index,
        effort: &mut Effort,
    ) -> Result<Option<Choice>, Failure> {
        let (from, to) = self.spans.iter().fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(from, to), &[start, end]| (least(from, start), greatest(to, end)),
        );
        // A well behind the yards offers the line nearest to the rear boundary, however far away it is.
        let beside = [from - LANE_ASIDE, to + LANE_ASIDE];
        let wells = index.by_well.matching(&|around| {
            self.plot
                .could_hold(around, beside, self.depth + LANE_ASIDE)
        });
        // Testing a box against the row projects all four corners onto both axes.
        let wells = effort.found(wells, 50)?;
        let wells = wells.into_iter().map(|i| &index.wells[i]);
        let (mut best, mut last): (Option<Choice>, _) = (None, None);
        for v in lane_depths(&self.plot, from, to, self.depth, wells) {
            if last == Some(v) {
                continue;
            }
            last = Some(v);
            let choice = self.choose(v, lots, sites, index, effort)?;
            let score = |choice: &Choice| (choice.reached, choice.clear);
            if best
                .as_ref()
                .is_none_or(|best| score(&choice) > score(best))
            {
                best = Some(choice);
            }
        }
        Ok(best)
    }

    fn choose(
        &self,
        v: f64,
        lots: &[Lot],
        sites: &[Site],
        index: &Index,
        effort: &mut Effort,
    ) -> Result<Choice, Failure> {
        let mut obstacles = Vec::new();
        for (&i, &span) in self.lots.iter().zip(&self.spans) {
            let lot = &lots[i];
            obstacles.push(self.obstacle(lot, span, v, sites, index, effort)?);
        }
        let mut clear: Vec<_> = (0..self.lots.len())
            .filter(|&i| obstacles[i].is_none())
            .collect();
        clear.sort_by(|&a, &b| order(self.spans[a][0], self.spans[b][0]));
        let mut runs: Vec<Run> = Vec::new();
        for &i in &clear {
            let [from, to] = self.spans[i];
            // A surveyed fence between two yards ends the lane.
            let seam = strip(
                self.plot.point(from - 0.3, v),
                self.plot.point(from + 0.3, v),
            );
            match runs.last_mut() {
                Some(last)
                    if (from - last.to).abs() < 0.05 + self.slack
                        && !index.fenced(&seam, effort)? =>
                {
                    last.to = to;
                    last.lots.push(self.lots[i]);
                }
                _ => runs.push(Run {
                    from,
                    to,
                    lots: vec![self.lots[i]],
                    end: None,
                }),
            }
        }
        if let Some(well) = lots[self.lots[0]].well {
            for run in &mut runs {
                run.end = self.leave(run, v, well, sites, index, effort)?;
            }
        }
        let reached = runs.iter().filter(|run| run.end.is_some());
        Ok(Choice {
            v,
            reached: reached.map(|run| run.lots.len()).sum(),
            clear: clear.len(),
            obstacles,
            runs,
        })
    }

    /// What is in the way of the lane across a yard
    fn obstacle(
        &self,
        lot: &Lot,
        span: [f64; 2],
        v: f64,
        sites: &[Site],
        index: &Index,
        effort: &mut Effort,
    ) -> Result<Option<Reason>, Failure> {
        let Home { depth, plot, .. } = &lot.homes[0];
        if v > depth - WALK / 2.0 - 0.1 {
            return Ok(Some("Yard too shallow for a lane"));
        }
        let (plot, [from, to]) = if self.slack == 0.0 {
            (plot, [0.0, plot.frame.along])
        } else {
            (&self.plot, span)
        };
        let lane = strip(
            plot.point(from + PANEL + 0.01, v),
            plot.point(to - PANEL - 0.01, v),
        );
        effort.cross(1, lot.surveyed.len() as u64)?;
        if hits(&lane, &index.lines(&lot.surveyed)) {
            return Ok(Some("Path crosses fence"));
        }
        let occupants = lot.occupants.iter().map(|&i| &sites[i]);
        let extent = reach(&lane.shape);
        let wells = index.wells_in(&extent, effort)?;
        effort.pass(1, &extent, occupants.clone(), wells.len() as u64)?;
        Ok(obstruction(&lane.shape, occupants, wells))
    }

    /// Where a run of the lane is nearest to the well, if the well can be reached from there
    fn leave(
        &self,
        run: &Run,
        v: f64,
        goal: usize,
        sites: &[Site],
        index: &Index,
        effort: &mut Effort,
    ) -> Result<Option<Point>, Failure> {
        let well = &index.wells[goal];
        let u = least(run.to - WALK / 2.0, self.plot.u(well.point));
        let end = self.plot.point(greatest(run.from + WALK / 2.0, u), v);
        if length(sub(end, well.point)) > REACH {
            return Ok(None);
        }
        let Some(step) = approach(end, well) else {
            return Ok(Some(end));
        };
        let extent = reach(&step.shape);
        let near = effort.about(&index.by_building, &extent)?.into_iter();
        let near: Vec<_> = near.map(|i| &sites[i]).collect();
        let wells = index.wells_in(&extent, effort)?;
        effort.pass(1, &extent, near.iter().copied(), wells.len() as u64)?;
        let others = wells
            .into_iter()
            .filter(|&other| !std::ptr::eq(other, well));
        let blocked =
            obstruction(&step.shape, near, others).is_some() || index.fenced(&step, effort)?;
        Ok((!blocked).then_some(end))
    }
}

impl Choice {
    /// Lays the lane through the yards of the row.
    fn apply(self, row: &Row, lots: &mut [Lot], lanes: &mut Vec<Strip>) {
        for (&i, reason) in row.lots.iter().zip(self.obstacles) {
            lots[i].reason = reason;
        }
        // The lane stops beside the fences at its two ends.
        let inset = PANEL + 0.01 + row.slack;
        for run in self.runs {
            let strip = strip(
                row.plot.point(run.from + inset, self.v),
                row.plot.point(run.to - inset, self.v),
            );
            lanes.push(strip);
            for i in run.lots {
                lots[i].lane = Some(Lane {
                    v: self.v,
                    strip,
                    end: run.end,
                });
                if run.end.is_none() {
                    lots[i].reason = Some("Lane ends before the well");
                }
            }
        }
    }
}
