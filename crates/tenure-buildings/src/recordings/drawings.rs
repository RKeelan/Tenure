//! Compares the drawings, most of them by a hash.

use serde::Deserialize;
use serde_json::{Value, json};

use super::written::{Written, digest, outcome};
use super::{FOLDER, Outcome, read};
use crate::catalogue::{Attribute, Part, Reduction, Row, Rule, Surface};
use crate::draw_parts::draw_parts;
use crate::drawing::{Batch, Builder, Detail, Drawing, Feature, Instance, Recess};
use crate::failure::Failure;
use crate::finishes::Swaps;
use crate::footprint::orient;
use crate::names::{Names, Swap};
use crate::openings::plan_openings;
use crate::parts::plan_parts;
use crate::ranges::plan_ranges;
use crate::shell::draw_shell;
use crate::site::Site;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

impl Written for Feature {
    fn written(&self) -> Value {
        json!([&*self.key, self.start, self.count])
    }
}

impl Written for Batch<'_> {
    fn written(&self) -> Value {
        json!([
            self.surface,
            self.position.as_flattened().written(),
            self.normal.as_flattened().written(),
            self.uv.as_flattened().written(),
            self.tint.as_flattened().written(),
            self.band.as_flattened().written(),
            self.opening.as_flattened().written(),
            self.lining.as_flattened().written(),
            self.indices,
            self.features.written(),
        ])
    }
}

impl Written for Recess {
    fn written(&self) -> Value {
        json!([self.depth.written(), self.lining.written()])
    }
}

impl Written for Attribute {
    fn written(&self) -> Value {
        json!(match self {
            Attribute::SkyVis => "skyVis",
            Attribute::Band => "band",
            Attribute::Opening => "opening",
            Attribute::Lining => "lining",
        })
    }
}

impl Written for Instance<'_> {
    fn written(&self) -> Value {
        json!([
            &*self.key,
            self.pose.position.written(),
            self.pose.axis.written(),
            self.pose.scale.written(),
            self.opening.written(),
            [
                json!(self.path),
                json!(self.triangles),
                json!(self.bindings.iter().collect::<Vec<_>>()),
                self.colour_scale.written(),
                self.attributes.written(),
            ],
            self.recess.written(),
        ])
    }
}

impl Written for Drawing<'_> {
    fn written(&self) -> Value {
        json!([
            self.origin.written(),
            self.batches.written(),
            self.instances.written(),
            self.triangles,
            self.materials,
        ])
    }
}

/// A drawing that is recorded as a hash
struct Hashed<'a>(Drawing<'a>);

impl Written for Hashed<'_> {
    fn written(&self) -> Value {
        json!(digest(&self.0.written()))
    }
}

#[derive(Deserialize)]
struct Drawings {
    parts: Vec<Names<Part>>,
    surfaces: Vec<Names<Surface>>,
    plans: Vec<Plan>,
    lots: Vec<Site>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Plan {
    /// The places of its package's parts and surfaces
    parts: usize,
    surfaces: usize,
    rule: Rule<Row>,
}

/// A plan on a lot
#[derive(Deserialize)]
struct Case {
    plan: usize,
    lot: usize,
    storeys: usize,
    swaps: Replaced,
    drawings: Vec<Level>,
}

#[derive(Deserialize)]
struct Replaced {
    parts: Vec<Swap>,
    surfaces: Vec<Swap>,
}

#[derive(Deserialize)]
struct Level {
    /// A detail and then the reductions, with `+` between them
    level: String,
    #[serde(flatten)]
    outcome: Outcome<Value>,
}

impl Level {
    fn read(&self) -> (Detail, Vec<Reduction>) {
        let (detail, reductions) = self.level.split_once('+').unwrap_or((&self.level, ""));
        let detail = match detail {
            "near" => Detail::Near,
            "middle" => Detail::Middle,
            _ => panic!("no detail {detail}"),
        };
        let names = reductions.split('+').filter(|name| !name.is_empty());
        let reductions = names.map(|name| serde_json::from_value(json!(name)).unwrap());
        (detail, reductions.collect())
    }
}

/// How many of each thing that the recordings are meant to compare
#[derive(Debug, Default)]
struct Tally {
    whole: usize,
    hashed: usize,
    failed: usize,
    instances: usize,
    /// Batches with timbers or courses for the shader, and with recesses
    bands: usize,
    recesses: usize,
}

#[test]
fn drawings_match() {
    let recorded: Drawings = recording!("drawings");
    let mut tally = Tally::default();
    for case in &recorded.cases {
        let (plan, site) = (&recorded.plans[case.plan], &recorded.lots[case.lot]);
        let (parts, rule) = (&recorded.parts[plan.parts], &plan.rule);
        let surfaces = &recorded.surfaces[plan.surfaces];
        let what = format!("plan {} on {}", case.plan, site.id);
        let swaps = Swaps {
            parts: case.swaps.parts.iter().collect(),
            surfaces: case.swaps.surfaces.iter().collect(),
        };
        let f = orient(site).expect("a sound footprint");
        let ranges = plan_ranges(&f, rule, case.storeys, true).expect("ranges that fit");
        let (openings, galleries) =
            plan_openings(parts, site, site.court_door, rule, &ranges, &swaps)
                .expect("openings that fit");
        let attached =
            plan_parts(parts, &f, rule, &ranges, &openings, &swaps).expect("parts that fit");
        for level in &case.drawings {
            let what = format!("{what}, {}", level.level);
            let (detail, reductions) = level.read();
            let draw = || -> Result<Drawing, Failure> {
                let mut b = Builder::new(site, surfaces, &reductions, &swaps.surfaces);
                draw_shell(&mut b, &ranges, &openings, &galleries)?;
                draw_parts(&mut b, parts, &attached, &openings, detail)?;
                Ok(b.finish())
            };
            let is_hashed =
                matches!(&level.outcome, Outcome::Result { result } if result.is_string());
            let drawn = if is_hashed {
                outcome(draw().map(Hashed), &level.outcome, &what).map(|Hashed(drawn)| drawn)
            } else {
                outcome(draw(), &level.outcome, &what)
            };
            let Some(drawn) = drawn else {
                tally.failed += 1;
                continue;
            };
            assert_eq!(drawn.reductions, reductions, "{what}");
            if is_hashed {
                tally.hashed += 1;
            } else {
                tally.whole += 1;
            }
            tally.instances += drawn.instances.len();
            let batches = &drawn.batches;
            tally.bands += batches.iter().filter(|b| !b.band.is_empty()).count();
            tally.recesses += batches.iter().filter(|b| !b.opening.is_empty()).count();
        }
    }
    assert!(tally.hashed > 0, "nothing to compare");
    let counts = [
        tally.whole,
        tally.failed,
        tally.instances,
        tally.bands,
        tally.recesses,
    ];
    // Other tilesets don't have them all.
    let own = std::env::var_os(FOLDER).is_none();
    assert!(!own || counts.iter().all(|&count| count > 0), "{tally:?}");
}

/// Draws a house with a gabled roof whose courses are a region of an image.
fn courses(repeat: [f64; 2]) -> Result<u64, Failure> {
    let site = Site {
        ring: vec![[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]],
        ..Site::default()
    };
    let rule: Rule<Row> = serde_json::from_value(json!({
        "layout": "single",
        "storeys": [{ "height": 3, "support": "wall", "surface": "stone" }],
        "roof": { "family": "gable", "pitch": 45, "surface": "tile", "band": "course" },
    }))
    .unwrap();
    let surfaces: Names<Surface> = serde_json::from_value(json!({ "tile": {
        "baseColour": { "width": 64, "height": 64 },
        "regions": { "course": { "origin": [0, 0], "size": [64, 64], "repeat": repeat } },
    }}))
    .unwrap();
    let f = orient(&site).unwrap();
    let ranges = plan_ranges(&f, &rule, 1, true)?;
    let mut b = Builder::new(&site, &surfaces, &[], &[]);
    draw_shell(&mut b, &ranges, &[], &[])?;
    Ok(b.finish().triangles)
}

#[test]
fn a_roof_with_too_many_courses_is_refused() {
    let refused = Err(Failure::Faulty("Too many courses".to_owned()));
    // Each slope is 100 m by 35.4 m.
    let walls = courses([1000.0, 1000.0]).unwrap() - 4;
    assert_eq!(courses([1.0, 1.0]), Ok(walls + 2 * 2 * 100 * 36));
    assert_eq!(courses([0.1, 0.1]), refused);
    assert_eq!(courses([1000.0, 1e-4]), refused);
    assert_eq!(courses([1e-4, 1000.0]), refused);
    assert_eq!(courses([1.0, 1e-320]), refused);
    assert_eq!(courses([0.0, 1e-320]), refused);
    assert_eq!(courses([1e-320, 0.0]), refused);
    // The client draws nothing for a region that repeats at no distance.
    assert_eq!(courses([0.0, 1.0]), Ok(walls));
}
