//! What stands in a town, with what makes it quick to search.

use std::collections::BTreeMap;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, at, dot, edge, inside, sub, unit};
use tenure_buildings::site::Site;
use tenure_town::town::Parcel;

use crate::access::{Bounds, PANEL, Segment, Strip, Well, bounds, distance, hits};
use crate::effort::Effort;
use crate::layers::{MOST_BUILDINGS, MOST_LOTS, MOST_SURVEYED_IN_ALL};
use crate::tree::Tree;
use crate::{check_outline, faulty};

/// The most wells, which is one for each building
pub(crate) const MOST_WELLS: usize = MOST_BUILDINGS;
/// More than rounding can hide in a distance
const SLACK: f64 = 1e-3;

/// The wells and the surveyed fences of a town, and what is near a place in it
pub struct Index<'a> {
    pub wells: &'a [Well],
    /// The surveyed fences of every lot
    pub fences: &'a [Segment],
    /// The first well with each id
    names: BTreeMap<&'a str, usize>,
    pub(crate) by_building: Tree,
    pub(crate) by_well: Tree,
    pub(crate) by_fence: Tree,
}

impl<'a> Index<'a> {
    pub fn new(sites: &[Site], wells: &'a [Well], fences: &'a [Segment]) -> Result<Self, Failure> {
        if sites.len() > MOST_BUILDINGS {
            return Err(faulty("Too many buildings"));
        }
        if wells.len() > MOST_WELLS {
            return Err(faulty("Too many wells"));
        }
        if fences.len() > MOST_SURVEYED_IN_ALL {
            return Err(faulty("Too many fences"));
        }
        for site in sites {
            if site.ring.is_empty() {
                return Err(faulty("Building without an outline"));
            }
            check_outline(&site.ring)?;
        }
        let mut names = BTreeMap::new();
        for (i, well) in wells.iter().enumerate() {
            names.entry(well.id.as_str()).or_insert(i);
        }
        Ok(Self {
            wells,
            fences,
            names,
            by_building: Tree::new(sites.iter().map(|site| bounds(&site.ring, 0.0))),
            by_well: Tree::new(wells.iter().map(|well| bounds(&[well.point], 0.0))),
            by_fence: Tree::new(fences.iter().map(|line| bounds(line, PANEL))),
        })
    }

    /// The first well with an id
    pub(crate) fn well(&self, id: &str) -> Option<&'a Well> {
        self.names.get(id).map(|&i| &self.wells[i])
    }

    /// The wells that aren't apart from a box, in the order of the list
    pub(crate) fn wells_in(
        &self,
        extent: &Bounds,
        effort: &mut Effort,
    ) -> Result<Vec<&'a Well>, Failure> {
        let near = effort.about(&self.by_well, extent)?;
        Ok(near.into_iter().map(|i| &self.wells[i]).collect())
    }

    /// The lines of some surveyed fences, given their places
    pub(crate) fn lines(&self, places: &[usize]) -> Vec<Segment> {
        places.iter().map(|&i| self.fences[i]).collect()
    }

    /// Whether a path meets a surveyed fence
    pub(crate) fn fenced(&self, path: &Strip, effort: &mut Effort) -> Result<bool, Failure> {
        let near = effort.about(&self.by_fence, &bounds(&path.shape, SLACK))?;
        effort.cross(1, near.len() as u64)?;
        Ok(hits(path, &self.lines(&near)))
    }
}

/// Turns wells to face as their surroundings do.
pub struct Facing<'a> {
    parcels: &'a [Parcel],
    by_lot: Tree,
    /// The lots with a side that has no length. Such a lot can have no distance from a point.
    odd: Vec<usize>,
}

/// How much nearer a lot has to be than the ones before it
const NEARER: f64 = 1e-3;

impl<'a> Facing<'a> {
    pub fn new(parcels: &'a [Parcel]) -> Result<Self, Failure> {
        if parcels.len() > MOST_LOTS {
            return Err(faulty("Too many lots"));
        }
        for Parcel { ring, .. } in parcels {
            check_outline(ring)?;
            if ring.is_empty() {
                return Err(faulty("Lot without an outline"));
            }
        }
        let odd = |ring: &[Point]| {
            let mut sides = (0..ring.len()).map(|i| sub(*at(ring, i + 1), ring[i]));
            sides.any(|d| !(dot(d, d) > 0.0 && dot(d, d).is_finite()))
        };
        let places = 0..parcels.len();
        Ok(Self {
            parcels,
            by_lot: Tree::new(parcels.iter().map(|parcel| bounds(&parcel.ring, 0.0))),
            odd: places.filter(|&i| odd(&parcels[i].ring)).collect(),
        })
    }

    /// How far a lot is from a point
    fn apart(&self, place: usize, point: Point, effort: &mut Effort) -> Result<f64, Failure> {
        let ring = &self.parcels[place].ring;
        effort.compare(1, ring.len() as u64)?;
        Ok(if inside(ring, point, true) {
            0.0
        } else {
            distance(point, ring)
        })
    }

    /// The direction of the nearest lot to a well. The first of those that are about as near counts.
    pub fn axis(&self, point: Point, effort: &mut Effort) -> Result<Point, Failure> {
        // A lot without a distance puts the ones before it out of the running.
        let mut from = 0;
        for &i in self.odd.iter().rev() {
            if self.apart(i, point, effort)?.is_nan() {
                from = i + 1;
                break;
            }
        }
        let axis = |i: usize| unit(edge(&self.parcels[i].ring, 0));
        if from == self.parcels.len() {
            return Ok(from.checked_sub(1).map_or([1.0, 0.0], axis));
        }
        let mut radius = 16.0;
        loop {
            let everywhere = radius > 1e9;
            let near = if everywhere {
                (0..self.parcels.len()).collect()
            } else {
                effort.about(&self.by_lot, &bounds(&[point], radius))?
            };
            let mut distances = Vec::new();
            for i in near.into_iter().filter(|&i| i >= from) {
                let apart = self.apart(i, point, effort)?;
                if everywhere || apart < radius - SLACK {
                    distances.push((i, apart));
                }
            }
            // Lots beyond a gap wider than `NEARER` make no difference to those before it.
            let mut sorted: Vec<_> = distances.iter().map(|&(_, apart)| apart).collect();
            sorted.sort_by(f64::total_cmp);
            sorted.push(if everywhere {
                f64::INFINITY
            } else {
                radius - SLACK
            });
            if sorted.windows(2).any(|w| w[1] - w[0] > 2.0 * NEARER) {
                let mut best = (f64::INFINITY, from);
                for (i, apart) in distances {
                    if apart <= best.0 - NEARER {
                        best = (apart, i);
                    }
                }
                return Ok(axis(best.1));
            }
            if everywhere {
                return Err(faulty("Too far apart"));
            }
            radius *= 4.0;
        }
    }
}
