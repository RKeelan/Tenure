//! The paths of a town's lots.

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, at, cross, edge, on, shift, snap, sub, unit};
use tenure_buildings::site::{CourtFace, Projection, Site};
use tenure_town::town::Route;

use crate::access::{
    Bounds, Fit, Gate, REACH, Reason, Segment, Strip, WALK, bounds, fit_among, fit_gate, hits,
};
use crate::effort::{Effort, WORK};
use crate::faulty;
use crate::fences::openings;
use crate::index::Index;
use crate::infer::{Candidate, Surroundings, lane_routes, straight_routes, well_routes};
use crate::layers::metres;
use crate::lots::{Home, Lane, Lot, street_doors};
use crate::outdoors::Outdoors;

/// What preparation left out, and why
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The id of a lot or a work
    pub owner: String,
    pub message: String,
}

/// Adds a notice, and counts its room.
pub(crate) fn report(
    notices: &mut Vec<Notice>,
    owner: &str,
    message: String,
    effort: &mut Effort,
) -> Result<(), Failure> {
    effort.hold(NOTICE + owner.len() as u64 + message.len() as u64, 1)?;
    notices.push(Notice {
        owner: owner.to_owned(),
        message,
    });
    Ok(())
}

/// An area to keep clear
#[derive(Clone, Debug, PartialEq)]
pub struct Reserved {
    pub strip: Strip,
    /// The id of its lot, or `None` for a lane, which can go through several
    pub lot: Option<String>,
    pub bounds: Bounds,
}

/// The areas kept clear for paths, and the gates that the paths need
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paths {
    pub reserved: Vec<Reserved>,
    pub gates: Vec<Gate>,
}

/// The distances from the middle of a rear wall at which to try a door
const SHIFTS: [f64; 7] = [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4];

/// The steps to compare two names
const NAME: u64 = 10;
/// The bytes of a reserved area
const RESERVED: u64 = 250;
/// The bytes of a notice without its text
const NOTICE: u64 = 80;

/// Lays the surveyed routes, then infers one for each house without one. It gives each house that a
/// route starts at a door onto the court there.
///
/// A surveyed route is part of the town's data, so one that doesn't fit is an error.
pub fn lay_routes(
    lots: &mut [Lot],
    lanes: &[Strip],
    sites: &mut [Site],
    index: &Index,
    outdoors: &mut Outdoors,
    notices: &mut Vec<Notice>,
    effort: &mut Effort,
) -> Result<Paths, Failure> {
    let mut layout = Layout {
        sites,
        index,
        outdoors,
        effort,
        paths: Paths::default(),
    };
    for &strip in lanes {
        layout.reserve(strip, None)?;
    }
    for lot in &mut *lots {
        let id = lot.parcel.id.as_str();
        for &i in &lot.occupants {
            layout
                .effort
                .spend(WORK, layout.sites[i].entrances.len() as u64)?;
            let doors: Vec<_> = street_doors(&layout.sites[i]).collect();
            for strip in doors {
                layout.reserve(strip, Some(id))?;
            }
        }
        if let Some(garden) = lot.garden_path() {
            layout.reserve(garden, Some(id))?;
            layout.pave(&garden, 0.0)?;
        }
        layout.survey(lot)?;
    }
    for lot in lots {
        for i in 0..lot.homes.len() {
            layout.effort.spend(NAME, lot.parcel.routes.len() as u64)?;
            let house = &layout.sites[lot.homes[i].site].id;
            if !lot.parcel.routes.iter().any(|r| r.structure == *house) {
                layout.infer(lot, i)?;
            }
        }
        let Some(well) = lot.well else {
            continue;
        };
        let to_well = |r: &Route| r.well.as_ref().is_some_and(|id| !id.is_empty());
        if !lot.parcel.routes.iter().any(to_well) {
            let reason = lot.reason.unwrap_or("Surveyed routes end elsewhere");
            let message = format!("No path to {}: {reason}", index.wells[well].id);
            report(notices, &lot.parcel.id, message, layout.effort)?;
        }
    }
    Ok(layout.paths)
}

struct Layout<'t, 'o> {
    sites: &'t mut [Site],
    index: &'t Index<'t>,
    outdoors: &'t mut Outdoors<'o>,
    effort: &'t mut Effort,
    paths: Paths,
}

impl Layout<'_, '_> {
    fn reserve(&mut self, strip: Strip, lot: Option<&str>) -> Result<(), Failure> {
        let name = lot.map_or(0, str::len);
        self.effort.hold(RESERVED + name as u64, 1)?;
        self.paths.reserved.push(Reserved {
            strip,
            lot: lot.map(str::to_owned),
            bounds: bounds(&strip.shape, 0.0),
        });
        Ok(())
    }

    /// Covers a path with earth.
    fn pave(&mut self, strip: &Strip, height: f64) -> Result<(), Failure> {
        self.outdoors
            .cover("earth", &strip.shape, height, self.effort)?;
        Ok(())
    }

    fn nearby(&self, lot: &Lot) -> Vec<&Site> {
        lot.nearby.iter().map(|&i| &self.sites[i]).collect()
    }

    /// Fits a route on a lot. It can go on along a lane past the boundary.
    fn fit(
        &mut self,
        lot: &Lot,
        route: &Route,
        lane: Option<Lane>,
    ) -> Result<Result<(usize, Fit), Reason>, Failure> {
        let sites = lot.nearby.iter().map(|&i| &self.sites[i]);
        // Each point adds a strip and a bend.
        let strips = 2 * route.path.len() as u64 + 1;
        // The strips stay on the lot and the lane, and the last step goes on to a well.
        let lane = lane.as_ref().map(|lane| &lane.strip.shape[..]);
        let places = lot.ring.iter().chain(lane.unwrap_or_default());
        let places: Vec<_> = places.chain(&route.path).copied().collect();
        let around = bounds(&places, 2.0 * WALK + REACH);
        let wells = self.index.wells_in(&around, self.effort)?;
        // Most routes take up little of a large lot.
        let around = bounds(&route.path, 2.0 * WALK + REACH);
        let near = wells.iter().filter(|well| around.holds(well.point)).count();
        self.effort.pass(
            strips,
            &around,
            sites,
            near as u64 + wells.len().div_ceil(50) as u64,
        )?;
        self.effort.compare(strips, lot.ring.len() as u64)?;
        let goal = route.well.as_ref().and_then(|id| self.index.well(id));
        let sites = self.nearby(lot);
        Ok(fit_among(&lot.ring, &sites, route, &wells, goal, lane))
    }

    /// Adds a route that fits to its lot.
    fn connect(
        &mut self,
        lot: &mut Lot,
        route: Route,
        nearby: usize,
        fit: Fit,
        gates: Vec<Gate>,
    ) -> Result<(), Failure> {
        let mut occupants = lot.occupants.iter();
        let site = occupants.find(|&&i| self.sites[i].id == route.structure);
        let (Some(&site), Some(&door)) = (site, route.path.first()) else {
            return Ok(());
        };
        // When two buildings have the same id, the first nearby and the first on the
        // lot can be different. A face of one doesn't belong to the other.
        let face = fit.face;
        let known = face.known && lot.nearby[nearby] == site;
        let site = &mut self.sites[site];
        site.court_door = Some(door);
        if !known {
            site.court_faces.push(CourtFace {
                edge: face.edge,
                start: face.start,
                end: face.end,
                door_only: true,
            });
            let allowed = site.projections.iter().any(|p| {
                p.edge == face.edge && p.start <= face.start + 1e-6 && p.end >= face.end - 1e-6
            });
            if !allowed {
                site.projections.push(Projection {
                    edge: face.edge,
                    start: face.start,
                    end: face.end,
                    distance: [1.5, 1.5],
                    above: site.floor,
                    ground: None,
                });
            }
        }
        for strip in fit.strips {
            self.reserve(strip, Some(&lot.parcel.id))?;
            self.pave(&strip, 0.004)?;
        }
        if route.path.len() > 1 && lot.parcel.access.is_empty() {
            lot.parcel.access.clone_from(&route.path);
        }
        lot.parcel.routes.push(route);
        self.paths.gates.extend(gates);
        Ok(())
    }

    /// Lays the surveyed routes of a lot.
    fn survey(&mut self, lot: &mut Lot) -> Result<(), Failure> {
        let known = self.index.lines(&lot.surveyed);
        let fences = every_fence(lot, self.index);
        for surveyed in &lot.survey.routes {
            let refuse = |reason: Reason| {
                faulty(format!(
                    "{}/{}: {reason}",
                    lot.parcel.id, surveyed.structure
                ))
            };
            let path: Vec<_> = surveyed.path.iter().copied().map(metres).collect();
            let [.., last, end] = path[..] else {
                return Err(refuse("Invalid court door"));
            };
            let mut gates = Vec::new();
            if surveyed.gate {
                self.effort
                    .cross(1, lot.ring.len() as u64 + fences.len() as u64)?;
                let sides = lot.ring.iter().enumerate();
                let side = sides
                    .map(|(i, &a)| [a, *at(&lot.ring, i + 1)])
                    .find(|&[a, b]| on(a, b, end))
                    .ok_or_else(|| refuse("Gate outside parcel"))?;
                let gate = fit_gate(side, end, unit(sub(end, last))).map_err(refuse)?;
                if !fences.iter().any(|&[a, b]| on(a, b, end)) {
                    return Err(refuse("Gate has no fence"));
                }
                gates.push(gate);
            }
            let route = Route {
                structure: surveyed.structure.clone(),
                path,
                gate: surveyed.gate.then_some(end),
                well: surveyed.well.clone(),
            };
            self.effort.spend(NAME, lot.occupants.len() as u64)?;
            let mut occupants = lot.occupants.iter();
            if !occupants.any(|&i| self.sites[i].id == route.structure) {
                return Err(refuse("Invalid court door"));
            }
            // A surveyed route has to stay on its lot, even where there is a lane.
            let (nearby, fit) = self.fit(lot, &route, None)?.map_err(refuse)?;
            self.effort
                .cross(fit.strips.len() as u64, known.len() as u64)?;
            for &line in &known {
                let found = openings(line, &fit.strips, |_| Ok(true))?;
                if !found.tight.is_empty() {
                    return Err(refuse("Path too close to fence"));
                }
            }
            self.connect(lot, route, nearby, fit, gates)?;
        }
        Ok(())
    }

    /// Lays the first of some inferred routes that fits. If none does, gives the first reason.
    fn attempt(
        &mut self,
        lot: &mut Lot,
        candidates: Vec<Candidate>,
    ) -> Result<Option<Reason>, Failure> {
        let fences = every_fence(lot, self.index);
        let mut reason = None;
        for Candidate { route, gates } in candidates {
            let (nearby, fit) = match self.fit(lot, &route, lot.lane)? {
                Ok(fit) => fit,
                Err(fault) => {
                    reason = reason.or(Some(fault));
                    continue;
                }
            };
            self.effort
                .cross(fit.strips.len() as u64, fences.len() as u64)?;
            self.effort
                .spend(20 * gates.len() as u64, fences.len() as u64)?;
            self.effort.spend(NAME, lot.occupants.len() as u64)?;
            let gated = |[a, b]: Segment| gates.iter().any(|gate| on(a, b, gate.at));
            let closed = fences.iter().copied().filter(|&line| !gated(line));
            let closed: Vec<_> = closed.collect();
            if fit.strips.iter().any(|strip| hits(strip, &closed)) {
                reason = reason.or(Some("Path crosses fence"));
                continue;
            }
            let mut occupants = lot.occupants.iter().copied();
            let site = occupants.find(|&i| self.sites[i].id == route.structure);
            self.connect(lot, route, nearby, fit, gates)?;
            if let Some(site) = site {
                self.sites[site].court_door_optional = true;
            }
            return Ok(None);
        }
        Ok(reason.or(Some("No well behind the door")))
    }

    /// Finds a route for one of the houses on a lot. There can be none.
    fn infer(&mut self, lot: &mut Lot, home: usize) -> Result<(), Failure> {
        let home = lot.homes[home].clone();
        let house = &self.sites[home.site];
        let id = house.id.clone();
        let doors = doors(&home, house);
        let corners = lot.nearby.iter().map(|&i| self.sites[i].ring.len() as u64);
        let sides = corners.sum::<u64>()
            + lot.ring.len() as u64
            + lot.surveyed.len() as u64
            + lot.fences.len() as u64;
        self.effort.cross(doors.len() as u64, sides)?;
        // A path straight out of a door ends at the boundary at the latest.
        let places: Vec<_> = lot.ring.iter().chain(&doors).copied().collect();
        let around = bounds(&places, WALK + REACH);
        let wells = self.index.wells_in(&around, self.effort)?;
        // Each well straight behind a door is compared with the outline of the lot.
        let steps = 20 + 5 * lot.ring.len() as u64;
        self.effort
            .spend(steps * doors.len() as u64, wells.len() as u64)?;

        let lane = lot.lane;
        // Where a path straight out of a door joins the lane
        let join = |door: Point| match lane {
            // Rounding can put the lot a little out of line with its row.
            Some(lane) if home.slack != 0.0 => {
                let [a, b] = lane.strip.line;
                let axis = sub(b, a);
                let depth = cross(sub(a, door), axis) / cross(home.out, axis);
                shift(door, home.out, depth)
            }
            _ => home
                .plot
                .point(home.plot.u(door), lane.map_or(0.0, |lane| lane.v)),
        };
        let mut reason = None;
        if let (Some(end), Some(well)) = (lane.and_then(|lane| lane.end), lot.well) {
            let routes = lane_routes(&id, &doors, join, end, &self.index.wells[well]);
            reason = self.attempt(lot, routes)?;
            if reason.is_none() {
                return Ok(());
            }
        }
        let own = doors.iter();
        let own = own
            .flat_map(|&door| well_routes(&lot.ring, &id, door, home.out, wells.iter().copied()));
        let own = own.collect();
        let Some(failed) = self.attempt(lot, own)? else {
            return Ok(());
        };
        lot.reason = reason.or(lot.reason).or(Some(failed));
        if lane.is_some() {
            let routes = doors.iter().map(|&door| Candidate {
                route: Route {
                    structure: id.clone(),
                    path: vec![door, join(door)],
                    gate: None,
                    well: None,
                },
                gates: Vec::new(),
            });
            if self.attempt(lot, routes.collect())?.is_none() {
                return Ok(());
            }
        }
        let around = Surroundings {
            lot: &lot.ring,
            sites: &self.nearby(lot),
            wells: &wells,
            fences: &every_fence(lot, self.index),
        };
        let house = &self.sites[home.site];
        let routes = straight_routes(&around, house, &doors, home.out, !lot.open);
        self.attempt(lot, routes)?;
        Ok(())
    }
}

/// The surveyed fences in and around a lot, then its inferred ones
fn every_fence(lot: &Lot, index: &Index) -> Vec<Segment> {
    let mut lines = index.lines(&lot.surveyed);
    lines.extend(lot.fences.iter().map(|fence| fence.line));
    lines
}

/// The places to try for a door in the rear walls of a house, from the best
fn doors(home: &Home, house: &Site) -> Vec<Point> {
    let doors = home.faces.iter().flat_map(|face| {
        let half = snap((face.end - face.start) / 2.0);
        let axis = unit(edge(&house.ring, face.edge));
        let start = *at(&house.ring, face.edge);
        let fits = move |d: &f64| *d == 0.0 || d.abs() <= half - 1.0;
        let shifts = SHIFTS.into_iter().filter(fits);
        shifts.map(move |d| shift(start, axis, face.start + half + d))
    });
    doors.collect()
}
