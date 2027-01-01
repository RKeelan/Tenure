//! The plants and outdoor objects of a town's lots.

use tenure_buildings::catalogue::Vector;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, centre, edge, greatest, least, left, rectangle, right, snap, unit,
};
use tenure_buildings::numbers::round;
use tenure_buildings::site::Site;
use tenure_town::town::Work;

use crate::access::{Bounds, PANEL, WALK, Well, bounds, contains, footprint};
use crate::crowd::{Barriers, Crowd, MARGIN, Parts, Shape, Visitor, meets, outline_of};
use crate::effort::Effort;
use crate::index::Index;
use crate::lots::{BACK_LANE, Home, Lot};
use crate::outdoors::{Outdoors, Stance, corridor};
use crate::plot::plot_of;
use crate::routes::Reserved;
use crate::tree::Tree;

const CROPS: [&str; 3] = ["vegetables", "beans", "herbs"];
/// The most shapes around a lot that are gathered for all of its plants at once. Around a larger lot
/// they are gathered for each plant.
pub(crate) const MOST_AROUND: usize = 4_000;
/// The steps to try a plant
const PLANT: u64 = 1_000;
/// The steps to pass over a place for one
const STEP: u64 = 50;
/// The steps for a corner to find the box round a shape
const BOX: u64 = 5;
/// The bytes of a plant's shape while its lot is being planted
const SHAPE: u64 = 200;

/// What stands in a town before its lots are furnished, and what has been planted since
pub(crate) struct Grounds<'t> {
    pub(crate) parts: Parts<'t>,
    pub(crate) sites: &'t [Site],
    pub(crate) index: &'t Index<'t>,
    reserved: &'t [Reserved],
    /// As [`MOST_AROUND`], which the tests change
    most_around: usize,
    by_path: Tree,
    /// The space that each well takes
    wells: Vec<[Point; 4]>,
    by_well: Tree,
    /// The barriers that aren't planted here
    pub(crate) standing: Vec<Barriers>,
    /// The lots, whose plants are inside them
    by_lot: Tree,
    /// For each lot so far, the places of its works in the list, and a box round its plants
    planted: Vec<([usize; 2], Bounds)>,
}

impl<'t> Grounds<'t> {
    pub(crate) fn new(
        parts: Parts<'t>,
        sites: &'t [Site],
        index: &'t Index<'t>,
        reserved: &'t [Reserved],
        lots: &[Lot],
        most_around: usize,
    ) -> Self {
        let print = |well: &Well| footprint(parts, "well", well.point, well.axis, None);
        let wells: Vec<_> = index.wells.iter().map(print).collect();
        Self {
            parts,
            sites,
            index,
            reserved,
            most_around,
            by_path: Tree::new(reserved.iter().map(|r| r.bounds)),
            by_well: Tree::new(wells.iter().map(|well| bounds(well, 0.0))),
            wells,
            standing: Vec::new(),
            by_lot: Tree::new(lots.iter().map(|lot| bounds(&lot.ring, MARGIN))),
            planted: Vec::with_capacity(lots.len()),
        }
    }

    /// The areas kept clear for paths whose boxes meet one
    fn paths(&self, area: &Bounds, effort: &mut Effort) -> Result<Vec<&'t Reserved>, Failure> {
        let near = effort.search(&self.by_path, area)?.into_iter();
        Ok(near.map(|i| &self.reserved[i]).collect())
    }

    /// Whether a shape is on a path
    pub(crate) fn blocks(&self, shape: &[Point], effort: &mut Effort) -> Result<bool, Failure> {
        for path in self.paths(&bounds(shape, 0.0), effort)? {
            if meets(shape, Shape::Ring(&path.strip.shape), effort)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The space that the wells take that aren't apart from a box, with their places
    pub(crate) fn wells(
        &self,
        area: &Bounds,
        effort: &mut Effort,
    ) -> Result<Vec<(usize, [Point; 4])>, Failure> {
        let near = effort.about(&self.by_well, area)?.into_iter();
        Ok(near.map(|i| (i, self.wells[i])).collect())
    }

    /// Visits the barriers and the plants whose boxes meet one, until the visitor says to stop. Gives
    /// whether it did.
    pub(crate) fn visit(
        &self,
        works: &[Work],
        area: &Bounds,
        effort: &mut Effort,
        visitor: &mut Visitor,
    ) -> Result<bool, Failure> {
        for barriers in &self.standing {
            if barriers.visit(works, area, self.parts, effort, visitor)? {
                return Ok(true);
            }
        }
        let lots = effort.search(&self.by_lot, area)?.into_iter();
        for &([from, to], around) in lots.filter_map(|lot| self.planted.get(lot)) {
            if !around.meet(area) {
                continue;
            }
            effort.spend(200, (to - from) as u64)?;
            for work in &works[from..to] {
                let Work::Object(object) = work else {
                    continue;
                };
                let shape = outline_of(object, self.parts);
                let around = bounds(&shape, 0.0);
                if around.meet(area) && visitor(&around, shape, effort)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Plants a lot, the next in the list.
    pub(crate) fn furnish(
        &mut self,
        lot: &Lot,
        outdoors: &mut Outdoors<'t>,
        effort: &mut Effort,
    ) -> Result<(), Failure> {
        let first = outdoors.works().len();
        let mut garden = Garden {
            grounds: self,
            lot,
            extent: bounds(&lot.ring, 0.0),
            crowd: None,
            lane: None,
            plants: bounds(&[], 0.0),
            shapes: 0,
            outdoors,
            effort,
        };
        garden.furnish()?;
        let Garden { plants, shapes, .. } = garden;
        effort.release(SHAPE, shapes);
        self.planted.push(([first, outdoors.works().len()], plants));
        Ok(())
    }
}

/// The shapes that a plant has to keep clear of
struct Around<'t> {
    crowd: Crowd<'t>,
    /// Whether these are only the lot's own plants, because there is too much else
    own: bool,
}

/// A lot that is being furnished
struct Garden<'g, 't> {
    grounds: &'g Grounds<'t>,
    lot: &'g Lot<'g>,
    extent: Bounds,
    /// There is none before the first plant.
    crowd: Option<Around<'t>>,
    /// The bare earth behind a private yard, which nothing is planted on
    lane: Option<[Point; 4]>,
    /// A box round the plants
    plants: Bounds,
    /// How many of the plants are in the crowd
    shapes: u64,
    outdoors: &'g mut Outdoors<'t>,
    effort: &'g mut Effort,
}

impl<'t> Garden<'_, 't> {
    fn furnish(&mut self) -> Result<(), Failure> {
        let lot = self.lot;
        if let Some(home) = lot.homes.first() {
            if lot.regular {
                // Earth on the back lane, as far as the far side of a shared one
                let depth = if lot.open {
                    greatest(3.0, lot.lane.map_or(0.0, |lane| lane.v) + WALK / 2.0)
                } else if lot.survey.fences.is_empty() {
                    BACK_LANE
                } else {
                    0.0
                };
                if depth > 0.0 {
                    let end = |u| home.plot.point(u, depth / 2.0);
                    let lane = corridor(end(0.0), end(home.plot.frame.along), depth);
                    self.outdoors.cover("earth", &lane, -0.006, self.effort)?;
                    self.lane = (!lot.open).then_some(lane);
                }
            }
            if !lot.open {
                self.furnish_yard(home)?;
            }
        }
        self.furnish_land()
    }

    /// Visits everything near a box that a plant on the lot has to keep clear of, besides the lot's own
    /// plants, until the visitor says to stop. Gives whether it did. Only the paths and barriers whose
    /// boxes meet that of the lot count.
    fn visit(
        &mut self,
        area: &Bounds,
        mut visitor: impl FnMut(Shape<'t>, &mut Effort) -> Result<bool, Failure>,
    ) -> Result<bool, Failure> {
        let Self {
            grounds,
            lot,
            extent,
            ..
        } = *self;
        let effort = &mut *self.effort;
        for &i in &lot.occupants {
            let ring = grounds.sites[i].ring.as_slice();
            effort.spend(BOX, 1 + ring.len() as u64)?;
            if !bounds(ring, 0.0).apart(area) && visitor(Shape::Ring(ring), effort)? {
                return Ok(true);
            }
        }
        for pond in self.outdoors.ponds_about(area, effort)? {
            if visitor(Shape::Ring(pond), effort)? {
                return Ok(true);
            }
        }
        for (_, print) in grounds.wells(area, effort)? {
            if visitor(Shape::Square(print), effort)? {
                return Ok(true);
            }
        }
        for path in grounds.paths(area, effort)? {
            if path.bounds.meet(&extent) && visitor(Shape::Square(path.strip.shape), effort)? {
                return Ok(true);
            }
        }
        if let Some(lane) = self.lane
            && visitor(Shape::Square(lane), effort)?
        {
            return Ok(true);
        }
        let works = self.outdoors.works();
        grounds.visit(works, area, effort, &mut |around, shape, effort| {
            Ok(around.meet(&extent) && visitor(Shape::Square(shape), effort)?)
        })
    }

    /// Places a part if it fits on the lot, clear of everything else.
    fn plant(
        &mut self,
        part: &str,
        p: Point,
        axis: Point,
        scale: Option<Vector>,
    ) -> Result<(), Failure> {
        self.effort.spend(PLANT, 1)?;
        self.effort.cross(1, self.lot.ring.len() as u64)?;
        let shape = footprint(self.grounds.parts, part, p, axis, scale);
        if !contains(&self.lot.ring, &shape) {
            return Ok(());
        }
        let mut around = match self.crowd.take() {
            Some(around) => around,
            None => self.surroundings()?,
        };
        let blocked = around.crowd.blocks(&shape, self.effort)?
            || around.own
                && self.visit(&bounds(&shape, MARGIN), |other, effort| {
                    meets(&shape, other, effort)
                })?;
        if !blocked {
            around.crowd.add(Shape::Square(shape));
            self.plants = self.plants.with(&bounds(&shape, 0.0));
            self.effort.add(1)?;
            self.effort.hold(SHAPE, 1)?;
            self.shapes += 1;
            let stance = Stance {
                axis,
                scale,
                ..Stance::default()
            };
            self.outdoors.place(part, p, stance);
        }
        self.crowd = Some(around);
        Ok(())
    }

    /// What the first plant has to keep clear of
    fn surroundings(&mut self) -> Result<Around<'t>, Failure> {
        let mut crowd = Crowd::default();
        let most = self.grounds.most_around;
        let own = self.visit(&bounds(&self.lot.ring, MARGIN), |shape, effort| {
            effort.spend(BOX, 20 + shape.as_ref().len() as u64)?;
            crowd.add(shape);
            Ok(crowd.len() > most)
        })?;
        if own {
            crowd = Crowd::default();
        }
        Ok(Around { crowd, own })
    }

    fn furnish_yard(&mut self, home: &Home) -> Result<(), Failure> {
        let site = &self.grounds.sites[home.site];
        let (width, depth) = (home.width, home.depth);
        let (wide, deep) = (width + home.slack, depth + home.slack);
        let point = |u, v| home.plot.point(u, v);
        let axis = home.plot.frame.x;
        // A seed can be any 32 bits, which is all that an index has in WebAssembly.
        let crop = |n| CROPS[(site.seed as usize % CROPS.len() + n) % CROPS.len()];
        if !self.lot.regular {
            if deep > 4.0 {
                self.plant(crop(0), point(1.32, depth - 2.5), axis, None)?;
            }
            return Ok(());
        }
        if wide < 5.7 || deep < 6.0 {
            return Ok(());
        }
        self.plant(crop(0), point(1.32, depth - 2.5), axis, None)?;
        let smith = site.establishments.iter().any(|e| e.kind == "smithy");
        let item = site.seed % 7;
        if (smith || item == 4) && wide >= 6.25 && deep >= 6.4 {
            // The open side is turned towards the central path.
            let part = if smith { "workshop" } else { "woodshed" };
            self.plant(part, point(width - 1.38, depth - 2.35), right(axis), None)?;
        } else if item == 5 {
            self.plant("laundry", point(width - 1.4, depth - 2.1), left(axis), None)?;
        } else if item != 0 {
            let part = match item {
                1 => "water-tub",
                2 => "chopping-block",
                _ => "hen",
            };
            self.plant(part, point(width - 1.2, depth - 1.65), axis, None)?;
        }
        if deep < 15.0 {
            return Ok(());
        }
        self.plant("sapling", point(width - 1.3, depth - 5.0), axis, None)?;
        self.plant(crop(1), point(1.32, depth - 6.0), axis, None)?;
        // The canopy fills the space between the side fence and the path.
        let middle = home.plot.u(home.door);
        let canopy = least(0.68, (middle - WALK / 2.0 - PANEL - 0.04) / 3.7);
        let u = PANEL + 0.02 + 1.85 * canopy;
        let size = Some([canopy, 0.8, canopy]);
        self.plant("fruit-tree", point(u, depth - 10.0), axis, size)?;
        self.plant("privy", point(1.0, 2.1), axis.map(|n| -n), None)
    }

    /// Covers and plants a lot that is used for more than a yard.
    fn furnish_land(&mut self) -> Result<(), Failure> {
        let purpose = self.lot.parcel.purpose.as_str();
        let surface = match purpose {
            "green" | "garden" | "field" => "ground",
            "court" => "paving",
            "lane" | "farmyard" => "earth",
            _ => return Ok(()),
        };
        let whole = &self.lot.parcel.ring;
        self.outdoors.cover(surface, whole, -0.01, self.effort)?;
        let ring = &self.lot.ring;
        let Some(plot) = plot_of(ring, unit(edge(ring, 0))) else {
            return Ok(());
        };
        let point = |u, v| plot.point(u, v);
        let x = plot.frame.x;
        let (w, d) = (snap(plot.frame.along), snap(plot.frame.across));
        match purpose {
            "garden" => {
                for i in steps(2.0, 3.0, w - 1.0) {
                    self.effort.spend(STEP, 1)?;
                    if (i - w / 2.0).abs() < 1.8 {
                        continue;
                    }
                    for j in steps(3.0, 3.6, d * 0.55 - 1.5) {
                        let crop = CROPS[round(i + j) as usize % CROPS.len()];
                        self.plant(crop, point(i, j), x, None)?;
                    }
                }
                for i in steps(3.0, 5.0, w - 2.0) {
                    self.effort.spend(STEP, 1)?;
                    for j in steps(d * 0.55 + 3.0, 5.0, d - 2.0) {
                        self.effort.spend(STEP, 1)?;
                        if (i - w / 2.0).abs() > 2.0 {
                            self.plant("fruit-tree", point(i, j), x, None)?;
                        }
                    }
                }
            }
            "field" => {
                // It stays inside the sides of a lot that is a little out of square.
                let fill = if rectangle(ring) { 1.0 } else { 0.97 };
                let size = [(fill * w) / 12.0, 1.0, (fill * d) / 36.0];
                self.plant("field-winter", centre(whole), x, Some(size))?;
            }
            "farmyard" if d >= 14.0 && w >= 4.0 => {
                self.plant("hay-cart", point(w / 2.0, 5.0), x, None)?;
                self.plant("trough", point(w / 2.0, d - 2.0), x, None)?;
                self.plant("horse", point(w / 2.0, d - 5.0), x, None)?;
            }
            "green" if w >= 3.0 => {
                for j in steps(3.0, 7.0, d - 2.0) {
                    self.plant("sapling", point(w / 2.0, j), x, None)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The numbers from one up to another. Each is the last with the step added, so that they are rounded
/// as the client's are.
fn steps(from: f64, step: f64, to: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(from), move |n| Some(n + step)).take_while(move |&n| n < to)
}
