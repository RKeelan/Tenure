//! Compares the footprints.

use serde::Deserialize;
use serde_json::Value;

use super::written::{Written, agrees, outcome, written};
use super::{Outcome, read};
use crate::catalogue::{Edge, Rule, When};
use crate::footprint::{
    Footprint, Side, Span, Stretch, allowance, matches, orient, selects, sides, split,
};
use crate::geometry::{Frame, Point};
use crate::site::Site;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

written!(Span: start, end, edge, offsets, neighbour, shared, top, principal, street, court, door_only);
written!(Side: a, b, axis, out, length, spans);
written!(Frame: x, y, origin, along, across);
#[derive(Deserialize)]
struct Footprints {
    whens: Vec<When>,
    splits: Vec<Rule>,
    lots: Vec<Lot>,
}

#[derive(Deserialize)]
struct Lot {
    site: Site,
    #[serde(flatten)]
    footprint: Outcome<Oriented>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Oriented {
    spans: Value,
    outline: Value,
    front: Value,
    frame: Value,
    quad: bool,
    #[serde(default)]
    depth: Value,
    matches: Value,
    /// Those of the whole outline as one range
    walls: Walls,
    pieces: Vec<Pieces>,
    /// Those of a range that is outside the footprint, and of one whose edges face nothing
    faults: [Walls; 2],
}

/// The rings that a plan makes, and for some plans that make several, the walls of each
#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Pieces {
    #[serde(flatten)]
    rings: Outcome<Value>,
    walls: Option<Vec<Walls>>,
}

/// The walls of a range, whether each of their spans is for each edge, and how far each wall can
/// project
#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Walls {
    #[serde(flatten)]
    walls: Outcome<Value>,
    selects: Vec<Vec<u8>>,
    allowances: Value,
}

/// How often the recordings have what they are meant to compare
#[derive(Default)]
struct Tally {
    footprints: usize,
    /// Plans that make several ranges, with the walls of each
    divisions: usize,
    /// Seams between ranges
    seams: usize,
    /// Answers of `matches` and of `selects`, those that are no and those that are yes
    matches: [usize; 2],
    selects: [usize; 2],
    /// Walls of one of several ranges that can project
    projections: usize,
}

#[test]
fn footprints_match() {
    let recorded: Footprints = recording!("footprints");
    let mut tally = Tally::default();
    for lot in &recorded.lots {
        let site = &lot.site;
        let expected = match (&lot.footprint, orient(site)) {
            (Outcome::Result { result }, Ok(found)) => {
                tally.footprints += 1;
                let (whens, splits) = (&recorded.whens, &recorded.splits);
                footprint_matches(&found, result, whens, splits, &mut tally);
                continue;
            }
            (expected, found) => (expected, found.map(|_| "a footprint")),
        };
        let (Outcome::Error { error, rejected }, Err(found)) = expected else {
            panic!("{}: found {:?}", site.id, expected.1);
        };
        assert!(*rejected && found.0 == *error, "{}: {found}", site.id);
    }
    assert!(tally.footprints > 0, "no lot has a footprint");
    assert!(tally.divisions > 0, "no plan makes several ranges");
    assert!(tally.seams > 0, "no wall is on a seam");
    assert!(tally.matches.iter().all(|&n| n > 0), "every match is alike");
    assert!(
        tally.selects.iter().all(|&n| n > 0),
        "every choice is alike"
    );
    assert!(tally.projections > 0, "no wall can project");
}

fn footprint_matches(
    f: &Footprint,
    recorded: &Oriented,
    whens: &[When],
    splits: &[Rule],
    tally: &mut Tally,
) {
    let name = |part: &str| format!("{} {part}", f.site.id);
    agrees(&f.spans, &recorded.spans, &name("spans"));
    agrees(&f.outline, &recorded.outline, &name("outline"));
    agrees(&f.front, &recorded.front, &name("front"));
    agrees(&f.frame, &recorded.frame, &name("frame"));
    agrees(&f.depth, &recorded.depth, &name("depth"));
    assert_eq!(f.quad, recorded.quad, "{}", f.site.id);
    let matched: Vec<_> = whens.iter().map(|when| matches(f, when)).collect();
    agrees(&matched, &recorded.matches, &name("matches"));
    for matched in matched {
        tally.matches[usize::from(matched)] += 1;
    }

    assert_eq!(splits.len(), recorded.pieces.len());
    for (i, (rule, recorded)) in splits.iter().zip(&recorded.pieces).enumerate() {
        let what = name(&format!("split {i}"));
        let rings = outcome(split(f, rule), &recorded.rings, &what).unwrap_or_default();
        let Some(walls) = &recorded.walls else {
            continue;
        };
        assert_eq!(walls.len(), rings.len(), "{what}");
        assert!(rings.len() > 1, "{what}");
        tally.divisions += 1;
        for (range, recorded) in walls.iter().enumerate() {
            let walls = walls_match(f, &rings, range, recorded, &what, tally);
            let spans = walls.iter().flat_map(|wall| &wall.spans);
            tally.seams += spans.filter(|span| span.neighbour.is_some()).count();
            let projects = |wall: &&Side| allowed(f, wall).iter().any(|&far| far > 0.0);
            tally.projections += walls.iter().filter(projects).count();
        }
    }
    let elsewhere = [vec![[-50.0, -50.0], [-40.0, -50.0], [-45.0, -40.0]]];
    let whole = [f.outline.clone()];
    let mut bare = f.clone();
    bare.spans.iter_mut().for_each(Vec::clear);
    let [outside, unknown] = &recorded.faults;
    walls_match(f, &elsewhere, 0, outside, &name("elsewhere"), tally);
    walls_match(&bare, &whole, 0, unknown, &name("bare"), tally);
    walls_match(f, &whole, 0, &recorded.walls, &name("walls"), tally);
}

/// Compares the walls of a range, and gives them back.
fn walls_match(
    f: &Footprint,
    rings: &[Vec<Point>],
    range: usize,
    recorded: &Walls,
    what: &str,
    tally: &mut Tally,
) -> Vec<Side> {
    let walls = outcome(sides(f, rings, range), &recorded.walls, what).unwrap_or_default();
    let spans = walls.iter().flat_map(|wall| &wall.spans);
    let selected: Vec<_> = spans.map(selected).collect();
    assert_eq!(selected, recorded.selects, "{what} selects");
    for selected in selected.into_iter().flatten() {
        tally.selects[usize::from(selected)] += 1;
    }
    let allowances: Vec<_> = walls.iter().map(|wall| allowed(f, wall)).collect();
    agrees(
        &allowances,
        &recorded.allowances,
        &format!("{what} allowances"),
    );
    walls
}

/// Whether a span is for each edge, as 0 or 1, at the recorder's heights and clearances
fn selected(span: &Span) -> Vec<u8> {
    let edges = [
        Edge::Principal,
        Edge::Open,
        Edge::Street,
        Edge::Court,
        Edge::Shared,
    ];
    let cases = [(f64::NEG_INFINITY, 0.0), (4.0, 0.0), (4.0, 0.5)];
    let selected =
        |edge| cases.map(|(sill, clearance)| selects(span, edge, sill, clearance).into());
    edges.into_iter().flat_map(selected).collect()
}

/// How far a wall can project along the recorder's stretches of it
fn allowed(f: &Footprint, wall: &Side) -> [f64; 5] {
    // From one share of the wall's length to another
    let whole = Stretch {
        end: 1.0,
        ..Stretch::whole(wall)
    };
    let part = |start, end| Stretch {
        start,
        end,
        ..whole
    };
    let overhead = Stretch {
        clearance: 2.5,
        ..part(0.1, 0.6)
    };
    let moving = Stretch {
        used: [0.1, 0.25],
        rate: [1.0, 1.25],
        ..part(0.5, 1.2)
    };
    let stretches = [
        (3.0, whole),
        (1.0, whole),
        (9.0, overhead),
        (6.0, moving),
        (2.0, part(0.6, 0.6)),
    ];
    stretches.map(|(z, stretch)| {
        let stretch = Stretch {
            start: stretch.start * wall.length,
            end: stretch.end * wall.length,
            ..stretch
        };
        allowance(f.site, wall, z, stretch)
    })
}
