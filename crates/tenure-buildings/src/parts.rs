//! The parts that a building's walls, roofs and floors carry.

use crate::catalogue::{Anchor, Axis, Edge, Part, Placement, Row, Rule, Vector};
use crate::failure::{Failure, require_fit};
use crate::finishes::Swaps;
use crate::footprint::{Footprint, Side, Stretch, allowance};
use crate::geometry::{
    Point, centre, cross, dot, edge, greatest, inside, length, micro, order, right, shift, sub,
    unit,
};
use crate::names::Names;
use crate::numbers::round;
use crate::openings::{Eligible, Location, Opening, eligible, resolve_part};
use crate::ranges::Range;
use crate::roofs::roof_height;

/// What a part is on a building for
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The door of one of the site's entrances
    Entrance,
    Surround,
    /// The anchor of its placement. One in an opening has that of the opening or of a shop.
    At(Anchor),
}

impl Role {
    /// Its name in the keys of features
    pub fn name(self) -> &'static str {
        match self {
            Role::Entrance => "entrance",
            Role::Surround => "surround",
            Role::At(anchor) => match anchor {
                Anchor::Edge => "edge",
                Anchor::Bay => "bay",
                Anchor::BayBoundary => "bay-boundary",
                Anchor::Opening => "opening",
                Anchor::Storey => "storey",
                Anchor::Eave => "eave",
                Anchor::Ridge => "ridge",
                Anchor::Ground => "ground",
                Anchor::Roof => "roof",
                Anchor::Shop => "shop",
            },
        }
    }
}

/// A part in its place
#[derive(Clone, Debug, PartialEq)]
pub struct Attachment<'a> {
    pub location: Location,
    pub role: Role,
    /// The name of the part
    pub id: &'a str,
    pub position: Vector,
    /// The direction of its width
    pub axis: Point,
    pub scale: Vector,
    /// The place of the opening that it fills
    pub opening: Option<usize>,
    /// Where a part that goes through a roof meets it. The line goes round the part's clearance and
    /// has a point wherever the roof changes slope.
    pub flashing: Option<Vec<Vector>>,
}

/// Somewhere that a part can go
#[derive(Clone, Copy)]
struct Spot<'a> {
    location: Location,
    point: Point,
    z: f64,
    axis: Point,
    wall: Option<&'a Side>,
    /// The line that several parts can be spread along
    line: Option<[Point; 2]>,
}

/// The most parts that a building can have, and the most along one line. Real ones have far fewer,
/// and a faulty package could ask for enough to use up the memory.
const MOST: usize = 100_000;
const MOST_ON_LINE: f64 = 1000.0;

fn too_many() -> Failure {
    Failure::Faulty("Too many parts".to_owned())
}

/// A point along a wall, at a distance in front of it
pub fn wall_point(wall: &Side, x: f64, out: f64) -> Point {
    shift(shift(wall.a, wall.axis, x), wall.out, out)
}

/// The line where a ring meets the roof above it
fn contact(range: &Range, corners: [Point; 4]) -> Result<Vec<Vector>, Failure> {
    let roof = &range.roof;
    let mut points = Vec::new();
    for (i, &p) in corners.iter().enumerate() {
        let d = edge(&corners, i);
        let mut stops = vec![0.0, 1.0];
        for face in &roof.faces {
            for (j, &q) in face.iter().enumerate() {
                let v = edge(face, j);
                let slant = cross(d, v);
                if slant.abs() < 1e-10 {
                    continue;
                }
                let t = cross(sub(q, p), v) / slant;
                let u = cross(sub(q, p), d) / slant;
                if t > 0.0 && t < 1.0 && (0.0..=1.0).contains(&u) {
                    stops.push(t);
                }
            }
        }
        stops.sort_by(|&a, &b| order(a, b));
        for pair in stops.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b - a < 1e-9 {
                continue;
            }
            let middle = shift(p, d, (a + b) / 2.0);
            require_fit(
                roof.faces.iter().any(|face| inside(face, middle, true)),
                "Part extends beyond roof",
            )?;
            let q = shift(p, d, a);
            points.push([q[0], q[1], roof_height(roof, q)]);
        }
    }
    Ok(points)
}

struct Parts<'a, 'b> {
    known: &'a Names<Part>,
    f: &'b Footprint<'a>,
    ranges: &'b [Range<'a>],
    openings: &'b [Opening<'a>],
    swaps: &'b Swaps<'a>,
    found: Vec<Attachment<'a>>,
}

impl<'a, 'b> Parts<'a, 'b> {
    /// Puts a part at a spot, and stretches it to an opening if it fills one.
    fn place(
        &mut self,
        spot: Spot<'b>,
        at: Anchor,
        name: &'a str,
        offset: Vector,
        role: Role,
        opening: Option<usize>,
    ) -> Result<(), Failure> {
        let (id, part) = resolve_part(self.known, self.swaps, name)?;
        let Location {
            range, side, level, ..
        } = spot.location;
        let (r, axis, normal) = (&self.ranges[range], spot.axis, right(spot.axis));
        let [along, up, out] = offset;
        let position = shift(shift(spot.point, axis, along), normal, out);
        let mut scale = [1.0; 3];
        if let Some(opening) = opening.map(|i| &self.openings[i]) {
            scale[0] = opening.width / part.size[0];
            scale[1] = (opening.head - opening.sill) / part.size[1];
        } else if at == Anchor::BayBoundary && part.stretch.contains(&Axis::Y) {
            scale[1] = r.floors[level - 1].height / part.size[1];
        }
        let mut z = spot.z + up;
        let on_roof = matches!(at, Anchor::Roof | Anchor::Ridge);
        if on_roof {
            let mut faces = r.roof.faces.iter();
            require_fit(
                inside(&r.roof.ring, position, true)
                    && faces.any(|face| inside(face, position, true)),
                "Anchor outside roof",
            )?;
            z = roof_height(&r.roof, position) + up;
        } else if at == Anchor::Ground {
            require_fit(
                inside(&r.floors[0].ring, position, true),
                "Anchor outside footprint",
            )?;
        }
        let [low, high] = part.clearance;
        let mut flashing = None;
        if on_roof {
            let corner = |x, y| shift(shift(position, axis, x), normal, y);
            let corners = [
                corner(low[0], high[2]),
                corner(high[0], high[2]),
                corner(high[0], low[2]),
                corner(low[0], low[2]),
            ];
            let path = contact(r, corners)?;
            flashing = (low[1] + up <= 0.0 && high[1] + up > 0.0).then_some(path);
        }
        if let Some(wall) = spot.wall {
            let from = sub(position, wall.a);
            let x = dot(from, wall.axis);
            let (start, end) = (x + low[0] * scale[0], x + high[0] * scale[0]);
            require_fit(
                micro(start) >= 0.0 && micro(end) <= micro(wall.length),
                "Part outside wall",
            )?;
            let depth = dot(from, wall.out) + high[2] * scale[2];
            if depth > 0.0 {
                let original = &r.floors[0].sides[side];
                let stretch = Stretch {
                    start,
                    end,
                    used: [wall.a, wall.b].map(|p| original.reach(p)),
                    ..Stretch::whole(wall)
                };
                let limit = allowance(self.f.site, wall, z + low[1] * scale[1], stretch);
                require_fit(
                    micro(depth * dot(wall.out, original.out)) <= micro(limit),
                    "Part exceeds projection limit",
                )?;
            }
        }
        if self.found.len() == MOST {
            return Err(too_many());
        }
        self.found.push(Attachment {
            location: spot.location,
            role,
            id,
            position: [position[0], position[1], z],
            axis,
            scale,
            opening,
            flashing,
        });
        Ok(())
    }

    fn opening_spot(&self, opening: &Opening) -> Spot<'b> {
        let Location {
            range, side, level, ..
        } = opening.location;
        let floor = &self.ranges[range].floors[level - 1];
        let wall = &floor.sides[side];
        Spot {
            location: opening.location,
            point: wall_point(wall, opening.centre, opening.out),
            z: floor.base + opening.sill,
            axis: wall.axis,
            wall: Some(wall),
            line: None,
        }
    }

    /// Fills the openings, and puts surrounds round those that have them.
    fn fill_openings(&mut self) -> Result<(), Failure> {
        for (i, opening) in self.openings.iter().enumerate() {
            let spot = self.opening_spot(opening);
            let role = match opening.entrance {
                Some(_) => Role::Entrance,
                None if opening.row.shop => Role::At(Anchor::Shop),
                None => Role::At(Anchor::Opening),
            };
            let parts = [
                Some((opening.part, role)),
                opening
                    .row
                    .surround()
                    .filter(|_| opening.entrance.is_none())
                    .map(|part| (part, Role::Surround)),
            ];
            for (part, role) in parts.into_iter().flatten() {
                self.place(spot, Anchor::Opening, part, [0.0; 3], role, Some(i))?;
            }
        }
        Ok(())
    }

    /// The spots of a placement on a range. `shop` is the one that it is for, if it is for one.
    fn spots(
        &self,
        placement: &Placement,
        r: &'b Range<'a>,
        shop: Option<usize>,
    ) -> Result<Vec<Spot<'b>>, Failure> {
        let includes = |level| placement.storey.is_none_or(|storey| storey.includes(level));
        match placement.at {
            Anchor::Ground | Anchor::Roof | Anchor::Ridge => {
                let ground = placement.at == Anchor::Ground;
                let level = if ground { 1 } else { r.floors.len() };
                if !includes(level) {
                    return Ok(Vec::new());
                }
                let line = r.roof.ridge.filter(|_| placement.at == Anchor::Ridge);
                require_fit(
                    placement.at != Anchor::Ridge || line.is_some(),
                    "Roof has no ridge",
                )?;
                let point = match line {
                    Some([a, b]) => shift(a, sub(b, a), 0.5),
                    None => centre(&r.floors[0].ring),
                };
                Ok(vec![Spot {
                    location: Location {
                        range: r.index,
                        side: 0,
                        edge: None,
                        level,
                        bay: None,
                    },
                    point,
                    z: self.f.site.floor,
                    axis: self.f.front,
                    wall: None,
                    line,
                }])
            }
            Anchor::Shop | Anchor::Opening => {
                let shops_only = placement.at == Anchor::Shop;
                let openings = match shop {
                    Some(shop) => &self.openings[shop..=shop],
                    None => self.openings,
                };
                let openings = openings.iter().filter(|o| {
                    o.location.range == r.index
                        && includes(o.location.level)
                        && (!shops_only || o.row.shop && o.entrance.is_none())
                });
                let spots = openings.map(|o| (o.centre, self.opening_spot(o)));
                let faces = |&(x, spot): &(f64, Spot)| {
                    let (Some(edge), Some(wall)) = (placement.edge, spot.wall) else {
                        return true;
                    };
                    let stretches = eligible(&wall.spans, edge, spot.z, 0.0);
                    stretches.iter().any(|s| s.start <= x && x <= s.end)
                };
                Ok(spots.filter(faces).map(|(_, spot)| spot).collect())
            }
            Anchor::Edge | Anchor::Bay | Anchor::BayBoundary | Anchor::Storey | Anchor::Eave => {
                let mut found = Vec::new();
                for floor in r.floors.iter().filter(|floor| includes(floor.level)) {
                    if placement.at == Anchor::Eave && floor.level != r.floors.len() {
                        continue;
                    }
                    if !self.hall_spots(placement, r, floor.level, &mut found)? {
                        for side in 0..floor.sides.len() {
                            self.wall_spots(placement, r, [floor.level, side], &mut found);
                        }
                    }
                    if found.len() > MOST {
                        return Err(too_many());
                    }
                }
                Ok(found)
            }
        }
    }

    /// Adds the spots of a placement at the bays of a hall. Gives false if it isn't for those.
    fn hall_spots(
        &self,
        placement: &Placement,
        r: &Range,
        level: usize,
        found: &mut Vec<Spot>,
    ) -> Result<bool, Failure> {
        let (extra, along) = match placement.at {
            Anchor::Bay => (0, 0.5),
            Anchor::BayBoundary => (1, 0.0),
            _ => return Ok(false),
        };
        let Some(hall) = &r.hall else {
            return Ok(false);
        };
        let count = hall.count + extra;
        if count as f64 > MOST_ON_LINE {
            return Err(too_many());
        }
        for (side, &[a, b]) in hall.rows.iter().enumerate() {
            for bay in 0..count {
                let t = (bay as f64 + along) / hall.count as f64;
                found.push(Spot {
                    location: Location {
                        range: r.index,
                        side,
                        edge: None,
                        level,
                        bay: Some(bay),
                    },
                    point: shift(a, sub(b, a), t),
                    z: r.floors[level - 1].base,
                    axis: unit(sub(b, a)),
                    wall: None,
                    line: None,
                });
            }
        }
        Ok(true)
    }

    /// Adds the spots of a placement on one wall of a storey.
    fn wall_spots(
        &self,
        placement: &Placement,
        r: &'b Range<'a>,
        [level, side]: [usize; 2],
        found: &mut Vec<Spot<'b>>,
    ) {
        let (floor, at) = (&r.floors[level - 1], placement.at);
        let wall = &floor.sides[side];
        let usual = if at == Anchor::Storey {
            Edge::Principal
        } else {
            Edge::Open
        };
        let selector = placement.edge.unwrap_or(usual);
        let spans = wall.spans.iter();
        let spans = spans.filter(|span| selector != Edge::Court || !span.door_only);
        for Eligible { edge, start, end } in eligible(spans, selector, floor.base, 0.0) {
            let spot = |x: f64| Spot {
                location: Location {
                    range: r.index,
                    side,
                    edge,
                    level,
                    bay: None,
                },
                point: wall_point(wall, x, 0.0),
                z: floor.base,
                axis: wall.axis,
                wall: Some(wall),
                line: None,
            };
            if !matches!(at, Anchor::Bay | Anchor::BayBoundary) {
                let middle = spot((start + end) / 2.0);
                found.push(Spot {
                    z: self.height(at, r, middle.point, floor.base),
                    line: Some([start, end].map(|x| wall_point(wall, x, 0.0))),
                    ..middle
                });
                continue;
            }
            let openings = self.openings.iter().filter(|o| {
                let place = o.location;
                (place.range, place.side, place.level) == (r.index, side, level)
                    && o.centre >= start
                    && o.centre <= end
            });
            let mut places: Vec<_> = openings.map(|o| o.centre).collect();
            if places.is_empty() {
                continue;
            }
            places.sort_by(|&a, &b| order(a, b));
            if at == Anchor::BayBoundary {
                let between = places.windows(2).map(|pair| (pair[1] + pair[0]) / 2.0);
                places = [start].into_iter().chain(between).chain([end]).collect();
            }
            found.extend(places.into_iter().enumerate().map(|(bay, x)| {
                let spot = spot(x);
                Spot {
                    location: Location {
                        bay: Some(bay),
                        ..spot.location
                    },
                    ..spot
                }
            }));
        }
    }

    /// The height of a point that a placement is at: that of the roof for one at the eaves
    fn height(&self, at: Anchor, r: &Range, point: Point, z: f64) -> f64 {
        if at == Anchor::Eave {
            roof_height(&r.roof, point)
        } else {
            z
        }
    }

    /// Puts the parts of a placement on a range.
    fn apply(
        &mut self,
        placement: &'a Placement,
        r: &'b Range<'a>,
        shop: Option<usize>,
    ) -> Result<(), Failure> {
        let (at, part, role) = (placement.at, &placement.part, Role::At(placement.at));
        let offset = placement.offset.unwrap_or([0.0; 3]);
        let spacing = placement.spacing.filter(|&spacing| spacing != 0.0);
        for spot in self.spots(placement, r, shop)? {
            let (Some([a, b]), Some(spacing)) = (spot.line, spacing) else {
                self.place(spot, at, part, offset, role, None)?;
                continue;
            };
            let count = greatest(1.0, round(length(sub(b, a)) / spacing));
            if count > MOST_ON_LINE {
                return Err(too_many());
            }
            for bay in 0..count as usize {
                let point = shift(a, sub(b, a), (bay as f64 + 0.5) / count);
                let spot = Spot {
                    location: Location {
                        bay: Some(bay),
                        ..spot.location
                    },
                    point,
                    z: self.height(at, r, point, spot.z),
                    ..spot
                };
                self.place(spot, at, part, offset, role, None)?;
            }
        }
        Ok(())
    }
}

/// Works out the parts of a building: those that fill its openings, those of its plan, the fittings
/// of its shops, and those of a fire.
pub fn plan_parts<'a>(
    known: &'a Names<Part>,
    f: &Footprint<'a>,
    rule: &'a Rule<Row>,
    ranges: &[Range<'a>],
    openings: &[Opening<'a>],
    swaps: &Swaps<'a>,
) -> Result<Vec<Attachment<'a>>, Failure> {
    let site = f.site;
    let mut parts = Parts {
        known,
        f,
        ranges,
        openings,
        swaps,
        found: Vec::new(),
    };
    parts.fill_openings()?;
    for range in ranges {
        for placement in &rule.placements {
            parts.apply(placement, range, None)?;
        }
    }
    for (i, opening) in openings.iter().enumerate() {
        let mut establishments = site.establishments.iter();
        let Some(shop) = establishments.find(|e| Some(e.id.as_str()) == opening.establishment)
        else {
            continue;
        };
        for placement in rule.fittings.get(&shop.kind).into_iter().flatten() {
            parts.apply(placement, &ranges[opening.location.range], Some(i))?;
        }
    }
    if site.fire {
        for range in ranges {
            for placement in &rule.states.fire {
                parts.apply(placement, range, None)?;
            }
        }
    }
    Ok(parts.found)
}
