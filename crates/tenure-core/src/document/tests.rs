//! Tests of the layer files, loading into the place and saving.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::*;
use crate::table::Handle;

/// City blocks: a layer on the plane that the others refer to.
struct CityBlock;
/// Parcels, inside city blocks, each in a city block.
struct Parcel;
/// Structures, inside city blocks, each on a parcel.
struct Structure;
/// Streets, on the plane, with text fields to exercise escaping.
struct Street;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CityBlockRecord {
    generation: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParcelRecord {
    city_block: Id,
    area: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StructureRecord {
    parcel: Id,
    storeys: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StreetRecord {
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rank: Option<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    nodes: Vec<i64>,
}

impl Layer for CityBlock {
    const SPEC: LayerSpec = LayerSpec {
        name: "blocks",
        placement: Placement::Plane,
    };
    type Record = CityBlockRecord;
}

impl Layer for Parcel {
    const SPEC: LayerSpec = LayerSpec {
        name: "parcels",
        placement: Placement::CityBlocks,
    };
    type Record = ParcelRecord;
}

impl Layer for Structure {
    const SPEC: LayerSpec = LayerSpec {
        name: "structures",
        placement: Placement::CityBlocks,
    };
    type Record = StructureRecord;
}

impl Layer for Street {
    const SPEC: LayerSpec = LayerSpec {
        name: "streets",
        placement: Placement::Plane,
    };
    type Record = StreetRecord;
}

const LAYERS: [LayerSpec; 4] = [CityBlock::SPEC, Parcel::SPEC, Structure::SPEC, Street::SPEC];

type CityBlocks = FeatureTable<CityBlock, Vec<u32>>;
type Parcels = FeatureTable<Parcel, (Vec<Handle<CityBlock>>, Vec<u32>)>;
type Structures = FeatureTable<Structure, (Vec<Handle<Parcel>>, Vec<u8>)>;
type Streets = FeatureTable<Street, StreetColumns>;

/// Streets keep their record whole, to show a layer with columns of its own type.
#[derive(Clone, Default)]
struct StreetColumns(Vec<StreetRecord>);

impl crate::table::Columns for StreetColumns {
    type Row = StreetRecord;

    fn put(&mut self, slot: usize, row: StreetRecord) {
        if slot == self.0.len() {
            self.0.push(row);
        } else {
            self.0[slot] = row;
        }
    }

    fn row(&self, slot: usize) -> StreetRecord {
        self.0[slot].clone()
    }

    fn gather(&mut self, order: &[usize]) {
        self.0 = order.iter().map(|&slot| self.0[slot].clone()).collect();
    }
}

/// A small city in the canonical form.
fn canonical_files() -> BTreeMap<String, Vec<u8>> {
    let files = [
        (
            "authored/blocks.jsonl",
            concat!(
                "{\"id\":\"market-1\",\"status\":\"canon\",\"generation\":2}\n",
                "{\"id\":\"quay-3\",\"status\":\"placeholder\",\"generation\":0}\n",
            ),
        ),
        (
            "authored/parcels.jsonl",
            concat!(
                "{\"id\":\"guildhall\",\"status\":\"canon\",\"external\":\"plans/guildhall.pdf\",\"city_block\":\"market-1\",\"area\":900}\n",
                "{\"id\":\"market-1-g1-4\",\"status\":\"canon\",\"city_block\":\"market-1\",\"area\":120}\n",
            ),
        ),
        (
            "authored/streets.jsonl",
            concat!(
                "{\"id\":\"high-street\",\"status\":\"canon\",\"name\":\"High Street\",\"rank\":1,\"nodes\":[-3,0,17]}\n",
                "{\"id\":\"rue-saint-denis\",\"status\":\"canon\",\"external\":\"Rôle de la taille, 1292\",\"name\":\"Rue \\\"Saint\\\"-Denis\\\\\\n\\t\\u0001 ⁂\"}\n",
            ),
        ),
        (
            "generated/blocks/market-1.jsonl",
            concat!(
                "{\"id\":\"market-1-g2-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"market-1\",\"area\":200}\n",
                "{\"id\":\"market-1-g2-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"market-1-g2-0\",\"storeys\":2}\n",
                "{\"id\":\"market-1-g2-10\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"guildhall\",\"storeys\":3}\n",
                "{\"id\":\"market-1-g2-2\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"market-1\",\"area\":180}\n",
            ),
        ),
        (
            "generated/blocks/quay-3.jsonl",
            "{\"id\":\"quay-3-g1-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"quay-3\",\"area\":75}\n",
        ),
        (
            "generated/streets.jsonl",
            "{\"id\":\"market-1-g2-3\",\"status\":\"generated\",\"name\":\"Back Lane\"}\n",
        ),
    ];
    files
        .into_iter()
        .map(|(file, text)| (file.to_owned(), text.as_bytes().to_vec()))
        .collect()
}

fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

fn parse(files: impl IntoIterator<Item = (String, Vec<u8>)>) -> Result<ParsedDocument, LoadError> {
    ParsedDocument::from_files(files, &LAYERS)
}

/// One file of text.
fn one(file: &str, text: &str) -> Vec<(String, Vec<u8>)> {
    vec![(file.to_owned(), text.as_bytes().to_vec())]
}

/// The error from reading one file, as text.
fn error_of(file: &str, text: &str) -> String {
    match parse(one(file, text)) {
        Ok(_) => panic!("{file} was read without error"),
        Err(error) => error.to_string(),
    }
}

struct Place {
    city_blocks: CityBlocks,
    parcels: Parcels,
    structures: Structures,
    streets: Streets,
}

fn load(mut document: ParsedDocument) -> Result<Place, LoadError> {
    let city_blocks: CityBlocks = build_table(document.take::<CityBlock>()?, |_, record, _| {
        Ok(record.generation)
    })?;
    let parcels: Parcels = build_table(document.take::<Parcel>()?, |_, record, _| {
        let city_block = city_blocks
            .handle(&record.city_block)
            .ok_or_else(|| format!("there is no city block `{}`", record.city_block))?;
        Ok((city_block, record.area))
    })?;
    let structures: Structures = build_table(document.take::<Structure>()?, |_, record, _| {
        let parcel = parcels
            .handle(&record.parcel)
            .ok_or_else(|| format!("there is no parcel `{}`", record.parcel))?;
        Ok((parcel, record.storeys))
    })?;
    let streets: Streets = build_table(document.take::<Street>()?, |_, record, _| Ok(record))?;
    Ok(Place {
        city_blocks,
        parcels,
        structures,
        streets,
    })
}

fn save(place: &Place) -> Result<BTreeMap<String, Vec<u8>>, SaveError> {
    let mut writer = DocumentWriter::new();
    writer.add_all::<CityBlock>(table_features(&place.city_blocks, |_, generation| {
        CityBlockRecord { generation }
    }))?;
    writer.add_all::<Parcel>(table_features(&place.parcels, |_, (city_block, area)| {
        ParcelRecord {
            city_block: place.city_blocks.id(city_block).unwrap().clone(),
            area,
        }
    }))?;
    writer.add_all::<Structure>(table_features(&place.structures, |_, (parcel, storeys)| {
        StructureRecord {
            parcel: place.parcels.id(parcel).unwrap().clone(),
            storeys,
        }
    }))?;
    writer.add_all::<Street>(table_features(&place.streets, |_, record| record))?;
    writer.finish()
}

#[test]
fn a_canonical_document_round_trips_byte_for_byte() {
    let files = canonical_files();
    let place = load(parse(files.clone()).unwrap()).unwrap();
    let saved = save(&place).unwrap();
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
fn features_load_into_the_place_in_identifier_order_with_references_resolved() {
    let mut document = parse(canonical_files()).unwrap();
    assert_eq!(document.city_blocks(), [id("market-1"), id("quay-3")]);
    let parcels = document.take::<Parcel>().unwrap();
    let order: Vec<&str> = parcels.iter().map(|(_, f)| f.id.as_str()).collect();
    assert_eq!(
        order,
        [
            "guildhall",
            "market-1-g1-4",
            "market-1-g2-0",
            "market-1-g2-2",
            "quay-3-g1-0"
        ]
    );
    assert_eq!(
        parcels[2].0,
        Location {
            file: "generated/blocks/market-1.jsonl".to_owned(),
            line: 1
        }
    );
    assert!(document.take::<Parcel>().unwrap().is_empty());

    let place = load(parse(canonical_files()).unwrap()).unwrap();
    for (slot, handle) in place.parcels.iter().enumerate() {
        assert_eq!(handle.slot(), slot);
    }
    let ids: Vec<&str> = place
        .parcels
        .iter()
        .map(|h| place.parcels.id(h).unwrap().as_str())
        .collect();
    assert_eq!(ids, order);

    let guildhall = place.parcels.handle("guildhall").unwrap();
    let (frame, (city_block, area)) = place.parcels.get(guildhall).unwrap();
    assert_eq!(frame.status, Status::Canon);
    assert_eq!(frame.external.as_deref(), Some("plans/guildhall.pdf"));
    assert_eq!(
        place.city_blocks.id(city_block).unwrap().as_str(),
        "market-1"
    );
    assert_eq!(area, 900);

    let structure = place.structures.handle("market-1-g2-10").unwrap();
    let (frame, (parcel, storeys)) = place.structures.get(structure).unwrap();
    assert_eq!(
        frame,
        Frame {
            status: Status::Generated,
            external: None
        }
    );
    assert_eq!(parcel, guildhall);
    assert_eq!(storeys, 3);

    let street = place.streets.handle("market-1-g2-3").unwrap();
    assert_eq!(place.streets.get(street).unwrap().1.name, "Back Lane");
}

#[test]
fn a_reference_that_does_not_resolve_names_the_feature_file_and_line() {
    let mut files = canonical_files();
    files.insert(
        "authored/structures.jsonl".to_owned(),
        b"{\"id\":\"mill\",\"status\":\"canon\",\"parcel\":\"nowhere\",\"storeys\":1}\n".to_vec(),
    );
    let error = load(parse(files).unwrap()).err().unwrap();
    assert_eq!(
        error.to_string(),
        "authored/structures.jsonl line 1: `mill`: there is no parcel `nowhere`"
    );
}

#[test]
fn reordering_a_table_keeps_each_frame_with_its_feature() {
    let mut place = load(parse(canonical_files()).unwrap()).unwrap();
    let removed = place.streets.handle("high-street").unwrap();
    place.streets.remove(removed);
    let added = StreetRecord {
        name: "Aldgate".to_owned(),
        rank: None,
        nodes: Vec::new(),
    };
    let frame = Frame {
        status: Status::Placeholder,
        external: Some("survey 4".to_owned()),
    };
    place
        .streets
        .insert(id("aldgate"), (frame.clone(), added.clone()))
        .unwrap();
    place.streets.reorder_by_id();
    let first = place.streets.iter().next().unwrap();
    assert_eq!(place.streets.id(first).unwrap().as_str(), "aldgate");
    assert_eq!(place.streets.get(first).unwrap(), (frame, added));
    let saint_denis = place.streets.handle("rue-saint-denis").unwrap();
    assert_eq!(
        place
            .streets
            .get(saint_denis)
            .unwrap()
            .0
            .external
            .as_deref(),
        Some("Rôle de la taille, 1292")
    );
}

#[test]
fn any_json_object_on_a_line_is_read_and_written_back_in_the_canonical_form() {
    // Spaces, keys in another order, an escape that need not be one, an empty list that the
    // canonical form omits, and a CRLF line ending.
    let text = concat!(
        "{ \"name\" : \"High\\u0020Street\", \"status\": \"canon\",\t\"id\":\"zz\", ",
        "\"nodes\": [], \"rank\": 7 }\r\n"
    );
    let place = load(parse(one("authored/streets.jsonl", text)).unwrap()).unwrap();
    let saved = save(&place).unwrap();
    assert_eq!(
        String::from_utf8(saved["authored/streets.jsonl"].clone()).unwrap(),
        "{\"id\":\"zz\",\"status\":\"canon\",\"name\":\"High Street\",\"rank\":7}\n"
    );

    let unterminated = "{\"id\":\"a\",\"status\":\"canon\",\"name\":\"A\"}";
    let place = load(parse(one("authored/streets.jsonl", unterminated)).unwrap()).unwrap();
    assert_eq!(
        save(&place).unwrap()["authored/streets.jsonl"],
        format!("{unterminated}\n").into_bytes()
    );
}

#[test]
fn authored_and_generated_features_are_written_to_separate_files() {
    let mut writer = DocumentWriter::new();
    let street = |text: &str, status| Feature {
        id: id(text),
        status,
        external: None,
        record: StreetRecord {
            name: "S".to_owned(),
            rank: None,
            nodes: Vec::new(),
        },
    };
    writer.add::<Street>(&street("a", Status::Canon)).unwrap();
    writer
        .add::<Street>(&street("b", Status::Placeholder))
        .unwrap();
    writer
        .add::<Street>(&street("b-g1-0", Status::Generated))
        .unwrap();
    let parcel = |text: &str, status| Feature {
        id: id(text),
        status,
        external: None,
        record: ParcelRecord {
            city_block: id("b"),
            area: 1,
        },
    };
    writer.add::<Parcel>(&parcel("p", Status::Canon)).unwrap();
    writer
        .add::<Parcel>(&parcel("b-g1-1", Status::Generated))
        .unwrap();
    writer
        .add::<Parcel>(&parcel("c-g4-0", Status::Generated))
        .unwrap();
    let files = writer.finish().unwrap();
    let text = |file: &str| String::from_utf8(files[file].clone()).unwrap();
    assert_eq!(
        files.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "authored/parcels.jsonl",
            "authored/streets.jsonl",
            "generated/blocks/b.jsonl",
            "generated/blocks/c.jsonl",
            "generated/streets.jsonl",
        ]
    );
    assert_eq!(text("authored/streets.jsonl").lines().count(), 2);
    assert!(text("authored/streets.jsonl").contains("\"placeholder\""));
    assert_eq!(
        text("generated/blocks/b.jsonl"),
        "{\"id\":\"b-g1-1\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"b\",\"area\":1}\n"
    );
    assert_eq!(
        text("generated/streets.jsonl"),
        "{\"id\":\"b-g1-0\",\"status\":\"generated\",\"name\":\"S\"}\n"
    );
    assert_eq!(authored_file("parcels"), "authored/parcels.jsonl");
    assert_eq!(generated_file("streets"), "generated/streets.jsonl");
    assert_eq!(city_block_file("b"), "generated/blocks/b.jsonl");
}

#[test]
fn a_city_blocks_generated_features_of_every_layer_share_one_file_sorted_by_identifier() {
    let block = id("market-1");
    let mut writer = DocumentWriter::new();
    // Added out of order, and across two layers.
    for index in [10, 2, 1, 0] {
        let feature_id = Id::generated(&block, 2, index).unwrap();
        if index % 2 == 0 {
            writer
                .add::<Parcel>(&Feature {
                    id: feature_id,
                    status: Status::Generated,
                    external: None,
                    record: ParcelRecord {
                        city_block: block.clone(),
                        area: 1,
                    },
                })
                .unwrap();
        } else {
            writer
                .add::<Structure>(&Feature {
                    id: feature_id,
                    status: Status::Generated,
                    external: None,
                    record: StructureRecord {
                        parcel: id("market-1-g2-0"),
                        storeys: 1,
                    },
                })
                .unwrap();
        }
    }
    let files = writer.finish().unwrap();
    assert_eq!(files.len(), 1);
    let text = String::from_utf8(files["generated/blocks/market-1.jsonl"].clone()).unwrap();
    let ids: Vec<&str> = text
        .lines()
        .map(|line| line.split('"').nth(3).unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "market-1-g2-0",
            "market-1-g2-1",
            "market-1-g2-10",
            "market-1-g2-2"
        ]
    );
    assert!(
        text.lines()
            .nth(1)
            .unwrap()
            .contains("\"layer\":\"structures\"")
    );
}

#[test]
fn files_are_read_from_a_city_directory() {
    let root = std::env::temp_dir().join(format!("tenure-document-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (file, bytes) in canonical_files() {
        let path = root.join(&file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    // Files that are not layer files are not read.
    std::fs::write(root.join("authored/notes.txt"), "not a layer").unwrap();
    std::fs::write(root.join("generated/streets.jsonl.new"), "{").unwrap();
    std::fs::create_dir_all(root.join("authored/old.jsonl")).unwrap();
    std::fs::write(root.join("README.jsonl"), "{").unwrap();

    let place = load(ParsedDocument::read_dir(&root, &LAYERS).unwrap()).unwrap();
    assert_eq!(save(&place).unwrap(), canonical_files());

    // A directory with no layer files is a city with no features.
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let place = load(ParsedDocument::read_dir(&empty, &LAYERS).unwrap()).unwrap();
    assert!(place.parcels.is_empty() && place.streets.is_empty());

    let missing = ParsedDocument::read_dir(&root.join("missing"), &LAYERS)
        .err()
        .unwrap();
    assert_eq!(
        missing.to_string(),
        ".: cannot read: the city directory does not exist"
    );

    std::fs::write(root.join("authored/roads.jsonl"), "").unwrap();
    let unknown = ParsedDocument::read_dir(&root, &LAYERS).err().unwrap();
    assert_eq!(
        unknown.to_string(),
        "authored/roads.jsonl: there is no layer \"roads\""
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn an_empty_file_has_no_features() {
    let mut document = parse(one("authored/streets.jsonl", "")).unwrap();
    assert!(document.take::<Street>().unwrap().is_empty());
}

#[test]
fn files_out_of_place_are_rejected() {
    let cases = [
        (
            "streets.jsonl",
            "streets.jsonl: this is not where a layer file belongs",
        ),
        (
            "authored/streets.json",
            "authored/streets.json: this is not where a layer file belongs",
        ),
        (
            "other/streets.jsonl",
            "other/streets.jsonl: this is not where a layer file belongs",
        ),
        (
            "authored/roads.jsonl",
            "authored/roads.jsonl: there is no layer \"roads\"",
        ),
        (
            "generated/parcels.jsonl",
            "generated/parcels.jsonl: the layer `parcels` is inside city blocks, so its generated \
             features belong in generated/blocks/<city block>.jsonl",
        ),
        (
            "generated/blocks/Market.jsonl",
            "generated/blocks/Market.jsonl: \"Market\" is not a valid identifier: 'M' at byte 0 \
             is not a lowercase ASCII letter, a digit or a hyphen",
        ),
    ];
    for (file, message) in cases {
        assert_eq!(error_of(file, ""), message, "{file}");
    }
}

#[test]
fn lines_that_are_not_features_are_rejected_with_file_and_line() {
    const S: &str = "authored/streets.jsonl";
    let good = "{\"id\":\"a\",\"status\":\"canon\",\"name\":\"A\"}\n";
    let cases = [
        ("\n", "line 2: the line is blank"),
        (
            "[1]\n",
            "line 2: the line is not a JSON object: invalid type: sequence, expected a JSON object",
        ),
        (
            "{\"id\":\"b\",\n",
            "line 2: the line is not a JSON object: EOF while parsing a value at column 10",
        ),
        (
            "{\"id\":\"b\",\"id\":\"c\"}\n",
            "line 2: the key `id` appears twice",
        ),
        ("{\"status\":\"canon\"}\n", "line 2: `id` is missing"),
        (
            "{\"id\":7,\"status\":\"canon\"}\n",
            "line 2: `id` is not a string",
        ),
        (
            "{\"id\":\"B\",\"status\":\"canon\"}\n",
            "line 2: \"B\" is not a valid identifier: 'B' at byte 0 is not a lowercase ASCII letter, a digit or a hyphen",
        ),
        ("{\"id\":\"b\"}\n", "line 2: `status` is missing"),
        (
            "{\"id\":\"b\",\"status\":\"Canon\"}\n",
            "line 2: the status \"Canon\" is not canon, placeholder or generated",
        ),
        (
            "{\"id\":\"b\",\"status\":\"canon\",\"external\":\"\"}\n",
            "line 2: `external` is empty",
        ),
        (
            "{\"id\":\"b\",\"status\":\"canon\",\"external\":3}\n",
            "line 2: `external` is not a string",
        ),
        (
            "{\"id\":\"b\",\"layer\":\"streets\",\"status\":\"canon\"}\n",
            "line 2: `layer` belongs only in the generated file of a city block",
        ),
        (
            "{\"id\":\"b-g1-0\",\"status\":\"generated\"}\n",
            "line 2: a generated feature is in a file of authored features",
        ),
        (
            "{\"id\":\"0\",\"status\":\"canon\",\"name\":\"Z\"}\n",
            "line 2: `0` is out of order: it does not sort after `a` on the line before",
        ),
        (
            "{\"id\":\"a\",\"status\":\"canon\",\"name\":\"Z\"}\n",
            "line 2: the identifier `a` is already used at authored/streets.jsonl line 1",
        ),
    ];
    for (second, message) in cases {
        assert_eq!(
            error_of(S, &format!("{good}{second}")),
            format!("{S} {message}"),
            "{second:?}"
        );
    }

    let mut not_utf8 = good.as_bytes().to_vec();
    not_utf8.extend_from_slice(b"{\"id\":\"b\xff\"}\n");
    let error = parse(vec![(S.to_owned(), not_utf8)]).err().unwrap();
    assert_eq!(
        error.to_string(),
        format!("{S} line 2: the text is not UTF-8")
    );
}

#[test]
fn records_with_wrong_fields_are_rejected_when_their_layer_is_taken() {
    const S: &str = "authored/streets.jsonl";
    let cases = [
        (
            "{\"id\":\"a\",\"status\":\"canon\"}",
            "missing field `name`",
        ),
        (
            "{\"id\":\"a\",\"status\":\"canon\",\"name\":\"A\",\"width\":4}",
            "unknown field `width`, expected one of `name`, `rank`, `nodes`",
        ),
        (
            "{\"id\":\"a\",\"status\":\"canon\",\"name\":5}",
            "invalid type: integer `5`, expected a string",
        ),
    ];
    for (text, message) in cases {
        let mut document = parse(one(S, text)).unwrap();
        let error = document.take::<Street>().err().unwrap();
        assert_eq!(error.to_string(), format!("{S} line 1: {message}"));
    }
}

#[test]
fn generated_files_hold_only_generated_features_of_their_scope() {
    const B: &str = "generated/blocks/market-1.jsonl";
    const G: &str = "generated/streets.jsonl";
    let cases = [
        (
            G,
            "{\"id\":\"x-g1-0\",\"status\":\"canon\",\"name\":\"A\"}",
            "a feature that is not generated is in a file of generated features",
        ),
        (
            G,
            "{\"id\":\"lane\",\"status\":\"generated\",\"name\":\"A\"}",
            "the generated feature `lane` does not have a generated identifier, <scope>-g<generation>-<index>",
        ),
        (
            B,
            "{\"id\":\"market-1-g1-0\",\"status\":\"generated\"}",
            "`layer` is missing",
        ),
        (
            B,
            "{\"id\":\"market-1-g1-0\",\"layer\":\"roads\",\"status\":\"generated\"}",
            "there is no layer \"roads\"",
        ),
        (
            B,
            "{\"id\":\"market-1-g1-0\",\"layer\":\"streets\",\"status\":\"generated\"}",
            "the layer `streets` is not inside city blocks, so its generated features belong in generated/streets.jsonl",
        ),
        (
            B,
            "{\"id\":\"market-1-g1-0\",\"layer\":\"parcels\",\"status\":\"placeholder\"}",
            "a feature that is not generated is in a file of generated features",
        ),
        (
            B,
            "{\"id\":\"quay-3-g1-0\",\"layer\":\"parcels\",\"status\":\"generated\"}",
            "`quay-3-g1-0` was not generated for the city block `market-1` whose file it is in",
        ),
        (
            B,
            "{\"id\":\"market-1\",\"layer\":\"parcels\",\"status\":\"generated\"}",
            "the generated feature `market-1` does not have a generated identifier, <scope>-g<generation>-<index>",
        ),
    ];
    for (file, text, message) in cases {
        assert_eq!(
            error_of(file, text),
            format!("{file} line 1: {message}"),
            "{text}"
        );
    }
}

#[test]
fn an_identifier_used_in_two_files_or_two_layers_is_rejected_naming_both() {
    let mut files = canonical_files();
    files.insert(
        "authored/structures.jsonl".to_owned(),
        b"{\"id\":\"high-street\",\"status\":\"canon\",\"parcel\":\"guildhall\",\"storeys\":1}\n"
            .to_vec(),
    );
    assert_eq!(
        parse(files).err().unwrap().to_string(),
        "authored/structures.jsonl line 1: the identifier `high-street` is already used at \
         authored/streets.jsonl line 1"
    );

    // A generated feature adopted into the authored file but not removed from the generated one.
    let mut files = canonical_files();
    files.insert(
        "authored/parcels.jsonl".to_owned(),
        b"{\"id\":\"quay-3-g1-0\",\"status\":\"canon\",\"city_block\":\"quay-3\",\"area\":75}\n"
            .to_vec(),
    );
    assert_eq!(
        parse(files).err().unwrap(),
        LoadError::Duplicate {
            id: id("quay-3-g1-0"),
            first: Location {
                file: "authored/parcels.jsonl".to_owned(),
                line: 1
            },
            second: Location {
                file: "generated/blocks/quay-3.jsonl".to_owned(),
                line: 1
            },
        }
    );
}

/// A layer whose record is not a JSON object.
struct Bad;

impl Layer for Bad {
    const SPEC: LayerSpec = LayerSpec {
        name: "bad",
        placement: Placement::Plane,
    };
    type Record = u32;
}

/// A layer whose record cannot be serialised.
struct Unserialisable;

impl Layer for Unserialisable {
    const SPEC: LayerSpec = LayerSpec {
        name: "unserialisable",
        placement: Placement::Plane,
    };
    type Record = BTreeMap<Vec<u8>, u8>;
}

#[test]
fn features_that_cannot_be_written_are_refused() {
    let street = |text: &str, status, external: Option<&str>| Feature {
        id: id(text),
        status,
        external: external.map(str::to_owned),
        record: StreetRecord {
            name: "S".to_owned(),
            rank: None,
            nodes: Vec::new(),
        },
    };

    let mut writer = DocumentWriter::new();
    let error = writer
        .add::<Street>(&street("lane", Status::Generated, None))
        .unwrap_err();
    assert_eq!(error, SaveError::NotGeneratedForm(id("lane")));
    assert!(
        error
            .to_string()
            .starts_with("`lane`: a generated feature needs")
    );

    let error = writer
        .add::<Street>(&street("lane", Status::Canon, Some("")))
        .unwrap_err();
    assert_eq!(error.to_string(), "`lane`: the external reference is empty");

    let error = writer
        .add::<Bad>(&Feature {
            id: id("x"),
            status: Status::Canon,
            external: None,
            record: 4,
        })
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "`x`: the record serialises to 4, not a JSON object"
    );

    let error = writer
        .add::<Unserialisable>(&Feature {
            id: id("y"),
            status: Status::Canon,
            external: None,
            record: BTreeMap::from([(vec![1], 1)]),
        })
        .unwrap_err();
    assert!(matches!(error, SaveError::Record { .. }), "{error}");

    let mut writer = DocumentWriter::new();
    writer
        .add::<Street>(&street("lane", Status::Canon, None))
        .unwrap();
    writer
        .add::<Street>(&street("x-g1-0", Status::Generated, None))
        .unwrap();
    writer
        .add::<Parcel>(&Feature {
            id: id("lane"),
            status: Status::Canon,
            external: None,
            record: ParcelRecord {
                city_block: id("b"),
                area: 1,
            },
        })
        .unwrap();
    let error = writer.finish().unwrap_err();
    assert_eq!(error, SaveError::Duplicate(id("lane")));
    assert_eq!(
        error.to_string(),
        "`lane`: two features have this identifier"
    );
}

#[test]
fn statuses_are_written_in_lowercase() {
    for (status, text) in [
        (Status::Canon, "canon"),
        (Status::Placeholder, "placeholder"),
        (Status::Generated, "generated"),
    ] {
        assert_eq!(status.to_string(), text);
        assert_eq!(Status::parse(text), Some(status));
    }
    assert_eq!(Status::parse("Canon"), None);
}

#[test]
fn every_load_error_names_where_it_is() {
    let at = Location {
        file: "authored/streets.jsonl".to_owned(),
        line: 3,
    };
    let read = LoadError::Read {
        file: "authored/streets.jsonl".to_owned(),
        message: "denied".to_owned(),
    };
    assert_eq!(
        read.to_string(),
        "authored/streets.jsonl: cannot read: denied"
    );
    let line = LoadError::Line {
        at: at.clone(),
        error: LineError::Record("bad".to_owned()),
    };
    assert_eq!(line.to_string(), "authored/streets.jsonl line 3: bad");
    let record = LoadError::Record {
        at,
        id: id("lane"),
        message: "no such node".to_owned(),
    };
    assert_eq!(
        record.to_string(),
        "authored/streets.jsonl line 3: `lane`: no such node"
    );
}

/// Wall sections, each joined to the next one along the wall: a reference within the layer.
struct Wall;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WallRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next: Option<Id>,
}

impl Layer for Wall {
    const SPEC: LayerSpec = LayerSpec {
        name: "walls",
        placement: Placement::Plane,
    };
    type Record = WallRecord;
}

type Walls = FeatureTable<Wall, Vec<Option<Handle<Wall>>>>;

fn load_walls(text: &str) -> Result<Walls, LoadError> {
    let mut document =
        ParsedDocument::from_files(one("authored/walls.jsonl", text), &[Wall::SPEC]).unwrap();
    build_table(document.take::<Wall>()?, |_, record, walls| {
        record
            .next
            .map(|next| {
                walls
                    .handle(next.as_str())
                    .ok_or_else(|| format!("there is no wall `{next}`"))
            })
            .transpose()
    })
}

#[test]
fn a_feature_can_refer_to_features_of_its_own_layer_before_and_after_it() {
    // `east` refers forward to `north`, `north` back to `east`, and `south` back to `east`.
    let text = concat!(
        "{\"id\":\"east\",\"status\":\"canon\",\"next\":\"north\"}\n",
        "{\"id\":\"north\",\"status\":\"canon\",\"next\":\"east\"}\n",
        "{\"id\":\"south\",\"status\":\"canon\",\"next\":\"east\"}\n",
        "{\"id\":\"west\",\"status\":\"canon\"}\n",
    );
    let walls = load_walls(text).unwrap();
    let handle = |id: &str| walls.handle(id).unwrap();
    let next = |id: &str| walls.get(handle(id)).unwrap().1;
    assert_eq!(next("east"), Some(handle("north")));
    assert_eq!(next("north"), Some(handle("east")));
    assert_eq!(next("south"), Some(handle("east")));
    assert_eq!(next("west"), None);

    let mut writer = DocumentWriter::new();
    writer
        .add_all::<Wall>(table_features(&walls, |_, next| WallRecord {
            next: next.map(|h| walls.id(h).unwrap().clone()),
        }))
        .unwrap();
    assert_eq!(
        writer.finish().unwrap()["authored/walls.jsonl"],
        text.as_bytes()
    );
}

#[test]
fn a_reference_within_the_layer_that_does_not_resolve_names_the_feature() {
    let text = concat!(
        "{\"id\":\"east\",\"status\":\"canon\",\"next\":\"north\"}\n",
        "{\"id\":\"south\",\"status\":\"canon\"}\n",
    );
    assert_eq!(
        load_walls(text).err().unwrap().to_string(),
        "authored/walls.jsonl line 1: `east`: there is no wall `north`"
    );
}

/// A record whose field is named like a field of the envelope.
struct Clash;

#[derive(Serialize, Deserialize)]
struct ClashRecord {
    status: u8,
}

impl Layer for Clash {
    const SPEC: LayerSpec = LayerSpec {
        name: "clash",
        placement: Placement::Plane,
    };
    type Record = ClashRecord;
}

/// A record that serialises one key twice.
struct Twice;

#[derive(Deserialize)]
struct TwiceRecord;

impl Serialize for TwiceRecord {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("width", &1)?;
        map.serialize_entry("width", &2)?;
        map.end()
    }
}

impl Layer for Twice {
    const SPEC: LayerSpec = LayerSpec {
        name: "twice",
        placement: Placement::Plane,
    };
    type Record = TwiceRecord;
}

#[test]
fn a_record_that_would_write_a_line_loading_rejects_is_refused() {
    let mut writer = DocumentWriter::new();
    let error = writer
        .add::<Clash>(&Feature {
            id: id("a"),
            status: Status::Canon,
            external: None,
            record: ClashRecord { status: 1 },
        })
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "`a`: the record has the field `status`, which belongs to the envelope"
    );
    let error = writer
        .add::<Twice>(&Feature {
            id: id("b"),
            status: Status::Canon,
            external: None,
            record: TwiceRecord,
        })
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "`b`: the record has the field `width` twice"
    );
}

#[test]
fn a_generated_feature_whose_scope_would_be_a_reserved_name_is_refused() {
    let mut writer = DocumentWriter::new();
    let error = writer
        .add::<Parcel>(&Feature {
            id: id("con-g1-0"),
            status: Status::Generated,
            external: None,
            record: ParcelRecord {
                city_block: id("b"),
                area: 1,
            },
        })
        .unwrap_err();
    assert_eq!(error, SaveError::NotGeneratedForm(id("con-g1-0")));
}
