//! Compares how the yards of whole towns are laid out with what the client's functions return, as
//! `client/src/record-layouts.ts` records it.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{Value, json};
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, rectangle};
use tenure_buildings::site::Site;
use tenure_town::town::Parcel;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::access::Well;
use crate::effort::Effort;
use crate::fences::lay_fences;
use crate::index::{Facing, Index};
use crate::lanes::lay_lanes;
use crate::layers::{self, Layers};
use crate::lots::{Home, Lot, classify};
use crate::outdoors::Outdoors;
use crate::plot::plot_of;
use crate::recordings::{Spring, chosen, difference, gate, listed, same, sides, strip};
use crate::routes::lay_routes;

#[derive(Deserialize)]
struct Recorded {
    towns: Vec<Town>,
    /// A ring, a direction, a point, whether the ring is a rectangle, and its plot
    plots: Vec<(Vec<Point>, Point, Point, bool, Value)>,
}

#[derive(Deserialize)]
struct Town {
    parcels: Vec<Parcel>,
    surveys: Vec<layers::Parcel>,
    sites: Vec<Site>,
    wells: Vec<Spring>,
    /// Wells with an explicit axis, rather than the direction of their nearest lot
    fixed: BTreeSet<String>,
    ponds: Vec<Vec<Point>>,
    /// How many works come before those of the yards
    works: usize,
    held: BTreeMap<String, Vec<bool>>,
    /// What each step gives, in full or as a hash
    found: Option<BTreeMap<String, Value>>,
    error: Option<String>,
}

/// A hash of a value, which the recorder works out in the same way
pub(crate) struct Hash(u64);

impl Hash {
    pub(crate) fn of(value: &Value) -> Value {
        let mut hash = Self(0xcbf2_9ce4_8422_2325);
        hash.visit(value);
        format!("{:x}", hash.0).into()
    }

    fn add(&mut self, n: f64) {
        self.0 = (self.0 ^ n.to_bits()).wrapping_mul(0x0100_0000_01b3);
        self.0 ^= self.0 >> 32;
    }

    fn text(&mut self, text: &str) {
        self.add(text.len() as f64);
        text.bytes().for_each(|byte| self.add(f64::from(byte)));
    }

    fn visit(&mut self, value: &Value) {
        match value {
            Value::Null => self.add(-1.0),
            Value::Bool(b) => self.text(if *b { "true" } else { "false" }),
            Value::Number(n) => self.add(n.as_f64().expect("a number")),
            Value::String(text) => self.text(text),
            Value::Array(items) => {
                self.add(items.len() as f64);
                items.iter().for_each(|item| self.visit(item));
            }
            Value::Object(_) => panic!("an object isn't hashed"),
        }
    }
}

fn home(home: &Home) -> Value {
    let faces = home
        .faces
        .iter()
        .map(|f| json!([f.edge, f.start, f.end, f.door_only]));
    let frame = &home.plot.frame;
    json!([
        home.site,
        faces.collect::<Value>(),
        home.axis,
        home.out,
        [
            json!(home.plot.point(1.0, 2.0)),
            json!(frame.along),
            json!(frame.across)
        ],
        [home.width, home.depth, home.slack, home.limit],
        home.door,
    ])
}

fn yard(lot: &Lot, index: &Index) -> Value {
    let fences = lot.fences.iter().map(|f| json!([f.line, f.kind]));
    let lane = lot
        .lane
        .map(|lane| json!([lane.v, strip(lane.strip), lane.end]));
    json!([
        lot.parcel.purpose,
        lot.ring,
        lot.occupants,
        lot.nearby,
        index.lines(&lot.surveyed),
        lot.homes.iter().map(home).collect::<Value>(),
        lot.open,
        lot.well,
        lot.regular,
        fences.collect::<Value>(),
        lane,
        lot.reason,
    ])
}

/// The routes and what they change in the lot. The client leaves out a list with nothing in it.
fn paths(lot: &Lot) -> Value {
    let Parcel { access, routes, .. } = &lot.parcel;
    let routes = routes
        .iter()
        .map(|r| json!([r.structure, r.path, r.gate, r.well]));
    json!([some(access), some(&routes.collect::<Vec<_>>()), lot.reason])
}

fn some<T: serde::Serialize>(list: &[T]) -> Value {
    if list.is_empty() {
        Value::Null
    } else {
        json!(list)
    }
}

pub(crate) fn site(site: &Site) -> Value {
    let faces = site.court_faces.iter();
    let faces = faces.map(|f| json!([f.edge, f.start, f.end, f.door_only]));
    let projections = site.projections.iter();
    let projections =
        projections.map(|p| json!([p.edge, p.start, p.end, p.distance, p.above, p.ground]));
    json!([
        site.court_door,
        site.court_door_optional,
        some(&faces.collect::<Vec<_>>()),
        some(&projections.collect::<Vec<_>>()),
    ])
}

/// Lays out the yards of a town, and gives the results of each step.
fn lay_out(town: Town, wells: &[Well]) -> Result<BTreeMap<&'static str, Value>, Failure> {
    let layers = Layers {
        parcels: town.surveys,
        ..Layers::default()
    };
    let mut sites = town.sites;
    let fences = layers.surveyed_fences();
    let mut effort = Effort::default();
    let index = Index::new(&sites, wells, &fences)?;
    let mut lots = classify(
        town.parcels,
        &layers.parcels,
        &sites,
        &index,
        &town.held,
        &mut effort,
    )?;
    let lanes = lay_lanes(&mut lots, &sites, &index, &mut effort)?;
    let yards = lots.iter().map(|lot| yard(lot, &index)).collect();
    let (mut works, mut notices) = (Vec::new(), Vec::new());
    let mut outdoors = Outdoors::new(&mut works, town.works, &town.ponds);
    let found = lay_routes(
        &mut lots,
        &lanes,
        &mut sites,
        &index,
        &mut outdoors,
        &mut notices,
        &mut effort,
    )?;
    lay_fences(
        &lots,
        &sites,
        &index,
        &found,
        &mut outdoors,
        &mut notices,
        &mut effort,
    )?;
    let reserved = found
        .reserved
        .iter()
        .map(|r| json!([r.strip.shape, r.strip.line, r.lot, sides(r.bounds)]));
    let notices = notices.iter().map(|n| json!([n.owner, n.message]));
    Ok(BTreeMap::from([
        ("lanes", lanes.into_iter().map(strip).collect()),
        ("yards", yards),
        (
            "routes",
            json!([
                reserved.collect::<Value>(),
                found.gates.iter().map(gate).collect::<Value>(),
                lots.iter().map(paths).collect::<Value>(),
                sites.iter().map(site).collect::<Value>(),
            ]),
        ),
        ("notices", notices.collect()),
        ("works", listed(&works)),
    ]))
}

#[test]
fn layouts_match() {
    let recorded: Recorded = chosen("layouts", include_str!("../tests/recordings/layouts.json"));
    let mut wrong = Vec::new();
    for (i, mut town) in recorded.towns.into_iter().enumerate() {
        let wells = std::mem::take(&mut town.wells).into_iter();
        let wells: Vec<Well> = wells.map(Well::from).collect();
        let facing = Facing::new(&town.parcels).unwrap();
        for well in wells.iter().filter(|well| !town.fixed.contains(&well.id)) {
            let axis = facing.axis(well.point, &mut Effort::default()).unwrap();
            let [axis, expected] = [axis, well.axis].map(|p| p.map(f64::to_bits));
            assert_eq!(axis, expected, "town {i}, {}", well.id);
        }
        let (expected, error) = (town.found.take(), town.error.take());
        let found = lay_out(town, &wells).map_err(|failure| failure.to_string());
        let difference = match (found, expected) {
            (Ok(found), Some(expected)) => found.into_iter().find_map(|(step, found)| {
                let expected = &expected[step];
                let found = if expected.is_string() {
                    Hash::of(&found)
                } else {
                    found
                };
                difference(&found, expected, step)
            }),
            (found, _) => {
                let found = found.map_or_else(Some, |_| None);
                (found != error).then(|| format!("found {found:?}, recorded {error:?}"))
            }
        };
        wrong.extend(difference.map(|difference| format!("town {i}: {difference}")));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn plots_match() {
    let recorded: Recorded = chosen("layouts", include_str!("../tests/recordings/layouts.json"));
    for (i, (ring, x, p, square, expected)) in recorded.plots.into_iter().enumerate() {
        assert_eq!(rectangle(&ring), square, "plot {i}");
        let found = plot_of(&ring, x).map(|plot| {
            let f = &plot.frame;
            json!([
                [
                    json!(f.x),
                    json!(f.y),
                    json!(f.origin),
                    json!(f.along),
                    json!(f.across)
                ],
                plot.point(1.0, 2.0),
                plot.u(p),
                plot.v(p),
                plot.u(plot.point(3.0, 4.0)),
            ])
        });
        same(found.into(), &expected, format!("plot {i}"));
    }
}
