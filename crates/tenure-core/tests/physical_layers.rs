//! A small city directory with every physical layer, in `fixtures/city`, including generated
//! features in city blocks' files and in a layer's generated file. It loads into the place and
//! saves back to the same bytes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tenure_core::document::{DocumentWriter, ParsedDocument};
use tenure_core::geom::{Point, Rect};
use tenure_core::layers::fortifications::FortificationShape;
use tenure_core::layers::position::Side;
use tenure_core::layers::{PHYSICAL_LAYERS, PhysicalLayers};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/city")
}

/// Every layer file of the city directory at `root`, by path relative to it.
fn layer_files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    for dir in ["authored", "generated", "generated/blocks"] {
        for entry in std::fs::read_dir(root.join(dir)).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            if name.ends_with(".jsonl") {
                files.insert(
                    format!("{dir}/{name}"),
                    std::fs::read(entry.path()).unwrap(),
                );
            }
        }
    }
    files
}

fn load() -> PhysicalLayers {
    let mut document = ParsedDocument::read_dir(&root(), &PHYSICAL_LAYERS).unwrap();
    PhysicalLayers::load(&mut document).unwrap()
}

#[test]
fn the_city_loads_and_saves_back_to_the_same_bytes() {
    let layers = load();
    let mut writer = DocumentWriter::new();
    layers.save(&mut writer).unwrap();
    let saved = writer.finish().unwrap();
    let files = layer_files(&root());
    assert_eq!(
        saved.keys().collect::<Vec<_>>(),
        files.keys().collect::<Vec<_>>()
    );
    for (file, bytes) in &files {
        assert_eq!(
            String::from_utf8_lossy(&saved[file]),
            String::from_utf8_lossy(bytes),
            "{file}"
        );
    }
}

#[test]
fn references_within_and_between_layers_resolve() {
    let layers = load();

    let streets = &layers.streets;
    let node = streets.nodes.handle("high-street-n").unwrap();
    let (_, (_, gate)) = streets.nodes.get(node).unwrap();
    let gate = gate.unwrap();
    assert_eq!(
        layers.fortifications.id(gate).unwrap().as_str(),
        "north-gate"
    );
    let (_, gate) = layers.fortifications.get(gate).unwrap();
    let FortificationShape::On(on) = gate.shape else {
        panic!("the gate is not placed on the wall");
    };
    assert_eq!(
        layers.fortifications.id(on.along).unwrap().as_str(),
        "town-wall"
    );
    assert_eq!((on.side, on.offset), (Side::Centre, 1000));

    let leat = layers.water.handle("mill-leat").unwrap();
    let (_, leat) = layers.water.get(leat).unwrap();
    assert_eq!(layers.water.id(leat.fed_by[0]).unwrap().as_str(), "river");

    let cadastre = &layers.cadastre;
    let shed = layers.structures.handle("market-1-g2-2").unwrap();
    let (frame, shed) = layers.structures.get(shed).unwrap();
    assert_eq!(frame.status.as_str(), "generated");
    assert_eq!(
        cadastre.parcels.id(shed.parcel).unwrap().as_str(),
        "guildhall"
    );
    let (_, guildhall) = cadastre.parcels.get(shed.parcel).unwrap();
    assert_eq!(
        cadastre
            .city_blocks
            .id(guildhall.city_block)
            .unwrap()
            .as_str(),
        "market-1"
    );
    assert_eq!(
        streets
            .segments
            .id(guildhall.frontage[0].along)
            .unwrap()
            .as_str(),
        "high-street-1"
    );

    let house = layers.structures.handle("west-1-g1-1").unwrap();
    let (_, house) = layers.structures.get(house).unwrap();
    let entrance = house.entrances[0];
    assert_eq!(
        streets.segments.id(entrance.along).unwrap().as_str(),
        "back-lane"
    );
    let (_, lane) = streets.segments.get(entrance.along).unwrap();
    assert_eq!(streets.nodes.id(lane.to).unwrap().as_str(), "market-cross");
}

#[test]
fn the_city_terrain_bakes() {
    let layers = load();
    let plane = Rect::new(Point::new(0, 0), Point::new(2000, 2000));
    let grid = layers.terrain.bake(plane).unwrap();
    let (column, row) = grid.cell_at(Point::new(1400, 1400)).unwrap();
    assert_eq!(grid.height(column, row), Some(1250));
}
