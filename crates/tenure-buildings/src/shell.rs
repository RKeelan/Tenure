//! Draws a building's foundations, walls, floors that project, galleries and roofs.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::catalogue::{Arch, GallerySupport, Reduction, Support};
use crate::drawing::{Builder, Patch, Vertex, region, vertex};
use crate::draws::Place;
use crate::failure::Failure;
use crate::footprint::Side;
use crate::geometry::{
    Point, at, between, clip, cross, dot, edge, greatest, hypot, least, left, length, micro, on,
    order, shift, sub, triangles, unit,
};
use crate::openings::{Balcony, Location, Opening, Run};
use crate::parts::wall_point;
use crate::ranges::{Floor, Range};
use crate::roofs::{Board, RoofPlan, breaks, roof_height};
use crate::whole::Whole;

/// Closes the gap between the ground and the ground floor under a wall.
pub fn foundation<'a>(b: &mut Builder<'a>, side: &Side, surface: &'a str) -> Result<(), Failure> {
    let site = b.site;
    let Some(terrain) = &site.terrain else {
        return Ok(());
    };
    for span in &side.spans {
        let (Some(i), Some(offsets)) = (span.edge, span.offsets) else {
            continue;
        };
        if terrain.is_empty() {
            return Err(Failure::empty());
        }
        let ground = |d: f64| {
            let ends = [*at(terrain, i), *at(terrain, i + 1)];
            between(ends, d / length(edge(&site.ring, i)))
        };
        let a = wall_point(side, span.start, 0.0);
        let c = wall_point(side, span.end, 0.0);
        let place = Place {
            edge: span.edge,
            ..Place::default()
        };
        let key = b.key("plinth", place);
        let corners = [
            vertex(a, ground(offsets[0])),
            vertex(c, ground(offsets[1])),
            vertex(c, site.floor),
            vertex(a, site.floor),
        ];
        b.face(&key, surface, &corners)?;
    }
    Ok(())
}

/// Fills a ring at a height, to be seen from above or from below.
pub fn cap<'a>(
    b: &mut Builder<'a>,
    ring: &[Point],
    z: f64,
    surface: &'a str,
    key: &Arc<str>,
    down: bool,
) -> Result<(), Failure> {
    for mut corners in triangles(ring) {
        if down {
            corners.reverse();
        }
        b.face(key, surface, &corners.map(|i| vertex(ring[i], z)))?;
    }
    Ok(())
}

/// The line of an opening's head from left to right, as distances along the wall and heights above
/// the storey's floor. A `reduced` arch has fewer points.
pub fn arch(o: &Opening, reduced: bool) -> Vec<Point> {
    let radius = o.width / 2.0;
    let rise = match o.row.shape {
        Arch::Flat => return vec![[o.centre - radius, o.head], [o.centre + radius, o.head]],
        Arch::Segmental => radius * 0.5,
        Arch::Round => radius,
        Arch::Pointed => radius * 1.5,
    };
    let rise = least(o.head - o.sill, rise);
    let steps = if reduced { 4 } else { 12 };
    let point = |i| {
        let x = f64::from(2 * i) / f64::from(steps) - 1.0;
        let h = match o.row.shape {
            Arch::Pointed => (1.0 - x.abs()).sqrt(),
            _ => (1.0 - x * x).sqrt(),
        };
        [o.centre + x * radius, o.head - rise * (1.0 - h)]
    };
    (0..=steps).map(point).collect()
}

/// The height of an opening's head at a distance along the wall
fn arch_height(arc: &[Point], x: f64) -> f64 {
    let Some(i) = arc.iter().position(|p| p[0] >= x).filter(|&i| i > 0) else {
        return arc[0][1];
    };
    let ([a, h], [c, k]) = (arc[i - 1], arc[i]);
    between([h, k], (x - a) / (c - a))
}

/// Where a wall's posts are, which is at its ends and half way between its openings
fn frame_bays(side: &Side, openings: &[&Opening]) -> Vec<f64> {
    let mut centres: Vec<f64> = openings.iter().map(|o| o.centre).collect();
    centres.sort_by(|a, b| order(*a, *b));
    let between = centres.windows(2).map(|pair| (pair[1] + pair[0]) / 2.0);
    [0.0]
        .into_iter()
        .chain(between)
        .chain([side.length])
        .collect()
}

/// Puts numbers from 0 to 3 into one, with the first in its lowest two bits
fn pack(cells: impl DoubleEndedIterator<Item = Whole<0, 3>>) -> f64 {
    let packed = cells.rev().fold(0, |packed, cell| packed << 2 | cell.get());
    packed as f64
}

/// How many bays of timbers the shader draws from one number
const BAYS_IN_BAND: usize = 12;

/// A wall of one storey
struct Wall<'r, 'a> {
    ranges: &'r [Range<'a>],
    range: &'r Range<'a>,
    floor: &'r Floor<'a>,
    side: &'r Side,
    openings: Vec<&'r Opening<'a>>,
    /// The stretches that a gallery brings forward
    runs: Vec<Run>,
}

fn draw_wall<'a>(b: &mut Builder<'a>, wall: &Wall<'_, 'a>) -> Result<(), Failure> {
    let Wall { range, side, .. } = *wall;
    let Floor {
        level,
        spec,
        base,
        height,
        ..
    } = *wall.floor;
    if level == 1 {
        foundation(b, side, &spec.surface)?;
    }
    if spec.support == Support::Posts {
        return Ok(());
    }
    let is_top = level == range.floors.len();
    let head = |x: f64| {
        if is_top {
            roof_height(&range.roof, wall_point(side, x, 0.0))
        } else {
            base + height
        }
    };
    let reduced = b.has(Reduction::Facets);
    let openings = wall.openings.iter().map(|&o| (o, arch(o, reduced)));
    let mut arches: Vec<(&Opening, Vec<Point>)> = openings.collect();
    let bays = frame_bays(side, &wall.openings);
    let pattern = spec.pattern.as_ref();
    let banded = pattern.is_some() && b.has(Reduction::Bands);
    let surface = pattern.map_or(&spec.surface, |pattern| &pattern.surface);

    // The wall is in pieces with straight edges, which end at these distances along it.
    let mut cuts = Vec::new();
    if is_top {
        cuts.extend(breaks(&range.roof, side));
    }
    cuts.extend(arches.iter().flat_map(|(_, arc)| arc).map(|p| p[0]));
    cuts.extend(wall.runs.iter().flat_map(|run| [run.start, run.end]));
    if pattern.is_some() {
        cuts.extend(&bays);
    }
    // The openings over a point of the wall, from the lowest
    arches.sort_by(|(a, _), (b, _)| order(a.sill, b.sill));

    let mut frame_keys = BTreeMap::new();
    for span in &side.spans {
        let neighbour = span.neighbour.map(|i| &wall.ranges[i].roof);
        let beyond = neighbour.map(|roof| breaks(roof, side)).unwrap_or_default();
        let mut stops: Vec<f64> = cuts.iter().chain(&beyond).copied().collect();
        stops.retain(|&x| x > span.start && x < span.end);
        stops.sort_by(|a, b| order(*a, *b));
        stops.insert(0, span.start);
        stops.push(span.end);
        let place = Place {
            range: Some(range.index),
            edge: span.edge,
            storey: Some(level),
            bay: None,
        };
        let is_frame = spec.support == Support::Frame;
        let key = b.key(if is_frame { "frame" } else { "wall" }, place);
        if let Some(edge) = span.edge {
            frame_keys.insert(edge, key.clone());
        }
        for ends in stops.windows(2) {
            let [a, c] = [ends[0], ends[1]];
            if micro(c - a) <= 0.0 {
                continue;
            }
            let middle = (a + c) / 2.0;
            let mut runs = wall.runs.iter();
            let run = runs.find(|run| run.start <= middle && middle <= run.end);
            let out = run.map_or(0.0, |run| run.out);
            let after = bays.iter().position(|&x| x > middle);
            let bay = after.unwrap_or(bays.len()).clamp(1, bays.len() - 1) - 1;
            let point = |x: f64, z: f64| {
                let corner = vertex(wall_point(side, x, out), z);
                let Some(pattern) = pattern else {
                    return corner;
                };
                let u = (x - bays[bay]) / (bays[bay + 1] - bays[bay]);
                let v = (z - base) / height / 3.0;
                if banded {
                    let first = bay - bay % BAYS_IN_BAND;
                    let last = (first + BAYS_IN_BAND).min(bays.len() - 1);
                    let sequence = pack((first..last).map(|i| *at(&pattern.cells, i)));
                    let along = (bay - first) as f64 + least(u, 0.999999);
                    Vertex {
                        band: Some([sequence, -1.0 - pattern.base, along]),
                        uv: Some([0.0, v]),
                        ..corner
                    }
                } else {
                    let cell = at(&pattern.cells, bay).get() as f64;
                    Vertex {
                        uv: Some([(cell + u) / 4.0, pattern.base + v]),
                        ..corner
                    }
                }
            };
            // Draws the wall between two lines, which can meet or cross.
            let mut panel = |low: Point, high: Point| {
                let [l, h] = sub(high, low);
                if l <= 0.0 && h <= 0.0 {
                    return Ok(());
                }
                if pattern.is_some_and(|pattern| pattern.cells.is_empty()) {
                    return Err(Failure::empty());
                }
                if l < 0.0 || h < 0.0 {
                    let t = l / (l - h);
                    let meeting = point(between([a, c], t), between(low, t));
                    let corners = if l < 0.0 {
                        [meeting, point(c, low[1]), point(c, high[1])]
                    } else {
                        [point(a, low[0]), meeting, point(a, high[0])]
                    };
                    return b.face(&key, surface, &corners);
                }
                let corners = [
                    point(a, low[0]),
                    point(c, low[1]),
                    point(c, high[1]),
                    point(a, high[0]),
                ];
                b.face(&key, surface, &corners)
            };
            let mut bottom = [a, c].map(|x| match neighbour {
                Some(roof) => greatest(base, roof_height(roof, wall_point(side, x, 0.0))),
                None => base,
            });
            for (o, arc) in &arches {
                if (middle - o.centre).abs() < o.width / 2.0 {
                    panel(bottom, [base + o.sill; 2])?;
                    bottom = [a, c].map(|x| base + arch_height(arc, x));
                }
            }
            panel(bottom, [head(a), head(c)])?;
        }
    }
    if spec.support == Support::Frame && !banded {
        draw_posts(b, wall, &bays, &frame_keys)?;
    }
    Ok(())
}

/// Draws the posts of a framed wall. `keys` has those of its stretches, by the edge of the site.
fn draw_posts<'a>(
    b: &mut Builder<'a>,
    wall: &Wall<'_, 'a>,
    bays: &[f64],
    keys: &BTreeMap<usize, Arc<str>>,
) -> Result<(), Failure> {
    let Wall { floor, side, .. } = *wall;
    let (low, high) = (floor.base, floor.base + floor.height);
    for &x in bays {
        let span = side.spans.iter().find(|s| x >= s.start && x <= s.end);
        let Some(span) = span.filter(|span| !span.shared) else {
            continue;
        };
        let Some(key) = span.edge.and_then(|edge| keys.get(&edge)) else {
            continue;
        };
        let a = wall_point(side, greatest(0.0, x - 0.05), 0.015);
        let c = wall_point(side, least(side.length, x + 0.05), 0.015);
        let corners = [
            vertex(a, low),
            vertex(c, low),
            vertex(c, high),
            vertex(a, high),
        ];
        b.face(key, &floor.spec.surface, &corners)?;
    }
    Ok(())
}

fn draw_balcony<'a>(b: &mut Builder<'a>, g: &Balcony<'a>, floor: &Floor) -> Result<(), Failure> {
    let wall = &floor.sides[g.location.side];
    let (depth, surface) = (g.spec.depth, &g.spec.surface);
    let (low, high) = (floor.base, floor.base + floor.height);
    let key = b.key("gallery", g.location.place());
    let (Some(first), Some(last)) = (g.runs.first(), g.runs.last()) else {
        return Err(Failure::empty());
    };
    let (start, end) = (first.start, last.end);
    let p = |x: f64, d: f64, z: f64| vertex(wall_point(wall, x, d), z);
    let deck = [
        p(start, depth, low),
        p(end, depth, low),
        p(end, 0.0, low),
        p(start, 0.0, low),
    ];
    b.face(&key, surface, &deck)?;
    let bottom = match g.spec.support {
        GallerySupport::Piers => b.site.floor,
        GallerySupport::Joists => low - 0.16,
    };
    for i in 0..=g.bays {
        let x = start + (end - start) * i as f64 / g.bays as f64;
        let front = [
            p(x - 0.07, depth, bottom),
            p(x + 0.07, depth, bottom),
            p(x + 0.07, depth, low),
            p(x - 0.07, depth, low),
        ];
        b.face(&key, surface, &front)?;
        let side = [
            p(x, 0.0, bottom),
            p(x, depth, bottom),
            p(x, depth, low),
            p(x, 0.0, low),
        ];
        b.face(&key, surface, &side)?;
    }
    for &Run {
        start: a,
        end: c,
        out,
    } in g.runs.iter().filter(|run| is_out(run))
    {
        let faces = [
            [
                p(a, 0.0, low),
                p(a, out, low),
                p(a, out, high),
                p(a, 0.0, high),
            ],
            [
                p(c, out, low),
                p(c, 0.0, low),
                p(c, 0.0, high),
                p(c, out, high),
            ],
            [
                p(a, out, high),
                p(c, out, high),
                p(c, 0.0, high),
                p(a, 0.0, high),
            ],
        ];
        for face in &faces {
            b.face(&key, surface, face)?;
        }
    }
    Ok(())
}

/// Whether the wall is brought forward along a gallery's run
fn is_out(run: &Run) -> bool {
    run.out != 0.0 && !run.out.is_nan()
}

/// Whether an edge of a roof's face lies along a side
fn borders(side: &Board, p: Point, q: Point) -> bool {
    on(side.a, side.b, p) && on(side.a, side.b, q)
}

/// Draws an upright strip under the edge of a roof's face from `a` to `c`. U runs along the edge
/// and V square to it.
fn draw_board<'a>(
    b: &mut Builder<'a>,
    key: &Arc<str>,
    roof: &RoofPlan<'a>,
    side: &Board,
    [a, c]: [Point; 2],
) -> Result<(), Failure> {
    let spec = roof.spec;
    let surface = spec.edge.as_ref().map_or(&spec.surface, |e| &e.surface);
    let height = |p: Point| roof_height(roof, p);
    let slant = |p: Point, q: Point| hypot([length(sub(q, p)), height(q) - height(p)]);
    let start = |p: Point| length(sub(p, side.a));
    // A side can change slope, so add up the pieces before this one.
    let mut before = 0.0;
    for face in &roof.faces {
        for (i, &p) in face.iter().enumerate() {
            let q = *at(face, i + 1);
            if borders(side, p, q) && micro(start(q)) <= micro(start(a)) {
                before += slant(p, q);
            }
        }
    }
    let along = sub(c, a);
    let (span, climb, whole) = (length(along), height(c) - height(a), slant(a, c));
    if micro(span) == 0.0 {
        return Ok(());
    }
    let under = spec.thickness.unwrap_or(0.0);
    let bottom = height(a) - under - side.drop;
    // A gable's board is sawn off level with whatever it meets at its lower end.
    let [first, last] = side.ends.unwrap_or([f64::INFINITY; 2]);
    let foot = if climb > 0.0 {
        height(side.a) - under - first
    } else {
        height(side.b) - under - last
    };
    let strip = [
        [0.0, bottom],
        [span, bottom + climb],
        [span, height(c)],
        [0.0, height(a)],
    ];
    let repeat = b.metres(surface);
    let corner = |[x, z]: Point| Vertex {
        uv: Some([
            (before + (x * span + (z - bottom) * climb) / whole) / repeat[0],
            ((z - bottom) * span - x * climb) / whole / repeat[1],
        ]),
        ..vertex(shift(a, along, x / span), z)
    };
    let corners: Vec<Vertex> = clip(&strip, |p| p[1] - foot)
        .into_iter()
        .map(corner)
        .collect();
    b.face(key, surface, &corners)
}

/// The most cells in the grid that is laid over one face of a roof, to cut it into pieces, where its
/// courses are a region of an image. Cells that miss the face count too. Real grids have far fewer,
/// and a region that repeats every micrometre would take for ever.
const MOST_CELLS: f64 = 100_000.0;

/// Which way one face of a roof slopes
struct Slope {
    /// Its lowest corner
    low: Point,
    /// The way from there to its highest corner
    run: Point,
    /// How much higher that is
    rise: f64,
    /// The direction of level courses, which need not be parallel to any edge
    axis: Point,
}

impl Slope {
    fn new(roof: &RoofPlan, face: &[Point]) -> Result<Self, Failure> {
        let height = |p: Point| roof_height(roof, p);
        let points = || face.iter().copied();
        let low = points().reduce(|a, p| if height(p) < height(a) { p } else { a });
        let high = points().reduce(|a, p| if height(p) > height(a) { p } else { a });
        let (low, high) = low.zip(high).ok_or_else(Failure::empty)?;
        let (run, rise) = (sub(high, low), height(high) - height(low));
        let third = points().find(|&p| cross(run, sub(p, low)).abs() > 1e-9);
        let axis = match third {
            Some(third) if rise > 1e-9 => {
                let up = -(height(third) - height(low)) / rise;
                unit(shift(sub(third, low), run, up))
            }
            _ => roof.frame.x,
        };
        Ok(Self {
            low,
            run,
            rise,
            axis,
        })
    }
}

fn draw_roof<'a>(b: &mut Builder<'a>, range: &Range<'a>) -> Result<(), Failure> {
    let (roof, spec) = (&range.roof, range.roof.spec);
    let place = Place {
        range: Some(range.index),
        ..Place::default()
    };
    let key = b.key("roof", place);
    let band = spec.band.as_ref().filter(|band| !band.is_empty());
    let strip = band.map(|band| region(b.surfaces, b.surface(&spec.surface), band));
    let strip = strip.transpose()?;
    for face in &roof.faces {
        let slope = Slope::new(roof, face)?;
        draw_courses(b, &key, roof, face, &slope, strip)?;
        if let Some(thickness) = spec.thickness.filter(|t| *t != 0.0 && !t.is_nan()) {
            draw_underside(b, &key, roof, face, &slope, thickness)?;
            draw_edges(b, &key, roof, face, thickness)?;
        }
    }
    Ok(())
}

/// Draws the top of one face of a roof. `strip` is the region that marks its courses, which can't
/// repeat by itself, so the face is cut into pieces that each have it once. The shader can repeat
/// it up the slope instead.
fn draw_courses<'a>(
    b: &mut Builder<'a>,
    key: &Arc<str>,
    roof: &RoofPlan<'a>,
    face: &[Point],
    slope: &Slope,
    strip: Option<Patch>,
) -> Result<(), Failure> {
    let (frame, surface) = (&roof.frame, &roof.spec.surface);
    let &Slope {
        low, rise, axis, ..
    } = slope;
    let height = |p: Point| roof_height(roof, p);
    let points = || face.iter().copied();
    let banded = b.has(Reduction::Bands);
    let repeat = strip.and_then(|strip| strip.repeat);
    let repeat = repeat.unwrap_or_else(|| b.metres(surface));
    let along = |p: Point| dot(sub(p, low), axis);
    let start = points().map(along).fold(f64::INFINITY, least);
    let u = |p: Point| (along(p) - start) / repeat[0];
    let v = |p: Point| {
        let up = if rise > 1e-9 {
            let across = dot(sub(p, low), [-axis[1], axis[0]]);
            hypot([across, height(p) - height(low)])
        } else {
            dot(sub(p, frame.origin), frame.y)
        };
        up / repeat[1]
    };
    let count = |of: &dyn Fn(Point) -> f64| {
        let most = points().map(of).fold(f64::NEG_INFINITY, greatest);
        greatest(1.0, most.ceil())
    };
    let rows = if strip.is_some() && !banded {
        count(&v)
    } else {
        1.0
    };
    let columns = if strip.is_some() { count(&u) } else { 1.0 };
    if rows > MOST_CELLS || columns > MOST_CELLS || rows * columns > MOST_CELLS {
        return Err(Failure::Faulty("Too many courses".to_owned()));
    }
    // Nothing is drawn if either number is NaN, which `as` makes 0.
    for i in 0..rows as usize {
        let i = i as f64;
        let row = if rows == 1.0 {
            face.to_vec()
        } else {
            clip(&clip(face, |p| v(p) - i), |p| i + 1.0 - v(p))
        };
        for j in 0..columns as usize {
            let j = j as f64;
            let piece = if columns == 1.0 {
                row.clone()
            } else {
                clip(&clip(&row, |p| u(p) - j), |p| j + 1.0 - u(p))
            };
            if piece.len() < 3 {
                continue;
            }
            let corner = |p: Point| {
                let (x, y) = (u(p) - j, v(p));
                let (uv, band) = match strip {
                    None => ([x, y], None),
                    Some(strip) => {
                        let [left, bottom] = strip.origin;
                        let [width, height] = strip.size;
                        let x = left + width * x;
                        if banded {
                            ([x, bottom], Some([bottom, height, y]))
                        } else {
                            ([x, bottom + height * (y - i)], None)
                        }
                    }
                };
                Vertex {
                    uv: Some(uv),
                    band,
                    ..vertex(p, height(p))
                }
            };
            let corners: Vec<Vertex> = piece.into_iter().map(corner).collect();
            b.face(key, surface, &corners)?;
        }
    }
    Ok(())
}

/// Draws the underside of one face of a roof. Seen from below, U runs right along level courses and
/// V up the slope.
fn draw_underside<'a>(
    b: &mut Builder<'a>,
    key: &Arc<str>,
    roof: &RoofPlan<'a>,
    face: &[Point],
    slope: &Slope,
    thickness: f64,
) -> Result<(), Failure> {
    let (frame, spec) = (&roof.frame, roof.spec);
    let height = |p: Point| roof_height(roof, p);
    let square = left(slope.axis);
    let climb = if dot(slope.run, square) < 0.0 {
        -1.0
    } else {
        1.0
    };
    let up = shift([0.0, 0.0], square, climb);
    let grade = if slope.rise > 1e-9 {
        slope.rise / dot(slope.run, up)
    } else {
        0.0
    };
    let surface = spec.soffit.as_ref().unwrap_or(&spec.surface);
    let size = b.metres(surface);
    let uv = |p: Point| {
        let from = sub(p, frame.origin);
        // Every piece of a slope measures V from the level of the eaves.
        let v = if grade == 0.0 || grade.is_nan() {
            dot(from, up)
        } else {
            (height(p) - roof.eaves) * hypot([1.0, grade]) / grade
        };
        [dot(from, left(up)) / size[0], v / size[1]]
    };
    let has_soffit = spec.soffit.as_ref().is_some_and(|name| !name.is_empty());
    let corner = |&p: &Point| Vertex {
        uv: has_soffit.then(|| uv(p)),
        ..vertex(p, height(p) - thickness)
    };
    let corners: Vec<Vertex> = face.iter().rev().map(corner).collect();
    b.face(key, surface, &corners)
}

/// Draws the thickness of one face of a roof, with the boards on its edges.
fn draw_edges<'a>(
    b: &mut Builder<'a>,
    key: &Arc<str>,
    roof: &RoofPlan<'a>,
    face: &[Point],
    thickness: f64,
) -> Result<(), Failure> {
    for (i, &a) in face.iter().enumerate() {
        let c = *at(face, i + 1);
        if let Some(side) = roof.boards.iter().find(|side| borders(side, a, c)) {
            draw_board(b, key, roof, side, [a, c])?;
            continue;
        }
        let [p, q] = [a, c].map(|p| roof_height(roof, p));
        let corners = [
            vertex(a, p - thickness),
            vertex(c, q - thickness),
            vertex(c, q),
            vertex(a, p),
        ];
        b.face(key, &roof.spec.surface, &corners)?;
    }
    Ok(())
}

/// Draws everything but a building's parts.
pub fn draw_shell<'a>(
    b: &mut Builder<'a>,
    ranges: &[Range<'a>],
    openings: &[Opening<'a>],
    galleries: &[Balcony<'a>],
) -> Result<(), Failure> {
    for range in ranges {
        for floor in &range.floors {
            // A storey that can project has a soffit even where it has no room to.
            if floor.level > 1 && floor.spec.jetty.is_some() {
                let place = Place {
                    range: Some(range.index),
                    storey: Some(floor.level),
                    ..Place::default()
                };
                let key = b.key("soffit", place);
                cap(b, &floor.ring, floor.base, &floor.spec.surface, &key, true)?;
            }
            let on_floor = |at: &Location| at.range == range.index && at.level == floor.level;
            for (i, side) in floor.sides.iter().enumerate() {
                let here = |at: &Location| on_floor(at) && at.side == i;
                let runs = galleries.iter().filter(|g| here(&g.location));
                let runs = runs.flat_map(|g| &g.runs).copied();
                let wall = Wall {
                    ranges,
                    range,
                    floor,
                    side,
                    openings: openings.iter().filter(|o| here(&o.location)).collect(),
                    runs: runs.filter(is_out).collect(),
                };
                draw_wall(b, &wall)?;
            }
            for gallery in galleries.iter().filter(|g| on_floor(&g.location)) {
                draw_balcony(b, gallery, floor)?;
            }
        }
        draw_roof(b, range)?;
    }
    Ok(())
}
