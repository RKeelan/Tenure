//! Compares whole buildings, with their plans and their drawings by a hash.

use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::openings::Planned;
use super::written::{Written, digest, outcome};
use super::{FOLDER, Outcome, read};
use crate::building::{Building, Diagnostic, Form, Plan, Size, generate_building};
use crate::catalogue::{Candidate, Catalogue, Reduction, Row, Rule};
use crate::drawing::Drawing;
use crate::failure::Failure;
use crate::finishes::Factors;
use crate::site::Site;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

impl Written for Reduction {
    fn written(&self) -> Value {
        json!(match self {
            Self::Facets => "facets",
            Self::Reveals => "reveals",
            Self::Bands => "bands",
            Self::FlatParts => "flat-parts",
        })
    }
}

impl Written for Size {
    fn written(&self) -> Value {
        json!([self.triangles, self.materials])
    }
}

impl Written for Diagnostic<'_> {
    fn written(&self) -> Value {
        let counts = self.counts.map(|counts| [counts.near, counts.middle]);
        json!([
            self.owner,
            self.kind,
            self.seed,
            self.reason,
            self.rule,
            self.grade,
            self.finish,
            self.storeys,
            self.feature.as_deref(),
            counts.written(),
        ])
    }
}

/// The choices of a plan
fn choices(plan: &Plan) -> Value {
    json!([
        plan.rule,
        plan.grade,
        plan.finish,
        plan.storeys,
        plan.court_door_omitted.written(),
    ])
}

/// The lists of a plan that follows a rule
fn lists(plan: &Plan, rule: &Rule<Row>) -> Value {
    let galleries = plan.galleries.iter().cloned();
    let galleries: Vec<_> = galleries.map(|g| Planned::new(g, rule)).collect();
    json!([
        plan.ranges.written(),
        plan.openings.written(),
        galleries.written(),
        plan.parts.written(),
    ])
}

/// A building, its catalogue, and whether it is recorded in full
struct Recorded<'a>(Building<'a>, &'a Catalogue<Row>, bool);

/// The rule that a plan follows, or its grade's
fn rule<'a>(catalogue: &'a Catalogue<Row>, kind: &str, plan: &Plan) -> &'a Rule<Row> {
    match &catalogue.buildings.get(kind).expect("a known kind")[plan.rule] {
        Candidate::Plain(rule) => rule,
        Candidate::Graded(rule) => {
            let drawn = plan.grade.expect("a grade");
            &rule.grade(drawn).expect("a rule with grades").plan
        }
    }
}

impl Written for Recorded<'_> {
    fn written(&self) -> Value {
        let Self(building, catalogue, whole) = self;
        let shorten = |value: Value| if *whole { value } else { json!(digest(&value)) };
        let drawn = |drawing: &Drawing| {
            let mut fields = vec![drawing.reductions.written()];
            fields.extend(drawing.written().as_array().into_iter().flatten().cloned());
            shorten(Value::Array(fields))
        };
        let diagnostics = building.diagnostics.written();
        match &building.form {
            Form::Planned(planned) => json!([
                "planned",
                diagnostics,
                choices(&planned.plan),
                shorten(lists(
                    &planned.plan,
                    rule(catalogue, &building.site.kind, &planned.plan)
                )),
                drawn(&planned.near),
                drawn(&planned.middle),
            ]),
            Form::Massing(drawing) => {
                let drawing = drawn(drawing);
                json!(["massing", diagnostics, null, null, drawing, drawing])
            }
            Form::Omitted => json!(["omitted", diagnostics, null, null, null, null]),
        }
    }
}

#[derive(Deserialize)]
struct Buildings {
    catalogues: Vec<Catalogue>,
    lots: Vec<Map<String, Value>>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    catalogue: usize,
    lot: usize,
    /// The fields of the site that differ from those of the lot
    site: Map<String, Value>,
    #[serde(default)]
    factors: Factors,
    #[serde(flatten)]
    building: Outcome<Value>,
}

/// How many buildings of each kind there are
#[derive(Debug, Default)]
struct Tally {
    planned: usize,
    massing: usize,
    omitted: usize,
    failed: usize,
    whole: usize,
    /// Planned without the door onto a court that the site asks for
    doorless: usize,
}

#[test]
fn buildings_match() {
    let recorded: Buildings = recording!("buildings");
    let catalogues = recorded.catalogues.into_iter().map(Catalogue::resolve);
    let catalogues: Vec<_> = catalogues.map(|c| c.expect("known rows")).collect();
    let mut tally = Tally::default();
    for (i, case) in recorded.cases.iter().enumerate() {
        let mut site = recorded.lots[case.lot].clone();
        site.extend(case.site.clone());
        let site: Site = serde_json::from_value(Value::Object(site)).expect("a site");
        let what = format!("case {i}, {} on {}", site.kind, site.id);
        let catalogue = &catalogues[case.catalogue];
        let found = generate_building(catalogue, &site, &case.factors);
        // The place of the first drawing
        let whole = matches!(&case.building, Outcome::Result { result } if result[4].is_array());
        let found = found.map(|building| Recorded(building, catalogue, whole));
        let Some(Recorded(building, ..)) = outcome(found, &case.building, &what) else {
            tally.failed += 1;
            continue;
        };
        tally.whole += usize::from(whole);
        match &building.form {
            Form::Planned(planned) => {
                tally.planned += 1;
                tally.doorless += usize::from(planned.plan.court_door_omitted);
            }
            Form::Massing(_) => tally.massing += 1,
            Form::Omitted => tally.omitted += 1,
        }
    }
    assert!(tally.planned > 0, "nothing to compare");
    let counts = [
        tally.massing,
        tally.omitted,
        tally.failed,
        tally.whole,
        tally.doorless,
    ];
    // Other tilesets don't have them all.
    let own = std::env::var_os(FOLDER).is_none();
    assert!(!own || counts.iter().all(|&count| count > 0), "{tally:?}");
}

/// The numbers of storeys that are tried for a site, whose drawings all exceed their budgets.
/// `fields` are those of the rule that differ from a plain one's.
fn tried(site: Value, fields: Value) -> Result<Vec<Option<usize>>, Failure> {
    let with = |mut value: Value, fields: Value| {
        let Value::Object(fields) = fields else {
            panic!("expected fields");
        };
        value.as_object_mut().unwrap().extend(fields);
        value
    };
    let rule = json!({
        "layout": "single",
        "storeys": [{ "height": 3, "support": "wall", "surface": "stone", "repeat": true }],
        "roof": { "family": "flat", "surface": "tile" },
    });
    let catalogue: Catalogue = serde_json::from_value(json!({
        "buildings": { "house": [with(rule, fields)] },
        "parts": {},
        "materials": { "roof": {}, "wall": {}, "surfaces": {} },
        "fallback": { "roof": "tile", "wall": "stone", "ground": "earth" },
        "limits": { "near": 1, "middle": 1, "materials": 1 },
    }))
    .unwrap();
    let lot = json!({
        "id": "lot", "kind": "house", "seed": 1, "ring": [[0, 0], [8, 0], [8, 6], [0, 6]],
        "floor": 0, "height": 6, "wall": "brick", "roof": "slate",
    });
    let site: Site = serde_json::from_value(with(lot, site)).unwrap();
    let catalogue = catalogue.resolve()?;
    let building = generate_building(&catalogue, &site, &Factors::default())?;
    Ok(building.diagnostics.iter().map(|d| d.storeys).collect())
}

#[test]
fn a_reduction_that_is_repeated_is_drawn_once() {
    // Drawing again for each of them would take minutes.
    let repeated = json!({ "reductions": vec!["facets"; 1_000_000] });
    let found = tried(json!({ "storeys": 2 }), repeated);
    assert_eq!(found, Ok(vec![Some(2)]));
}

#[test]
fn a_site_that_allows_too_many_storeys_is_refused() {
    let most = u32::MAX;
    for site in [
        json!({ "permitted": [1, most] }),
        json!({ "permitted": [most, most] }),
        json!({ "permitted": [1, 1001] }),
        json!({ "storeys": 1001 }),
    ] {
        let refused = Err(Failure::Faulty("Too many storeys".to_owned()));
        assert_eq!(tried(site.clone(), json!({})), refused, "{site}");
    }
    // The rule allows few, or its storeys can't be repeated.
    let when = |storeys: [u64; 2]| json!({ "when": { "storeys": storeys } });
    let once = json!({ "storeys": [{ "height": 3, "support": "wall", "surface": "stone" }] });
    // Past what 32 bits can hold
    let past = 1 << 32;
    for (site, rule, expected) in [
        (
            json!({ "permitted": [1, most] }),
            when([1, 3]),
            vec![Some(2), Some(1), Some(3)],
        ),
        (json!({ "storeys": most }), when([1, 3]), vec![None]),
        (
            json!({ "permitted": [1, most] }),
            once.clone(),
            vec![Some(1)],
        ),
        (json!({ "storeys": most }), once, vec![None]),
        (
            json!({ "permitted": [1, most] }),
            when([past, past]),
            vec![None],
        ),
        (
            json!({ "permitted": [2, 2] }),
            when([1, (1 << 53) - 1]),
            vec![Some(2)],
        ),
    ] {
        assert_eq!(
            tried(site.clone(), rule.clone()),
            Ok(expected),
            "{site} {rule}"
        );
    }
}
