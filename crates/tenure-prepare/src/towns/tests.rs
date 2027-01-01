//! The examples and the reading of a city.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use super::*;
use crate::city::{Water, fortification_blocks, visual_seeds, water_blocks};
use crate::layers::{Fortification, Layers, Structure};
use crate::project::project;

#[derive(Deserialize)]
struct Examples {
    source: Fixture,
    french: Fixture,
    #[cfg(not(target_arch = "wasm32"))]
    rome: Fixture,
    weavers: Fixture,
}

/// Ordinary equality does not distinguish the two signs of zero.
fn compare(a: &Fixture, b: &Fixture) {
    assert_eq!(format!("{a:?}"), format!("{b:?}"), "{}", a.city);
}

#[test]
fn examples_match_the_client() {
    let cases: Examples = read(include_str!("../../tests/recordings/cities.json")).unwrap();
    let french = french::market_town(cases.source, false).unwrap();
    compare(&french, &cases.french);
    let cottages = weavers().unwrap();
    compare(&cottages, &cases.weavers);
    assert_eq!(project(cottages, None).unwrap().0.sites.len(), 2);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cities");
        let mut rome = imperial_rome(&root.join("imperial-rome")).unwrap();
        assert_eq!(project(rome.clone(), None).unwrap().0.sites.len(), 133);
        assert_eq!(rome.ruleset.take().unwrap().id, "imperial-rome");
        compare(&rome, &cases.rome);
        assert!(crate::city::read_city(&root.join("atlantis")).is_err());
    }
}

#[test]
fn repeated_ids_have_one_visual_seed() {
    let house = Structure {
        id: "house-17".into(),
        ..Structure::default()
    };
    let seeds = visual_seeds("town", &[house.clone(), house]).unwrap();
    assert_eq!(seeds.len(), 1);
    assert_eq!(seeds.get("house-17"), Some(&517742415));
}

#[test]
fn waterworks_move_towards_the_first_of_two_equally_close_streets() {
    let layers:Layers=read(r#"{
        "structures":[{"id":"house","parcel":"lot","height":500,"footprint":[[0,0],[120,0],[120,60],[0,60]]}],
        "parcels":[],
        "street-nodes":[{"id":"a","at":[-30,-30]},{"id":"b","at":[200,-30]},{"id":"c","at":[-30,80]}],
        "street-segments":[{"id":"unused","from":"e","to":"a","width":30},{"id":"one","from":"a","to":"b","width":30},{"id":"two","from":"a","to":"c","width":30}]
    }"#).unwrap();
    let items: Vec<Water> = read(
        r#"[
        {"id":"pipe","kind":"private-pipe","at":[7,2]},
        {"id":"spout","kind":"fountain","works":["fountain"],"at":[0,0]},
        {"id":"canal","kind":"aqueduct","works":["channel"],"line":[[0,0],[0,100]],"width":6}
    ]"#,
    )
    .unwrap();
    let blocks = water_blocks(&items, &layers).unwrap();
    assert_eq!(blocks.len(), 2);
    assert_eq!(
        blocks[0].ring,
        [[-1.5, -1.9], [1.5, -1.9], [1.5, -0.1], [-1.5, -0.1]]
    );
    assert_eq!(blocks[1].height, 5.0);
}

#[test]
fn faulty_works_are_refused() {
    let gate: Fortification =
        read(r#"{"id":"g","kind":"gate","on":{"along":"wall","offset":100,"side":"centre"}}"#)
            .unwrap();
    assert_eq!(
        fortification_blocks(&[gate]).unwrap_err().to_string(),
        "Gate g has no wall"
    );
    for (item, reason) in [
        (
            r#"{"kind":"mill","id":"m","works":["mill"],"at":[0,0]}"#,
            "Missing size of mill m",
        ),
        (
            r#"{"kind":"aqueduct","id":"a","works":["a"],"line":[[0,0],[20,0]]}"#,
            "Missing width of a",
        ),
    ] {
        let w = read(item).unwrap();
        assert_eq!(
            water_blocks(&[w], &Layers::default())
                .unwrap_err()
                .to_string(),
            reason
        );
    }
}

#[test]
fn the_ruleset_names_the_bands() {
    assert!(
        wealth_bands("high-medieval-france")
            .unwrap()
            .iter()
            .any(|name| name == "poor")
    );
    assert!(!wealth_bands("imperial-rome").unwrap().is_empty());
    assert!(wealth_bands("missing").is_err());
}
