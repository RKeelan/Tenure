//! The review sheet and the map of the fixture city in `tenure-core/tests/fixtures/city`,
//! compared byte for byte with the SVG files in `fixtures`, and drawings of single cases.
//!
//! Run with `TENURE_UPDATE_FIXTURES=1` to rewrite the files from the current drawings.

use std::collections::BTreeMap;
use std::path::PathBuf;

use tenure_core::document::ParsedDocument;
use tenure_core::layers::{LAYERS, Layers, PhysicalLayers};
use tenure_draw::{Scale, Sheet, map, review_sheet};

fn layers() -> PhysicalLayers {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tenure-core/tests/fixtures/city");
    let mut document = ParsedDocument::read_dir(&root, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap().physical
}

/// The contents of a layer file with these lines.
fn lines(features: &[String]) -> Vec<u8> {
    let lines: String = features.iter().map(|line| format!("{line}\n")).collect();
    lines.into_bytes()
}

fn check(sheet: &Sheet, name: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/{name}"));
    if std::env::var_os("TENURE_UPDATE_FIXTURES").is_some_and(|v| v == "1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &sheet.svg).unwrap();
    }
    let expected = std::fs::read(&path).unwrap();
    assert!(
        expected == sheet.svg.as_bytes(),
        "the drawing differs from {}; run with TENURE_UPDATE_FIXTURES=1 to rewrite it",
        path.display()
    );
}

#[test]
fn the_review_sheet_matches_the_checked_in_drawing() {
    let sheet = review_sheet::draw(&layers(), Scale::DEFAULT).unwrap();
    // The districts cover 200 m by 200 m, and every other feature lies within them, so at 1:1000
    // the map is 200 mm square, with 10 mm margins and a 25 mm footer.
    assert_eq!((sheet.page.width_mm, sheet.page.height_mm), (220, 245));
    check(&sheet, "review-sheet.svg");
}

#[test]
fn the_map_matches_the_checked_in_drawing() {
    let sheet = map::draw(&layers(), Scale::new(2500).unwrap()).unwrap();
    check(&sheet, "map.svg");
}

#[test]
fn drawing_twice_gives_the_same_bytes() {
    let layers = layers();
    let scale = Scale::new(1250).unwrap();
    assert_eq!(
        review_sheet::draw(&layers, scale).unwrap(),
        review_sheet::draw(&layers.clone(), scale).unwrap()
    );
    assert_eq!(
        map::draw(&layers, scale).unwrap(),
        map::draw(&layers, scale).unwrap()
    );
}

#[test]
fn every_feature_is_labelled_on_the_review_sheet() {
    let sheet = review_sheet::draw(&layers(), Scale::DEFAULT).unwrap();
    let labels = &sheet.svg[sheet.svg.find("<g id=\"labels\"").unwrap()..];
    for id in [
        "east-ward",
        "town",
        "church-platform 12.5 m",
        "hill-top 15 m",
        "riverbank",
        "fish-pond",
        "town-well",
        "west-1-g1-2",
        "north-gate",
        "town-wall",
        "back-lane-w",
        "high-street-1",
        "market-1",
        "guildhall",
        "market-1-g2-0",
        "guildhall-hall",
        "west-1-g1-1",
    ] {
        assert!(
            labels.contains(&format!(">{id}</text>")),
            "{id} is not labelled"
        );
    }
}

#[test]
fn streets_are_drawn_over_waterways_and_from_the_narrowest_to_the_widest() {
    let nodes = [
        ("east", 900, 100),
        ("lock", 700, 0),
        ("middle", 500, 100),
        ("north", 500, 900),
        ("quay", 700, 300),
        ("west", 100, 100),
    ]
    .map(|(id, x, y)| format!(r#"{{"id":"{id}","status":"canon","at":[{x},{y}]}}"#));
    // The narrow lanes end on the wide street, whose identifier comes before theirs, and one of
    // them crosses a canal wider than any street.
    let segments = [
        ("a-street", "west", "middle", "road", 80),
        ("b-lane", "north", "middle", "road", 30),
        ("c-lane", "east", "middle", "road", 30),
        ("d-street", "west", "north", "road", 60),
        ("e-canal", "lock", "quay", "canal", 120),
    ]
    .map(|(id, from, to, kind, width)| {
        format!(
            r#"{{"id":"{id}","status":"canon","from":"{from}","to":"{to}","kind":"{kind}","width":{width}}}"#
        )
    });
    let files = BTreeMap::from([
        ("authored/street-nodes.jsonl".to_owned(), lines(&nodes)),
        (
            "authored/street-segments.jsonl".to_owned(),
            lines(&segments),
        ),
    ]);
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    let layers = Layers::load(&mut document).unwrap().physical;
    let drawn = [
        "700,0 700,-300",
        "500,-900 500,-100",
        "900,-100 500,-100",
        "100,-100 500,-900",
        "100,-100 500,-100",
    ];
    for sheet in [
        map::draw(&layers, Scale::DEFAULT).unwrap(),
        review_sheet::draw(&layers, Scale::DEFAULT).unwrap(),
    ] {
        for group in ["street-casings", "street-segments"] {
            let start = sheet.svg.find(&format!("<g id=\"{group}\"")).unwrap();
            let group = sheet.svg[start..].split("</g>").next().unwrap();
            let points = group.split("points=\"").skip(1);
            let points: Vec<&str> = points.map(|rest| rest.split('"').next().unwrap()).collect();
            assert_eq!(points, drawn);
        }
    }
}

#[test]
fn open_ground_is_drawn_in_its_own_colour_beneath_the_buildings_on_it() {
    let structure = |id: &str, kind: &str, height: u32, left: i32, right: i32| {
        format!(
            r#"{{"id":"{id}","status":"canon","parcel":"lot","kind":"{kind}","height":{height},"footprint":[[{left},0],[{right},0],[{right},400],[{left},400]]}}"#
        )
    };
    let ring = "[[0,0],[1000,0],[1000,400],[0,400]]";
    let files = BTreeMap::from([
        (
            "authored/city-blocks.jsonl".to_owned(),
            lines(&[format!(
                r#"{{"id":"block","status":"canon","ring":{ring}}}"#
            )]),
        ),
        (
            "authored/parcels.jsonl".to_owned(),
            lines(&[format!(
                r#"{{"id":"lot","status":"canon","city_block":"block","ring":{ring}}}"#
            )]),
        ),
        (
            "authored/structures.jsonl".to_owned(),
            lines(&[
                structure("a-hall", "market-hall", 500, 100, 200),
                structure("b-stall", "stall", 300, 300, 350),
                structure("c-graves", "cemetery", 0, 700, 1000),
                structure("d-green", "green", 0, 600, 700),
                structure("e-market", "market-place", 0, 0, 600),
                structure("f-stall", "stall", 300, 400, 450),
            ]),
        ),
    ]);
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    let layers = Layers::load(&mut document).unwrap().physical;
    // From the largest to the smallest: the market place, the graves, the hall, the green, which is
    // as large as the hall, and the two stalls.
    let drawn = [
        ("0,0", "#d8c4a4"),
        ("700,0", "#c9d6ab"),
        ("100,0", "#a0603c"),
        ("600,0", "#ded8b8"),
        ("300,0", "#bfa58a"),
        ("400,0", "#bfa58a"),
    ];
    for sheet in [
        map::draw(&layers, Scale::DEFAULT).unwrap(),
        review_sheet::draw(&layers, Scale::DEFAULT).unwrap(),
    ] {
        let start = sheet.svg.find("<g id=\"structures\"").unwrap();
        let group = sheet.svg[start..].split("</g>").next().unwrap();
        let polygons: Vec<(&str, &str)> = group
            .split("points=\"")
            .skip(1)
            .map(|rest| {
                let fill = rest.split("fill=\"").nth(1).unwrap();
                (
                    rest.split(' ').next().unwrap(),
                    fill.split('"').next().unwrap(),
                )
            })
            .collect();
        assert_eq!(polygons, drawn);
    }
}

#[test]
fn the_map_has_no_labels() {
    let sheet = map::draw(&layers(), Scale::DEFAULT).unwrap();
    assert!(!sheet.svg.contains("guildhall"));
}
