//! Compares the openings, the galleries and the parts.

use serde::Deserialize;
use serde_json::{Value, json};

use super::written::{Written, outcome, written};
use super::{FOLDER, Outcome, read};
use crate::catalogue::{Anchor, Part, Row, Rule};
use crate::failure::Failure;
use crate::finishes::Swaps;
use crate::footprint::orient;
use crate::names::{Names, Swap};
use crate::openings::{Balcony, Location, Opening, Run, plan_openings};
use crate::parts::{Attachment, Role, plan_parts};
use crate::ranges::plan_ranges;
use crate::site::Site;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

written!(Location: range, side, edge, level, bay);
written!(Run: start, end, out);
written!(Attachment<'_>: location, role, id, position, axis, scale, opening, flashing);

impl Written for str {
    fn written(&self) -> Value {
        json!(self)
    }
}

impl Written for Role {
    fn written(&self) -> Value {
        json!(match self {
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
        })
    }
}

impl Written for Opening<'_> {
    fn written(&self) -> Value {
        json!([
            self.location.written(),
            self.index,
            self.part,
            self.centre.written(),
            self.width.written(),
            self.sill.written(),
            self.head.written(),
            self.out.written(),
            self.entrance.written(),
            self.establishment.written(),
        ])
    }
}

/// A gallery, with the place of the first row that has one like it
struct Planned<'a>(usize, Balcony<'a>);

impl Written for Planned<'_> {
    fn written(&self) -> Value {
        let Self(row, gallery) = self;
        json!([
            gallery.location.written(),
            row,
            gallery.bays,
            gallery.runs.written()
        ])
    }
}

impl Written for (Vec<Opening<'_>>, Vec<Planned<'_>>) {
    fn written(&self) -> Value {
        json!([self.0.written(), self.1.written()])
    }
}

#[derive(Deserialize)]
struct Openings {
    parts: Vec<Names<Part>>,
    plans: Vec<Plan>,
    lots: Vec<Site>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Plan {
    /// The place of its package's parts
    parts: usize,
    rule: Rule<Row>,
}

/// A plan on a lot
#[derive(Deserialize)]
struct Case {
    plan: usize,
    lot: usize,
    storeys: usize,
    /// The replacements for parts
    swaps: Vec<Swap>,
    openings: Outcome<Value>,
    /// Nothing if the openings don't fit
    parts: Option<Outcome<Value>>,
}

/// How many of each thing that the recordings are meant to compare
#[derive(Debug, Default)]
struct Tally {
    openings: usize,
    entrances: usize,
    shops: usize,
    galleries: usize,
    /// Parts that don't fill an opening
    placed: usize,
    flashings: usize,
}

#[test]
fn openings_and_parts_match() {
    let recorded: Openings = recording!("openings");
    let mut tally = Tally::default();
    for case in &recorded.cases {
        let (plan, site) = (&recorded.plans[case.plan], &recorded.lots[case.lot]);
        let (parts, rule) = (&recorded.parts[plan.parts], &plan.rule);
        let what = format!("plan {} on {}", case.plan, site.id);
        let f = orient(site).expect("a sound footprint");
        let ranges = plan_ranges(&f, rule, case.storeys, true).expect("ranges that fit");
        let swaps = Swaps {
            parts: case.swaps.iter().collect(),
            surfaces: Vec::new(),
        };
        let found =
            plan_openings(parts, site, rule, &ranges, &swaps).map(|(openings, galleries)| {
                let planned = galleries.into_iter().map(|gallery| {
                    let mut rows = rule.rows.iter();
                    let row = rows.position(|row| row.gallery.as_ref() == Some(gallery.spec));
                    Planned(row.expect("the row of a gallery"), gallery)
                });
                (openings, planned.collect::<Vec<_>>())
            });
        let Some((openings, galleries)) = outcome(found, &case.openings, &what) else {
            assert!(case.parts.is_none(), "{what}");
            continue;
        };
        tally.openings += openings.len();
        tally.entrances += openings.iter().filter(|o| o.entrance.is_some()).count();
        let shops = openings.iter().filter(|o| o.establishment.is_some());
        tally.shops += shops.count();
        tally.galleries += galleries.len();

        let recorded = case.parts.as_ref().expect("the parts of openings that fit");
        let found = plan_parts(parts, &f, rule, &ranges, &openings, &swaps);
        let attached = outcome(found, recorded, &what).unwrap_or_default();
        tally.placed += attached.iter().filter(|a| a.opening.is_none()).count();
        tally.flashings += attached.iter().filter(|a| a.flashing.is_some()).count();
    }
    assert!(tally.openings > 0, "nothing to compare");
    let counts = [
        tally.entrances,
        tally.shops,
        tally.galleries,
        tally.placed,
        tally.flashings,
    ];
    // Other tilesets don't have them all.
    let own = std::env::var_os(FOLDER).is_none();
    assert!(!own || counts.iter().all(|&count| count > 0), "{tally:?}");
}

/// Plans a wall 100 m long.
fn wall(rule: Value) -> Result<[usize; 2], Failure> {
    let part = |stretch: &[&str]| {
        let drawing =
            json!({ "size": [1, 1], "pivot": [0, 0], "surface": "oak", "region": "face" });
        let clearance = [[0.0; 3]; 2];
        json!({
            "size": [1.0, 1.0, 0.1], "stretch": stretch, "clearance": clearance, "near": drawing,
            "middle": drawing,
        })
    };
    let parts = json!({ "pane": part(&["x"]), "fixed": part(&[]) });
    let parts: Names<Part> = serde_json::from_value(parts).unwrap();
    let mut plan = json!({
        "layout": "single",
        "storeys": [{ "height": 3, "support": "wall", "surface": "stone", "repeat": true }],
        "roof": { "family": "flat", "surface": "tile" },
    });
    for (name, value) in rule.as_object().unwrap() {
        plan[name] = value.clone();
    }
    let rule: Rule<Row> = serde_json::from_value(plan).unwrap();
    let site = Site {
        ring: vec![[0.0, 0.0], [100.0, 0.0], [100.0, 9.0], [0.0, 9.0]],
        ..Site::default()
    };
    let (f, swaps) = (orient(&site).unwrap(), Swaps::default());
    let storeys = if rule.rows.len() > 1 { 1000 } else { 1 };
    let ranges = plan_ranges(&f, &rule, storeys, true)?;
    let (openings, _) = plan_openings(&parts, &site, &rule, &ranges, &swaps)?;
    let parts = plan_parts(&parts, &f, &rule, &ranges, &openings, &swaps)?;
    Ok([openings.len(), parts.len()])
}

#[test]
fn a_building_with_too_many_openings_is_refused() {
    let row = |storey: Value, spacing: f64| {
        json!({
            "edge": "principal", "storey": storey, "spacing": spacing, "pier": 0, "sill": 1,
            "head": 2, "shape": "flat", "part": "pane",
        })
    };
    let refused = Err(Failure::Faulty("Too many openings".to_owned()));
    let one = |spacing| wall(json!({ "rows": [row(json!(1), spacing)] }));
    assert_eq!(one(0.1), Ok([1000, 1000]));
    assert_eq!(one(0.099), refused);
    assert_eq!(one(1e-9), refused);
    // Wide openings leave room for fewer than are asked for.
    let mut wide = row(json!(1), 0.01);
    wide["minimumWidth"] = json!(1);
    assert_eq!(wall(json!({ "rows": [wide] })), Ok([100, 100]));
    let mut fixed = row(json!(1), 0.01);
    fixed["part"] = json!("fixed");
    assert_eq!(wall(json!({ "rows": [fixed] })), Ok([100, 100]));
    // Rows that ask for no openings, on 999 storeys
    let rows = |count| json!({ "rows": vec![row(json!("upper"), 1e9); count] });
    assert_eq!(wall(rows(100)), Ok([0, 0]));
    assert_eq!(wall(rows(101)), refused);
    // 1,000 on each storey
    let rows = json!({ "rows": [row(json!("upper"), 0.1), row(json!(1), 0.1)] });
    assert_eq!(wall(rows), refused);
}

#[test]
fn a_building_with_too_many_parts_is_refused() {
    let edge = |spacing: f64| json!({ "at": "storey", "part": "pane", "spacing": spacing });
    let refused = Err(Failure::Faulty("Too many parts".to_owned()));
    let parts = |placements: Vec<Value>| wall(json!({ "placements": placements }));
    assert_eq!(parts(vec![edge(0.1)]), Ok([0, 1000]));
    assert_eq!(parts(vec![edge(0.099)]), refused);
    assert_eq!(parts(vec![edge(1e-320)]), refused);
    assert_eq!(parts(vec![edge(0.1); 100]), Ok([0, 100_000]));
    assert_eq!(parts(vec![edge(0.1); 101]), refused);
    // On each of a hall's two rows of posts
    let hall = |at: &str, bays: f64| {
        wall(json!({
            "layout": "hall",
            "bays": { "axis": "long", "spacing": 100.0 / bays, "maximum": 20 },
            "placements": [{ "at": at, "part": "pane" }],
        }))
    };
    assert_eq!(hall("bay", 1000.0), Ok([0, 2000]));
    assert_eq!(hall("bay", 1001.0), refused);
    assert_eq!(hall("bay-boundary", 999.0), Ok([0, 2000]));
    assert_eq!(hall("bay-boundary", 1000.0), refused);
}
