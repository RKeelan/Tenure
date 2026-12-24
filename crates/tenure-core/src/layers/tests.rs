//! Tests of loading and saving the layers.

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
        "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"frontage\":[{\"along\":\"lane\",\"side\":\"right\",\"from\":0,\"to\":40},{\"along\":\"canal\",\"side\":\"left\",\"from\":10,\"to\":20}],\"ring\":[[50,0],[70,0],[70,40]],\"points\":[{\"kind\":\"cesspit\",\"at\":[60,5]}]}\n",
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
        (
            "authored/parcels.jsonl",
            format!(
                "{{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,0],[70,40]],\"points\":[{{\"kind\":\"cesspit\",\"at\":[{beyond},0]}}]}}\n"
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
        b"{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"frontage\":[{\"along\":\"lane\",\"side\":\"right\",\"from\":0,\"to\":40}],\"ring\":[[50,0],[70,0],[70,40]],\"points\":[{\"kind\":\"cesspit\",\"at\":[60,5]}]}\n".to_vec(),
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

/// The upper layers of a small city above [`CANONICAL`], in the canonical form, using every
/// optional field of every layer.
const UPPER: [(&str, &str); 18] = [
    (
        "authored/finishes.jsonl",
        concat!(
            "{\"id\":\"finish-ochre\",\"status\":\"canon\",\"finish\":\"ochre\",\"factor\":250}\n",
            "{\"id\":\"finish-white\",\"status\":\"placeholder\",\"external\":\"survey 4\",\"finish\":\"white\",\"factor\":0}\n",
        ),
    ),
    (
        "authored/rural-units.jsonl",
        concat!(
            "{\"id\":\"hamlet\",\"status\":\"placeholder\",\"households\":3}\n",
            "{\"id\":\"village\",\"status\":\"canon\",\"households\":30,\"people\":[{\"bond\":\"slavery\",\"number\":12},{\"status\":\"serf\",\"number\":40}],\"land\":[{\"kind\":\"arable\",\"area\":900000},{\"kind\":\"wood\",\"area\":40000}]}\n",
        ),
    ),
    (
        "authored/gateways.jsonl",
        "{\"id\":\"landing\",\"status\":\"canon\",\"node\":\"a\",\"kind\":\"river-port\"}\n",
    ),
    (
        "authored/route-legs.jsonl",
        concat!(
            "{\"id\":\"river-leg\",\"status\":\"canon\",\"kind\":\"river\",\"length\":9000,\"flow\":\"outward\"}\n",
            "{\"id\":\"track\",\"status\":\"canon\",\"kind\":\"road\",\"length\":1200}\n",
        ),
    ),
    (
        "authored/routes.jsonl",
        "{\"id\":\"village-route\",\"status\":\"canon\",\"rural_unit\":\"village\",\"gateway\":\"landing\",\"legs\":[\"track\",\"river-leg\"]}\n",
    ),
    (
        "authored/channels.jsonl",
        concat!(
            "{\"id\":\"cut\",\"status\":\"canon\",\"kind\":\"channel\",\"fed_by\":[\"head\"],\"fed_by_water\":[\"brook\"],\"waters\":[\"village\",\"hamlet\"],\"feeds\":[\"pond\"]}\n",
            "{\"id\":\"head\",\"status\":\"canon\",\"kind\":\"spring\"}\n",
        ),
    ),
    (
        "authored/tracts.jsonl",
        "{\"id\":\"lowland\",\"status\":\"canon\",\"rural_units\":[\"hamlet\"],\"route_legs\":[\"track\"],\"protected_by\":[\"track\",\"lane\",\"wall\"],\"flooded_by\":[\"brook\",\"house\"]}\n",
    ),
    (
        "authored/names.jsonl",
        concat!(
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"Mill Lane\",\"of\":[\"lane\",\"canal\"]}\n",
            "{\"id\":\"village-name\",\"status\":\"canon\",\"external\":\"place 12\",\"name\":\"Ashby \\\"the Less\\\"\",\"of\":[\"village\",\"cut\"]}\n",
        ),
    ),
    (
        "generated/names.jsonl",
        "{\"id\":\"block-g3-2\",\"status\":\"generated\",\"name\":\"Back Row\",\"of\":[\"block-g3-1\"]}\n",
    ),
    (
        "authored/dwellings.jsonl",
        "{\"id\":\"attic\",\"status\":\"canon\",\"structure\":\"house\",\"share\":\"room\",\"floor_area\":12}\n",
    ),
    (
        "generated/blocks/block.jsonl",
        concat!(
            "{\"id\":\"block-g3-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[[70,0],[90,0],[90,40]]}\n",
            "{\"id\":\"block-g3-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"block-g3-0\",\"kind\":\"shed\",\"height\":200,\"footprint\":[[72,2],[80,2],[80,10]]}\n",
            "{\"id\":\"block-g3-3\",\"layer\":\"dwellings\",\"status\":\"generated\",\"structure\":\"house\",\"share\":\"bed\",\"floor_area\":4}\n",
            "{\"id\":\"block-g3-6\",\"layer\":\"establishments\",\"status\":\"generated\",\"kind\":\"bakery\",\"structure\":\"house\",\"tenure\":\"lease\",\"owner_kind\":\"owner-occupied\"}\n",
        ),
    ),
    (
        "authored/actors.jsonl",
        concat!(
            "{\"id\":\"guild\",\"status\":\"canon\",\"kind\":\"guild\",\"overlord\":\"lord\",\"authorised\":true,\"jurisdiction\":[\"ward\",\"block\",\"village\",\"landing\",\"river-leg\"]}\n",
            "{\"id\":\"lord\",\"status\":\"canon\",\"kind\":\"lord\",\"outside\":true}\n",
        ),
    ),
    (
        "generated/actors.jsonl",
        "{\"id\":\"block-g3-4\",\"status\":\"generated\",\"kind\":\"ward\",\"jurisdiction\":[\"block\"]}\n",
    ),
    (
        "authored/households.jsonl",
        concat!(
            "{\"id\":\"family\",\"status\":\"canon\",\"family_of\":\"lord\",\"class\":\"noble\",\"size\":5}\n",
            "{\"id\":\"garrison\",\"status\":\"canon\",\"external\":\"muster 3\",\"kind\":\"garrison\",\"keeper\":\"lord\",\"size\":40}\n",
        ),
    ),
    (
        "authored/persons.jsonl",
        concat!(
            "{\"id\":\"heir\",\"status\":\"canon\",\"household\":\"family\",\"relation\":\"child\",\"sex\":\"male\",\"born\":-12}\n",
            "{\"id\":\"lady\",\"status\":\"canon\",\"household\":\"family\",\"head\":true,\"sex\":\"female\",\"born\":-40,\"statuses\":[{\"dimension\":\"freedom\",\"status\":\"free\"},{\"dimension\":\"rank\",\"status\":\"noble\"}],\"occupation\":\"landholder\"}\n",
        ),
    ),
    (
        "authored/holdings.jsonl",
        concat!(
            "{\"id\":\"attic-let\",\"status\":\"canon\",\"dwelling\":\"attic\",\"tenure\":\"at-will\",\"held_of\":\"freehold\",\"holder\":\"family\"}\n",
            "{\"id\":\"freehold\",\"status\":\"canon\",\"parcel\":\"plot\",\"tenure\":\"freehold\",\"holder\":\"lord\"}\n",
            "{\"id\":\"manor\",\"status\":\"canon\",\"rural_unit\":\"village\",\"tenure\":\"fief\",\"holder\":\"guild\"}\n",
            "{\"id\":\"village-fields\",\"status\":\"placeholder\",\"external\":\"terrier 2\",\"rural_unit\":\"village\",\"land\":\"arable\",\"area\":600000,\"number\":12,\"tenure\":\"villeinage\",\"held_of\":\"manor\",\"owner_kind\":\"customary\",\"class\":\"serf\"}\n",
        ),
    ),
    (
        "generated/holdings.jsonl",
        "{\"id\":\"block-g3-5\",\"status\":\"generated\",\"parcel\":\"block-g3-0\",\"tenure\":\"burgage\",\"owner_kind\":\"landlord\"}\n",
    ),
    (
        "authored/establishments.jsonl",
        concat!(
            "{\"id\":\"smithy\",\"status\":\"canon\",\"kind\":\"smithy\",\"structure\":\"house\",\"operator\":\"garrison\"}\n",
            "{\"id\":\"yard\",\"status\":\"canon\",\"external\":\"lease 9\",\"kind\":\"market\",\"parcel\":\"plot\",\"operator\":\"guild\"}\n",
        ),
    ),
];

fn all_files() -> BTreeMap<String, Vec<u8>> {
    let mut all = files(&CANONICAL);
    all.extend(files(&UPPER));
    all
}

/// The city of every layer with `file` replaced by `text`.
fn with_all(file: &str, text: &str) -> BTreeMap<String, Vec<u8>> {
    let mut files = all_files();
    files.insert(file.to_owned(), text.as_bytes().to_vec());
    files
}

fn load_all(files: BTreeMap<String, Vec<u8>>) -> Result<Layers, LoadError> {
    let mut document = ParsedDocument::from_files(files, &LAYERS)?;
    Layers::load(&mut document)
}

fn save_all(layers: &Layers) -> Result<BTreeMap<String, Vec<u8>>, SaveError> {
    let mut writer = DocumentWriter::new();
    layers.save(&mut writer)?;
    writer.finish()
}

fn error_all(files: BTreeMap<String, Vec<u8>>) -> String {
    match load_all(files) {
        Ok(_) => panic!("the city loaded without error"),
        Err(error) => error.to_string(),
    }
}

fn assert_same_files(saved: &BTreeMap<String, Vec<u8>>, expected: &BTreeMap<String, Vec<u8>>) {
    assert_eq!(
        saved.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>()
    );
    for (file, bytes) in expected {
        assert_eq!(
            String::from_utf8_lossy(&saved[file]),
            String::from_utf8_lossy(bytes),
            "{file}"
        );
    }
}

#[test]
fn every_upper_layer_round_trips_byte_for_byte() {
    let files = all_files();
    let saved = save_all(&load_all(files.clone()).unwrap()).unwrap();
    assert_same_files(&saved, &files);
}

#[test]
fn attached_works_round_trip_and_reject_repeated_kinds() {
    for (file, feature, record, kind) in [
        (
            "authored/route-legs.jsonl",
            "track",
            r#"{"id":"track","status":"canon","kind":"road","works":["causeway"],"length":1200}"#,
            "causeway",
        ),
        (
            "authored/street-segments.jsonl",
            "lane",
            r#"{"id":"lane","status":"canon","from":"a","to":"b","kind":"road","works":["bridge"],"width":30}"#,
            "bridge",
        ),
        (
            "authored/water.jsonl",
            "brook",
            r#"{"id":"brook","status":"canon","kind":"spring","works":["well"],"at":[0,0]}"#,
            "well",
        ),
    ] {
        let mut expected = all_files();
        let original = std::str::from_utf8(&expected[file]).unwrap();
        let line = original
            .lines()
            .find(|line| line.starts_with(&format!(r#"{{"id":"{feature}","#)))
            .unwrap();
        let text = original.replace(line, record);
        expected.insert(file.to_owned(), text.as_bytes().to_vec());
        let saved = save_all(&load_all(expected.clone()).unwrap()).unwrap();
        assert_same_files(&saved, &expected);

        let duplicate = record.replace(
            &format!(r#"["{kind}"]"#),
            &format!(r#"["{kind}","{kind}"]"#),
        );
        let error = error_all(with_all(file, &text.replace(record, &duplicate)));
        assert!(
            error.ends_with(&format!("`{feature}`: it gives `{kind}` twice in `works`")),
            "{error}"
        );
    }
}

#[test]
fn a_tract_requires_members_and_distinct_resolvable_references() {
    for (fields, error) in [
        (
            r#""route_legs":["track"]"#,
            "a tract has no rural units, districts or parcels",
        ),
        (
            r#""rural_units":["missing"]"#,
            "there is no rural unit `missing`",
        ),
        (
            r#""rural_units":["hamlet","hamlet"]"#,
            "it gives `hamlet` twice in `rural_units`",
        ),
        (r#""districts":["plot"]"#, "there is no district `plot`"),
        (r#""parcels":["ward"]"#, "there is no parcel `ward`"),
        (
            r#""districts":["ward","ward"]"#,
            "it gives `ward` twice in `districts`",
        ),
        (
            r#""parcels":["plot","plot"]"#,
            "it gives `plot` twice in `parcels`",
        ),
        (
            r#""rural_units":["hamlet"],"route_legs":["track","track"]"#,
            "it gives `track` twice in `route_legs`",
        ),
        (
            r#""rural_units":["hamlet"],"route_legs":["missing"]"#,
            "there is no route leg `missing`",
        ),
        (
            r#""rural_units":["hamlet"],"protected_by":["wall","wall"]"#,
            "it gives `wall` twice in `protected_by`",
        ),
        (
            r#""rural_units":["hamlet"],"flooded_by":["wall","wall"]"#,
            "it gives `wall` twice in `flooded_by`",
        ),
        (
            r#""rural_units":["hamlet"],"flooded_by":["village"]"#,
            "there is no work `village`",
        ),
    ] {
        let text = format!("{{\"id\":\"lowland\",\"status\":\"canon\",{fields}}}\n");
        assert_eq!(
            error_all(with_all("authored/tracts.jsonl", &text)),
            format!("authored/tracts.jsonl line 1: `lowland`: {error}"),
        );
    }
}

#[test]
fn district_only_and_parcel_only_tracts_round_trip_after_reordering() {
    let mut files = all_files();
    files
        .get_mut("authored/districts.jsonl")
        .unwrap()
        .extend_from_slice(
            b"{\"id\":\"west-quarter\",\"status\":\"canon\",\"ring\":[[0,0],[20,0],[20,20]]}\n",
        );
    files
        .get_mut("authored/parcels.jsonl")
        .unwrap()
        .extend_from_slice(b"{\"id\":\"riverside-field\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[70,0],[80,0],[80,10]]}\n");
    let tracts = concat!(
        "{\"id\":\"field-tract\",\"status\":\"canon\",\"parcels\":[\"riverside-field\"]}\n",
        "{\"id\":\"quarter-tract\",\"status\":\"canon\",\"districts\":[\"west-quarter\"]}\n",
    );
    files.insert(
        "authored/tracts.jsonl".to_owned(),
        tracts.as_bytes().to_vec(),
    );
    let mut layers = load_all(files).unwrap();
    layers.reorder().unwrap();
    assert_eq!(
        save_all(&layers).unwrap()["authored/tracts.jsonl"],
        tracts.as_bytes()
    );

    let mut without_district = layers.clone();
    without_district
        .physical
        .districts
        .remove_id("west-quarter")
        .unwrap();
    assert_eq!(
        save_all(&without_district).unwrap_err().to_string(),
        "`quarter-tract`: it refers to a district that is not in the place"
    );
    assert!(without_district.reorder().is_err());

    layers
        .physical
        .cadastre
        .parcels
        .remove_id("riverside-field")
        .unwrap();
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`field-tract`: it refers to a parcel that is not in the place"
    );
    assert!(layers.reorder().is_err());
}

#[test]
fn saving_and_reordering_a_tract_checks_its_work_references() {
    let mut layers = load_all(all_files()).unwrap();
    layers.physical.structures.remove_id("house").unwrap();
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`lowland`: a work is no longer in the place"
    );
    assert!(layers.reorder().is_err());
}

#[test]
fn an_unresolvable_reference_in_an_upper_layer_names_the_feature_that_makes_it() {
    let cases = [
        (
            "authored/gateways.jsonl",
            "{\"id\":\"landing\",\"status\":\"canon\",\"node\":\"z\",\"kind\":\"river-port\"}\n",
            "authored/gateways.jsonl line 1: `landing`: there is no street node `z`",
        ),
        (
            "authored/routes.jsonl",
            "{\"id\":\"village-route\",\"status\":\"canon\",\"rural_unit\":\"town\",\"gateway\":\"landing\",\"legs\":[\"track\"]}\n",
            "authored/routes.jsonl line 1: `village-route`: there is no rural unit `town`",
        ),
        (
            "authored/routes.jsonl",
            "{\"id\":\"village-route\",\"status\":\"canon\",\"rural_unit\":\"village\",\"gateway\":\"a\",\"legs\":[\"track\"]}\n",
            "authored/routes.jsonl line 1: `village-route`: there is no gateway `a`",
        ),
        (
            "authored/routes.jsonl",
            "{\"id\":\"village-route\",\"status\":\"canon\",\"rural_unit\":\"village\",\"gateway\":\"landing\",\"legs\":[\"sea\"]}\n",
            "authored/routes.jsonl line 1: `village-route`: there is no route leg `sea`",
        ),
        (
            "authored/channels.jsonl",
            "{\"id\":\"cut\",\"status\":\"canon\",\"kind\":\"channel\",\"fed_by\":[\"brook\"]}\n",
            "authored/channels.jsonl line 1: `cut`: there is no channel `brook`",
        ),
        (
            "authored/channels.jsonl",
            "{\"id\":\"cut\",\"status\":\"canon\",\"kind\":\"channel\",\"fed_by_water\":[\"head\"]}\n",
            "authored/channels.jsonl line 1: `cut`: there is no water `head`",
        ),
        (
            "authored/channels.jsonl",
            "{\"id\":\"cut\",\"status\":\"canon\",\"kind\":\"channel\",\"waters\":[\"town\"]}\n",
            "authored/channels.jsonl line 1: `cut`: there is no rural unit `town`",
        ),
        (
            "authored/channels.jsonl",
            "{\"id\":\"cut\",\"status\":\"canon\",\"kind\":\"channel\",\"feeds\":[\"lake\"]}\n",
            "authored/channels.jsonl line 1: `cut`: there is no water `lake`",
        ),
        (
            "authored/channels.jsonl",
            "{\"id\":\"cut\",\"status\":\"canon\",\"kind\":\"channel\",\"fed_by\":[\"cut\"]}\n",
            "authored/channels.jsonl line 1: `cut`: it names itself in `fed_by`",
        ),
        (
            "authored/names.jsonl",
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"Mill Lane\",\"of\":[\"lane\",\"alley\"]}\n",
            "authored/names.jsonl line 1: `lane-name`: there is no feature `alley`",
        ),
    ];
    for (file, text, expected) in cases {
        assert_eq!(error_all(with_all(file, text)), expected, "{file}");
    }
}

#[test]
fn the_region_checks_its_records() {
    let land = "{\"id\":\"village\",\"status\":\"canon\",\"households\":1,\"land\":[{\"kind\":\"wood\",\"area\":1},{\"kind\":\"arable\",\"area\":2},{\"kind\":\"wood\",\"area\":3}]}\n";
    assert_eq!(
        error_all(with_all("authored/rural-units.jsonl", land)),
        "authored/rural-units.jsonl line 1: `village`: it gives the land `wood` twice"
    );
    let one_of = "each entry of `people` gives exactly one of a `bond` and a `status`";
    for (people, expected) in [
        (
            r#"{"bond":"slavery","number":1},{"status":"serf","number":2},{"bond":"slavery","number":3}"#,
            "it gives the bond `slavery` twice in `people`",
        ),
        (
            r#"{"status":"serf","number":1},{"status":"serf","number":2}"#,
            "it gives the status `serf` twice in `people`",
        ),
        (r#"{"number":1}"#, one_of),
        (r#"{"bond":"slavery","status":"slave","number":1}"#, one_of),
    ] {
        let unit = format!(
            "{{\"id\":\"village\",\"status\":\"canon\",\"households\":0,\"people\":[{people}]}}\n"
        );
        assert_eq!(
            error_all(with_all("authored/rural-units.jsonl", &unit)),
            format!("authored/rural-units.jsonl line 1: `village`: {expected}")
        );
    }
    let nobody = "{\"id\":\"village\",\"status\":\"canon\",\"households\":0,\"people\":[{\"bond\":\"slavery\",\"number\":0}]}\n";
    let error = error_all(with_all("authored/rural-units.jsonl", nobody));
    assert!(
        error.starts_with("authored/rural-units.jsonl line 1: "),
        "{error}"
    );
    let route = "{\"id\":\"village-route\",\"status\":\"canon\",\"rural_unit\":\"village\",\"gateway\":\"landing\",\"legs\":[]}\n";
    assert_eq!(
        error_all(with_all("authored/routes.jsonl", route)),
        "authored/routes.jsonl line 1: `village-route`: a route has at least one leg"
    );
    let flow =
        "{\"id\":\"track\",\"status\":\"canon\",\"kind\":\"road\",\"length\":1,\"flow\":\"up\"}\n";
    assert!(
        error_all(with_all("authored/route-legs.jsonl", flow))
            .starts_with("authored/route-legs.jsonl line 1: ")
    );
}

#[test]
fn the_gazetteer_checks_its_entries() {
    let cases = [
        (
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"\",\"of\":[\"lane\"]}\n",
            "`lane-name`: its name is empty",
        ),
        (
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"Mill Lane\",\"of\":[]}\n",
            "`lane-name`: it names no feature",
        ),
        (
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"Mill Lane\",\"of\":[\"lane\",\"lane\"]}\n",
            "`lane-name`: it names the feature `lane` twice",
        ),
        (
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"Mill Lane\",\"of\":[\"lane\"]}\n{\"id\":\"old-name\",\"status\":\"canon\",\"name\":\"Old Lane\",\"of\":[\"lane\"]}\n",
            "`old-name`: the feature `lane` is already named by `lane-name`",
        ),
        (
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"Mill Lane\",\"of\":[\"lane-name\"]}\n",
            "`lane-name`: there is no feature `lane-name`",
        ),
    ];
    for (text, expected) in cases {
        let error = error_all(with_all("authored/names.jsonl", text));
        assert!(error.ends_with(expected), "{error}");
    }
    // A name generated by a later generation than its city block has reached.
    let late = "{\"id\":\"block-g4-0\",\"status\":\"generated\",\"name\":\"Back Row\",\"of\":[\"house\"]}\n";
    assert_eq!(
        error_all(with_all("generated/names.jsonl", late)),
        "generated/names.jsonl line 1: `block-g4-0`: it is from generation 4 of the city block \
         `block`, whose latest generation is 3"
    );
}

#[test]
fn the_name_index_looks_up_a_feature_by_its_identifier() {
    let layers = load_all(all_files()).unwrap();
    let names = layers.names();
    assert_eq!(names.get("lane"), Some("Mill Lane"));
    assert_eq!(names.get("canal"), Some("Mill Lane"));
    assert_eq!(names.get("village"), Some("Ashby \"the Less\""));
    assert_eq!(names.get("cut"), Some("Ashby \"the Less\""));
    assert_eq!(names.get("block-g3-1"), Some("Back Row"));
    assert_eq!(names.get("house"), None);
    let named: Vec<&str> = names.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(named, ["block-g3-1", "canal", "cut", "lane", "village"]);

    // A feature removed from the place has no name.
    let mut layers = layers;
    layers.physical.streets.segments.remove_id("canal");
    assert_eq!(layers.names().get("canal"), None);
}

#[test]
fn every_layer_beneath_the_gazetteer_can_be_named() {
    let ids = [
        ("town", "districts"),
        ("platform", "terraces"),
        ("spot", "spot-heights"),
        ("bank", "breaklines"),
        ("pond", "water"),
        ("wall", "fortifications"),
        ("a", "street-nodes"),
        ("lane", "street-segments"),
        ("block", "city-blocks"),
        ("plot", "parcels"),
        ("house", "structures"),
        ("village", "rural-units"),
        ("landing", "gateways"),
        ("track", "route-legs"),
        ("village-route", "routes"),
        ("cut", "channels"),
        ("lowland", "tracts"),
        ("attic", "dwellings"),
        ("guild", "actors"),
        ("garrison", "households"),
        ("lady", "persons"),
        ("freehold", "holdings"),
        ("smithy", "establishments"),
    ];
    let of: Vec<String> = ids.iter().map(|(id, _)| format!("\"{id}\"")).collect();
    let text = format!(
        "{{\"id\":\"everything\",\"status\":\"canon\",\"name\":\"All\",\"of\":[{}]}}\n",
        of.join(",")
    );
    let mut files = with_all("authored/names.jsonl", &text);
    files.remove("generated/names.jsonl");
    let mut layers = load_all(files.clone()).unwrap();
    let entry = layers.gazetteer.handle("everything").unwrap();
    let (_, entry) = layers.gazetteer.get(entry).unwrap();
    for (named, (id, layer)) in entry.of.iter().zip(ids) {
        assert_eq!(named.layer(), layer);
        assert_eq!(named.id(layers.beneath()).unwrap().as_str(), id);
    }
    // Reordering every table keeps every name on its feature.
    layers.reorder().unwrap();
    assert_same_files(&save_all(&layers).unwrap(), &files);
}

#[test]
fn saving_an_upper_layer_checks_its_references() {
    type Remove = fn(&mut Layers);
    let cases: [(Remove, &str); 6] = [
        (
            |layers| {
                layers.region.rural_units.remove_id("hamlet");
            },
            "`cut`: it refers to a rural unit that is not in the place",
        ),
        (
            |layers| {
                layers.region.gateways.remove_id("landing");
            },
            "`village-route`: it refers to a gateway that is not in the place",
        ),
        (
            |layers| {
                layers.region.route_legs.remove_id("river-leg");
            },
            "`village-route`: it refers to a route leg that is not in the place",
        ),
        (
            |layers| {
                layers.region.channels.remove_id("head");
            },
            "`cut`: it refers to a channel that is not in the place",
        ),
        (
            |layers| {
                layers.physical.water.remove_id("pond");
            },
            "`brook`: it refers to a feature of water that is not in the place",
        ),
        (
            |layers| {
                layers.physical.structures.remove_id("block-g3-1");
            },
            "`block-g3-2`: it names a feature of the `structures` layer that is not in the place",
        ),
    ];
    for (remove, expected) in cases {
        let mut layers = load_all(all_files()).unwrap();
        remove(&mut layers);
        let error = save_all(&layers).unwrap_err().to_string();
        assert_eq!(error, expected);
        assert!(layers.reorder().is_err(), "{expected}");
    }

    // Removing the gateway's street node is found in the region, once the physical layers that
    // refer to it no longer do.
    let mut layers = load_all(all_files()).unwrap();
    layers.physical.streets.segments.remove_id("lane");
    layers.physical.streets.segments.remove_id("canal");
    layers.physical.cadastre.parcels.remove_id("plot");
    layers.physical.structures.remove_id("house");
    layers.physical.streets.nodes.remove_id("a");
    let error = save_all(&layers).unwrap_err().to_string();
    assert_eq!(
        error,
        "`landing`: it refers to a street node that is not in the place"
    );
}

#[test]
fn saving_the_gazetteer_refuses_a_feature_named_twice() {
    let mut layers = load_all(all_files()).unwrap();
    let gazetteer = &mut layers.gazetteer;
    let lane = gazetteer.handle("lane-name").unwrap();
    let (frame, row) = gazetteer.get(lane).unwrap();
    let village = gazetteer.handle("village-name").unwrap();
    let (village_frame, mut village_row) = gazetteer.get(village).unwrap();
    village_row.of.push(row.of[0]);
    gazetteer.set(village, (village_frame, village_row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`village-name`: the feature `lane` is already named by `lane-name`"
    );
    let mut twice = row.clone();
    twice.of.push(row.of[0]);
    let mut layers = load_all(all_files()).unwrap();
    layers.gazetteer.set(lane, (frame, twice));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`lane-name`: it names the feature `lane` twice"
    );
}

#[test]
fn saving_the_gazetteer_refuses_an_empty_name() {
    let mut layers = load_all(all_files()).unwrap();
    let lane = layers.gazetteer.handle("lane-name").unwrap();
    let (frame, mut row) = layers.gazetteer.get(lane).unwrap();
    row.name.clear();
    layers.gazetteer.set(lane, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`lane-name`: its name is empty"
    );
}

#[test]
fn saving_the_gazetteer_refuses_an_entry_that_names_no_feature() {
    let mut layers = load_all(all_files()).unwrap();
    let lane = layers.gazetteer.handle("lane-name").unwrap();
    let (frame, mut row) = layers.gazetteer.get(lane).unwrap();
    row.of.clear();
    layers.gazetteer.set(lane, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`lane-name`: it names no feature"
    );
}

#[test]
fn a_finish_is_given_once_with_a_factor_of_at_most_a_thousand() {
    let line = |id: &str, finish: &str, factor: u32| {
        format!(
            "{{\"id\":\"{id}\",\"status\":\"canon\",\"finish\":\"{finish}\",\"factor\":{factor}}}\n"
        )
    };
    let file = "authored/finishes.jsonl";
    let most = with_all(file, &line("ochre", "ochre", 1000));
    assert_same_files(&save_all(&load_all(most.clone()).unwrap()).unwrap(), &most);
    assert_eq!(
        error_all(with_all(file, &line("ochre", "ochre", 1001))),
        "authored/finishes.jsonl line 1: `ochre`: its factor is 1001, and the most is 1000"
    );
    let twice = line("less-ochre", "ochre", 0) + &line("more-ochre", "ochre", 250);
    assert_eq!(
        error_all(with_all(file, &twice)),
        "authored/finishes.jsonl line 2: `more-ochre`: the finish `ochre` is already given by \
         `less-ochre`"
    );
    let negative = "{\"id\":\"ochre\",\"status\":\"canon\",\"finish\":\"ochre\",\"factor\":-1}\n";
    let error = error_all(with_all(file, negative));
    assert!(error.contains("-1"), "{error}");

    // The gazetteer lies beneath the finishes, so it can't name one.
    let named =
        "{\"id\":\"a-name\",\"status\":\"canon\",\"name\":\"Ochre\",\"of\":[\"finish-ochre\"]}\n";
    let error = error_all(with_all("authored/names.jsonl", named));
    assert!(
        error.ends_with("there is no feature `finish-ochre`"),
        "{error}"
    );
}

#[test]
fn saving_the_finishes_checks_what_loading_checks() {
    let edited = |edit: fn(&mut finishes::FinishRow)| {
        let mut layers = load_all(all_files()).unwrap();
        let handle = layers.finishes.handle("finish-white").unwrap();
        let (frame, mut row) = layers.finishes.get(handle).unwrap();
        edit(&mut row);
        layers.finishes.set(handle, (frame, row));
        save_all(&layers).unwrap_err().to_string()
    };
    assert_eq!(
        edited(|row| row.factor = 1001),
        "`finish-white`: its factor is 1001, and the most is 1000"
    );
    assert_eq!(
        edited(|row| row.finish = Id::new("ochre").unwrap()),
        "`finish-white`: the finish `ochre` is already given by `finish-ochre`"
    );
}

#[test]
fn reordering_rewrites_every_reference_of_the_upper_layers() {
    let mut layers = load_all(all_files()).unwrap();
    // Free and refill slots in the tables the upper layers refer to, so that rows move.
    let nodes = &mut layers.physical.streets.nodes;
    let a = nodes.get(nodes.handle("a").unwrap()).unwrap();
    nodes.remove_id("a");
    let a = nodes.insert(Id::new("a").unwrap(), a).unwrap();
    let segments = &mut layers.physical.streets.segments;
    let lane = segments.handle("lane").unwrap();
    let (frame, mut row) = segments.get(lane).unwrap();
    row.from = a;
    segments.set(lane, (frame, row));
    let canal = segments.handle("canal").unwrap();
    let (frame, mut row) = segments.get(canal).unwrap();
    row.to = a;
    segments.set(canal, (frame, row));
    let gateways = &mut layers.region.gateways;
    let landing = gateways.handle("landing").unwrap();
    let (frame, mut row) = gateways.get(landing).unwrap();
    row.node = a;
    gateways.set(landing, (frame, row));

    let units = &mut layers.region.rural_units;
    let hamlet = units.get(units.handle("hamlet").unwrap()).unwrap();
    units.remove_id("hamlet");
    let hamlet = units.insert(Id::new("hamlet").unwrap(), hamlet).unwrap();
    let channels = &mut layers.region.channels;
    let cut = channels.handle("cut").unwrap();
    let (frame, mut row) = channels.get(cut).unwrap();
    row.waters[1] = hamlet;
    channels.set(cut, (frame, row));

    let legs = &mut layers.region.route_legs;
    let track = legs.get(legs.handle("track").unwrap()).unwrap();
    legs.remove_id("track");
    let track = legs.insert(Id::new("track").unwrap(), track).unwrap();
    let routes = &mut layers.region.routes;
    let route = routes.handle("village-route").unwrap();
    let (frame, mut row) = routes.get(route).unwrap();
    row.legs[0] = track;
    routes.set(route, (frame, row));

    let tracts = &mut layers.region.tracts;
    let lowland = tracts.handle("lowland").unwrap();
    let (frame, mut row) = tracts.get(lowland).unwrap();
    row.rural_units[0] = hamlet;
    row.route_legs[0] = track;
    row.protected_by[0] = super::region::TractWork::RouteLeg(track);
    tracts.set(lowland, (frame, row));

    layers.gazetteer.remove_id("lane-name");

    let finishes = &mut layers.finishes;
    let ochre = finishes
        .get(finishes.handle("finish-ochre").unwrap())
        .unwrap();
    finishes.remove_id("finish-ochre");
    finishes
        .insert(Id::new("later").unwrap(), ochre.clone())
        .unwrap();
    finishes
        .insert(Id::new("finish-ochre").unwrap(), ochre)
        .unwrap();
    finishes.remove_id("later");

    layers.reorder().unwrap();
    let mut expected = all_files();
    expected.insert(
        "authored/names.jsonl".to_owned(),
        files(&UPPER)["authored/names.jsonl"]
            .split(|&b| b == b'\n')
            .nth(1)
            .map(|line| [line, b"\n"].concat())
            .unwrap(),
    );
    assert_same_files(&save_all(&layers).unwrap(), &expected);
    // Every row is in identifier order, in slots from 0.
    let track = layers.region.route_legs.handle("track").unwrap();
    assert_eq!(track.slot(), 1);
    let ochre = layers.finishes.handle("finish-ochre").unwrap();
    assert_eq!(ochre.slot(), 0);
    let route = layers.region.routes.handle("village-route").unwrap();
    let (_, route) = layers.region.routes.get(route).unwrap();
    assert_eq!(route.legs[0], track);
}

#[test]
fn an_unresolvable_reference_of_a_dwelling_or_an_actor_names_the_feature_that_makes_it() {
    let cases = [
        (
            "authored/dwellings.jsonl",
            "{\"id\":\"attic\",\"status\":\"canon\",\"structure\":\"plot\",\"share\":\"room\",\"floor_area\":12}\n",
            "authored/dwellings.jsonl line 1: `attic`: there is no structure `plot`",
        ),
        (
            "authored/actors.jsonl",
            "{\"id\":\"guild\",\"status\":\"canon\",\"kind\":\"guild\",\"overlord\":\"king\"}\n",
            "authored/actors.jsonl line 1: `guild`: there is no corporate actor `king`",
        ),
        (
            "authored/actors.jsonl",
            "{\"id\":\"guild\",\"status\":\"canon\",\"kind\":\"guild\",\"overlord\":\"guild\"}\n",
            "authored/actors.jsonl line 1: `guild`: it names itself in `overlord`",
        ),
        (
            "authored/actors.jsonl",
            "{\"id\":\"guild\",\"status\":\"canon\",\"kind\":\"guild\",\"jurisdiction\":[\"house\"]}\n",
            "authored/actors.jsonl line 1: `guild`: there is no district, city block, rural unit, \
             gateway or route leg `house`",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"garrison\",\"status\":\"canon\",\"kind\":\"garrison\",\"keeper\":\"ward\"}\n",
            "authored/households.jsonl line 1: `garrison`: there is no corporate actor `ward`",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"family\",\"status\":\"canon\",\"family_of\":\"guild-hall\"}\n",
            "authored/households.jsonl line 1: `family`: there is no corporate actor `guild-hall`",
        ),
        (
            "authored/persons.jsonl",
            "{\"id\":\"lady\",\"status\":\"canon\",\"household\":\"lord\",\"sex\":\"female\"}\n",
            "authored/persons.jsonl line 1: `lady`: there is no household `lord`",
        ),
    ];
    for (file, text, expected) in cases {
        assert_eq!(error_all(with_all(file, text)), expected, "{file}");
    }
}

#[test]
fn actors_households_and_persons_check_their_records() {
    let cases = [
        (
            "authored/actors.jsonl",
            "{\"id\":\"lord\",\"status\":\"canon\",\"kind\":\"lord\",\"jurisdiction\":[\"ward\",\"block\",\"ward\"]}\n",
            "`lord`: it gives the place `ward` twice",
        ),
        (
            "authored/actors.jsonl",
            "{\"id\":\"lord\",\"status\":\"canon\",\"kind\":\"lord\",\"authorised\":true}\n",
            "`lord`: it is authorised, and it has no overlord to authorise it",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"garrison\",\"status\":\"canon\",\"kind\":\"garrison\",\"class\":\"noble\"}\n",
            "`garrison`: an institutional household has no class",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"garrison\",\"status\":\"canon\",\"kind\":\"garrison\",\"family_of\":\"lord\"}\n",
            "`garrison`: an institutional household is not an actor's family household",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"family\",\"status\":\"canon\",\"keeper\":\"lord\"}\n",
            "`family`: only an institutional household has a keeper",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"family\",\"status\":\"canon\",\"size\":0}\n",
            "`family`: a household has at least one member",
        ),
        (
            "authored/persons.jsonl",
            "{\"id\":\"lady\",\"status\":\"canon\",\"household\":\"family\",\"sex\":\"female\",\"statuses\":[{\"dimension\":\"rank\",\"status\":\"noble\"},{\"dimension\":\"rank\",\"status\":\"gentle\"}]}\n",
            "`lady`: it gives the dimension `rank` twice",
        ),
        (
            "authored/persons.jsonl",
            "{\"id\":\"heir\",\"status\":\"canon\",\"household\":\"family\",\"head\":true,\"sex\":\"male\"}\n{\"id\":\"lady\",\"status\":\"canon\",\"household\":\"family\",\"head\":true,\"sex\":\"female\"}\n",
            "`lady`: the household `family` is already headed by `heir`",
        ),
        (
            "authored/persons.jsonl",
            "{\"id\":\"lady\",\"status\":\"canon\",\"household\":\"family\",\"head\":true,\"relation\":\"kin\",\"sex\":\"female\"}\n",
            "`lady`: the head of a household has no `relation`",
        ),
        (
            "authored/persons.jsonl",
            "{\"id\":\"lady\",\"status\":\"canon\",\"household\":\"garrison\",\"relation\":\"kin\",\"sex\":\"female\"}\n",
            "`lady`: a member of an institutional household is only a dependant",
        ),
    ];
    for (file, text, expected) in cases {
        let error = error_all(with_all(file, text));
        assert!(error.ends_with(expected), "{error}");
    }
    // A sex other than the two, and a household with a field of neither kind.
    for (file, text) in [
        (
            "authored/persons.jsonl",
            "{\"id\":\"lady\",\"status\":\"canon\",\"household\":\"family\",\"sex\":\"f\"}\n",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"family\",\"status\":\"canon\",\"members\":3}\n",
        ),
    ] {
        assert!(error_all(with_all(file, text)).starts_with(&format!("{file} line 1: ")));
    }
}

#[test]
fn a_generated_dwelling_is_bounded_by_its_city_blocks_generation() {
    let late = concat!(
        "{\"id\":\"block-g3-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[[70,0],[90,0],[90,40]]}\n",
        "{\"id\":\"block-g3-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"block-g3-0\",\"kind\":\"shed\",\"height\":200,\"footprint\":[[72,2],[80,2],[80,10]]}\n",
        "{\"id\":\"block-g4-0\",\"layer\":\"dwellings\",\"status\":\"generated\",\"structure\":\"house\",\"share\":\"bed\",\"floor_area\":4}\n",
    );
    assert_eq!(
        error_all(with_all("generated/blocks/block.jsonl", late)),
        "generated/blocks/block.jsonl line 3: `block-g4-0`: it is from generation 4 of the city \
         block `block`, whose latest generation is 3"
    );
}

#[test]
fn saving_a_dwelling_or_an_actor_checks_its_references() {
    type Remove = fn(&mut Layers);
    let cases: [(Remove, &str); 4] = [
        (
            |layers| {
                layers.region.tracts.remove_id("lowland");
                layers.physical.structures.remove_id("house");
            },
            "`attic`: it refers to a structure that is not in the place",
        ),
        (
            |layers| {
                layers.physical.districts.remove_id("ward");
            },
            "`guild`: it refers to a district that is not in the place",
        ),
        (
            |layers| {
                layers.actors.actors.remove_id("lord");
            },
            "`guild`: it refers to a corporate actor that is not in the place",
        ),
        (
            |layers| {
                layers.actors.households.remove_id("family");
            },
            "`heir`: it refers to a household that is not in the place",
        ),
    ];
    for (remove, expected) in cases {
        let mut layers = load_all(all_files()).unwrap();
        remove(&mut layers);
        let error = save_all(&layers).unwrap_err().to_string();
        assert_eq!(error, expected);
        assert!(layers.reorder().is_err(), "{expected}");
    }
}

#[test]
fn saving_households_and_persons_checks_what_loading_checks() {
    let mut layers = load_all(all_files()).unwrap();
    let households = &mut layers.actors.households;
    let garrison = households.handle("garrison").unwrap();
    let (frame, mut row) = households.get(garrison).unwrap();
    row.class = Some(Id::new("noble").unwrap());
    households.set(garrison, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`garrison`: an institutional household has no class"
    );

    let mut layers = load_all(all_files()).unwrap();
    let persons = &mut layers.actors.persons;
    let heir = persons.handle("heir").unwrap();
    let (frame, mut row) = persons.get(heir).unwrap();
    row.head = true;
    row.relation = None;
    persons.set(heir, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`lady`: the household `family` is already headed by `heir`"
    );

    let mut layers = load_all(all_files()).unwrap();
    let actors = &mut layers.actors.actors;
    let guild = actors.handle("guild").unwrap();
    let (frame, mut row) = actors.get(guild).unwrap();
    row.jurisdiction.push(row.jurisdiction[0]);
    actors.set(guild, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`guild`: it gives the place `ward` twice"
    );
}

#[test]
fn reordering_rewrites_every_reference_of_dwellings_and_actors() {
    let mut layers = load_all(all_files()).unwrap();
    // Free and refill a slot of each table that dwellings, actors, households and persons refer
    // to, and point the references at the refilled rows, so that rows move.
    let structures = &mut layers.physical.structures;
    let house = structures.get(structures.handle("house").unwrap()).unwrap();
    structures.remove_id("house");
    let house = structures.insert(Id::new("house").unwrap(), house).unwrap();
    let tracts = &mut layers.region.tracts;
    let lowland = tracts.handle("lowland").unwrap();
    let (frame, mut row) = tracts.get(lowland).unwrap();
    row.flooded_by[1] = super::region::TractWork::Structure(house);
    tracts.set(lowland, (frame, row));
    let dwellings = &mut layers.dwellings;
    for id in ["attic", "block-g3-3"] {
        let dwelling = dwellings.handle(id).unwrap();
        let (frame, mut row) = dwellings.get(dwelling).unwrap();
        row.structure = house;
        dwellings.set(dwelling, (frame, row));
    }

    let districts = &mut layers.physical.districts;
    let ward = districts.get(districts.handle("ward").unwrap()).unwrap();
    districts.remove_id("ward");
    let ward = districts.insert(Id::new("ward").unwrap(), ward).unwrap();

    let actors = &mut layers.actors.actors;
    let lord = actors.get(actors.handle("lord").unwrap()).unwrap();
    actors.remove_id("lord");
    let lord = actors.insert(Id::new("lord").unwrap(), lord).unwrap();
    let guild = actors.handle("guild").unwrap();
    let (frame, mut row) = actors.get(guild).unwrap();
    row.overlord = Some(lord);
    row.jurisdiction[0] = actors::Place::District(ward);
    actors.set(guild, (frame, row));

    let households = &mut layers.actors.households;
    let family = households
        .get(households.handle("family").unwrap())
        .unwrap();
    households.remove_id("family");
    let family = households
        .insert(Id::new("family").unwrap(), family)
        .unwrap();
    for id in ["family", "garrison"] {
        let household = households.handle(id).unwrap();
        let (frame, mut row) = households.get(household).unwrap();
        row.keeper = row.keeper.map(|_| lord);
        row.family_of = row.family_of.map(|_| lord);
        households.set(household, (frame, row));
    }
    let persons = &mut layers.actors.persons;
    for id in ["heir", "lady"] {
        let person = persons.handle(id).unwrap();
        let (frame, mut row) = persons.get(person).unwrap();
        row.household = family;
        persons.set(person, (frame, row));
    }
    let holdings = &mut layers.holdings;
    for (id, holder) in [
        ("attic-let", holdings::Party::Household(family)),
        ("freehold", holdings::Party::Actor(lord)),
    ] {
        let holding = holdings.handle(id).unwrap();
        let (frame, mut row) = holdings.get(holding).unwrap();
        row.holder = holdings::Holder::Party(holder);
        holdings.set(holding, (frame, row));
    }
    let establishments = &mut layers.establishments;
    for id in ["smithy", "block-g3-6"] {
        let establishment = establishments.handle(id).unwrap();
        let (frame, mut row) = establishments.get(establishment).unwrap();
        row.premises = establishments::Premises::Structure(house);
        establishments.set(establishment, (frame, row));
    }

    layers.reorder().unwrap();
    assert_same_files(&save_all(&layers).unwrap(), &all_files());
    // Every row is in identifier order, in slots from 0.
    let lord = layers.actors.actors.handle("lord").unwrap();
    assert_eq!(lord.slot(), 2);
    let guild = layers.actors.actors.handle("guild").unwrap();
    let (_, guild) = layers.actors.actors.get(guild).unwrap();
    assert_eq!(guild.overlord, Some(lord));
    assert!(guild.authorised);
    let family = layers.actors.households.handle("family").unwrap();
    assert_eq!(family.slot(), 0);
}

/// The parcels of [`CANONICAL`] with `plot` moved to the city block `empty`.
const PLOT_IN_EMPTY: &str = "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"empty\",\"ring\":[[50,0],[70,0],[70,40]]}\n";

#[test]
fn a_generated_structure_lies_in_the_city_block_that_generated_it() {
    let mut files = with("authored/parcels.jsonl", PLOT_IN_EMPTY);
    files.insert(
        "generated/blocks/block.jsonl".to_owned(),
        concat!(
            "{\"id\":\"block-g3-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[[70,0],[90,0],[90,40]]}\n",
            "{\"id\":\"block-g3-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"plot\",\"kind\":\"shed\",\"height\":200,\"footprint\":[[72,2],[80,2],[80,10]]}\n",
        )
        .as_bytes()
        .to_vec(),
    );
    assert_eq!(
        error(files),
        "generated/blocks/block.jsonl line 2: `block-g3-1`: it was generated by the city block \
         `block` but lies in `empty`"
    );

    let mut layers = load(with("authored/parcels.jsonl", PLOT_IN_EMPTY)).unwrap();
    let plot = layers.cadastre.parcels.handle("plot").unwrap();
    let structures = &mut layers.structures;
    let shed = structures.handle("block-g3-1").unwrap();
    let (frame, mut row) = structures.get(shed).unwrap();
    row.parcel = plot;
    structures.set(shed, (frame, row));
    assert_eq!(
        save_error(&layers),
        "`block-g3-1`: it was generated by the city block `block` but lies in `empty`"
    );
}

#[test]
fn a_generated_dwelling_lies_in_the_city_block_that_generated_it() {
    // The dwelling `block-g3-3` is in the structure `house`, on the parcel `plot`.
    assert_eq!(
        error_all(with_all("authored/parcels.jsonl", PLOT_IN_EMPTY)),
        "generated/blocks/block.jsonl line 3: `block-g3-3`: it was generated by the city block \
         `block` but lies in `empty`"
    );

    let mut layers = load_all(all_files()).unwrap();
    let empty = layers
        .physical
        .cadastre
        .city_blocks
        .handle("empty")
        .unwrap();
    let parcels = &mut layers.physical.cadastre.parcels;
    let plot = parcels.handle("plot").unwrap();
    let (frame, mut row) = parcels.get(plot).unwrap();
    row.city_block = empty;
    parcels.set(plot, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`block-g3-3`: it was generated by the city block `block` but lies in `empty`"
    );
}

#[test]
fn saving_an_actor_that_answers_to_itself_is_refused() {
    let mut layers = load_all(all_files()).unwrap();
    let actors = &mut layers.actors.actors;
    let guild = actors.handle("guild").unwrap();
    let (frame, mut row) = actors.get(guild).unwrap();
    row.overlord = Some(guild);
    actors.set(guild, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`guild`: it names itself in `overlord`"
    );
}

#[test]
fn an_unresolvable_reference_of_a_holding_or_an_establishment_names_the_feature_that_makes_it() {
    let holdings = "authored/holdings.jsonl";
    let establishments = "authored/establishments.jsonl";
    let cases = [
        (
            holdings,
            "{\"id\":\"freehold\",\"status\":\"canon\",\"parcel\":\"house\",\"tenure\":\"freehold\",\"holder\":\"lord\"}\n",
            "`freehold`: there is no parcel `house`",
        ),
        (
            holdings,
            "{\"id\":\"freehold\",\"status\":\"canon\",\"dwelling\":\"cellar\",\"tenure\":\"freehold\",\"holder\":\"lord\"}\n",
            "`freehold`: there is no dwelling `cellar`",
        ),
        (
            holdings,
            "{\"id\":\"freehold\",\"status\":\"canon\",\"rural_unit\":\"town\",\"tenure\":\"freehold\",\"holder\":\"lord\"}\n",
            "`freehold`: there is no rural unit `town`",
        ),
        (
            holdings,
            "{\"id\":\"freehold\",\"status\":\"canon\",\"parcel\":\"plot\",\"tenure\":\"freehold\",\"held_of\":\"manor\",\"holder\":\"lord\"}\n",
            "`freehold`: there is no holding `manor`",
        ),
        (
            holdings,
            "{\"id\":\"freehold\",\"status\":\"canon\",\"parcel\":\"plot\",\"tenure\":\"freehold\",\"held_of\":\"freehold\",\"holder\":\"lord\"}\n",
            "`freehold`: it names itself in `held_of`",
        ),
        (
            holdings,
            "{\"id\":\"freehold\",\"status\":\"canon\",\"parcel\":\"plot\",\"tenure\":\"freehold\",\"holder\":\"heir\"}\n",
            "`freehold`: there is no corporate actor or household `heir`",
        ),
        (
            establishments,
            "{\"id\":\"smithy\",\"status\":\"canon\",\"kind\":\"smithy\",\"structure\":\"plot\",\"operator\":\"guild\"}\n",
            "`smithy`: there is no structure `plot`",
        ),
        (
            establishments,
            "{\"id\":\"smithy\",\"status\":\"canon\",\"kind\":\"smithy\",\"parcel\":\"house\",\"operator\":\"guild\"}\n",
            "`smithy`: there is no parcel `house`",
        ),
        (
            establishments,
            "{\"id\":\"smithy\",\"status\":\"canon\",\"kind\":\"smithy\",\"structure\":\"house\",\"operator\":\"lady\"}\n",
            "`smithy`: there is no corporate actor or household `lady`",
        ),
    ];
    for (file, text, expected) in cases {
        let error = error_all(with_all(file, text));
        assert_eq!(error, format!("{file} line 1: {expected}"));
    }
}

#[test]
fn holdings_and_establishments_check_their_records() {
    let holding = |fields: &str| {
        format!("{{\"id\":\"freehold\",\"status\":\"canon\",{fields},\"tenure\":\"freehold\"}}\n")
    };
    let holdings = [
        (
            holding("\"holder\":\"lord\""),
            "a holding holds exactly one of a `parcel`, a `dwelling` and a `rural_unit`",
        ),
        (
            holding("\"parcel\":\"plot\",\"dwelling\":\"attic\",\"holder\":\"lord\""),
            "a holding holds exactly one of a `parcel`, a `dwelling` and a `rural_unit`",
        ),
        (
            holding("\"parcel\":\"plot\",\"number\":2,\"holder\":\"lord\""),
            "only a holding in a rural unit gives a `land`, an `area` or a `number`",
        ),
        (
            holding("\"rural_unit\":\"village\",\"land\":\"wood\",\"holder\":\"lord\""),
            "a holding of land gives both its `land` and its `area`",
        ),
        (
            holding("\"rural_unit\":\"village\",\"area\":5,\"holder\":\"lord\""),
            "a holding of land gives both its `land` and its `area`",
        ),
        (
            holding("\"rural_unit\":\"village\",\"number\":3,\"holder\":\"lord\""),
            "only a holding of land gives a `number`",
        ),
        (
            holding(
                "\"rural_unit\":\"village\",\"land\":\"wood\",\"area\":5,\"number\":0,\"holder\":\"lord\"",
            ),
            "a holding of land stands for at least one holding",
        ),
        (
            holding("\"parcel\":\"plot\""),
            "a holding gives exactly one of a `holder` and an `owner_kind`",
        ),
        (
            holding("\"parcel\":\"plot\",\"holder\":\"lord\",\"owner_kind\":\"landlord\""),
            "a holding gives exactly one of a `holder` and an `owner_kind`",
        ),
        (
            holding("\"parcel\":\"plot\",\"holder\":\"lord\",\"class\":\"serf\""),
            "only an open holding gives a `class`",
        ),
    ];
    for (text, expected) in holdings {
        let error = error_all(with_all("authored/holdings.jsonl", &text));
        assert_eq!(
            error,
            format!("authored/holdings.jsonl line 1: `freehold`: {expected}")
        );
    }
    let establishment = |fields: &str| {
        format!("{{\"id\":\"smithy\",\"status\":\"canon\",\"kind\":\"smithy\",{fields}}}\n")
    };
    let premises = "an establishment is in exactly one of a `structure` and a `parcel`";
    let operator = "an establishment gives an `operator`, or the `tenure` and `owner_kind` of an \
                    open operator, and not both";
    let establishments = [
        (establishment("\"operator\":\"guild\""), premises),
        (
            establishment("\"structure\":\"house\",\"parcel\":\"plot\",\"operator\":\"guild\""),
            premises,
        ),
        (establishment("\"structure\":\"house\""), operator),
        (
            establishment("\"structure\":\"house\",\"tenure\":\"lease\""),
            operator,
        ),
        (
            establishment(
                "\"structure\":\"house\",\"operator\":\"guild\",\"tenure\":\"lease\",\"owner_kind\":\"landlord\"",
            ),
            operator,
        ),
    ];
    for (text, expected) in establishments {
        let error = error_all(with_all("authored/establishments.jsonl", &text));
        assert_eq!(
            error,
            format!("authored/establishments.jsonl line 1: `smithy`: {expected}")
        );
    }
    // A number given as 1 is the default, and is not saved.
    let one = "{\"id\":\"freehold\",\"status\":\"canon\",\"rural_unit\":\"village\",\"land\":\"wood\",\"area\":5,\"number\":1,\"tenure\":\"freehold\",\"owner_kind\":\"landlord\"}\n";
    let layers = load_all(with_all("authored/holdings.jsonl", one)).unwrap();
    let saved = save_all(&layers).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&saved["authored/holdings.jsonl"]),
        one.replace(",\"number\":1", "")
    );
}

#[test]
fn a_generated_establishment_lies_in_the_city_block_that_generated_it() {
    // The establishment `block-g3-6` is in the structure `house`, on the parcel `plot`.
    let mut files = with_all("authored/parcels.jsonl", PLOT_IN_EMPTY);
    files.insert(
        "generated/blocks/block.jsonl".to_owned(),
        concat!(
            "{\"id\":\"block-g3-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[[70,0],[90,0],[90,40]]}\n",
            "{\"id\":\"block-g3-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"block-g3-0\",\"kind\":\"shed\",\"height\":200,\"footprint\":[[72,2],[80,2],[80,10]]}\n",
            "{\"id\":\"block-g3-6\",\"layer\":\"establishments\",\"status\":\"generated\",\"kind\":\"bakery\",\"parcel\":\"plot\",\"tenure\":\"lease\",\"owner_kind\":\"owner-occupied\"}\n",
        )
        .as_bytes()
        .to_vec(),
    );
    assert_eq!(
        error_all(files),
        "generated/blocks/block.jsonl line 3: `block-g3-6`: it was generated by the city block \
         `block` but lies in `empty`"
    );

    let mut layers = load_all(all_files()).unwrap();
    layers.dwellings.remove_id("block-g3-3");
    let empty = layers
        .physical
        .cadastre
        .city_blocks
        .handle("empty")
        .unwrap();
    let parcels = &mut layers.physical.cadastre.parcels;
    let plot = parcels.handle("plot").unwrap();
    let (frame, mut row) = parcels.get(plot).unwrap();
    row.city_block = empty;
    parcels.set(plot, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`block-g3-6`: it was generated by the city block `block` but lies in `empty`"
    );
}

#[test]
fn saving_a_holding_or_an_establishment_checks_its_references() {
    type Remove = fn(&mut Layers);
    let cases: [(Remove, &str); 4] = [
        (
            |layers| {
                layers.dwellings.remove_id("attic");
            },
            "`attic-let`: it refers to a dwelling that is not in the place",
        ),
        (
            |layers| {
                layers.holdings.remove_id("freehold");
            },
            "`attic-let`: it refers to a holding that is not in the place",
        ),
        (
            |layers| {
                layers.actors.households.remove_id("garrison");
            },
            "`smithy`: it refers to a household that is not in the place",
        ),
        (
            |layers| {
                layers.region.tracts.remove_id("lowland");
                layers.physical.structures.remove_id("house");
                layers.dwellings.remove_id("attic");
                layers.dwellings.remove_id("block-g3-3");
                layers.holdings.remove_id("attic-let");
            },
            "`block-g3-6`: it refers to a structure that is not in the place",
        ),
    ];
    for (remove, expected) in cases {
        let mut layers = load_all(all_files()).unwrap();
        remove(&mut layers);
        let error = save_all(&layers).unwrap_err().to_string();
        assert_eq!(error, expected);
        assert!(layers.reorder().is_err(), "{expected}");
    }

    // A holding held of itself.
    let mut layers = load_all(all_files()).unwrap();
    let freehold = layers.holdings.handle("freehold").unwrap();
    let (frame, mut row) = layers.holdings.get(freehold).unwrap();
    row.held_of = Some(freehold);
    layers.holdings.set(freehold, (frame, row));
    assert_eq!(
        save_all(&layers).unwrap_err().to_string(),
        "`freehold`: it names itself in `held_of`"
    );
}

#[test]
fn reordering_rewrites_every_reference_of_holdings_and_establishments() {
    let mut layers = load_all(all_files()).unwrap();
    // Free and refill a slot of each table that holdings and establishments refer to, and point
    // the references at the refilled rows, so that rows move.
    let parcels = &mut layers.physical.cadastre.parcels;
    let lot = parcels.get(parcels.handle("block-g3-0").unwrap()).unwrap();
    parcels.remove_id("block-g3-0");
    let lot = parcels.insert(Id::new("block-g3-0").unwrap(), lot).unwrap();
    let structures = &mut layers.physical.structures;
    let shed = structures.handle("block-g3-1").unwrap();
    let (frame, mut row) = structures.get(shed).unwrap();
    row.parcel = lot;
    structures.set(shed, (frame, row));

    let dwellings = &mut layers.dwellings;
    let attic = dwellings.get(dwellings.handle("attic").unwrap()).unwrap();
    dwellings.remove_id("attic");
    let attic = dwellings.insert(Id::new("attic").unwrap(), attic).unwrap();

    let households = &mut layers.actors.households;
    let garrison = households
        .get(households.handle("garrison").unwrap())
        .unwrap();
    households.remove_id("garrison");
    let garrison = households
        .insert(Id::new("garrison").unwrap(), garrison)
        .unwrap();

    let holdings = &mut layers.holdings;
    let manor = holdings.get(holdings.handle("manor").unwrap()).unwrap();
    holdings.remove_id("manor");
    let manor = holdings.insert(Id::new("manor").unwrap(), manor).unwrap();
    let edit_holding =
        |holdings: &mut holdings::Holdings, id: &str, f: &dyn Fn(&mut holdings::HoldingRow)| {
            let holding = holdings.handle(id).unwrap();
            let (frame, mut row) = holdings.get(holding).unwrap();
            f(&mut row);
            holdings.set(holding, (frame, row));
        };
    edit_holding(holdings, "village-fields", &|row| row.held_of = Some(manor));
    edit_holding(holdings, "attic-let", &|row| {
        row.object = holdings::HoldingObject::Dwelling(attic);
    });
    edit_holding(holdings, "block-g3-5", &|row| {
        row.object = holdings::HoldingObject::Parcel(lot);
    });
    let establishments = &mut layers.establishments;
    let smithy = establishments.handle("smithy").unwrap();
    let (frame, mut row) = establishments.get(smithy).unwrap();
    row.operator = establishments::Operator::Party(holdings::Party::Household(garrison));
    establishments.set(smithy, (frame, row));

    layers.reorder().unwrap();
    assert_same_files(&save_all(&layers).unwrap(), &all_files());
    // Every row is in identifier order, in slots from 0.
    let manor = layers.holdings.handle("manor").unwrap();
    assert_eq!(manor.slot(), 3);
    let fields = layers.holdings.handle("village-fields").unwrap();
    let (_, fields) = layers.holdings.get(fields).unwrap();
    assert_eq!(fields.held_of, Some(manor));
}
