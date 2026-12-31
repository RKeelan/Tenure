//! Compares the ranges and their roofs.

use serde::Deserialize;
use serde_json::{Value, json};

use super::written::{Written, agrees, outcome, written};
use super::{FOLDER, Outcome, read};
use crate::catalogue::{Dimension, Rule};
use crate::footprint::orient;
use crate::geometry::{Point, edge, shift};
use crate::ranges::{Floor, Hall, Range, plan_ranges};
use crate::roofs::{Board, RoofPlan, breaks, roof_height};
use crate::site::Site;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

impl Written for Dimension {
    fn written(&self) -> Value {
        match self {
            Dimension::Fixed(size) => size.written(),
            Dimension::Between(limits) => limits.written(),
        }
    }
}

written!(Board: a, b, drop, ends);
written!(Hall: count, rows);
written!(Range<'_>: index, floors, roof, hall);

impl Written for Floor<'_> {
    fn written(&self) -> Value {
        json!([
            self.level,
            self.spec.surface,
            self.limits.written(),
            self.base.written(),
            self.height.written(),
            self.ring.written(),
            self.sides.written(),
        ])
    }
}

impl Written for RoofPlan<'_> {
    fn written(&self) -> Value {
        json!([
            self.spec.surface,
            self.ring.written(),
            self.frame.written(),
            self.rise.written(),
            self.pitch.written(),
            self.eaves.written(),
            self.hips.written(),
            self.ridge.written(),
            self.faces.written(),
            self.boards.written(),
            self.planes.written(),
        ])
    }
}

#[derive(Deserialize)]
struct Ranges {
    rules: Vec<Rule>,
    lots: Vec<Site>,
    cases: Vec<Case>,
}

/// A plan on a lot
#[derive(Deserialize)]
struct Case {
    rule: usize,
    lot: usize,
    height: f64,
    storeys: usize,
    nominal: bool,
    #[serde(flatten)]
    ranges: Outcome<Value>,
    /// For each range, the height of its roof at points on its outline, and where the roof changes
    /// slope along each wall
    #[serde(default)]
    above: Vec<Above>,
}

#[derive(Deserialize)]
struct Above {
    heights: Value,
    breaks: Value,
}

/// Puts back the walls of the storeys whose walls are the same as those of the storey below, which
/// are recorded as nothing
fn complete(ranges: &mut Outcome<Value>) {
    let Outcome::Result { result } = ranges else {
        return;
    };
    for range in result.as_array_mut().expect("a list of ranges") {
        let mut below = Value::Null;
        for floor in range[1].as_array_mut().expect("a list of storeys") {
            if floor[6].is_null() {
                floor[6] = below;
            }
            below = floor[6].clone();
        }
    }
}

/// How many of the ranges have each of the things that the recordings are meant to compare
#[derive(Debug, Default)]
struct Tally {
    /// Behind another
    rear: usize,
    /// With a storey that projects
    jettied: usize,
    halls: usize,
    /// With boards along the edge of the roof
    boards: usize,
    /// With a roof of each family
    families: [usize; 5],
}

impl Tally {
    fn add(&mut self, range: &Range) {
        let mut floors = range.floors.windows(2);
        self.rear += usize::from(range.index > 0);
        self.jettied += usize::from(floors.any(|floors| floors[0].ring != floors[1].ring));
        self.halls += usize::from(range.hall.is_some());
        self.boards += usize::from(!range.roof.boards.is_empty());
        self.families[range.roof.spec.family as usize] += 1;
    }
}

#[test]
fn ranges_match() {
    let mut recorded: Ranges = recording!("ranges");
    let mut tally = Tally::default();
    for case in &mut recorded.cases {
        complete(&mut case.ranges);
        let mut site = recorded.lots[case.lot].clone();
        site.height = case.height;
        let what = format!(
            "rule {} on {}, {} storeys, nominal {}",
            case.rule, site.id, case.storeys, case.nominal
        );
        let f = orient(&site).expect("a sound footprint");
        let rule = &recorded.rules[case.rule];
        let found = plan_ranges(&f, rule, case.storeys, case.nominal);
        let ranges = outcome(found, &case.ranges, &what).unwrap_or_default();
        assert_eq!(ranges.len(), case.above.len(), "{what}");
        for (range, above) in ranges.iter().zip(&case.above) {
            tally.add(range);
            let (roof, ring) = (&range.roof, &range.roof.ring);
            let point = |(i, &p): (usize, &Point)| shift(p, edge(ring, i), 0.3);
            let heights = ring.iter().enumerate().map(point);
            let heights: Vec<_> = heights.map(|p| roof_height(roof, p)).collect();
            agrees(&heights, &above.heights, &what);
            let top = range.floors.last().expect("a storey");
            let breaks: Vec<_> = top.sides.iter().map(|side| breaks(roof, side)).collect();
            agrees(&breaks, &above.breaks, &what);
        }
    }
    let counts = [tally.rear, tally.jettied, tally.halls, tally.boards];
    let mut counts = counts.iter().chain(&tally.families);
    assert!(
        tally.families.iter().sum::<usize>() > 0,
        "nothing to compare"
    );
    // Other tilesets don't have them all.
    let own = std::env::var_os(FOLDER).is_none();
    assert!(!own || counts.all(|&count| count > 0), "{tally:?}");
}

/// No real site has these sizes, so the results needn't be those of the client.
#[test]
fn a_site_of_any_size_is_planned_or_refused() {
    let recorded: Ranges = recording!("ranges");
    let mut planned = 0;
    for (size, height) in [(1e11, 8.0), (1e155, 1e155), (3e307, 1e308), (1.0, 1e308)] {
        for lot in recorded.lots.iter().step_by(5) {
            let mut site = lot.clone();
            site.height = height;
            for p in &mut site.ring {
                *p = p.map(|n| n * size);
            }
            let Ok(f) = orient(&site) else {
                continue;
            };
            for rule in &recorded.rules {
                for nominal in [false, true] {
                    let found = plan_ranges(&f, rule, rule.storeys.len(), nominal);
                    planned += usize::from(found.is_ok());
                }
            }
        }
    }
    assert!(planned > 0);
}
