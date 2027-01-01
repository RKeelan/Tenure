//! What the lots of a town are used for, and the fences of their yards.
//!
//! A [`Lot`] refers to buildings and wells by their places in the town's lists.

use std::collections::{BTreeMap, BTreeSet};

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, at, dot, edge, frame, greatest, inside, least, length, on, order, rectangle, right,
    shift, snap, unit,
};
use tenure_buildings::numbers::round;
use tenure_buildings::site::{CourtFace, Site};
use tenure_town::town::Parcel;

use crate::access::{
    Bounds, REACH, Reason, Segment, Strip, Well, bounds, distance, outline, strip,
};
use crate::align::rounding_of;
use crate::effort::Effort;
use crate::index::Index;
use crate::infer::SHALLOWEST;
use crate::layers::{self, metres};
use crate::outdoors::corridor;
use crate::plot::{Plot, plot_of, whole};
use crate::{check_outline, faulty};

/// A line of fence, and the part that its panels are
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fence {
    pub line: Segment,
    pub kind: &'static str,
}

/// A house with a yard behind it
#[derive(Clone, Debug, PartialEq)]
pub struct Home {
    pub site: usize,
    /// The rear walls, from the longest. A house with a wing has more than one.
    pub faces: Vec<CourtFace>,
    /// The direction along the longest rear wall
    pub axis: Point,
    /// The direction out of that wall
    pub out: Point,
    /// The lot, seen from its rear boundary
    pub plot: Plot,
    pub width: f64,
    /// The distance from the rear boundary to the longest rear wall
    pub depth: f64,
    /// How much of the size of the yard rounding can hide
    pub slack: f64,
    /// The distance from the rear boundary to the furthest rear wall
    pub limit: f64,
    /// The middle of the longest rear wall
    pub door: Point,
}

/// A lane across a yard to a well that it shares with others
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lane {
    /// The distance from the rear boundary to the middle of the lane
    pub v: f64,
    /// The whole lane, which can go on through other yards
    pub strip: Strip,
    /// Where to leave the lane for the well
    pub end: Option<Point>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lot<'a> {
    pub parcel: Parcel,
    /// The same lot in the city's record
    pub survey: &'a layers::Parcel,
    /// Its corners
    pub ring: Vec<Point>,
    /// The buildings that stand on it
    pub occupants: Vec<usize>,
    /// The buildings in and around it
    pub nearby: Vec<usize>,
    /// The surveyed fences in and around it
    pub surveyed: Vec<usize>,
    /// The houses with a yard on it, from the one that is furthest from the rear boundary
    pub homes: Vec<Home>,
    /// Whether it is common ground, with no fence or gate at the back
    pub open: bool,
    /// The well that it shares with other lots
    pub well: Option<usize>,
    /// Whether it is a rectangular yard as wide as its house
    pub regular: bool,
    /// The fences that aren't on record. There are none if some are.
    pub fences: Vec<Fence>,
    pub lane: Option<Lane>,
    /// Why no path leads to the well
    pub reason: Option<Reason>,
}

/// The kinds of house that have a yard
pub const HOMES: [&str; 3] = ["house", "small-house", "lodging-house"];
/// The other kinds that people live in
const DWELLINGS: [&str; 3] = ["cottage", "farmhouse", "great-house"];
/// The distance from the rear boundary within which a well serves the yards around it. One further
/// inside a yard belongs to the household.
const COMMON: f64 = 3.5;
/// The same on the other side of the boundary, where a lane in the yard has to reach it
const OUTSIDE: f64 = REACH - SHALLOWEST;
/// The space between a rear fence and the rear boundary
pub const BACK_LANE: f64 = 1.0;

/// The bytes of a lot
const LOT: u64 = 700;
/// The bytes for a corner of a lot, with a fence beside it
const CORNER: u64 = 100;
/// The bytes of a house with a yard
const HOME: u64 = 500;
/// The bytes of a rear wall
const FACE: u64 = 40;

impl Home {
    /// The yard of a house on a lot, if it has one
    fn find(place: usize, site: &Site, ring: &[Point]) -> Option<Self> {
        let first = site.court_faces.first()?;
        if !HOMES.contains(&site.kind.as_str()) {
            return None;
        }
        let axis = unit(edge(&site.ring, first.edge));
        let squared = plot_of(ring, axis);
        let plot = squared.unwrap_or_else(|| frame(ring, axis).into());
        // Rounding to a decimetre recovers the depth of a lot that was squared.
        let deep = |p| match squared {
            Some(_) if !rectangle(ring) => round(plot.v(p) * 10.0) / 10.0,
            _ => snap(plot.v(p)),
        };
        let mut walls: Vec<_> = site
            .court_faces
            .iter()
            .map(|&face| {
                let side = unit(edge(&site.ring, face.edge));
                let middle = (face.start + face.end) / 2.0;
                let door = shift(*at(&site.ring, face.edge), side, middle);
                Wall {
                    face,
                    door,
                    size: snap(face.end - face.start),
                    u: snap(plot.u(door)),
                    v: deep(door),
                }
            })
            .collect();
        // The order doesn't depend on where the footprint begins.
        walls.sort_by(|a, b| {
            let sizes = order(b.size, a.size);
            sizes.then(order(b.v, a.v)).then(order(a.u, b.u))
        });
        Some(Self {
            site: place,
            axis,
            out: right(axis),
            width: snap(plot.frame.along),
            depth: walls[0].v,
            slack: if squared.is_some() && whole(ring) {
                0.1 * rounding_of(axis)
            } else {
                0.0
            },
            limit: walls.iter().map(|w| w.v).fold(f64::NEG_INFINITY, greatest),
            door: walls[0].door,
            faces: walls.iter().map(|wall| wall.face).collect(),
            plot,
        })
    }

    /// A box round the wells that can serve the yard, if there is a simple one
    fn common(&self) -> Option<Bounds> {
        self.plot
            .region([-COMMON, self.width + COMMON], [-OUTSIDE, COMMON])
    }

    /// Whether a well is near enough to the rear boundary to serve the yard
    fn serves(&self, well: &Well) -> bool {
        let (u, v) = (snap(self.plot.u(well.point)), snap(self.plot.v(well.point)));
        u > -COMMON && u < snap(self.width + COMMON) && v > -OUTSIDE && v < COMMON
    }

    /// Whether the lot is a rectangle as wide as the house. `held` says which walls of the house are on
    /// a side of the lot.
    fn fills(&self, site: &Site, ring: &[Point], held: Option<&Vec<bool>>) -> bool {
        let along = self.plot.frame.along;
        let wide = |f: &CourtFace| (along - f.end + f.start).abs() <= 0.01;
        if rectangle(ring) && self.faces.iter().any(wide) {
            return true;
        }
        if self.slack == 0.0 || plot_of(ring, self.axis).is_none() {
            return false;
        }
        let corners = site.ring.len();
        // The wall that meets a face at a corner is along the side of the lot, or the face ends on the
        // side.
        let ends = |corner: bool, wall: usize, off: f64| {
            let wall = wall % corners;
            let side = unit(edge(&site.ring, wall));
            match held {
                Some(held) if corner && dot(side, self.plot.frame.y).abs() > 0.99 => {
                    held.get(wall).is_some_and(|&held| held)
                }
                _ => off.abs() < 0.05,
            }
        };
        self.faces.iter().any(|f| {
            let face = edge(&site.ring, f.edge);
            let point = |d| shift(*at(&site.ring, f.edge), unit(face), d);
            let (p, q) = (point(f.start), point(f.end));
            let last = length(face) - f.end < 1e-6;
            ends(f.start < 1e-6, f.edge + corners - 1, self.plot.u(p))
                && ends(last, f.edge + 1, self.plot.u(q) - along)
                && (self.plot.v(p) - self.plot.v(q)).abs() < 0.3
        })
    }

    /// The fences of a private yard as wide as the house
    fn yard_fences(&self, seed: u32) -> Vec<Fence> {
        let along = self.plot.frame.along;
        let ends = [0.0, along].map(|u| self.plot.point(u, BACK_LANE));
        let kind = if seed.is_multiple_of(3) {
            "hurdle"
        } else {
            "fence"
        };
        let mut fences = vec![Fence { line: ends, kind }];
        fences.extend(self.side_fences(BACK_LANE));
        fences
    }

    /// The fences along the sides of a yard, from a distance from the rear boundary
    pub(crate) fn side_fences(&self, from: f64) -> Vec<Fence> {
        if from > self.depth - 0.1 {
            return Vec::new();
        }
        let sides = [0.0, self.plot.frame.along];
        let line = |u| [from, self.depth].map(|v| self.plot.point(u, v));
        sides.map(|u| fence(line(u))).to_vec()
    }

    /// Fences the boundary as far forward as the furthest rear wall, or all of it if there is a gate
    /// beyond that. Open ground has fences only along its sides, which begin at the distance `from` the
    /// rear.
    fn boundary(&self, ring: &[Point], gates: &[Point], from: Option<f64>) -> Vec<Fence> {
        let past = |&p: &Point| self.plot.v(p) > self.limit + 1e-6;
        let to = (!gates.iter().any(past)).then_some(self.limit);
        let bounds = [(1.0, from), (-1.0, to)];
        let sides = ring.iter().enumerate();
        let fences = sides.filter_map(|(i, &p)| {
            let side = edge(ring, i);
            if from.is_some() && dot(right(unit(side)), self.out) > 0.7 {
                return None;
            }
            let v = self.plot.v(p);
            let rise = self.plot.v(*at(ring, i + 1)) - v;
            // The part of the side between the two distances
            let (mut start, mut end) = (0.0, 1.0);
            for (sign, bound) in bounds {
                let Some(bound) = bound else {
                    continue;
                };
                let (slack, rate) = (sign * (v - bound), sign * rise);
                if rate.abs() < 1e-6 {
                    if slack < 1e-6 {
                        end = 0.0;
                    }
                } else if rate > 0.0 {
                    start = greatest(start, -slack / rate);
                } else {
                    end = least(end, -slack / rate);
                }
            }
            let line = [start, end].map(|t| shift(p, side, t));
            ((end - start) * length(side) > 0.1).then_some(fence(line))
        });
        fences.collect()
    }
}

/// A rear wall
struct Wall {
    face: CourtFace,
    /// Its middle
    door: Point,
    size: f64,
    u: f64,
    v: f64,
}

fn fence(line: Segment) -> Fence {
    Fence {
        line,
        kind: "fence",
    }
}

/// Decides which lots are private and which are shared, and where the private ones have their fences.
/// `surveys` has the same lots in the city's record, in the same order. `held` is what
/// [`align`](crate::align::align) gives.
pub fn classify<'a>(
    parcels: Vec<Parcel>,
    surveys: &'a [layers::Parcel],
    sites: &[Site],
    index: &Index,
    held: &BTreeMap<String, Vec<bool>>,
    effort: &mut Effort,
) -> Result<Vec<Lot<'a>>, Failure> {
    layers::check_parcels(surveys)?;
    if parcels.len() != surveys.len() {
        return Err(faulty("Lots that aren't those on record"));
    }
    let mut places: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, site) in sites.iter().enumerate() {
        places.entry(&site.id).or_default().push(i);
    }
    let around = Around {
        sites,
        index,
        held,
        places,
    };
    let lots = parcels.into_iter().zip(surveys);
    lots.map(|(parcel, survey)| around.classify(parcel, survey, effort))
        .collect()
}

/// A town, with what makes it quick to search
struct Around<'a> {
    sites: &'a [Site],
    index: &'a Index<'a>,
    held: &'a BTreeMap<String, Vec<bool>>,
    /// The places of the buildings with each id
    places: BTreeMap<&'a str, Vec<usize>>,
}

impl Around<'_> {
    fn classify<'a>(
        &self,
        mut parcel: Parcel,
        survey: &'a layers::Parcel,
        effort: &mut Effort,
    ) -> Result<Lot<'a>, Failure> {
        let Self { sites, index, .. } = *self;
        check_outline(&parcel.ring)?;
        let ring = outline(&parcel.ring);
        if ring.is_empty() {
            return Err(faulty("Lot without an outline"));
        }
        // Its fences can follow every side, and the record has its corners too.
        effort.hold(LOT + CORNER * parcel.ring.len() as u64, 1)?;
        let ids = parcel.structures.iter();
        let mut occupants = Vec::new();
        for places in ids.filter_map(|id| self.places.get(id.as_str())) {
            occupants.extend(effort.keep(places.clone())?);
        }
        occupants.sort_unstable();
        occupants.dedup();
        // The street house comes before any house behind it.
        let mut homes = Vec::new();
        for &place in &occupants {
            let faces = sites[place].court_faces.len() as u64;
            effort.cross(1, faces + ring.len() as u64)?;
            effort.hold(HOME + FACE * faces, 1)?;
            homes.extend(Home::find(place, &sites[place], &ring));
        }
        homes.sort_by(|a, b| order(b.depth, a.depth));
        let well = nearest(&homes, index, &ring, effort)?;

        let lived = |&&i: &&usize| {
            let kind = sites[i].kind.as_str();
            HOMES.contains(&kind) || DWELLINGS.contains(&kind)
        };
        let court = parcel.purpose == "court";
        let shared = court || occupants.iter().filter(lived).count() > 1 || well.is_some();
        let open = court || well.is_some();
        let home = homes.first();
        if home.is_some() && parcel.purpose.is_empty() {
            parcel.purpose = match (shared, well) {
                (false, _) => "yard",
                (true, Some(_)) => "well court",
                (true, None) => "shared yard",
            }
            .to_owned();
        }
        let regular = home.is_some_and(|home| {
            let site = &sites[home.site];
            home.depth + home.slack >= 4.0
                && home.width + home.slack >= 4.0
                && home.fills(site, &ring, self.held.get(&site.id))
        });
        let extent = bounds(&ring, REACH);
        let nearby = effort.search(&index.by_building, &extent)?;
        let surveyed = effort.search(&index.by_fence, &extent)?;
        let mut lot = Lot {
            nearby: effort.keep(nearby)?,
            surveyed: effort.keep(surveyed)?,
            fences: Vec::new(),
            lane: None,
            reason: None,
            parcel,
            survey,
            ring,
            occupants,
            homes,
            open,
            well,
            regular,
        };
        if survey.fences.is_empty() {
            lot.fences = lot.inferred_fences(sites, effort)?;
        }
        Ok(lot)
    }
}

/// The well that serves one of the houses and is nearest to the lot
fn nearest(
    homes: &[Home],
    index: &Index,
    ring: &[Point],
    effort: &mut Effort,
) -> Result<Option<usize>, Failure> {
    // Many houses can share a well. Ties go to the first well in the town's list.
    let mut serving = BTreeSet::new();
    for home in homes {
        if serving.len() == index.wells.len() {
            break;
        }
        let near = match home.common() {
            Some(common) => effort.about(&index.by_well, &common)?,
            None => (0..index.wells.len()).collect(),
        };
        effort.spend(20, near.len() as u64)?;
        serving.extend(near.into_iter().filter(|&i| home.serves(&index.wells[i])));
    }
    effort.compare(serving.len() as u64, ring.len() as u64)?;
    let distances = serving.into_iter().map(|i| {
        let well = index.wells[i].point;
        let apart = if inside(ring, well, true) {
            0.0
        } else {
            snap(distance(well, ring))
        };
        (i, apart)
    });
    let nearest = distances.min_by(|a, b| order(a.1, b.1));
    Ok(nearest.map(|(i, _)| i))
}

impl Lot<'_> {
    fn inferred_fences(&self, sites: &[Site], effort: &mut Effort) -> Result<Vec<Fence>, Failure> {
        let ring = &self.ring;
        let gated = self.survey.routes.iter().filter(|route| route.gate);
        let gates = gated.map(|route| route.path.last().copied().map(metres));
        let gates: Option<Vec<_>> = gates.collect();
        let gates = gates.ok_or_else(|| faulty("Empty sequence"))?;
        let count = gates.len() as u64;
        effort.spend(20 * count, ring.len() as u64 + count)?;
        // The sides of a regular yard on open ground depend on its lane.
        let mut fences = match self.homes.first() {
            Some(home) if !self.open && self.regular && gates.is_empty() => {
                home.yard_fences(sites[home.site].seed)
            }
            Some(home) if !self.open => home.boundary(ring, &gates, None),
            Some(home) if !self.regular => home.boundary(ring, &gates, Some(3.0)),
            _ => Vec::new(),
        };
        // A surveyed gate stands in a fence even where there would be none.
        for p in gates {
            if fences
                .iter()
                .any(|Fence { line: [a, b], .. }| on(*a, *b, p))
            {
                continue;
            }
            let mut sides = ring.iter().enumerate().map(|(i, &a)| [a, *at(ring, i + 1)]);
            fences.extend(sides.find(|&[a, b]| on(a, b, p)).map(fence));
        }
        Ok(fences)
    }

    /// The middle path of a rectangular garden
    pub fn garden_path(&self) -> Option<Strip> {
        let plot = plot_of(&self.ring, unit(edge(&self.ring, 0)))?;
        let (along, across) = (plot.frame.along, plot.frame.across);
        if self.parcel.purpose != "garden" || across <= 1.0 {
            return None;
        }
        let line = [0.0, across - 1.0].map(|v| plot.point(along / 2.0, v));
        Some(Strip {
            shape: corridor(line[0], line[1], 1.5),
            line,
        })
    }
}

/// The clear area in front of each street door of a building
pub fn street_doors(site: &Site) -> impl Iterator<Item = Strip> {
    let doors = site.entrances.iter().filter_map(|entrance| entrance.door);
    doors.filter_map(|door| {
        let street = site.streets.get(door.street)?;
        let axis = unit(edge(&site.ring, street.edge));
        let start = shift(*at(&site.ring, street.edge), axis, door.distance);
        let end = shift(start, right(axis), greatest(0.6, street.margins[0]));
        Some(strip(start, end))
    })
}
