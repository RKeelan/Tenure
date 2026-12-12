//! Tests of loading and saving the physical layers.

use std::collections::BTreeMap;

use super::*;
use crate::geom::{Point, Rect};

/// A small city in the canonical form, using every optional field of every layer and every form
/// of shape.
const CANONICAL: [(&str, &str); 12] = [
    (
        "authored/districts.jsonl",
        concat!(
            "{\"id\":\"town\",\"status\":\"canon\",\"ring\":[[0,0],[100,0],[100,100]]}\n",
            "{\"id\":\"ward\",\"status\":\"canon\",\"within\":\"town\",\"ring\":[[0,0],[50,0],[50,50]]}\n",
        ),
    ),
    (
        "authored/terraces.jsonl",
        "{\"id\":\"platform\",\"status\":\"canon\",\"height\":-20,\"ring\":[[10,10],[20,10],[20,20]]}\n",
    ),
    (
        "authored/spot-heights.jsonl",
        "{\"id\":\"spot\",\"status\":\"placeholder\",\"external\":\"survey 4\",\"height\":5,\"at\":[90,90]}\n",
    ),
    (
        "authored/breaklines.jsonl",
        "{\"id\":\"bank\",\"status\":\"canon\",\"vertices\":[[30,0,1],[30,9,2]]}\n",
    ),
    (
        "authored/water.jsonl",
        concat!(
            "{\"id\":\"brook\",\"status\":\"canon\",\"kind\":\"channel\",\"fed_by\":[\"pond\",\"spring\"],\"line\":[[0,0],[5,5]],\"width\":3}\n",
            "{\"id\":\"pond\",\"status\":\"canon\",\"kind\":\"pond\",\"ring\":[[0,0],[4,0],[4,4]]}\n",
            "{\"id\":\"spring\",\"status\":\"canon\",\"kind\":\"spring\",\"at\":[7,7]}\n",
        ),
    ),
    (
        "authored/fortifications.jsonl",
        concat!(
            "{\"id\":\"gate\",\"status\":\"canon\",\"kind\":\"gate\",\"on\":{\"along\":\"wall\",\"side\":\"centre\",\"offset\":40}}\n",
            "{\"id\":\"post\",\"status\":\"canon\",\"kind\":\"tower\",\"at\":[60,0]}\n",
            "{\"id\":\"tower\",\"status\":\"canon\",\"kind\":\"tower\",\"ring\":[[0,0],[3,0],[3,3]]}\n",
            "{\"id\":\"wall\",\"status\":\"canon\",\"kind\":\"wall\",\"line\":[[0,100],[100,100]],\"width\":5}\n",
        ),
    ),
    (
        "authored/street-nodes.jsonl",
        concat!(
            "{\"id\":\"a\",\"status\":\"canon\",\"at\":[40,0]}\n",
            "{\"id\":\"b\",\"status\":\"canon\",\"gate\":\"gate\",\"at\":[40,100]}\n",
        ),
    ),
    (
        "authored/street-segments.jsonl",
        concat!(
            "{\"id\":\"canal\",\"status\":\"canon\",\"from\":\"b\",\"to\":\"a\",\"kind\":\"canal\",\"width\":60}\n",
            "{\"id\":\"lane\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"road\",\"rank\":\"lane\",\"width\":30,\"via\":[[45,50]]}\n",
        ),
    ),
    (
        "authored/city-blocks.jsonl",
        concat!(
            "{\"id\":\"block\",\"status\":\"canon\",\"generation\":3,\"ring\":[[50,0],[90,0],[90,90]]}\n",
            "{\"id\":\"empty\",\"status\":\"canon\",\"ring\":[[0,50],[30,50],[30,90]]}\n",
        ),
    ),
    (
        "authored/parcels.jsonl",
        "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"frontage\":[{\"along\":\"lane\",\"side\":\"right\",\"from\":0,\"to\":40},{\"along\":\"canal\",\"side\":\"left\",\"from\":10,\"to\":20}],\"ring\":[[50,0],[70,0],[70,40]]}\n",
    ),
    (
        "authored/structures.jsonl",
        "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"entrances\":[{\"along\":\"lane\",\"side\":\"right\",\"offset\":20}],\"footprint\":[[52,2],[60,2],[60,10]]}\n",
    ),
    (
        "generated/blocks/block.jsonl",
        concat!(
            "{\"id\":\"block-g3-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[[70,0],[90,0],[90,40]]}\n",
            "{\"id\":\"block-g3-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"block-g3-0\",\"kind\":\"shed\",\"height\":200,\"footprint\":[[72,2],[80,2],[80,10]]}\n",
        ),
    ),
];

fn files(entries: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
    entries
        .iter()
        .map(|(file, text)| ((*file).to_owned(), text.as_bytes().to_vec()))
        .collect()
}

/// The canonical city with `file` replaced by `text`.
fn with(file: &str, text: &str) -> BTreeMap<String, Vec<u8>> {
    let mut files = files(&CANONICAL);
    files.insert(file.to_owned(), text.as_bytes().to_vec());
    files
}

fn load(files: BTreeMap<String, Vec<u8>>) -> Result<PhysicalLayers, LoadError> {
    let mut document = ParsedDocument::from_files(files, &PHYSICAL_LAYERS)?;
    PhysicalLayers::load(&mut document)
}

fn save(layers: &PhysicalLayers) -> BTreeMap<String, Vec<u8>> {
    let mut writer = DocumentWriter::new();
    layers.save(&mut writer).unwrap();
    writer.finish().unwrap()
}

fn error(files: BTreeMap<String, Vec<u8>>) -> String {
    match load(files) {
        Ok(_) => panic!("the city loaded without error"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn every_layer_round_trips_byte_for_byte() {
    let files = files(&CANONICAL);
    let saved = save(&load(files.clone()).unwrap());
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
fn a_record_in_another_form_is_saved_in_the_canonical_form() {
    let files = with(
        "authored/street-segments.jsonl",
        concat!(
            "{ \"width\": 60, \"kind\": \"canal\", \"to\": \"a\", \"from\": \"b\", \"via\": [], \"status\": \"canon\", \"id\": \"canal\" }\r\n",
            "{\"id\":\"lane\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"road\",\"rank\":\"lane\",\"width\":30,\"via\":[[45,50]]}",
        ),
    );
    let saved = save(&load(files).unwrap());
    assert_eq!(
        saved["authored/street-segments.jsonl"],
        files_of("authored/street-segments.jsonl")
    );
}

fn files_of(file: &str) -> Vec<u8> {
    files(&CANONICAL).remove(file).unwrap()
}

#[test]
fn an_unresolvable_reference_names_the_feature_that_makes_it() {
    let cases = [
        (
            "authored/districts.jsonl",
            "{\"id\":\"ward\",\"status\":\"canon\",\"within\":\"shire\",\"ring\":[]}\n",
            "authored/districts.jsonl line 1: `ward`: there is no district `shire`",
        ),
        (
            "authored/water.jsonl",
            "{\"id\":\"brook\",\"status\":\"canon\",\"kind\":\"channel\",\"fed_by\":[\"lake\"],\"at\":[0,0]}\n",
            "authored/water.jsonl line 1: `brook`: there is no water `lake`",
        ),
        (
            "authored/fortifications.jsonl",
            "{\"id\":\"gate\",\"status\":\"canon\",\"kind\":\"gate\",\"on\":{\"along\":\"keep\",\"side\":\"left\",\"offset\":0}}\n",
            "authored/fortifications.jsonl line 1: `gate`: there is no fortification `keep`",
        ),
        (
            "authored/street-nodes.jsonl",
            "{\"id\":\"a\",\"status\":\"canon\",\"at\":[0,0]}\n{\"id\":\"b\",\"status\":\"canon\",\"gate\":\"postern\",\"at\":[0,0]}\n",
            "authored/street-nodes.jsonl line 2: `b`: there is no fortification `postern`",
        ),
        (
            "authored/street-segments.jsonl",
            "{\"id\":\"lane\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"c\",\"kind\":\"road\",\"width\":3}\n",
            "authored/street-segments.jsonl line 1: `lane`: there is no street node `c`",
        ),
        (
            "authored/parcels.jsonl",
            "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"blok\",\"ring\":[]}\n",
            "authored/parcels.jsonl line 1: `plot`: there is no city block `blok`",
        ),
        (
            "authored/parcels.jsonl",
            "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"frontage\":[{\"along\":\"alley\",\"side\":\"left\",\"from\":0,\"to\":1}],\"ring\":[]}\n",
            "authored/parcels.jsonl line 1: `plot`: there is no street segment `alley`",
        ),
        (
            "authored/structures.jsonl",
            "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"croft\",\"kind\":\"house\",\"height\":1,\"footprint\":[]}\n",
            "authored/structures.jsonl line 1: `house`: there is no parcel `croft`",
        ),
        (
            "authored/structures.jsonl",
            "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":1,\"entrances\":[{\"along\":\"alley\",\"side\":\"left\",\"offset\":0}],\"footprint\":[]}\n",
            "authored/structures.jsonl line 1: `house`: there is no street segment `alley`",
        ),
    ];
    for (file, text, expected) in cases {
        assert_eq!(error(with(file, text)), expected, "{file}");
    }
}

#[test]
fn a_shape_must_be_given_one_way() {
    let message = "the shape must be given by exactly one of `at`, `line` with `width`, and `ring`";
    for record in [
        "\"at\":[0,0],\"ring\":[[0,0]]",
        "\"line\":[[0,0],[1,1]]",
        "\"width\":3,\"ring\":[[0,0]]",
        "\"kind2\":1",
        "",
    ] {
        let text = format!(
            "{{\"id\":\"pond\",\"status\":\"canon\",\"kind\":\"pond\"{}{record}}}\n",
            if record.is_empty() { "" } else { "," }
        );
        let error = error(with("authored/water.jsonl", &text));
        if record.starts_with("\"kind2\"") {
            assert!(error.contains("unknown field `kind2`"), "{error}");
        } else {
            assert_eq!(
                error,
                format!("authored/water.jsonl line 1: `pond`: {message}")
            );
        }
    }
    let gate = "{\"id\":\"gate\",\"status\":\"canon\",\"kind\":\"gate\",\"on\":{\"along\":\"gate\",\"side\":\"left\",\"offset\":0},\"at\":[0,0]}\n";
    assert_eq!(
        error(with("authored/fortifications.jsonl", gate)),
        "authored/fortifications.jsonl line 1: `gate`: a fortification placed `on` another has \
         no shape of its own"
    );
    let wall = "{\"id\":\"wall\",\"status\":\"canon\",\"kind\":\"wall\"}\n";
    assert!(error(with("authored/fortifications.jsonl", wall)).ends_with(message));
}

#[test]
fn points_beyond_the_coordinate_limit_are_rejected() {
    let beyond = COORD_LIMIT + 1;
    let cases = [
        (
            "authored/districts.jsonl",
            format!("{{\"id\":\"town\",\"status\":\"canon\",\"ring\":[[0,{beyond}]]}}\n"),
        ),
        (
            "authored/terraces.jsonl",
            format!(
                "{{\"id\":\"far-1\",\"status\":\"canon\",\"height\":0,\"ring\":[[{beyond},0]]}}\n"
            ),
        ),
        (
            "authored/spot-heights.jsonl",
            format!("{{\"id\":\"far-2\",\"status\":\"canon\",\"height\":0,\"at\":[{beyond},0]}}\n"),
        ),
        (
            "authored/breaklines.jsonl",
            format!("{{\"id\":\"far-3\",\"status\":\"canon\",\"vertices\":[[0,-{beyond},0]]}}\n"),
        ),
        (
            "authored/water.jsonl",
            format!(
                "{{\"id\":\"far-4\",\"status\":\"canon\",\"kind\":\"well\",\"at\":[{beyond},0]}}\n"
            ),
        ),
        (
            "authored/street-nodes.jsonl",
            format!("{{\"id\":\"a\",\"status\":\"canon\",\"at\":[{beyond},0]}}\n"),
        ),
        (
            "authored/street-segments.jsonl",
            format!(
                "{{\"id\":\"canal\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"canal\",\"width\":1,\"via\":[[{beyond},0]]}}\n"
            ),
        ),
        (
            "authored/city-blocks.jsonl",
            format!(
                "{{\"id\":\"block\",\"status\":\"canon\",\"generation\":3,\"ring\":[[{beyond},0]]}}\n"
            ),
        ),
        (
            "authored/parcels.jsonl",
            format!(
                "{{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[{beyond},0]]}}\n"
            ),
        ),
        (
            "authored/structures.jsonl",
            format!(
                "{{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":1,\"footprint\":[[{beyond},0]]}}\n"
            ),
        ),
    ];
    for (file, text) in cases {
        let error = error(with(file, &text));
        assert!(error.starts_with(file), "{error}");
        assert!(
            error.ends_with(&format!(
                "is beyond the coordinate limit of {COORD_LIMIT} dm"
            )),
            "{error}"
        );
    }
}

#[test]
fn numbers_must_be_integers_in_range() {
    for height in ["1.5", "1e2", "2147483648", "\"3\""] {
        let text =
            format!("{{\"id\":\"s\",\"status\":\"canon\",\"height\":{height},\"at\":[0,0]}}\n");
        let error = error(with("authored/spot-heights.jsonl", &text));
        assert!(
            error.starts_with("authored/spot-heights.jsonl line 1: "),
            "{error}"
        );
    }
    let text = "{\"id\":\"s\",\"status\":\"canon\",\"height\":1,\"at\":[0,0,0]}\n";
    assert!(error(with("authored/spot-heights.jsonl", text)).contains("line 1"));
}

#[test]
fn a_city_block_file_needs_its_city_block() {
    let mut files = files(&CANONICAL);
    files.insert(
        "generated/blocks/lost.jsonl".to_owned(),
        b"{\"id\":\"lost-g1-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[]}\n".to_vec(),
    );
    assert_eq!(
        error(files),
        "generated/blocks/lost.jsonl: there is no city block `lost`"
    );
}

#[test]
fn a_generated_feature_is_from_a_generation_its_city_block_has_reached() {
    let parcel = "{\"id\":\"block-g4-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[]}\n";
    assert_eq!(
        error(with("generated/blocks/block.jsonl", parcel)),
        "generated/blocks/block.jsonl line 1: `block-g4-0`: it is from generation 4 of the city \
         block `block`, whose latest generation is 3"
    );
    let structure = "{\"id\":\"block-g9-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"plot\",\"kind\":\"shed\",\"height\":2,\"footprint\":[]}\n";
    assert!(
        error(with("generated/blocks/block.jsonl", structure)).ends_with(
            "it is from generation 9 of the city block `block`, whose latest generation is 3"
        )
    );
    // An authored feature with an identifier of the generated form is not a generation's.
    let adopted = format!(
        "{{\"id\":\"block-g7-0\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[]}}\n{}",
        String::from_utf8(files_of("authored/parcels.jsonl")).unwrap()
    );
    assert!(load(with("authored/parcels.jsonl", &adopted)).is_ok());
}

#[test]
fn the_terrain_bakes_with_its_errors_naming_features_by_identifier() {
    let layers = load(files(&CANONICAL)).unwrap();
    let plane = Rect::new(Point::new(0, 0), Point::new(100, 100));
    let grid = layers.terrain.bake(plane).unwrap();
    let (column, row) = grid.cell_at(Point::new(15, 12)).unwrap();
    assert_eq!(grid.height(column, row), Some(-20));

    let files = with(
        "authored/spot-heights.jsonl",
        "{\"id\":\"spot\",\"status\":\"canon\",\"height\":5,\"at\":[15,12]}\n",
    );
    let layers = load(files).unwrap();
    let error = layers.terrain.bake(plane).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the vertex of the spot height `spot` at (15, 12) lies inside the terrace `platform`"
    );
    assert!(matches!(
        error.error,
        crate::height_grid::BakeError::VertexInsideTerrace { .. }
    ));

    let files = with(
        "authored/breaklines.jsonl",
        "{\"id\":\"bank\",\"status\":\"canon\",\"vertices\":[[30,0,1],[30,9,2]]}\n{\"id\":\"dyke\",\"status\":\"canon\",\"vertices\":[[25,5,1],[35,5,1]]}\n",
    );
    let error = load(files).unwrap().terrain.bake(plane).unwrap_err();
    assert_eq!(
        error.to_string(),
        "an edge of the breakline `dyke` crosses an edge of the breakline `bank`"
    );
}

fn save_error(layers: &PhysicalLayers) -> String {
    let mut writer = DocumentWriter::new();
    match layers.save(&mut writer) {
        Ok(()) => panic!("the city saved without error"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_feature_cannot_name_itself() {
    let cases = [
        (
            "authored/districts.jsonl",
            "{\"id\":\"ward\",\"status\":\"canon\",\"within\":\"ward\",\"ring\":[]}\n",
            "authored/districts.jsonl line 1: `ward`: it names itself in `within`",
        ),
        (
            "authored/water.jsonl",
            "{\"id\":\"brook\",\"status\":\"canon\",\"kind\":\"channel\",\"fed_by\":[\"brook\"],\"at\":[0,0]}\n",
            "authored/water.jsonl line 1: `brook`: it names itself in `fed_by`",
        ),
        (
            "authored/fortifications.jsonl",
            "{\"id\":\"gate\",\"status\":\"canon\",\"kind\":\"gate\",\"on\":{\"along\":\"gate\",\"side\":\"left\",\"offset\":0}}\n",
            "authored/fortifications.jsonl line 1: `gate`: it names itself in `on`",
        ),
    ];
    for (file, text, expected) in cases {
        assert_eq!(error(with(file, text)), expected, "{file}");
    }
}

#[test]
fn a_generated_feature_of_any_layer_is_bounded_by_its_city_blocks_generation() {
    let mut files = files(&CANONICAL);
    files.insert(
        "generated/water.jsonl".to_owned(),
        b"{\"id\":\"block-g3-2\",\"status\":\"generated\",\"kind\":\"well\",\"at\":[60,60]}\n"
            .to_vec(),
    );
    assert!(load(files.clone()).is_ok());
    files.insert(
        "generated/water.jsonl".to_owned(),
        b"{\"id\":\"block-g5-0\",\"status\":\"generated\",\"kind\":\"well\",\"at\":[60,60]}\n"
            .to_vec(),
    );
    assert_eq!(
        error(files.clone()),
        "generated/water.jsonl line 1: `block-g5-0`: it is from generation 5 of the city block \
         `block`, whose latest generation is 3"
    );
    // A generated feature on the plane may have a scope that is not a city block.
    files.insert(
        "generated/water.jsonl".to_owned(),
        b"{\"id\":\"brook-g5-0\",\"status\":\"generated\",\"kind\":\"well\",\"at\":[60,60]}\n"
            .to_vec(),
    );
    assert!(load(files).is_ok());
}

#[test]
fn a_generated_parcel_lies_in_the_city_block_that_generated_it() {
    let text = "{\"id\":\"block-g3-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"empty\",\"ring\":[]}\n";
    assert_eq!(
        error(with("generated/blocks/block.jsonl", text)),
        "generated/blocks/block.jsonl line 1: `block-g3-0`: it was generated by the city block \
         `block` but lies in `empty`"
    );

    let mut layers = load(files(&CANONICAL)).unwrap();
    let parcels = &mut layers.cadastre.parcels;
    let parcel = parcels.handle("block-g3-0").unwrap();
    let (frame, mut row) = parcels.get(parcel).unwrap();
    row.city_block = layers.cadastre.city_blocks.handle("empty").unwrap();
    parcels.set(parcel, (frame, row));
    assert_eq!(
        save_error(&layers),
        "`block-g3-0`: it was generated by the city block `block` but lies in `empty`"
    );
}

#[test]
fn saving_checks_generated_features_as_loading_does() {
    let mut layers = load(files(&CANONICAL)).unwrap();
    let city_blocks = &mut layers.cadastre.city_blocks;
    let block = city_blocks.handle("block").unwrap();
    let (frame, mut row) = city_blocks.get(block).unwrap();
    row.generation = 2;
    city_blocks.set(block, (frame, row));
    assert_eq!(
        save_error(&layers),
        "`block-g3-0`: it is from generation 3 of the city block `block`, whose latest \
         generation is 2"
    );

    let mut layers = load(files(&CANONICAL)).unwrap();
    layers.cadastre.city_blocks.remove_id("block");
    assert_eq!(
        save_error(&layers),
        "`block-g3-0`: there is no city block `block`"
    );
}

#[test]
fn saving_a_reference_to_a_removed_feature_names_the_feature_that_makes_it() {
    type Remove = fn(&mut PhysicalLayers);
    let cases: [(Remove, &str); 5] = [
        (
            |layers| {
                layers.water.remove_id("spring");
            },
            "`brook`: it refers to a feature of water that is not in the place",
        ),
        (
            |layers| {
                layers.districts.remove_id("town");
            },
            "`ward`: it refers to a district that is not in the place",
        ),
        (
            |layers| {
                layers.fortifications.remove_id("wall");
            },
            "`gate`: it refers to a fortification that is not in the place",
        ),
        (
            |layers| {
                layers.streets.segments.remove_id("lane");
            },
            "`plot`: it refers to a street segment that is not in the place",
        ),
        (
            |layers| {
                layers.cadastre.parcels.remove_id("plot");
            },
            "`house`: it refers to a parcel that is not in the place",
        ),
    ];
    for (remove, expected) in cases {
        let mut layers = load(files(&CANONICAL)).unwrap();
        remove(&mut layers);
        assert_eq!(save_error(&layers), expected);
        assert!(layers.reorder().is_err(), "{expected}");
    }
}

#[test]
fn reordering_rewrites_every_reference() {
    let mut layers = load(files(&CANONICAL)).unwrap();
    // Free slots in the tables that others refer to, and fill one again, so that rows move.
    let nodes = &mut layers.streets.nodes;
    let a = nodes.get(nodes.handle("a").unwrap()).unwrap();
    let b = nodes.handle("b").unwrap();
    let (frame, (at, _)) = nodes.get(b).unwrap();
    nodes.set(b, (frame, (at, None)));
    nodes.remove_id("a");
    let a = nodes.insert(Id::new("a").unwrap(), a).unwrap();
    let segments = &mut layers.streets.segments;
    let lane = segments.handle("lane").unwrap();
    let (frame, mut row) = segments.get(lane).unwrap();
    row.from = a;
    segments.set(lane, (frame, row));
    segments.remove_id("canal");
    let parcels = &mut layers.cadastre.parcels;
    let plot = parcels.handle("plot").unwrap();
    let (frame, mut row) = parcels.get(plot).unwrap();
    row.frontage.truncate(1);
    parcels.set(plot, (frame, row));
    layers.fortifications.remove_id("gate");
    layers.cadastre.city_blocks.remove_id("empty");
    layers.water.remove_id("brook");
    layers.districts.remove_id("ward");

    layers.reorder().unwrap();
    let saved = save(&layers);

    let mut expected = files(&CANONICAL);
    for (file, id) in [
        ("authored/fortifications.jsonl", "gate"),
        ("authored/street-segments.jsonl", "canal"),
        ("authored/city-blocks.jsonl", "empty"),
        ("authored/water.jsonl", "brook"),
        ("authored/districts.jsonl", "ward"),
    ] {
        let text = String::from_utf8(expected[file].clone()).unwrap();
        let prefix = format!("{{\"id\":\"{id}\"");
        let kept: String = text
            .split_inclusive('\n')
            .filter(|line| !line.starts_with(&prefix))
            .collect();
        expected.insert(file.to_owned(), kept.into_bytes());
    }
    expected.insert(
        "authored/street-nodes.jsonl".to_owned(),
        b"{\"id\":\"a\",\"status\":\"canon\",\"at\":[40,0]}\n{\"id\":\"b\",\"status\":\"canon\",\"at\":[40,100]}\n".to_vec(),
    );
    expected.insert(
        "authored/parcels.jsonl".to_owned(),
        b"{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"frontage\":[{\"along\":\"lane\",\"side\":\"right\",\"from\":0,\"to\":40}],\"ring\":[[50,0],[70,0],[70,40]]}\n".to_vec(),
    );
    assert_eq!(
        saved.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>()
    );
    for (file, bytes) in &expected {
        assert_eq!(
            String::from_utf8_lossy(&saved[file]),
            String::from_utf8_lossy(bytes),
            "{file}"
        );
    }
    // Every row is in identifier order, in slots from 0.
    let lane = layers.streets.segments.handle("lane").unwrap();
    assert_eq!(lane.slot(), 0);
    let (_, lane) = layers.streets.segments.get(lane).unwrap();
    assert_eq!(layers.streets.nodes.id(lane.from).unwrap().as_str(), "a");
    assert_eq!(lane.from.slot(), 0);
}
