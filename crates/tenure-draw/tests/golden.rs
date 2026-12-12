//! The review sheet and the map of the fixture city in `tenure-core/tests/fixtures/city`,
//! compared byte for byte with the SVG files in `fixtures`.
//!
//! Run with `TENURE_UPDATE_FIXTURES=1` to rewrite the files from the current drawings.

use std::path::PathBuf;

use tenure_core::document::ParsedDocument;
use tenure_core::layers::{PHYSICAL_LAYERS, PhysicalLayers};
use tenure_draw::{Scale, Sheet, map, review_sheet};

fn layers() -> PhysicalLayers {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tenure-core/tests/fixtures/city");
    let mut document = ParsedDocument::read_dir(&root, &PHYSICAL_LAYERS).unwrap();
    PhysicalLayers::load(&mut document).unwrap()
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
fn the_map_has_no_labels() {
    let sheet = map::draw(&layers(), Scale::DEFAULT).unwrap();
    assert!(!sheet.svg.contains("guildhall"));
}
