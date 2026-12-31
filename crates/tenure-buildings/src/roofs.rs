//! The shape of a range's roof, and the height of the storeys under it.

use std::f64::consts::PI;

use crate::catalogue::{Ridge, Roof, RoofFamily, RoofSide, Vector};
use crate::draws::{Place, draw};
use crate::failure::{Failure, Rejection, require_fit};
use crate::footprint::{Footprint, Side, Stretch, allowance};
use crate::geometry::{
    Frame, Point, area, at, before, between, clamp, clip, cm, convex, cross, dot, edge, frame,
    greatest, least, left, micro, on, rectangle, shift, sub, triangles,
};
use crate::numbers::{atan, tan};
use crate::ranges::{Floor, is_clear};
use crate::site::Site;

/// The roof of a range
#[derive(Clone, Debug, PartialEq)]
pub struct RoofPlan<'a> {
    pub spec: &'a Roof,
    /// The outline of the roof, with its overhang
    pub ring: Vec<Point>,
    /// The box round the ring, with the ridge along `x`
    pub frame: Frame,
    pub rise: f64,
    /// In degrees
    pub pitch: f64,
    /// The elevation of the eaves
    pub eaves: f64,
    /// How far the ridge stops short of each end
    pub hips: [f64; 2],
    pub ridge: Option<[Point; 2]>,
    pub faces: Vec<Vec<Point>>,
    /// The overhanging sides that take the surface of the roof's edge
    pub boards: Vec<Board>,
    /// The slopes. Each gives a share of the rise as a multiple of `u`, a multiple of `v` and a
    /// number to add, where `u` and `v` are a place in the frame.
    pub planes: Vec<Vector>,
}

/// The boards along one side of a roof
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Board {
    pub a: Point,
    pub b: Point,
    /// How far they hang below the underside of the roof
    pub drop: f64,
    /// For a gable, how far the boards on the sides before and after it hang
    pub ends: Option<[f64; 2]>,
}

/// The share of the rise that a slope gives at a point
fn evaluate(frame: &Frame, [a, b, c]: Vector, p: Point) -> f64 {
    a * frame.u(p) + b * frame.v(p) + c
}

/// The elevation of a roof at a point
pub fn roof_height(roof: &RoofPlan, p: Point) -> f64 {
    let share = roof.planes.iter().fold(f64::INFINITY, |share, &plane| {
        least(share, evaluate(&roof.frame, plane, p))
    });
    let share = if roof.spec.family == RoofFamily::Inward {
        1.0 - share
    } else {
        share
    };
    roof.eaves + roof.rise * share
}

/// How far a side can still advance at a height above the original edge's rights
fn room(site: &Site, source: &Side, side: &Side, z: f64) -> f64 {
    let used = greatest(source.reach(side.a), source.reach(side.b));
    allowance(site, source, z, Stretch::whole(source)) - used
}

/// The outline of a roof that hangs over the walls as far as the site allows
fn overhang(
    site: &Site,
    base: &[Side],
    top: &Floor,
    distance: f64,
) -> Result<Vec<Point>, Rejection> {
    if distance == 0.0 {
        return Ok(top.ring.clone());
    }
    let offset = |(source, side): (&Side, &Side)| {
        let limit = room(site, source, side, top.base + top.height);
        greatest(0.0, least(distance, limit))
    };
    let offsets: Vec<_> = base.iter().zip(&top.sides).map(offset).collect();
    let corner = |(i, side): (usize, &Side)| {
        let previous = before(&top.sides, i);
        let a = shift(side.a, previous.out, *before(&offsets, i));
        let b = shift(side.a, side.out, offsets[i]);
        let along = cross(sub(b, a), side.axis) / cross(previous.axis, side.axis);
        shift(a, previous.axis, along)
    };
    let ring: Vec<_> = top.sides.iter().enumerate().map(corner).collect();
    require_fit(is_clear(site, &ring), "Invalid overhang")?;
    Ok(ring)
}

/// The sides of a roof that take its edge surface
fn boards(site: &Site, base: &[Side], top: &Floor, roof: &RoofPlan) -> Vec<Board> {
    let Some(board) = &roof.spec.edge else {
        return Vec::new();
    };
    let (ring, frame) = (&roof.ring, &roof.frame);
    let thickness = roof.spec.thickness.unwrap_or(0.0);
    let side_board = |(i, side): (usize, &Side)| {
        let (a, b) = (ring[i], *at(ring, i + 1));
        let out = side.reach(a);
        if micro(out) <= 0.0 {
            return None;
        }
        // Lots are rarely square, so an eave can slope a little. A side is a gable where the slope
        // at its middle runs along it more than across it.
        let middle = shift(a, sub(b, a), 0.5);
        let lowest = roof.planes.iter().copied().reduce(|p, q| {
            if evaluate(frame, q, middle) < evaluate(frame, p, middle) {
                q
            } else {
                p
            }
        });
        let [x, y, _] = lowest?;
        let fall = shift(shift([0.0, 0.0], frame.x, x), frame.y, y);
        let (along, across) = (dot(fall, side.axis).abs(), dot(fall, side.out).abs());
        let kind = if along > across + 1e-9 {
            RoofSide::Gable
        } else {
            RoofSide::Eave
        };
        if board.at.is_some_and(|at| at != kind) {
            return None;
        }
        let drop = board.drop.unwrap_or(0.0);
        let low = least(roof_height(roof, a), roof_height(roof, b));
        let clear = room(site, &base[i], side, low - thickness - drop) - out;
        let drop = if micro(clear) >= 0.0 { drop } else { 0.0 };
        let ends = (kind == RoofSide::Gable).then_some([0.0, 0.0]);
        Some(Board { a, b, drop, ends })
    };
    let all: Vec<_> = top.sides.iter().enumerate().map(side_board).collect();
    let drop = |board: &Option<Board>| board.map_or(0.0, |board| board.drop);
    let found = all.iter().enumerate().filter_map(|(i, board)| {
        let next = [drop(before(&all, i)), drop(at(&all, i + 1))];
        board.map(|board| Board {
            ends: board.ends.map(|_| next),
            ..board
        })
    });
    found.collect()
}

/// The direction of a ridge over a ring, which has to have a corner
pub fn ridge_axis(ring: &[Point], front: Point, ridge: Ridge) -> Point {
    let frame = frame(ring, front);
    let long = micro(frame.along) >= micro(frame.across);
    if ridge == Ridge::Front || long == (ridge == Ridge::Long) {
        front
    } else {
        left(front)
    }
}

/// How far a roof goes on the plan as it rises
fn run(spec: &Roof, frame: &Frame) -> f64 {
    match spec.family {
        RoofFamily::Flat => 0.0,
        RoofFamily::LeanTo => frame.across,
        RoofFamily::Inward => {
            let [u, v] = spec.opening.unwrap_or([0.0, 0.0]);
            least(frame.along * (1.0 - u), frame.across * (1.0 - v)) / 2.0
        }
        RoofFamily::Gable | RoofFamily::Hip => frame.across / 2.0,
    }
}

const RADIAN: f64 = PI / 180.0;

struct Fit {
    rise: f64,
    pitch: f64,
    eaves: f64,
}

/// Chooses a roof's pitch, and changes the heights of the storeys so that the first range is as high
/// as its site says and no other is higher. Nominal storeys keep their heights.
fn fit_height(
    site: &Site,
    index: usize,
    floors: &mut [Floor],
    spec: &Roof,
    run: f64,
    nominal: bool,
) -> Result<Fit, Rejection> {
    let place = Place {
        range: Some(index),
        ..Place::default()
    };
    let wall = floors.iter().fold(0.0, |sum, floor| sum + floor.height);
    let pitches = spec.pitch.map_or([0.0, 0.0], |pitch| pitch.bounds());
    let u = if nominal {
        0.5
    } else {
        draw(site.seed, "roof.pitch", place)
    };
    let mut pitch = between(pitches, u);
    let [low, high] = pitches;
    let rises = run != 0.0 && !run.is_nan();
    let most = match spec.maximum_rise {
        Some(rise) if rises => least(high, atan(rise / run) / RADIAN),
        _ => high,
    };
    require_fit(low <= most + 1e-9, "Roof exceeds maximum rise")?;
    if !nominal {
        pitch = if rises && index == 0 {
            clamp(atan((site.height - wall) / run) / RADIAN, low, most)
        } else {
            least(pitch, most)
        };
    }
    let rise = run * tan(pitch * RADIAN);
    let missing = site.height - wall - rise;
    if !nominal && index == 0 {
        // How far each storey can move towards the height that is needed
        let limit = usize::from(missing >= 0.0 || missing.is_nan());
        let rooms = floors.iter().map(|f| f.limits.bounds()[limit] - f.height);
        let rooms: Vec<_> = rooms.collect();
        let total = rooms.iter().fold(0.0, |sum, room| sum + room);
        if total != 0.0 && !total.is_nan() {
            for (floor, room) in floors.iter_mut().zip(rooms) {
                floor.height += room * least(1.0, missing / total);
            }
        }
    }
    let mut z = site.floor;
    for floor in floors {
        floor.base = z;
        z += floor.height;
    }
    if !nominal {
        let (found, wanted) = (cm(z - site.floor + rise), cm(site.height));
        let fits = found == wanted || index > 0 && found < wanted;
        require_fit(fits, "Cannot fit design height")?;
    }
    Ok(Fit {
        rise,
        pitch,
        eaves: z,
    })
}

/// The slopes of a roof, with the faces of one that slopes inwards
#[derive(Default)]
struct Slopes {
    planes: Vec<Vector>,
    faces: Vec<Vec<Point>>,
    hips: [f64; 2],
    ridge: Option<[Point; 2]>,
}

/// Works out the roof of a range, and fits the heights of its storeys to it.
pub fn roof_plan<'a>(
    f: &Footprint,
    index: usize,
    floors: &mut [Floor],
    spec: &'a Roof,
    nominal: bool,
) -> Result<RoofPlan<'a>, Failure> {
    let base = floors[0].sides.clone();
    let top = &floors[floors.len() - 1];
    let ring = overhang(f.site, &base, top, spec.overhang.unwrap_or(0.0))?;
    if ring.is_empty() {
        // The plan's limits for a split put the cut outside the footprint.
        return Err(Failure::Faulty("Empty sequence".to_owned()));
    }
    let axis = ridge_axis(&top.ring, f.front, spec.ridge.unwrap_or(Ridge::Long));
    let frame = frame(&ring, axis);
    let fit = fit_height(f.site, index, floors, spec, run(spec, &frame), nominal)?;
    let top = &floors[floors.len() - 1];
    let slopes = match spec.family {
        RoofFamily::Flat => Slopes {
            planes: vec![[0.0, 0.0, 0.0]],
            ..Slopes::default()
        },
        RoofFamily::Inward => inward(spec, &frame, top)?,
        RoofFamily::LeanTo => lean_to(&ring, &frame, top, index, fit.eaves + fit.rise)?,
        RoofFamily::Gable | RoofFamily::Hip => {
            pitched(f.site.seed, spec, &ring, &frame, top, index)?
        }
    };
    let faces = if slopes.faces.is_empty() {
        faces(&ring, &frame, &slopes.planes)
    } else {
        slopes.faces
    };
    let mut roof = RoofPlan {
        spec,
        ring,
        frame,
        rise: fit.rise,
        pitch: fit.pitch,
        eaves: fit.eaves,
        hips: slopes.hips,
        ridge: slopes.ridge,
        faces,
        boards: Vec::new(),
        planes: slopes.planes,
    };
    let peak = cm(roof.eaves + roof.rise);
    let mut corners = roof.faces.iter().flatten();
    let reached = corners.any(|&p| cm(roof_height(&roof, p)) == peak);
    require_fit(reached, "Roof peak outside footprint")?;
    roof.boards = boards(f.site, &base, top, &roof);
    Ok(roof)
}

/// A roof that slopes down to an opening in its middle
fn inward(spec: &Roof, frame: &Frame, top: &Floor) -> Result<Slopes, Rejection> {
    let opening = spec.opening.filter(|_| rectangle(&top.ring));
    let opening = opening.ok_or_else(|| Rejection("Inward roof needs a rectangle".to_owned()))?;
    let (along, across) = (frame.along, frame.across);
    let x = (along * (1.0 - opening[0])) / 2.0;
    let y = (across * (1.0 - opening[1])) / 2.0;
    let outer = [
        frame.point(0.0, 0.0),
        frame.point(along, 0.0),
        frame.point(along, across),
        frame.point(0.0, across),
    ];
    let inner = [
        frame.point(x, y),
        frame.point(along - x, y),
        frame.point(along - x, across - y),
        frame.point(x, across - y),
    ];
    let face = |i: usize| vec![outer[i], *at(&outer, i + 1), *at(&inner, i + 1), inner[i]];
    Ok(Slopes {
        planes: vec![
            [0.0, 1.0 / y, 0.0],
            [-1.0 / x, 0.0, along / x],
            [0.0, -1.0 / y, across / y],
            [1.0 / x, 0.0, 0.0],
        ],
        faces: (0..4).map(face).collect(),
        ..Slopes::default()
    })
}

/// A side that a lean-to roof could drain over
struct Drain {
    /// How far it is across the frame
    y: f64,
    /// Whether the opposite side is against something higher than the roof
    abuts: bool,
    edge: usize,
}

/// A roof with one slope, down to an open wall
fn lean_to(
    ring: &[Point],
    frame: &Frame,
    top: &Floor,
    index: usize,
    peak: f64,
) -> Result<Slopes, Rejection> {
    let across = frame.across;
    let mut drains = Vec::new();
    for (i, side) in top.sides.iter().enumerate() {
        let y = frame.v(ring[i]);
        let level = micro(y) == micro(frame.v(*at(ring, i + 1)));
        if !level || micro(y) != 0.0 && micro(y) != micro(across) {
            continue;
        }
        let open = side.spans.iter().filter(|span| !span.shared);
        let Some(edge) = open.filter_map(|span| span.edge).min() else {
            continue;
        };
        let abuts = top.sides.iter().any(|other| {
            micro(frame.v(other.a)) == micro(frame.v(other.b))
                && (frame.v(other.a) - y).abs() > across / 2.0
                && other.spans.iter().any(|span| {
                    span.neighbour == Some(0) && index > 0 || span.top.is_some_and(|z| z > peak)
                })
        });
        drains.push(Drain { y, abuts, edge });
    }
    let low = drains.iter().min_by_key(|drain| (!drain.abuts, drain.edge));
    let low = low.ok_or_else(|| Rejection("Lean-to cannot drain".to_owned()))?;
    let plane = if low.y < across / 2.0 {
        [0.0, 1.0 / across, 0.0]
    } else {
        [0.0, -1.0 / across, 1.0]
    };
    Ok(Slopes {
        planes: vec![plane],
        ..Slopes::default()
    })
}

/// A roof with a ridge, and hips at the ends that aren't against another building
fn pitched(
    seed: u32,
    spec: &Roof,
    ring: &[Point],
    frame: &Frame,
    top: &Floor,
    index: usize,
) -> Result<Slopes, Rejection> {
    let (along, across) = (frame.along, frame.across);
    let mut planes = vec![[0.0, 2.0 / across, 0.0], [0.0, -2.0 / across, 2.0]];
    let mut hips = [0.0, 0.0];
    let place = Place {
        range: Some(index),
        ..Place::default()
    };
    let chance = spec.hip_chance.unwrap_or(0.0);
    if spec.family == RoofFamily::Hip || draw(seed, "roof.hipChance", place) < chance {
        for (end, hip) in hips.iter_mut().enumerate() {
            let x = end as f64 * along;
            let at_end = |p| micro(frame.u(p)) == micro(x);
            let abuts = top.sides.iter().enumerate().any(|(i, side)| {
                let mut spans = side.spans.iter();
                at_end(ring[i])
                    && at_end(*at(ring, i + 1))
                    && spans.any(|span| span.shared || span.neighbour.is_some())
            });
            if abuts {
                continue;
            }
            let cut = across * spec.hip_fraction.unwrap_or(0.0);
            *hip = cut;
            planes.push(if end == 0 {
                [1.0 / cut, 0.0, 0.0]
            } else {
                [-1.0 / cut, 0.0, along / cut]
            });
        }
        require_fit(micro(along - hips[0] - hips[1]) >= 0.0, "Hip cuts overlap")?;
    }
    let ridge = [hips[0], along - hips[1]].map(|x| frame.point(x, across / 2.0));
    Ok(Slopes {
        planes,
        hips,
        ridge: Some(ridge),
        ..Slopes::default()
    })
}

/// The faces of a roof that is the lower envelope of its slopes. Triangles are clipped one by one
/// when a slope could leave separate pieces of a concave face.
fn faces(ring: &[Point], frame: &Frame, planes: &[Vector]) -> Vec<Vec<Point>> {
    let pieces = if convex(ring) {
        vec![ring.to_vec()]
    } else {
        let corners = triangles(ring).into_iter();
        corners.map(|c| c.map(|i| ring[i]).to_vec()).collect()
    };
    let mut faces = Vec::new();
    for (i, &plane) in planes.iter().enumerate() {
        for piece in &pieces {
            let mut face = piece.clone();
            for (j, &other) in planes.iter().enumerate() {
                if i != j {
                    let above = |p| evaluate(frame, other, p) - evaluate(frame, plane, p);
                    face = clip(&face, above);
                }
            }
            if face.len() >= 3 && area(&face) > 1e-10 {
                faces.push(face);
            }
        }
    }
    faces
}

/// The positions along a wall where a roof changes slope
pub fn breaks(roof: &RoofPlan, side: &Side) -> Vec<f64> {
    let mut found = Vec::new();
    for face in &roof.faces {
        for (i, &a) in face.iter().enumerate() {
            let from = sub(a, side.a);
            if on(side.a, side.b, a) {
                found.push(dot(from, side.axis));
            }
            let d = edge(face, i);
            let slant = cross(side.axis, d);
            if slant.abs() < 1e-10 {
                continue;
            }
            let t = cross(from, side.axis) / slant;
            if (0.0..=1.0).contains(&t) {
                found.push(cross(from, d) / slant);
            }
        }
    }
    found
}
