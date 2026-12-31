//! Tests of towns that are faulty, or that the client can't draw.

use serde_json::{Value, json};
use tenure_buildings::catalogue::read;
use tenure_buildings::drawing::Detail;
use tenure_buildings::failure::Failure;
use tenure_buildings::site::Site;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::drawing::draw_town;
use crate::ground::{Channel, GRADE, end_walls, open, open_banks, yielding};
use crate::package::Package;
use crate::town::{Town, Work};
use crate::works::locate_works;
use crate::{MOST_MESHES, MOST_OUTLINE, MOST_RIVERS, faulty};

fn package() -> Value {
    let mesh = |path| {
        json!({
            "path": path, "triangles": 1, "bindings": {}, "colourScale": 1, "attributes": [],
        })
    };
    json!({
        "id": "village",
        "buildings": {},
        "parts": { "arch": {
            "size": [1, 1, 1], "stretch": ["x", "z"], "clearance": [[0, 0, 0], [1, 1, 1]],
            "near": mesh("near.glb"), "middle": mesh("middle.glb"),
        } },
        "materials": { "roof": {}, "wall": {}, "surfaces": { "water": {}, "earth": {} } },
        "fallback": { "roof": "tile", "wall": "stone", "ground": "stone" },
        "limits": { "near": 1, "middle": 1, "materials": 1 },
        "works": { "wall": {
            "draw": { "operation": "repeat", "part": "arch", "spacing": 1, "maximum": 1 },
        } },
        "landmarks": {},
    })
}

fn town(works: Value) -> Value {
    json!({
        "city": "hamlet", "ruleset": "village", "sites": [], "works": works, "reservations": [],
    })
}

/// The corners and the meshes in a town that has some works
fn drawn(works: Value) -> Result<(usize, usize), Failure> {
    let package: Package = read(&package().to_string())?;
    let town: Town = read(&town(works).to_string())?;
    let drawn = draw_town(&package, &town, None)?;
    let corners = drawn.buffers.iter().map(|b| b.position.len()).sum();
    Ok((corners, drawn.placements.len()))
}

fn area(ring: Value, banks: bool) -> Value {
    json!({ "id": "area", "kind": "water", "ring": ring, "height": -1, "banks": banks })
}

fn wall(length: f64) -> Value {
    json!({
        "id": "wall", "kind": "wall", "position": [0, 0, 0], "axis": [1, 0], "length": length,
        "width": 1,
    })
}

/// A ring that crosses itself, so that the pieces of what it cuts overlap
const TWISTED: [[f64; 2]; 4] = [[0.0, 0.0], [40.0, 12.0], [40.0, 0.0], [0.0, 12.0]];

#[test]
fn a_work_with_too_many_meshes_is_refused() {
    assert_eq!(drawn(json!([wall(1000.0)])), Ok((0, 2000)));
    let refused = Err(faulty("Too many meshes"));
    for length in [MOST_MESHES as f64 + 1.0, 1e300] {
        assert_eq!(drawn(json!([wall(length)])), refused, "{length}");
    }
    // Each is within the limit.
    let half = MOST_MESHES as f64 / 2.0 + 1.0;
    let walls = town(json!([wall(half), wall(half)])).to_string();
    let (package, town) = (read(&package().to_string()).unwrap(), read(&walls).unwrap());
    let found = locate_works(&package, &town, Detail::Near);
    assert_eq!(
        found.map(|found| found.placements.len()),
        Err(faulty("Too many meshes"))
    );
}

#[test]
fn a_town_with_too_much_water_is_refused() {
    let refused = Err(faulty("Too many strips of water"));
    let river = |width: f64| area(json!([[0, 0], [9, 0], [9, width], [0, width]]), true);
    assert!(drawn(json!([river(2_000.0)])).is_ok());
    for width in [3.1e6, 1e300] {
        assert_eq!(drawn(json!([river(width)])), refused, "{width}");
    }
    // The second river's strips count again, because its water gives way to the first's.
    assert_eq!(drawn(json!([river(3.0), river(1.6e6)])), refused);
    for north in [3.1e6, 1e300] {
        let pond = area(json!([[0, 0], [9, 0], [0, north]]), false);
        assert_eq!(drawn(json!([pond])), refused, "{north}");
    }
    // One more than the number of a strip this far north is the same number.
    let far = area(
        json!([[0, 3e16], [9, 3e16], [0, 3.000_000_000_000_001e16]]),
        false,
    );
    assert_eq!(drawn(json!([far])), refused);
}

#[test]
fn rivers_that_cut_each_other_into_too_many_pieces_are_refused() {
    let refused = Err(faulty("Too many pieces of a river"));
    let rivers = vec![area(json!(TWISTED), true); 40];
    assert_eq!(drawn(json!(rivers)), refused);
    // The walls at the end of a river start at the corners of the others.
    let ring = [[0.0, 0.0], [40.0, 0.0], [40.0, 12.0], [0.0, 12.0]];
    let channel = Channel {
        ring: &ring,
        level: -2.0,
    };
    let found = end_walls(&channel, &[channel; 40]);
    assert_eq!(
        found.map(|walls| walls.len()),
        Err(faulty("Too many pieces of a river"))
    );
}

#[test]
fn a_channel_that_is_level_with_the_ground_has_no_walls() {
    let walls = |level| end_walls(&Channel { ring: &[], level }, &[]);
    assert_eq!(walls(GRADE), Ok(Vec::new()));
    assert_eq!(walls(GRADE - 1.0), Err(faulty("Empty sequence")));
}

#[test]
fn unsound_rings_are_drawn_or_refused() {
    let rings = [
        json!([]),
        json!([[1, 1]]),
        json!([[1, 1], [1, 1], [1, 1], [1, 1]]),
        json!([[0, 0], [9, 0], [0, 0], [9, 0]]),
        json!([
            [1e308, 1e308],
            [-1e308, 1e308],
            [-1e308, -1e308],
            [1e308, -1e308]
        ]),
        json!(TWISTED),
    ];
    for ring in &rings {
        for other in &rings {
            for banks in [[false, false], [true, true]] {
                let works = json!([area(ring.clone(), banks[0]), area(other.clone(), banks[1])]);
                if let Err(failure) = drawn(works) {
                    assert!(matches!(failure, Failure::Faulty(_)), "{ring} {other}");
                }
            }
        }
    }
}

#[test]
fn what_a_town_leaves_out_is_empty() {
    let least = town(json!([wall(1.0)]));
    let found: Town = read(&least.to_string()).unwrap();
    assert!(found.views.is_empty() && found.terrain.is_empty() && found.parcels.is_empty());
    let Work::Object(object) = &found.works[0] else {
        panic!("expected a work with a position");
    };
    assert_eq!(
        (&object.part, &object.market, object.scale),
        (&None, &None, None)
    );
    let mut misspelt = least.clone();
    misspelt["market"] = json!([]);
    let error = read::<Town>(&misspelt.to_string()).unwrap_err().to_string();
    assert!(error.starts_with("unknown field `market`"), "{error}");
    let both = town(json!([{ "id": "a", "kind": "b", "ring": [], "height": 0, "axis": [1, 0] }]));
    let error = read::<Town>(&both.to_string()).unwrap_err().to_string();
    assert!(error.starts_with("expected a work with a ring"), "{error}");
}

#[test]
fn an_edge_before_the_first_is_refused() {
    let text = json!({
        "id": "a", "kind": "house", "seed": 1, "ring": [], "floor": 0, "height": 3, "wall": "brick",
        "roof": "tile", "shared": [{ "edge": -1, "start": 0, "end": 1 }],
    });
    assert!(read::<Site>(&text.to_string()).is_err());
}

#[test]
fn a_package_that_names_unknown_rows_is_refused() {
    let mut faulty = package();
    faulty["buildings"] = json!({ "house": [{
        "layout": "single", "storeys": [], "roof": { "family": "flat", "surface": "tile" },
        "rows": ["windows"],
    }] });
    let error = read::<Package>(&faulty.to_string())
        .unwrap_err()
        .to_string();
    assert!(
        error.starts_with("Unknown row lists: \"windows\""),
        "{error}"
    );
}

#[test]
fn a_town_with_too_many_rivers_is_refused() {
    // They are counted before any is drawn.
    let rivers = |count| drawn(json!(vec![area(json!([]), true); count]));
    assert_eq!(rivers(MOST_RIVERS), Err(faulty("Missing river corners")));
    assert_eq!(rivers(MOST_RIVERS + 1), Err(faulty("Too many rivers")));
}

#[test]
fn an_outline_with_too_many_corners_is_refused() {
    // The teeth of a comb, which isn't convex
    let comb = |corners: usize| -> Vec<_> {
        let teeth = (0..corners - 2).map(|i| [i as f64, 1.0 + (i % 2) as f64]);
        [[corners as f64, 0.0], [0.0, 0.0]]
            .into_iter()
            .chain(teeth.rev())
            .collect()
    };
    let refused = Err(faulty("Too many corners in an outline"));
    for (kind, banks) in [("water", false), ("water", true), ("earth", false)] {
        let work = |corners| {
            let mut work = area(json!(comb(corners)), banks);
            work["kind"] = kind.into();
            drawn(json!([work]))
        };
        assert!(work(MOST_OUTLINE).is_ok(), "{kind} {banks}");
        assert_eq!(work(MOST_OUTLINE + 1), refused, "{kind} {banks}");
    }
    // Convex paving isn't cut into triangles.
    let bow: Vec<_> = (0..2 * MOST_OUTLINE)
        .map(|i| [i as f64, (i * i) as f64])
        .collect();
    let mut paving = area(json!(bow), false);
    paving["kind"] = "earth".into();
    assert_eq!(drawn(json!([paving])), Ok((2 * MOST_OUTLINE, 0)));
}

#[test]
fn pieces_of_water_are_counted_as_they_are_cut() {
    // A strip too thin to be cut stays whole beyond each edge of a flat ring. So these two rings
    // would cut it into 810,000 pieces before the count of the second.
    let flat = [[0.0, 0.0], [2.0, 0.0], [1.0, 0.0]].repeat(300);
    let thin = [[0.0, 0.0], [2.0, 0.0], [2.0, 9e-10], [0.0, 9e-10]];
    let channel = |ring| Channel { ring, level: -2.0 };
    let channels = [channel(&flat), channel(&flat), channel(&thin)];
    let sheets = yielding(&channels, 2).unwrap();
    let pieces = open([thin.to_vec()], &sheets[0]).unwrap();
    assert_eq!(pieces.len(), 900);
    let mut taken = 0;
    let refused = open(pieces.into_iter().inspect(|_| taken += 1), &sheets[1]);
    assert_eq!(refused, Err(faulty("Too many pieces of a river")));
    assert_eq!(taken, 12);
    let rivers = [
        area(json!(flat), true),
        area(json!(flat), true),
        area(json!(thin), true),
    ];
    assert!(drawn(json!(rivers)).is_err());
}

#[test]
fn walls_that_a_river_misses_are_counted() {
    let ring = [[0.0, 0.0], [40.0, 0.0], [40.0, 16.0], [0.0, 16.0]];
    let across = |south, north| [[-6.0, south], [6.0, south], [6.0, north], [-6.0, north]];
    let (first, second) = (across(4.0, 8.0), across(10.0, 12.0));
    let channel = |ring| Channel { ring, level: -2.0 };
    let river = channel(&ring);
    // Each copy cuts again what the last one cut. The last river cuts only the start of the wall,
    // into fewer pieces than the limit, and misses the pieces after it.
    let mut others = vec![channel(&first); 6];
    others.extend([channel(&second); 7]);
    assert!(end_walls(&river, &others).is_ok());
    others.push(channel(&first));
    let refused = faulty("Too many pieces of a river");
    assert_eq!(end_walls(&river, &others).unwrap_err(), refused);
}

#[test]
fn a_river_is_checked_before_those_that_cut_it() {
    let line = |corners| area(json!(vec![[0.0, 0.0]; corners]), true);
    let rivers = json!([line(3), line(MOST_OUTLINE + 1)]);
    assert_eq!(drawn(rivers), Err(faulty("Missing river corners")));
}

#[test]
fn an_unknown_river_is_refused() {
    let unknown = faulty("Unknown river");
    assert_eq!(open_banks(&[], 0).unwrap_err(), unknown);
    assert_eq!(yielding(&[], 0).unwrap_err(), unknown);
}

#[test]
fn a_factor_past_the_greatest_is_refused() {
    let with = |factor: f64| {
        let mut town = town(json!([]));
        town["finishes"] = json!({ "limed": factor });
        read::<Town>(&town.to_string())
    };
    assert!(with(1000.0).is_ok() && with(1001.0).is_err());
}
