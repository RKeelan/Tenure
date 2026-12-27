use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::document::ParsedDocument;
use crate::height_grid::HeightGrid;
use crate::layers::PHYSICAL_LAYERS;

fn at(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

fn of_rect(west: i32, south: i32, east: i32, north: i32) -> Rect {
    Rect::new(at(west, south), at(east, north))
}

/// A city of the given lines, each in the file of its layer.
fn city(lines: &[(&str, &str)]) -> PhysicalLayers {
    let mut files = BTreeMap::<String, Vec<u8>>::new();
    for (layer, line) in lines {
        let file = files.entry(format!("authored/{layer}.jsonl")).or_default();
        file.extend(line.as_bytes());
        file.push(b'\n');
    }
    let mut document = ParsedDocument::from_files(files, &PHYSICAL_LAYERS).unwrap();
    PhysicalLayers::load(&mut document).unwrap()
}

/// Two nodes, a city block and a parcel, whose bounds are a square of 40 m.
const SMALL: [(&str, &str); 4] = [
    (
        "street-nodes",
        r#"{"id":"a","status":"canon","at":[40,40]}"#,
    ),
    (
        "street-nodes",
        r#"{"id":"b","status":"canon","at":[400,400]}"#,
    ),
    (
        "city-blocks",
        r#"{"id":"block","status":"canon","ring":[[0,0],[80,0],[80,80]]}"#,
    ),
    (
        "parcels",
        r#"{"id":"plot","status":"canon","city_block":"block","ring":[[0,0],[80,0],[80,80]]}"#,
    ),
];

#[test]
fn the_bounds_go_round_every_point_of_the_physical_features() {
    assert_eq!(
        Plane::of(&city(&SMALL)).unwrap().bounds(),
        of_rect(0, 0, 400, 400)
    );
    // Each reaches to 1,000 dm east, and nowhere else beyond the others.
    let features = [
        (
            "districts",
            r#"{"id":"x","status":"canon","ring":[[0,0],[1000,0],[80,80]]}"#,
        ),
        (
            "terraces",
            r#"{"id":"x","status":"canon","height":0,"ring":[[0,0],[1000,0],[80,80]]}"#,
        ),
        (
            "spot-heights",
            r#"{"id":"x","status":"canon","height":0,"at":[1000,0]}"#,
        ),
        (
            "breaklines",
            r#"{"id":"x","status":"canon","vertices":[[0,0,0],[1000,0,0]]}"#,
        ),
        (
            "water",
            r#"{"id":"x","status":"canon","kind":"well","at":[1000,0]}"#,
        ),
        (
            "fortifications",
            r#"{"id":"x","status":"canon","kind":"wall","line":[[0,0],[1000,0]],"width":50}"#,
        ),
        (
            "street-nodes",
            r#"{"id":"x","status":"canon","at":[1000,0]}"#,
        ),
        (
            "street-segments",
            r#"{"id":"x","status":"canon","from":"a","to":"b","kind":"road","width":50,"via":[[1000,0]]}"#,
        ),
        (
            "city-blocks",
            r#"{"id":"x","status":"canon","ring":[[0,0],[1000,0],[80,80]]}"#,
        ),
        (
            "parcels",
            r#"{"id":"x","status":"canon","city_block":"block","ring":[[0,0],[1000,0],[80,80]]}"#,
        ),
        (
            "parcels",
            r#"{"id":"x","status":"canon","city_block":"block","ring":[[0,0],[80,0],[80,80]],"points":[{"kind":"cesspit","at":[1000,0]}]}"#,
        ),
        (
            "structures",
            r#"{"id":"x","status":"canon","parcel":"plot","kind":"shed","height":20,"footprint":[[0,0],[1000,0],[80,80]]}"#,
        ),
    ];
    let layers: BTreeSet<&str> = features.iter().map(|(layer, _)| *layer).collect();
    assert_eq!(layers.len(), PHYSICAL_LAYERS.len());
    for feature in features {
        let mut lines = SMALL.to_vec();
        lines.push(feature);
        let plane = Plane::of(&city(&lines)).unwrap();
        assert_eq!(plane.bounds(), of_rect(0, 0, 1000, 400), "{}", feature.0);
    }
}

#[test]
fn a_city_without_features_has_a_plane_around_the_origin() {
    let plane = Plane::of(&city(&[])).unwrap();
    assert_eq!(plane.bounds(), of_rect(0, 0, 0, 0));
    assert_eq!(plane.extent(), of_rect(-10_000, -10_000, 10_000, 10_000));
}

#[test]
fn the_bounds_are_rounded_outwards_and_the_plane_is_1_km_beyond_them() {
    let plane = Plane::around(of_rect(-41, 40, 39, 121)).unwrap();
    assert_eq!(plane.bounds(), of_rect(-80, 40, 40, 160));
    assert_eq!(plane.extent(), of_rect(-10_080, -9960, 10_040, 10_160));
    // Rounding again changes nothing.
    assert_eq!(Plane::around(plane.bounds()), Ok(plane));
}

#[test]
fn the_margin_is_cut_where_a_grid_would_be_too_large() {
    let most = MAX_CELLS_PER_SIDE as i32;
    // The cells across the bounds, and those of the margin on each side.
    for (cells, margin) in [
        (most - 2 * MARGIN, MARGIN),
        (most - 2 * MARGIN + 1, MARGIN - 1),
        (most - 1, 0),
        (most, 0),
    ] {
        let plane = Plane::around(of_rect(0, 0, CELL_SIZE * cells, 40)).unwrap();
        let extent = plane.extent();
        assert_eq!(extent.min().x, -CELL_SIZE * margin, "{cells} cells");
        assert_eq!(extent.max().x, CELL_SIZE * (cells + margin));
        assert_eq!(extent.min().y, -CELL_SIZE * MARGIN);
        assert!(HeightGrid::flat(extent, 0).is_ok());
    }
    let too_large = Plane::around(of_rect(0, 0, CELL_SIZE * most + 1, 40));
    let (columns, rows) = (u64::from(MAX_CELLS_PER_SIDE) + 1, 1);
    assert_eq!(too_large, Err(PlaneError::TooLarge { columns, rows }));
}

#[test]
fn the_margin_is_cut_at_the_coordinate_limit() {
    // The last whole cell ends at this coordinate.
    let last = COORD_LIMIT / CELL_SIZE * CELL_SIZE;
    let plane = Plane::around(of_rect(last - 400, -last, last, 80 - last)).unwrap();
    assert_eq!(
        plane.extent(),
        of_rect(last - 10_400, -last, last, 10_080 - last)
    );
    assert!(HeightGrid::flat(plane.extent(), 0).is_ok());
    // A point in the part of a cell that is left has no plane.
    let beyond = Plane::around(Rect::of_point(at(COORD_LIMIT, 0)));
    assert_eq!(beyond, Err(PlaneError::OutOfRange));
}

#[test]
fn ground_without_terrain_is_level() {
    let plane = Plane::of(&city(&SMALL)).unwrap();
    let level = city(&SMALL).terrain.ground(plane.extent()).unwrap();
    assert!(level.heights().iter().all(|&height| height == 0));
    let mut lines = SMALL.to_vec();
    lines.push((
        "spot-heights",
        r#"{"id":"x","status":"canon","height":7,"at":[90,90]}"#,
    ));
    let raised = city(&lines).terrain.ground(plane.extent()).unwrap();
    assert!(raised.heights().iter().all(|&height| height == 7));
}
