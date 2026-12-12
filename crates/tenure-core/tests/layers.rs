//! A small city directory with every layer, in `fixtures/city`, including generated features in
//! city blocks' files and in layers' generated files. It loads into the place and saves back to
//! the same bytes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tenure_core::document::{DocumentWriter, ParsedDocument};
use tenure_core::geom::{Point, Rect};
use tenure_core::layers::actors::{Place, Sex};
use tenure_core::layers::fortifications::FortificationShape;
use tenure_core::layers::gazetteer::Named;
use tenure_core::layers::position::Side;
use tenure_core::layers::region::Flow;
use tenure_core::layers::{LAYERS, Layers};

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

fn load() -> Layers {
    let mut document = ParsedDocument::read_dir(&root(), &LAYERS).unwrap();
    Layers::load(&mut document).unwrap()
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
    let layers = load().physical;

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
    let layers = load().physical;
    let plane = Rect::new(Point::new(0, 0), Point::new(2000, 2000));
    let grid = layers.terrain.bake(plane).unwrap();
    let (column, row) = grid.cell_at(Point::new(1400, 1400)).unwrap();
    assert_eq!(grid.height(column, row), Some(1250));
}

#[test]
fn references_of_the_region_resolve() {
    let layers = load();
    let region = &layers.region;
    let route = region.routes.handle("northby-by-river").unwrap();
    let (_, route) = region.routes.get(route).unwrap();
    assert_eq!(
        region.rural_units.id(route.rural_unit).unwrap().as_str(),
        "northby"
    );
    let legs: Vec<&str> = route
        .legs
        .iter()
        .map(|&leg| region.route_legs.id(leg).unwrap().as_str())
        .collect();
    assert_eq!(legs, ["northby-track", "lower-river"]);
    let (_, river) = region.route_legs.get(route.legs[1]).unwrap();
    assert_eq!((river.length, river.flow), (14000, Some(Flow::Inward)));
    let (_, node) = region.gateways.get(route.gateway).unwrap();
    assert_eq!(
        layers.physical.streets.nodes.id(node).unwrap().as_str(),
        "high-street-s"
    );

    let unit = region.rural_units.handle("eastfield").unwrap();
    let (_, unit) = region.rural_units.get(unit).unwrap();
    assert_eq!(unit.households, 40);
    assert_eq!(unit.land[0].kind.as_str(), "arable");

    let leat = region.channels.handle("eastfield-leat").unwrap();
    let (_, leat) = region.channels.get(leat).unwrap();
    assert_eq!(
        layers
            .physical
            .water
            .id(leat.fed_by_water[0])
            .unwrap()
            .as_str(),
        "river"
    );
    assert_eq!(
        region.rural_units.id(leat.waters[1]).unwrap().as_str(),
        "northby"
    );
    let conduit = region.channels.handle("hill-conduit").unwrap();
    let (_, conduit) = region.channels.get(conduit).unwrap();
    assert_eq!(
        region.channels.id(conduit.fed_by[0]).unwrap().as_str(),
        "hill-springs"
    );
}

#[test]
fn the_gazetteer_names_features_of_every_layer_beneath_it() {
    let layers = load();
    let names = layers.names();
    assert_eq!(names.get("high-street-1"), Some("High Street"));
    assert_eq!(names.get("high-street-2"), Some("High Street"));
    assert_eq!(names.get("guildhall-hall"), Some("Guildhall"));
    assert_eq!(names.get("eastfield"), Some("Eastfield"));
    assert_eq!(names.get("market-1-g2-1"), Some("Cross Row"));
    assert_eq!(names.get("alice-mercer"), Some("Alice Mercer"));
    assert_eq!(names.get("town-commune"), Some("The Commune"));
    assert_eq!(names.get("back-lane"), None);
    assert_eq!(names.iter().count(), 9);

    let entry = layers.gazetteer.handle("guildhall-name").unwrap();
    let (_, entry) = layers.gazetteer.get(entry).unwrap();
    let layers_named: Vec<&str> = entry.of.iter().map(|named| named.layer()).collect();
    assert_eq!(layers_named, ["parcels", "structures"]);
    assert!(matches!(entry.of[1], Named::Structure(_)));
}

#[test]
fn references_of_dwellings_resolve() {
    let layers = load();
    let structures = &layers.physical.structures;
    let room = layers.dwellings.handle("guildhall-keeper-room").unwrap();
    let (_, room) = layers.dwellings.get(room).unwrap();
    assert_eq!(
        structures.id(room.structure).unwrap().as_str(),
        "guildhall-hall"
    );
    assert_eq!((room.share.as_str(), room.floor_area), ("room", 18));

    // A generated dwelling is stored in its city block's file.
    let floor = layers.dwellings.handle("market-1-g2-5").unwrap();
    let (frame, floor) = layers.dwellings.get(floor).unwrap();
    assert_eq!(frame.status.as_str(), "generated");
    assert_eq!(
        structures.id(floor.structure).unwrap().as_str(),
        "market-1-g2-1"
    );
}

#[test]
fn references_of_actors_households_and_persons_resolve() {
    let layers = load();
    let actors = &layers.actors;
    let weavers = actors.actors.handle("weavers").unwrap();
    let (_, weavers) = actors.actors.get(weavers).unwrap();
    assert_eq!(weavers.kind.as_str(), "guild");
    let overlord = weavers.overlord.unwrap();
    assert_eq!(actors.actors.id(overlord).unwrap().as_str(), "town-commune");
    let Place::CityBlock(block) = weavers.jurisdiction[1] else {
        panic!("the guild's jurisdiction does not hold a city block");
    };
    assert_eq!(
        layers
            .physical
            .cadastre
            .city_blocks
            .id(block)
            .unwrap()
            .as_str(),
        "market-1"
    );
    let commune = actors.actors.get(overlord).unwrap().1;
    assert!(matches!(commune.jurisdiction[0], Place::District(_)));
    assert!(matches!(commune.jurisdiction[1], Place::Gateway(_)));
    let crown = actors.actors.handle("crown").unwrap();
    let (_, crown) = actors.actors.get(crown).unwrap();
    assert!(crown.outside);
    assert!(matches!(crown.jurisdiction[0], Place::RouteLeg(_)));
    let ward = actors.actors.handle("west-1-g1-3").unwrap();
    let (_, ward) = actors.actors.get(ward).unwrap();
    assert!(matches!(ward.jurisdiction[0], Place::CityBlock(_)));

    let garrison = actors.households.handle("castle-garrison").unwrap();
    let (_, garrison) = actors.households.get(garrison).unwrap();
    assert_eq!(garrison.kind.as_ref().unwrap().as_str(), "garrison");
    assert_eq!(garrison.size, Some(400));
    assert_eq!(
        actors.actors.id(garrison.keeper.unwrap()).unwrap().as_str(),
        "crown"
    );
    let hall = actors.households.handle("northby-hall").unwrap();
    let (_, hall) = actors.households.get(hall).unwrap();
    assert_eq!(
        actors.actors.id(hall.family_of.unwrap()).unwrap().as_str(),
        "lord-of-northby"
    );
    let widow = actors.households.handle("widow-household").unwrap();
    let (_, widow) = actors.households.get(widow).unwrap();
    assert_eq!(widow.class.as_ref().unwrap().as_str(), "destitute");

    let alice = actors.persons.handle("alice-mercer").unwrap();
    let (_, alice) = actors.persons.get(alice).unwrap();
    assert_eq!(
        actors.households.id(alice.household).unwrap().as_str(),
        "mercer-household"
    );
    assert!(alice.head);
    assert_eq!((alice.sex, alice.born), (Sex::Female, Some(1310)));
    assert_eq!(alice.statuses[1].dimension.as_str(), "citizenship");
    assert_eq!(alice.statuses[1].status.as_str(), "burgess");
    assert_eq!(alice.occupation.as_ref().unwrap().as_str(), "mercer");
}
