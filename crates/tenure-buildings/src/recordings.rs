//! Compares the crate with what the client's functions return, as `client/src/buildings/record.ts`
//! records it. Every number has to be the same to the last bit.
//!
//! Set `TENURE_RECORDINGS` to a folder to compare with the recordings there instead.

use std::fmt::Debug;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::catalogue::{
    self, Buildings, Candidate, Catalogue, Dimension, Drawing, FinishChoice, Layout, Library, Row,
    Rule, States,
};
use crate::draws::{Place, draw, weighted, word};
use crate::failure::{Failure, Rejection};
use crate::finishes::{
    Factors, check_bands, check_finishes, choose_finish, rarity, swap, swaps, unknown_finishes,
};
use crate::geometry::{
    Point, anticlockwise, area, at, centre, clamp, clip, cm, convex, cross, crosses, cut, edge,
    frame, hypot, inside, length, micro, on, overlap, rectangle, shift, simple, snap, sub,
    triangles, turn, unit,
};
use crate::names::{Names, Swap};
use crate::numbers::{asin, atan, atan2, round, tan};
use crate::rows::resolve_rows;
use crate::site::Site;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

/// The variable that names a folder of other recordings
const FOLDER: &str = "TENURE_RECORDINGS";

fn read<T: DeserializeOwned>(name: &str, recorded: &str) -> T {
    let folder = std::env::var(FOLDER);
    let other = folder.map(|folder| {
        let path = format!("{folder}/{name}.json");
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    });
    let text = other.as_deref().unwrap_or(recorded);
    catalogue::read(text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

macro_rules! recording {
    ($name:literal) => {
        read(
            $name,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/recordings/",
                $name,
                ".json"
            )),
        )
    };
}

mod buildings;
mod drawings;
mod footprints;
mod openings;
mod ranges;
mod written;

/// A recorded number. One that isn't finite is written as its name in a string.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(try_from = "Written")]
struct Number(f64);

#[derive(Deserialize)]
#[serde(untagged)]
enum Written {
    Finite(f64),
    Name(String),
}

impl TryFrom<Written> for Number {
    type Error = std::num::ParseFloatError;

    fn try_from(written: Written) -> Result<Self, Self::Error> {
        match written {
            Written::Finite(n) => Ok(Number(n)),
            Written::Name(name) => name.parse().map(Number),
        }
    }
}

/// Numbers that can be compared to the last bit. Every NaN is the same number.
trait Bits {
    fn bits(&self) -> Vec<u64>;
}

impl Bits for f64 {
    fn bits(&self) -> Vec<u64> {
        vec![if self.is_nan() { f64::NAN } else { *self }.to_bits()]
    }
}

impl Bits for Number {
    fn bits(&self) -> Vec<u64> {
        self.0.bits()
    }
}

impl<T: Bits, const N: usize> Bits for [T; N] {
    fn bits(&self) -> Vec<u64> {
        self.iter().flat_map(T::bits).collect()
    }
}

impl<T: Bits> Bits for Vec<T> {
    fn bits(&self) -> Vec<u64> {
        self.iter().flat_map(T::bits).collect()
    }
}

#[track_caller]
fn same<A: Bits + Debug, B: Bits + Debug>(found: A, recorded: B, what: impl Debug) {
    assert!(
        found.bits() == recorded.bits(),
        "{what:?}: found {found:?}, recorded {recorded:?}"
    );
}

#[derive(Deserialize)]
struct Geometry {
    /// A number, then what `micro`, `snap`, `cm` and `clamp` make of it
    values: Vec<[Number; 5]>,
    /// A number, the two that `clamp` keeps it within, and what it makes of them
    clamps: Vec<[Number; 4]>,
    /// A vector, then its length
    lengths: Vec<[Number; 3]>,
    /// A vector with an elevation, then its length
    spatial: Vec<[Number; 4]>,
    segments: Vec<Segments>,
    tangles: Vec<Tangle>,
    meetings: Vec<Meeting>,
    empty: Empty,
    rings: Vec<Ring>,
    pairs: Vec<Pair>,
}

#[derive(Deserialize)]
struct Segments {
    points: [Point; 4],
    on: bool,
    crosses: bool,
}

/// A ring that can cross itself
#[derive(Deserialize)]
struct Tangle {
    points: Vec<Point>,
    triangles: Vec<[usize; 3]>,
}

/// What the functions that take an empty ring make of one
#[derive(Deserialize)]
struct Empty {
    convex: bool,
    rectangle: bool,
    simple: bool,
    inside: bool,
    /// With another ring second, then first
    overlaps: [bool; 2],
    triangles: usize,
    /// The pieces left of a ring when an empty hole is cut from it
    pieces: usize,
}

#[derive(Deserialize)]
struct Meeting {
    a: Vec<Point>,
    b: Vec<Point>,
    overlap: bool,
}

#[derive(Deserialize)]
struct Ring {
    name: String,
    points: Vec<Point>,
    area: f64,
    centre: [Number; 2],
    convex: bool,
    rectangle: bool,
    simple: bool,
    lengths: Vec<f64>,
    turns: Vec<Number>,
    triangles: Vec<[usize; 3]>,
    reversed: bool,
    /// A point, whether it is inside if the edges count, and whether it is if they don't
    probes: Vec<(f64, f64, u8, u8)>,
    frames: Vec<Box>,
}

#[derive(Deserialize)]
struct Box {
    x: [Number; 2],
    y: [Number; 2],
    origin: [Number; 2],
    along: Number,
    across: Number,
    /// The point 1.5 along and 0.25 across, and how far the third corner is along and across
    values: [[Number; 2]; 2],
}

#[derive(Deserialize)]
struct Pair {
    a: String,
    b: String,
    by: Point,
    overlap: bool,
    pieces: Vec<Vec<Point>>,
    clipped: Vec<Point>,
}

#[test]
fn numbers_and_segments_match() {
    let recorded: Geometry = recording!("geometry");
    assert!(!recorded.values.is_empty() && !recorded.lengths.is_empty());
    for [Number(n), expected @ ..] in recorded.values {
        let found = [micro(n), snap(n), cm(n), clamp(n, -20.0, 30.0)];
        same(found, expected, n);
    }
    for [n, low, high, expected] in recorded.clamps {
        same(clamp(n.0, low.0, high.0), expected, [n, low, high]);
    }
    for [Number(x), Number(y), expected] in recorded.lengths {
        same(length([x, y]), expected, [x, y]);
    }
    for [Number(x), Number(y), Number(z), expected] in recorded.spatial {
        same(hypot([x, y, z]), expected, [x, y, z]);
    }
    for Segments {
        points,
        on: is_on,
        crosses: cross,
    } in recorded.segments
    {
        let [a, b, c, d] = points;
        assert_eq!(
            (on(a, b, c), crosses(a, b, c, d)),
            (is_on, cross),
            "{points:?}"
        );
    }
}

#[test]
fn rings_match() {
    let recorded: Geometry = recording!("geometry");
    assert!(!recorded.rings.is_empty() && !recorded.tangles.is_empty());
    for tangle in recorded.tangles {
        let points = tangle.points;
        assert_eq!(triangles(&points), tangle.triangles, "{points:?}");
    }
    let (house, empty) = (
        [[0.0, 0.0], [6.0, 0.0], [6.0, 8.0], [0.0, 8.0]],
        recorded.empty,
    );
    let found = (convex(&[]), rectangle(&[]), simple(&[]));
    assert_eq!(found, (empty.convex, empty.rectangle, empty.simple));
    assert_eq!(inside(&[], [0.0, 0.0], true), empty.inside);
    assert_eq!([overlap(&[], &house), overlap(&house, &[])], empty.overlaps);
    let counts = (triangles(&[]).len(), cut(&[house.to_vec()], &[]).len());
    assert_eq!(counts, (empty.triangles, empty.pieces));
    for ring in &recorded.rings {
        let (name, points) = (&ring.name, &ring.points);
        let corners = 0..points.len();
        same(area(points), ring.area, name);
        same(centre(points), ring.centre, name);
        let found = (convex(points), rectangle(points), simple(points));
        assert_eq!(found, (ring.convex, ring.rectangle, ring.simple), "{name}");
        let lengths: Vec<_> = corners.clone().map(|i| length(edge(points, i))).collect();
        same(lengths, ring.lengths.clone(), name);
        same(
            corners.map(|i| turn(points, i)).collect::<Vec<_>>(),
            ring.turns.clone(),
            name,
        );
        assert_eq!(triangles(points), ring.triangles, "{name}");
        let mut turned = points.clone();
        if ring.reversed {
            turned.reverse();
        }
        same(anticlockwise(points), turned, name);
        for &(x, y, with, without) in &ring.probes {
            let found = [true, false].map(|edges| inside(points, [x, y], edges));
            assert_eq!(found, [with != 0, without != 0], "{name} at {x}, {y}");
        }
        for recorded in &ring.frames {
            let found = frame(points, recorded.x.map(|n| n.0));
            let third = *at(points, 2);
            let values = [found.point(1.5, 0.25), [found.u(third), found.v(third)]];
            same([found.y, found.origin], [recorded.y, recorded.origin], name);
            same(
                [found.along, found.across],
                [recorded.along, recorded.across],
                name,
            );
            same(values, recorded.values, name);
        }
    }
}

#[test]
fn pairs_of_rings_match() {
    let recorded: Geometry = recording!("geometry");
    let ring = |name: &str| {
        let ring = recorded.rings.iter().find(|ring| ring.name == name);
        &ring.expect("a recorded ring").points
    };
    assert!(!recorded.pairs.is_empty() && !recorded.meetings.is_empty());
    for Meeting {
        a,
        b,
        overlap: expected,
    } in &recorded.meetings
    {
        assert_eq!(overlap(a, b), *expected, "{a:?} {b:?}");
    }
    for (i, pair) in recorded.pairs.iter().enumerate() {
        let what = (i, &pair.a, &pair.b);
        let a = ring(&pair.a);
        let b: Vec<_> = ring(&pair.b)
            .iter()
            .map(|&p| shift(p, pair.by, 1.0))
            .collect();
        assert_eq!(overlap(a, &b), pair.overlap, "{what:?}");
        let pieces = cut(&[anticlockwise(a)], &anticlockwise(&b));
        let counts = |pieces: &[Vec<Point>]| pieces.iter().map(Vec::len).collect::<Vec<_>>();
        assert_eq!(counts(&pieces), counts(&pair.pieces), "{what:?}");
        same(pieces, pair.pieces.clone(), what);
        let axis = unit(edge(&b, 0));
        same(
            clip(a, |p| cross(axis, sub(p, b[0]))),
            pair.clipped.clone(),
            what,
        );
    }
}

#[derive(Deserialize)]
struct Draws {
    words: Vec<Word>,
    weighted: Vec<Weights>,
    samples: Vec<Samples>,
}

/// A seed, a purpose, a place, and what `word` and `draw` give
#[derive(Deserialize)]
struct Word(u32, String, [Option<usize>; 4], u32, f64);

#[derive(Deserialize)]
struct Weights {
    weights: Vec<f64>,
    chosen: Vec<Chosen>,
}

/// A number and the place of the weight it falls to
#[derive(Deserialize)]
struct Chosen {
    u: f64,
    #[serde(flatten)]
    place: Outcome<usize>,
}

#[derive(Deserialize)]
struct Samples {
    dimension: Dimension,
    values: Vec<[f64; 2]>,
}

#[test]
fn draws_match() {
    let recorded: Draws = recording!("draws");
    assert!(!recorded.words.is_empty());
    for Word(seed, purpose, place, expected, drawn) in recorded.words {
        let [range, edge, storey, bay] = place;
        let place = Place {
            range,
            edge,
            storey,
            bay,
        };
        assert_eq!(
            word(seed, &purpose, place),
            expected,
            "{seed} {purpose} {place:?}"
        );
        same(draw(seed, &purpose, place), drawn, purpose);
    }
    for Weights { weights, chosen } in recorded.weighted {
        for Chosen { u, place } in chosen {
            let found = weighted(&weights, u).map_err(Failure::from);
            assert_eq!(Outcome::from(found), place, "{weights:?} at {u}");
        }
    }
    for Samples { dimension, values } in recorded.samples {
        for [u, expected] in values {
            same(dimension.sample(u), expected, (dimension, u));
        }
    }
}

#[derive(Deserialize)]
struct Numbers {
    tan: Vec<[Number; 2]>,
    atan: Vec<[Number; 2]>,
    asin: Vec<[Number; 2]>,
    atan2: Vec<[Number; 3]>,
    round: Vec<[Number; 2]>,
}

#[test]
fn numbers_match() {
    let recorded: Numbers = recording!("numbers");
    let functions = [
        (tan as fn(f64) -> f64, recorded.tan),
        (atan, recorded.atan),
        (asin, recorded.asin),
        (round, recorded.round),
    ];
    for (function, values) in functions {
        assert!(!values.is_empty());
        for [Number(n), expected] in values {
            same(function(n), expected, n);
        }
    }
    assert!(!recorded.atan2.is_empty());
    for [Number(y), Number(x), expected] in recorded.atan2 {
        same(atan2(y, x), expected, (y, x));
    }
}

/// What a function returned, or the message of what it threw
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
enum Outcome<T> {
    Result { result: T },
    Error { error: String, rejected: bool },
}

impl<T> From<Result<T, Failure>> for Outcome<T> {
    fn from(found: Result<T, Failure>) -> Self {
        match found {
            Ok(result) => Outcome::Result { result },
            Err(failure) => Outcome::Error {
                error: failure.to_string(),
                rejected: matches!(failure, Failure::Rejected(Rejection(_))),
            },
        }
    }
}

#[derive(Deserialize)]
struct Finishes {
    order: Order,
    scores: Vec<(u32, u64)>,
    choices: Vec<Choice>,
    library: Library,
    states: States,
    swaps: Vec<Swapped>,
}

/// The names of an object and the order that JavaScript gives them
#[derive(Deserialize)]
struct Order {
    text: String,
    keys: Vec<String>,
}

#[derive(Deserialize)]
struct Choice {
    finishes: Vec<FinishChoice>,
    site: Setting,
    #[serde(default)]
    factors: Factors,
    /// The first of the seeds, which are 7919 apart
    start: u32,
    #[serde(flatten)]
    picks: Outcome<Vec<usize>>,
}

/// What a choice of finish depends on besides the seed
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Setting {
    wall: String,
    roof: String,
    wealth_band: Option<String>,
    vacant: bool,
    derelict: bool,
}

impl Setting {
    fn site(&self, seed: u32) -> Site {
        Site {
            seed,
            wall: self.wall.clone(),
            roof: self.roof.clone(),
            wealth_band: self.wealth_band.clone(),
            vacant: self.vacant,
            derelict: self.derelict,
            ..Site::default()
        }
    }
}

#[derive(Deserialize)]
struct Swapped {
    finish: Option<String>,
    site: Setting,
    parts: Vec<Swap>,
    surfaces: Vec<Swap>,
    /// A name, and what it becomes among the parts and among the surfaces
    swapped: Vec<[String; 3]>,
}

fn plan(finishes: Option<Vec<FinishChoice>>, states: States) -> Rule<Row> {
    let roof = r#"{ "family": "flat", "surface": "tile" }"#;
    Rule {
        when: Default::default(),
        layout: Layout::Single,
        ranges: None,
        storeys: Vec::new(),
        bays: None,
        roof: catalogue::read(roof).expect("a roof"),
        rows: Vec::new(),
        placements: Vec::new(),
        fittings: Names::default(),
        finishes,
        states,
        reductions: Vec::new(),
        limits: Default::default(),
    }
}

/// The finish that each seed takes, as its place in the plan
fn picks<R>(
    library: &Library,
    rule: &Rule<R>,
    place: &Setting,
    factors: &Factors,
    seeds: impl Iterator<Item = u32>,
) -> Outcome<Vec<usize>> {
    let names = rule.finishes.as_deref().unwrap_or_default();
    let pick = |seed| {
        let name = choose_finish(library, &place.site(seed), rule, factors)?;
        let mut names = names.iter().map(|choice| choice.finish.as_str());
        Ok(names
            .position(|other| Some(other) == name)
            .expect("one of the plan's finishes"))
    };
    seeds.map(pick).collect::<Result<_, Failure>>().into()
}

#[test]
fn finishes_match() {
    let recorded: Finishes = recording!("finishes");
    let names: Names<u8> = catalogue::read(&recorded.order.text).expect("numbers by name");
    assert_eq!(names.keys().collect::<Vec<_>>(), recorded.order.keys);

    assert!(!recorded.scores.is_empty() && !recorded.choices.is_empty());
    for (word, score) in recorded.scores {
        assert_eq!(rarity(word), score, "{word}");
    }

    let known = recorded.choices.iter().flat_map(|choice| &choice.finishes);
    let mut known: Vec<_> = known.map(|f| f.finish.clone()).collect();
    known.retain(|name| name != "constructor");
    known.sort();
    known.dedup();
    let finishes = known.into_iter().map(|name| (name, Default::default()));
    let library = Library {
        finishes: Names::new(finishes.collect()).expect("different names"),
        ..Library::default()
    };
    for choice in recorded.choices {
        let rule = plan(Some(choice.finishes), States::default());
        let seeds = (0..2000).map(|i| choice.start + i * 7919);
        let found = picks(&library, &rule, &choice.site, &choice.factors, seeds);
        assert_eq!(found, choice.picks, "{:?} {:?}", rule.finishes, choice.site);
    }
    let unfinished = plan(None, States::default());
    let none = choose_finish(&library, &Site::default(), &unfinished, &Factors::default());
    assert_eq!(none, Ok(None));

    let rule = plan(None, recorded.states);
    assert!(!recorded.swaps.is_empty());
    for case in recorded.swaps {
        let site = case.site.site(0);
        let found = swaps(&recorded.library, &site, &rule, case.finish.as_deref());
        let maps = |maps: &[&Swap]| maps.iter().map(|&map| map.clone()).collect::<Vec<_>>();
        assert_eq!(maps(&found.parts), case.parts);
        assert_eq!(maps(&found.surfaces), case.surfaces);
        for [name, part, surface] in &case.swapped {
            let swapped = [swap(&found.parts, name), swap(&found.surfaces, name)];
            assert_eq!(swapped, [part, surface], "{name}");
        }
    }
}

#[derive(Deserialize)]
struct Catalogues {
    bands: Vec<String>,
    factors: Factors,
    catalogues: Vec<Recorded>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Recorded {
    name: String,
    catalogue: Catalogue,
    resolved: Outcome<Buildings<Row>>,
    band_faults: Vec<String>,
    finish_faults: Vec<String>,
    unknown: Vec<String>,
    /// The names of the near meshes' materials, and the surface for each
    materials: Vec<(String, String)>,
    plans: Vec<PlanPicks>,
}

#[derive(Deserialize)]
struct PlanPicks {
    kind: String,
    rule: usize,
    plan: usize,
    site: Setting,
    #[serde(flatten)]
    picks: Outcome<Vec<usize>>,
}

#[test]
fn catalogues_match() {
    let recorded: Catalogues = recording!("catalogues");
    let bands: Vec<&str> = recorded.bands.iter().map(String::as_str).collect();
    assert!(!recorded.catalogues.is_empty());
    for case in recorded.catalogues {
        let (name, catalogue) = (&case.name, &case.catalogue);
        assert_eq!(
            Outcome::from(resolve_rows(catalogue)),
            case.resolved,
            "{name}"
        );
        assert_eq!(
            check_bands(&catalogue.buildings, &bands),
            case.band_faults,
            "{name}"
        );
        assert_eq!(check_finishes(catalogue), case.finish_faults, "{name}");
        let unknown = unknown_finishes(&catalogue.library, &recorded.factors);
        assert_eq!(unknown, case.unknown, "{name}");
        let drawings = catalogue.parts.values().map(|part| &part.near);
        let bindings = drawings.flat_map(|drawing| match drawing {
            Drawing::Mesh(mesh) => mesh.bindings.iter().collect(),
            Drawing::Sprite(_) => Vec::new(),
        });
        let materials = case.materials.iter().map(|(name, id)| (name.as_str(), id));
        assert!(bindings.eq(materials), "{name}");
        for picked in case.plans {
            let rules = catalogue
                .buildings
                .get(&picked.kind)
                .expect("a recorded kind");
            let rule = match &rules[picked.rule] {
                Candidate::Plain(rule) => rule,
                Candidate::Graded(rule) => &rule.grades[picked.plan].plan,
            };
            let found = picks(
                &catalogue.library,
                rule,
                &picked.site,
                &Factors::default(),
                (0..40).map(|i| i * 7919),
            );
            assert_eq!(
                found, picked.picks,
                "{name} {} {:?}",
                picked.kind, picked.site
            );
        }
    }
}
