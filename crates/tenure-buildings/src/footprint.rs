//! A site's footprint: which side is its front, whether a rule suits it, how it is divided into
//! ranges, and what each wall faces.

use crate::catalogue::{Edge, Interval, Layout, Party, Rule, Shape, When};
use crate::draws::{Place, draw};
use crate::failure::{Rejection, require_fit};
use crate::geometry::{
    Frame, Point, anticlockwise, area, at, before, between, clamp, clip, convex, cross, dot, edge,
    frame, greatest, inside, least, length, micro, on, order, overlap, rectangle, right, shift,
    simple, sub, turn, unit,
};
use crate::site::Site;

/// A stretch of a wall that faces the same things all along
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    /// How far it is from the wall's first corner
    pub start: f64,
    pub end: f64,
    /// The footprint's edge that it is on, or `None` for a seam between ranges
    pub edge: Option<usize>,
    /// How far its start and its end are from the first corner of that edge
    pub offsets: Option<[f64; 2]>,
    /// The range on the other side of a seam
    pub neighbour: Option<usize>,
    pub shared: bool,
    /// The elevation that the building it touches reaches
    pub top: Option<f64>,
    /// Whether it is on the front
    pub principal: bool,
    /// The place of its street in the site's streets
    pub street: Option<usize>,
    pub court: bool,
    /// Whether it has doors and windows but no other parts
    pub door_only: bool,
}

/// A wall of one storey of a range
#[derive(Clone, Debug, PartialEq)]
pub struct Side {
    pub a: Point,
    pub b: Point,
    /// The direction from `a` to `b`
    pub axis: Point,
    /// The direction away from the building
    pub out: Point,
    pub length: f64,
    pub spans: Vec<Span>,
}

impl Side {
    /// How far a point is outside the wall
    pub fn reach(&self, p: Point) -> f64 {
        dot(sub(p, self.a), self.out)
    }
}

/// Distances along an edge at which something changes, without repeats
struct Cuts(Vec<f64>);

impl Cuts {
    /// Both ends of an edge
    fn new(length: f64) -> Self {
        let mut cuts = Self(Vec::new());
        cuts.add(0.0);
        cuts.add(length);
        cuts
    }

    fn add(&mut self, n: f64) {
        let known = |&cut: &f64| cut == n || cut.is_nan() && n.is_nan();
        if !self.0.iter().any(known) {
            self.0.push(n + 0.0); // -0 becomes 0
        }
    }

    /// The stretches between the cuts, in order, without those that are under half a micrometre
    fn stretches(mut self) -> Vec<Interval> {
        self.0.sort_by(|&a, &b| order(a, b));
        let mut stretches = Vec::new();
        for pair in self.0.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            if micro(end - start) <= 0.0 {
                continue;
            }
            stretches.push([start, end]);
        }
        stretches
    }
}

fn spans_on_edge(site: &Site, i: usize) -> Vec<Span> {
    let total = length(edge(&site.ring, i));
    let streets = site.streets.iter().map(|s| (s.edge, s.start, s.end));
    let shared = site.shared.iter().map(|s| (s.edge, s.start, s.end));
    let courts = site.court_faces.iter().map(|s| (s.edge, s.start, s.end));
    let projections = site.projections.iter().map(|s| (s.edge, s.start, s.end));
    let mut cuts = Cuts::new(total);
    for (edge, start, end) in streets.chain(shared).chain(courts).chain(projections) {
        if edge == i {
            cuts.add(clamp(start, 0.0, total));
            cuts.add(clamp(end, 0.0, total));
        }
    }
    let span = |[start, end]: Interval| {
        let x = (start + end) / 2.0;
        let covers = |edge, start, end| edge == i && start <= x && end >= x;
        let shared = site.shared.iter().find(|s| covers(s.edge, s.start, s.end));
        let mut streets = site.streets.iter();
        let street = streets.position(|s| covers(s.edge, s.start, s.end));
        let mut courts = site.court_faces.iter();
        let court = courts.find(|s| covers(s.edge, s.start, s.end));
        Span {
            start,
            end,
            edge: Some(i),
            shared: shared.is_some(),
            top: shared.and_then(|s| s.top),
            street: street.filter(|_| shared.is_none()),
            court: court.is_some(),
            door_only: court.is_some_and(|s| s.door_only),
            ..Span::default()
        }
    };
    cuts.stretches().into_iter().map(span).collect()
}

/// A footprint that has been checked and turned to its front
#[derive(Clone, Debug, PartialEq)]
pub struct Footprint<'a> {
    pub site: &'a Site,
    /// The stretches of each edge of the site's ring
    pub spans: Vec<Vec<Span>>,
    /// The corners where the ring turns, anticlockwise from the start of the front
    pub outline: Vec<Point>,
    /// The direction of the front
    pub front: Point,
    /// The box round the outline, square to the front
    pub frame: Frame,
    /// Whether it has four corners and turns left at each
    pub quad: bool,
    /// The least distance from the front to the back of one with four corners
    pub depth: Option<f64>,
}

/// A stretch of an edge that could be the front
struct Front {
    edge: usize,
    start: f64,
    length: f64,
    /// 3 for a street with an entrance, 2 for a street, 1 for an open wall and 0 for any edge
    rank: u8,
}

/// Checks a site's footprint and chooses its front.
pub fn orient(site: &Site) -> Result<Footprint<'_>, Rejection> {
    let ring = &site.ring;
    require_fit(simple(ring), "Invalid footprint")?;
    require_fit(
        !site.courts.iter().any(|court| overlap(ring, court)),
        "Footprint overlaps a court",
    )?;
    let spans: Vec<_> = (0..ring.len()).map(|i| spans_on_edge(site, i)).collect();
    let principal = principal(site, &spans);

    let vertices = anticlockwise(ring);
    let mut corners: Vec<_> = (0..vertices.len())
        .filter(|&i| turn(&vertices, i).abs() > 1e-10)
        .map(|i| vertices[i])
        .collect();
    let ends = [ring[principal], *at(ring, principal + 1)];
    let start = (0..corners.len()).find(|&i| {
        let (a, b) = (corners[i], *at(&corners, i + 1));
        ends.iter().all(|&p| on(a, b, p))
    });
    let start = start.ok_or_else(|| Rejection("Missing principal side".to_owned()))?;
    corners.rotate_left(start);
    let outline = corners;

    let front = unit(edge(&outline, 0));
    let frame = frame(&outline, front);
    let quad = outline.len() == 4 && convex(&outline);
    Ok(Footprint {
        site,
        spans,
        front,
        frame,
        quad,
        depth: quad.then(|| least(frame.v(outline[2]), frame.v(outline[3]))),
        outline,
    })
}

/// The edge that a building fronts: one with an entrance, then one on a street, then one that is
/// open, and of several the longest
fn principal(site: &Site, spans: &[Vec<Span>]) -> usize {
    let mut fronts = Vec::new();
    for (i, spans) in spans.iter().enumerate() {
        fronts.push(Front {
            edge: i,
            start: 0.0,
            length: length(edge(&site.ring, i)),
            rank: 0,
        });
        // The place in `fronts` of the open wall that the next span goes on from
        let mut open = None;
        for span in spans {
            if span.shared {
                open = None;
                continue;
            }
            let place = *open.get_or_insert(fronts.len());
            if place == fronts.len() {
                fronts.push(Front {
                    edge: i,
                    start: span.start,
                    length: 0.0,
                    rank: 1,
                });
            }
            fronts[place].length = span.end - fronts[place].start;
        }
    }
    for (i, street) in site.streets.iter().enumerate() {
        let faces = |spans: &Vec<Span>| spans.iter().any(|span| span.street == Some(i));
        if micro(street.end - street.start) > 0.0 && spans.get(street.edge).is_some_and(faces) {
            let mut doors = site.entrances.iter().filter_map(|e| e.door);
            let entrance = doors.any(|door| door.street == i);
            fronts.push(Front {
                edge: street.edge,
                start: street.start,
                length: street.end - street.start,
                rank: if entrance { 3 } else { 2 },
            });
        }
    }
    fronts.sort_by(|a, b| {
        let rank = b.rank.cmp(&a.rank);
        rank.then(order(micro(b.length), micro(a.length)))
            .then(a.edge.cmp(&b.edge))
            .then(order(a.start, b.start))
    });
    fronts[0].edge
}

/// Whether a site meets a rule's conditions, apart from its number of storeys
pub fn matches(f: &Footprint, when: &When) -> bool {
    let (site, outline) = (f.site, &f.outline);
    let lists = |list: &Option<Vec<String>>, name: &String| {
        list.as_ref().is_none_or(|list| list.contains(name))
    };
    let shared = || f.spans.iter().flatten().any(|span| span.shared);
    let shape = |shape| match shape {
        Shape::Rectangle => rectangle(outline),
        Shape::ConvexQuad => f.quad,
        Shape::Convex => convex(outline),
        Shape::Concave => !convex(outline),
    };
    let fits = |limits: Option<Interval>, x: Option<f64>| {
        limits.is_none_or(|[low, high]| {
            x.is_some_and(|x| micro(x) >= micro(low) && micro(x) <= micro(high))
        })
    };
    let (along, across) = (f.frame.along, f.frame.across);
    lists(&when.wall, &site.wall)
        && lists(&when.roof, &site.roof)
        && when.party.is_none_or(|p| (p == Party::Any) == shared())
        && when.shape.is_none_or(shape)
        && fits(when.front, Some(length(edge(outline, 0))))
        && fits(when.depth, f.depth)
        && fits(when.width, Some(least(along, across)))
        && fits(when.length, Some(greatest(along, across)))
        && fits(when.height, Some(site.height))
}

/// The edge of the site's ring that a point is on
fn original(f: &Footprint, p: Point) -> Option<usize> {
    let ring = &f.site.ring;
    (0..ring.len()).find(|&i| on(ring[i], *at(ring, i + 1), p))
}

/// Divides an outline into convex rings, with a straight cut from each corner that turns right. The
/// ring at the front comes first.
fn divide(f: &Footprint, outline: Vec<Point>) -> Result<Vec<Vec<Point>>, Rejection> {
    let mut rings = Vec::new();
    // Those still to divide, with the next one last. An outline can need a cut for each of its
    // corners, which is too many for a function that calls itself.
    let mut pending = vec![outline];
    while let Some(ring) = pending.pop() {
        match (0..ring.len()).find(|&i| turn(&ring, i) < -1e-10) {
            Some(i) => {
                let [first, second] = divide_at(f, &ring, i)?;
                pending.extend([second, first]);
            }
            None => rings.push(ring),
        }
    }
    Ok(rings)
}

/// Divides a ring in two with a cut from a corner that turns right. The piece at the front comes
/// first.
fn divide_at(f: &Footprint, ring: &[Point], i: usize) -> Result<[Vec<Point>; 2], Rejection> {
    let a = ring[i];
    // The two edges at the corner, carried on into the ring. The one nearer to square with the front
    // is tried first.
    let mut directions = [
        unit(sub(a, *before(ring, i))),
        unit(sub(a, *at(ring, i + 1))),
    ];
    let source = |v| original(f, shift(a, v, -1e-5));
    let front = |v| micro(dot(v, f.front).abs());
    directions.sort_by(|&u, &v| order(front(v), front(u)).then_with(|| source(u).cmp(&source(v))));
    for direction in directions {
        let Some(mut pieces) = cut_across(ring, i, direction) else {
            continue;
        };
        if !inside(&pieces[0], shift(ring[0], edge(ring, 0), 1e-4), true) {
            pieces.reverse();
        }
        return Ok(pieces);
    }
    Err(Rejection("No interior cut at reflex vertex".to_owned()))
}

/// The two pieces that a cut from a corner makes of a ring, or `None` if it doesn't make two
fn cut_across(ring: &[Point], i: usize, direction: Point) -> Option<[Vec<Point>; 2]> {
    let a = ring[i];
    // The nearest edge that the cut meets, and how far away it is
    let mut exit = (f64::INFINITY, None);
    for (j, &b) in ring.iter().enumerate() {
        let d = edge(ring, j);
        let slant = cross(direction, d);
        if slant.abs() < 1e-10 {
            continue;
        }
        let t = cross(sub(b, a), d) / slant;
        let u = cross(sub(b, a), direction) / slant;
        if micro(t) > 0.0 && (-1e-10..=1.0 + 1e-10).contains(&u) && t < exit.0 {
            exit = (t, Some(j));
        }
    }
    let (distance, Some(last)) = exit else {
        return None;
    };
    if !inside(ring, shift(a, direction, distance / 2.0), false) {
        return None;
    }
    let b = shift(a, direction, distance);
    let (mut between, mut rest) = (Vec::new(), Vec::new());
    for (j, &p) in ring.iter().enumerate() {
        let within = if i < last {
            j >= i && j <= last
        } else {
            j >= i || j <= last
        };
        if j == i {
            rest.push(p);
        }
        if within {
            between.push(p);
        } else {
            rest.push(p);
        }
        if j == last {
            between.push(b);
            rest.push(b);
        }
    }
    let kept = |ring: Vec<Point>, keep: &dyn Fn(&[Point], usize) -> bool| -> Vec<Point> {
        let places = (0..ring.len()).filter(|&j| keep(&ring, j));
        places.map(|j| ring[j]).collect()
    };
    let pieces = [between, rest].map(|ring| {
        let ring = kept(ring, &|r, j| micro(length(edge(r, j))) > 0.0);
        kept(ring, &|r, j| turn(r, j).abs() > 1e-10)
    });
    let sound = |ring: &Vec<Point>| simple(ring) && area(ring) > 0.0;
    pieces.iter().all(sound).then_some(pieces)
}

/// The rings of a plan's ranges, with the one at the front first. A ring can be degenerate or empty
/// if the plan's limits for a split aren't inside the footprint.
pub fn split<R>(f: &Footprint, rule: &Rule<R>) -> Result<Vec<Vec<Point>>, Rejection> {
    let outline = &f.outline;
    if rule.layout == Layout::Hall {
        require_fit(rectangle(outline), "Hall needs a rectangle")?;
    }
    if rule.layout == Layout::Ranges {
        if !convex(outline) {
            return divide(f, outline.clone());
        }
        let split = rule.ranges.as_ref().and_then(|ranges| ranges.split);
        if let (Some(split), Some(depth)) = (split, f.depth)
            && micro(depth) >= micro(split.minimum_depth)
        {
            let u = draw(f.site.seed, "split.fraction", Place::default());
            let [low, high] = split.front;
            let cut = clamp(depth * split.fraction.sample(u), low, high);
            if micro(depth - cut) >= micro(split.minimum_rear) {
                return Ok(vec![
                    clip(outline, |p| cut - f.frame.v(p)),
                    clip(outline, |p| f.frame.v(p) - cut),
                ]);
            }
        }
    }
    Ok(vec![outline.clone()])
}

/// The walls of one of several ranges, and what each faces. The rings are those of the whole
/// building, because a corner of one range divides the wall of another.
pub fn sides(f: &Footprint, rings: &[Vec<Point>], range: usize) -> Result<Vec<Side>, Rejection> {
    let ring = &rings[range];
    (0..ring.len()).map(|i| side(f, rings, range, i)).collect()
}

fn side(f: &Footprint, rings: &[Vec<Point>], range: usize, i: usize) -> Result<Side, Rejection> {
    let (ring, source) = (&rings[range], &f.site.ring);
    let (a, b) = (ring[i], *at(ring, i + 1));
    let (axis, total) = (unit(edge(ring, i)), length(edge(ring, i)));
    let mut cuts = Cuts::new(total);
    let mut cut = |p| {
        if on(a, b, p) {
            cuts.add(clamp(dot(sub(p, a), axis), 0.0, total));
        }
    };
    rings.iter().flatten().for_each(|&p| cut(p));
    for (j, spans) in f.spans.iter().enumerate() {
        let along = unit(edge(source, j));
        for span in spans {
            cut(shift(source[j], along, span.start));
            cut(shift(source[j], along, span.end));
        }
    }
    let mut spans = Vec::new();
    for [start, end] in cuts.stretches() {
        let middle = (start + end) / 2.0;
        let p = shift(a, axis, middle);
        let Some(k) = original(f, p) else {
            let touches = |ring: &Vec<Point>| {
                let mut corners = ring.iter().enumerate();
                corners.any(|(l, &q)| on(q, *at(ring, l + 1), p))
            };
            let mut others = rings.iter().enumerate();
            let neighbour = others.position(|(n, ring)| n != range && touches(ring));
            require_fit(neighbour.is_some(), "Unpaired range seam")?;
            spans.push(Span {
                start,
                end,
                neighbour,
                ..Span::default()
            });
            continue;
        };
        let along = unit(edge(source, k));
        let offset = |x| dot(sub(shift(a, axis, x), source[k]), along);
        let place = offset(middle);
        let mut known = f.spans[k].iter();
        let span = known.find(|span| span.start <= place && place <= span.end);
        let span = span.ok_or_else(|| Rejection("Missing source interval".to_owned()))?;
        spans.push(Span {
            start,
            end,
            offsets: Some([offset(start), offset(end)]),
            principal: on(f.outline[0], *at(&f.outline, 1), p),
            ..span.clone()
        });
    }
    Ok(Side {
        a,
        b,
        axis,
        out: right(axis),
        length: total,
        spans,
    })
}

/// Whether a span is one that a row or a placement is for. A shared wall is only for those that
/// start at least `clearance` above the building it touches.
pub fn selects(span: &Span, selector: Edge, sill: f64, clearance: f64) -> bool {
    if span.neighbour.is_some() {
        return false;
    }
    if span.shared {
        let above = |top| micro(sill - top) >= micro(clearance);
        return selector == Edge::Shared && span.top.is_some_and(above);
    }
    match selector {
        Edge::Open => true,
        Edge::Street => span.street.is_some(),
        Edge::Principal => span.principal,
        Edge::Court => span.court,
        Edge::Shared => false,
    }
}

/// The part of a wall that something projects from
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub start: f64,
    pub end: f64,
    /// How far above the ground it has to be
    pub clearance: f64,
    /// How far each end of the wall projects already
    pub used: [f64; 2],
    /// How far each end of the wall moves outwards for each metre
    pub rate: [f64; 2],
}

impl Stretch {
    /// All of a wall that doesn't project yet
    pub fn whole(side: &Side) -> Self {
        Self {
            start: 0.0,
            end: side.length,
            clearance: 0.0,
            used: [0.0, 0.0],
            rate: [1.0, 1.0],
        }
    }
}

/// How far a stretch of a wall can project at an elevation, or 0 if any of it can't
pub fn allowance(site: &Site, side: &Side, z: f64, stretch: Stretch) -> f64 {
    let mut limit = f64::INFINITY;
    for span in &side.spans {
        let low = greatest(span.start, stretch.start);
        let high = least(span.end, stretch.end);
        if micro(high - low) <= 0.0 {
            continue;
        }
        let Some(offsets) = span.offsets.filter(|_| !span.shared) else {
            return 0.0;
        };
        let offset = |x| between(offsets, (x - span.start) / (span.end - span.start));
        let middle = offset((low + high) / 2.0);
        let mut found = false;
        for right in &site.projections {
            let covers = right.start <= middle && middle <= right.end;
            if span.edge != Some(right.edge) || !covers {
                continue;
            }
            found = true;
            let ground = right.ground.unwrap_or(site.floor);
            if micro(z - right.above) < 0.0 || micro(z - ground - stretch.clearance) < 0.0 {
                return 0.0;
            }
            for x in [low, high] {
                // Both the distance allowed and the moving wall are straight along this span.
                let along = (offset(x) - right.start) / (right.end - right.start);
                let t = x / side.length;
                let room = between(right.distance, along) - between(stretch.used, t);
                limit = least(limit, room / between(stretch.rate, t));
            }
        }
        if !found {
            return 0.0;
        }
    }
    if limit == f64::INFINITY { 0.0 } else { limit }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site::Shared;

    const HOUSE: [Point; 4] = [[0.0, 0.0], [6.0, 0.0], [6.0, 8.0], [0.0, 8.0]];
    const EMPTY: &[Point] = &[];
    const POINT: &[Point] = &[[3.0, 3.0]];
    const REPEATED: &[Point] = &[[1.0, 1.0], [5.0, 1.0], [5.0, 1.0], [5.0, 4.0]];
    const CROSSED: &[Point] = &[[1.0, 1.0], [4.0, 4.0], [1.0, 4.0], [4.0, 1.0]];

    fn oriented(ring: &[Point], court: &[Point]) -> Result<(), Rejection> {
        let site = Site {
            ring: ring.to_vec(),
            courts: vec![court.to_vec()],
            ..Site::default()
        };
        orient(&site).map(|_| ())
    }

    #[test]
    fn a_faulty_footprint_is_rejected() {
        let invalid = Err(Rejection("Invalid footprint".to_owned()));
        for ring in [EMPTY, POINT, REPEATED, CROSSED] {
            assert_eq!(oriented(ring, EMPTY), invalid, "{ring:?}");
        }
    }

    #[test]
    fn a_range_with_one_corner_is_rejected() {
        let party_wall = |edge| Shared {
            edge,
            start: 0.0,
            end: 20.0,
            top: None,
        };
        let site = Site {
            ring: vec![[0.0, 0.0], [6.0, 0.0], [6.0, 8.0], [0.0, 10.0]],
            shared: [1, 2, 3].map(party_wall).to_vec(),
            ..Site::default()
        };
        let f = orient(&site).unwrap();
        // The cut touches the corner at the back. The wall there has no length and so no direction.
        let rings = [f.outline.clone(), clip(&f.outline, |p| f.frame.v(p) - 10.0)];
        assert_eq!(rings[1], [[0.0, 10.0]]);
        let unpaired = Err(Rejection("Unpaired range seam".to_owned()));
        assert_eq!(sides(&f, &rings, 1), unpaired);
    }

    #[test]
    fn a_staircase_is_divided_into_its_steps() {
        const STEPS: u32 = 30;
        // From the bottom of a step to its top, up its right side and down its left
        let step = |i: u32| {
            let (width, z) = (f64::from(STEPS - i), f64::from(i));
            [[width, z], [width, z + 1.0], [0.0, z + 1.0], [0.0, z]]
        };
        let mut steps: Vec<_> = (0..STEPS).map(step).collect();
        steps[0].rotate_right(1); // The outline starts at the left of its front.
        let mut ring = vec![[0.0, 0.0]];
        ring.extend((0..STEPS).flat_map(|i| [step(i)[0], step(i)[1]]));
        ring.push([0.0, f64::from(STEPS)]);
        let site = Site {
            ring,
            ..Site::default()
        };
        let f = orient(&site).unwrap();
        assert_eq!(divide(&f, f.outline.clone()).unwrap(), steps);
    }

    #[test]
    fn a_court_can_be_any_list_of_points() {
        let overlaps = Err(Rejection("Footprint overlaps a court".to_owned()));
        for (court, expected) in [
            (EMPTY, Ok(())),
            (POINT, overlaps.clone()),
            (REPEATED, overlaps.clone()),
            (CROSSED, overlaps),
        ] {
            assert_eq!(oriented(&HOUSE, court), expected, "{court:?}");
        }
    }
}
