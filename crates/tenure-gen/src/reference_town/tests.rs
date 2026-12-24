mod buildings;
mod plots;
mod quarters;
mod walls;
mod ways;
mod works;

use std::path::PathBuf;

use tenure_core::document::{DocumentWriter, Id, ParsedDocument};
use tenure_core::layers::actors::{ActorRecord, HouseholdRecord, PersonRecord, PersonStatus, Sex};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::validate;

use super::*;

fn key(text: &str) -> Id {
    Id::new(text).unwrap()
}

/// A town of four blocks, one laid out along each face, with every kind of feature the builder
/// makes.
fn sample() -> Town {
    let house = Lot::new()
        .held(Tenancy::new("burgage", Holder::open("private-landlord")))
        .building(
            Building::new("house", 750)
                .depth(120)
                .dwelling(
                    Dwelling::new("floor", FloorArea::Storey)
                        .held(Tenancy::new("lease", Holder::open_to("tenant", "artisan"))),
                )
                .dwelling(Dwelling::new("floor", FloorArea::Storey))
                .establishment(Establishment::new(
                    "workshop",
                    Operator::open("lease", "private-landlord"),
                )),
        );
    let cottage = Lot::new().mark(Mark::Placeholder).building(
        Building::new("cottage", 300)
            .depth(80)
            .dwelling(Dwelling::new("house", FloorArea::SquareMetres(40))),
    );
    Town {
        mark: Mark::Canon,
        district: Some("town".into()),
        north_south: vec![
            Street::new("west-street", 0, 60, "road"),
            Street::new("middle-street", 600, 80, "road")
                .rank("main")
                .name("Middle Street"),
            Street::new("east-street", 1200, 60, "road").mark(Mark::Placeholder),
        ],
        east_west: vec![
            Street::new("south-street", 0, 60, "road"),
            Street::new("market-street", 500, 80, "road").name("Market Street"),
            Street::new("north-street", 1000, 60, "footpath"),
        ],
        blocks: vec![
            Block::new(
                "south-west",
                0,
                0,
                Layout::Row {
                    face: Face::North,
                    lots: vec![house.clone(); 6],
                },
            ),
            Block::new(
                "south-east",
                1,
                0,
                Layout::BackToBack {
                    face: Face::West,
                    depth: 250,
                    lots: vec![house.clone().width(150), house.clone(), house],
                    back: vec![cottage.clone(), cottage],
                },
            )
            .external("survey/south-east.pdf"),
            Block::new(
                "market",
                0,
                1,
                Layout::Row {
                    face: Face::South,
                    lots: vec![
                        Lot::new()
                            .id("market-place")
                            .name("Market Place")
                            .held(Tenancy::new("lease", Holder::party("town-commune")))
                            .establishment(Establishment::new(
                                "market",
                                Operator::party("town-commune"),
                            )),
                    ],
                },
            ),
            Block::new(
                "north-east",
                1,
                1,
                Layout::Row {
                    face: Face::East,
                    lots: vec![
                        Lot::new()
                            .external("plans/mercer.pdf")
                            .held(Tenancy::new("burgage", Holder::party("mercer-household")))
                            .building(
                                Building::new("great-house", 900)
                                    .name("Mercer's House")
                                    .external("plans/mercer-house.pdf")
                                    .dwelling(Dwelling::new("house", FloorArea::Storey).held(
                                        Tenancy::new("at-will", Holder::party("mercer-household")),
                                    ))
                                    .establishment(
                                        Establishment::new(
                                            "mercery",
                                            Operator::party("mercer-household"),
                                        )
                                        .mark(Mark::Placeholder),
                                    ),
                            ),
                    ],
                },
            )
            .mark(Mark::Canon),
        ],
        actors: vec![
            Authored::new(
                "town-commune",
                ActorRecord {
                    kind: key("commune"),
                    overlord: None,
                    outside: false,
                    authorised: false,
                    jurisdiction: vec![key("town")],
                },
            )
            .name("The Commune")
            .external("charters/1205.pdf"),
        ],
        households: vec![Authored::new(
            "mercer-household",
            HouseholdRecord {
                kind: None,
                keeper: None,
                family_of: None,
                class: Some(key("notable")),
                size: Some(6),
            },
        )],
        persons: vec![
            Authored::new(
                "alice-mercer",
                PersonRecord {
                    household: key("mercer-household"),
                    head: true,
                    relation: None,
                    sex: Sex::Female,
                    born: Some(1310),
                    statuses: vec![PersonStatus {
                        dimension: key("freedom"),
                        status: key("free"),
                    }],
                    occupation: Some(key("mercer")),
                },
            )
            .name("Alice Mercer"),
        ],
        ..Town::default()
    }
}

fn ruleset() -> Ruleset {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tenure-core/tests/fixtures/ruleset");
    Ruleset::read_dir(&root).unwrap()
}

/// A fresh directory for a test to write a city into.
fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("tenure-gen-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    root
}

fn text(files: &BTreeMap<String, Vec<u8>>, file: &str) -> String {
    String::from_utf8(files[file].clone()).unwrap()
}

fn description_error(town: &Town) -> String {
    match town.build() {
        Err(Error::Description(message)) => message,
        other => panic!("expected a description error, got {other:?}"),
    }
}

#[test]
fn the_sample_town_loads_and_validates_with_no_findings() {
    let layers = town_layers(&sample());
    let findings = validate(&layers, Some(&ruleset()));
    assert!(findings.is_empty(), "{findings:#?}");
}

fn town_layers(town: &Town) -> Layers {
    town.layers().unwrap()
}

#[test]
fn the_sample_town_saves_back_to_the_bytes_it_was_built_as() {
    let town = sample();
    let mut writer = DocumentWriter::new();
    town_layers(&town).save(&mut writer).unwrap();
    assert_eq!(writer.finish().unwrap(), town.build().unwrap());
}

#[test]
fn building_twice_gives_the_same_bytes() {
    assert_eq!(sample().build().unwrap(), sample().clone().build().unwrap());
}

#[test]
fn a_written_town_reads_back_as_built_and_a_rewrite_removes_what_it_lacks() {
    let root = scratch("write");
    let town = sample();
    town.write(&root).unwrap();
    let mut document = ParsedDocument::read_dir(&root, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap();
    let built = town.build().unwrap();
    for (file, bytes) in &built {
        assert_eq!(&std::fs::read(root.join(file)).unwrap(), bytes, "{file}");
    }
    // Writing again changes nothing, and a town without the actors removes their file.
    town.write(&root).unwrap();
    let mut smaller = town.clone();
    smaller.actors.clear();
    smaller.blocks[2] = Block::new(
        "market",
        0,
        1,
        Layout::Row {
            face: Face::South,
            lots: vec![Lot::new().id("market-place").name("Market Place")],
        },
    );
    smaller.write(&root).unwrap();
    assert!(!root.join("authored/actors.jsonl").exists());
    assert!(root.join("authored/parcels.jsonl").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_block_is_laid_out_between_its_streets_with_its_lots_facing_the_street() {
    let town = Town {
        north_south: vec![
            Street::new("w", 0, 40, "road"),
            Street::new("e", 300, 41, "road"),
        ],
        east_west: vec![
            Street::new("s", 0, 60, "road"),
            Street::new("n", 200, 60, "road"),
        ],
        blocks: vec![Block::new(
            "b",
            0,
            0,
            Layout::Row {
                face: Face::South,
                lots: vec![
                    Lot::new()
                        .width(100)
                        .building(Building::new("house", 400).depth(50)),
                    Lot::new(),
                    Lot::new(),
                ],
            },
        )],
        ..Town::default()
    };
    let files = town.build().unwrap();
    // The block lies half each street's width, rounded up, from the centrelines: from x 20 to
    // 279 and y 30 to 170. The first lot is 100 dm wide, and the others share the 59 dm left.
    assert_eq!(
        text(&files, "authored/city-blocks.jsonl"),
        "{\"id\":\"b\",\"status\":\"placeholder\",\"ring\":[[20,30],[279,30],[279,170],[20,170]]}\n"
    );
    assert_eq!(
        text(&files, "authored/parcels.jsonl"),
        "{\"id\":\"b-1\",\"status\":\"placeholder\",\"city_block\":\"b\",\"frontage\":[{\"along\":\"s-1\",\"side\":\"left\",\"from\":20,\"to\":120}],\"ring\":[[20,30],[120,30],[120,170],[20,170]]}\n\
         {\"id\":\"b-2\",\"status\":\"placeholder\",\"city_block\":\"b\",\"frontage\":[{\"along\":\"s-1\",\"side\":\"left\",\"from\":120,\"to\":200}],\"ring\":[[120,30],[200,30],[200,170],[120,170]]}\n\
         {\"id\":\"b-3\",\"status\":\"placeholder\",\"city_block\":\"b\",\"frontage\":[{\"along\":\"s-1\",\"side\":\"left\",\"from\":200,\"to\":279}],\"ring\":[[200,30],[279,30],[279,170],[200,170]]}\n"
    );
    assert_eq!(
        text(&files, "authored/structures.jsonl"),
        "{\"id\":\"b-1-building\",\"status\":\"placeholder\",\"parcel\":\"b-1\",\"kind\":\"house\",\"height\":400,\"entrances\":[{\"along\":\"s-1\",\"side\":\"left\",\"offset\":70}],\"footprint\":[[20,30],[120,30],[120,80],[20,80]]}\n"
    );
    assert_eq!(
        text(&files, "authored/street-segments.jsonl")
            .lines()
            .next()
            .unwrap(),
        "{\"id\":\"e-1\",\"status\":\"placeholder\",\"from\":\"e-x-s\",\"to\":\"e-x-n\",\"kind\":\"road\",\"width\":41}"
    );
    assert!(!files.contains_key("authored/districts.jsonl"));
    let findings = validate(&town.layers().unwrap(), None);
    assert!(findings.is_empty(), "{findings:#?}");

    // Moving the second lot's west edge leaves a strip of the block uncovered.
    let mut broken = files.clone();
    let parcels = text(&files, "authored/parcels.jsonl").replace(
        "[[120,30],[200,30],[200,170],[120,170]]",
        "[[121,30],[200,30],[200,170],[121,170]]",
    );
    broken.insert("authored/parcels.jsonl".into(), parcels.into_bytes());
    let mut document = ParsedDocument::from_files(broken, &LAYERS).unwrap();
    let findings = validate(&Layers::load(&mut document).unwrap(), None);
    let codes: Vec<&str> = findings.iter().map(|finding| finding.code).collect();
    assert_eq!(codes, ["block-not-tiled"]);
}

#[test]
fn features_take_the_mark_of_what_contains_them() {
    let files = sample().build().unwrap();
    let status = |file: &str, id: &str| {
        let line = text(&files, file)
            .lines()
            .find(|line| line.starts_with(&format!("{{\"id\":\"{id}\",")))
            .unwrap_or_else(|| panic!("no `{id}` in {file}"))
            .to_owned();
        line.contains("\"status\":\"canon\"")
    };
    // A node is canon only if both its streets are.
    assert!(status(
        "authored/street-nodes.jsonl",
        "west-street-x-south-street"
    ));
    assert!(!status(
        "authored/street-nodes.jsonl",
        "east-street-x-south-street"
    ));
    assert!(!status("authored/street-segments.jsonl", "east-street-1"));
    // A placeholder lot makes its building and dwelling placeholders in a canon block.
    assert!(status("authored/parcels.jsonl", "south-east-1"));
    assert!(!status("authored/parcels.jsonl", "south-east-4"));
    assert!(!status(
        "authored/structures.jsonl",
        "south-east-4-building"
    ));
    assert!(!status(
        "authored/dwellings.jsonl",
        "south-east-4-building-dwelling-1"
    ));
    // An establishment given its own mark keeps it.
    assert!(status("authored/structures.jsonl", "north-east-1-building"));
    assert!(!status(
        "authored/establishments.jsonl",
        "north-east-1-establishment-1"
    ));
    // Names take the mark of what they name.
    assert!(status("authored/names.jsonl", "middle-street"));
    assert!(status("authored/names.jsonl", "alice-mercer-name"));
}

#[test]
fn a_dwelling_is_held_of_its_lots_holding() {
    let files = sample().build().unwrap();
    let holdings = text(&files, "authored/holdings.jsonl");
    assert!(holdings.contains(
        "{\"id\":\"south-west-1-building-dwelling-1-holding\",\"status\":\"canon\",\
         \"dwelling\":\"south-west-1-building-dwelling-1\",\"tenure\":\"lease\",\
         \"held_of\":\"south-west-1-holding\",\"owner_kind\":\"tenant\",\"class\":\"artisan\"}\n"
    ));
    // A cottage's lot has no holding, so neither does anything of it.
    assert!(!holdings.contains("south-east-4"));
}

#[test]
fn a_tenancy_is_held_of_the_superior_it_names() {
    let mut town = sample();
    let Layout::Row { lots, .. } = &mut town.blocks[0].layout else {
        panic!("the first block is one row");
    };
    let tenancy = || Tenancy::new("lease", Holder::open("tenant")).held_of("market-place-holding");
    let dwelling = Dwelling::new("whole", FloorArea::Storey);
    lots[0] = Lot::new().held(tenancy()).building(
        Building::new("house", 600)
            .depth(80)
            .dwelling(dwelling.clone().held(tenancy()))
            .dwelling(dwelling.held(Tenancy::new("lease", Holder::open("tenant")))),
    );
    let files = town.build().unwrap();
    let holdings = text(&files, "authored/holdings.jsonl");
    let superior = |holding: &str| {
        let start = format!("{{\"id\":\"{holding}\",");
        let line = holdings.lines().find(|line| line.starts_with(&start));
        let (_, rest) = line.unwrap().split_once("\"held_of\":\"").unwrap();
        rest.split_once('"').unwrap().0.to_owned()
    };
    assert_eq!(superior("south-west-1-holding"), "market-place-holding");
    let dwelling = |n| superior(&format!("south-west-1-building-dwelling-{n}-holding"));
    assert_eq!(dwelling(1), "market-place-holding");
    assert_eq!(dwelling(2), "south-west-1-holding");
}

#[test]
fn descriptions_that_cannot_be_laid_out_are_refused() {
    let cases: Vec<(&str, Change)> = vec![
        (
            "fewer than two streets running north",
            Box::new(|t| t.north_south.truncate(1)),
        ),
        (
            "has a stretch of no width",
            Box::new(|t| t.east_west[0].width = 0),
        ),
        (
            "beyond the coordinate limit",
            Box::new(|t| t.east_west[2].at = i32::MAX),
        ),
        ("not in order", Box::new(|t| t.north_south.swap(0, 1))),
        ("not in order", Box::new(|t| t.north_south[1].at = 70)),
        ("outside the grid", Box::new(|t| t.blocks[0].column = 2)),
        ("has a block already", Box::new(|t| t.blocks[1].column = 0)),
        (
            "is not an identifier",
            Box::new(|t| t.blocks[0].id = "Block".into()),
        ),
        (
            "generated identifier",
            Box::new(|t| t.blocks[0].id = "block-g1".into()),
        ),
        (
            "is not a ruleset key",
            Box::new(|t| t.north_south[0].kind = "Road".into()),
        ),
        (
            "external reference is empty",
            Box::new(|t| t.blocks[0].external = Some(String::new())),
        ),
        (
            "is empty",
            Box::new(|t| t.east_west[1].name = Some(String::new())),
        ),
        ("a row with no lots", Box::new(|t| set_lots(t, Vec::new()))),
        (
            "a lot of no width",
            Box::new(|t| set_lots(t, vec![Lot::new().width(0)])),
        ),
        (
            "do not fill",
            Box::new(|t| set_lots(t, vec![Lot::new().width(10)])),
        ),
        (
            "do not fill",
            Box::new(|t| set_lots(t, vec![Lot::new(); 1000])),
        ),
        (
            "is not from 1 to 529 dm deep",
            Box::new(|t| set_depth(t, 600)),
        ),
        ("front row", Box::new(|t| set_depth(t, 0))),
        (
            "the depth of its lot",
            Box::new(|t| set_building(t, Building::new("house", 600).depth(500))),
        ),
        (
            "no height",
            Box::new(|t| set_building(t, Building::new("house", 0))),
        ),
    ];
    assert_refused(&sample(), cases);
}

/// Asserts that `town` with each change is refused with a message that has the text given.
fn assert_refused(town: &Town, cases: Vec<(&str, Change)>) {
    for (expected, change) in cases {
        let mut town = town.clone();
        change(&mut town);
        let message = description_error(&town);
        assert!(
            message.contains(expected),
            "`{message}` does not say `{expected}`"
        );
    }
}

/// A change to a town.
type Change = Box<dyn Fn(&mut Town)>;

fn set_lots(town: &mut Town, new: Vec<Lot>) {
    let Layout::Row { lots, .. } = &mut town.blocks[0].layout else {
        unreachable!()
    };
    *lots = new;
}

fn set_depth(town: &mut Town, new: u32) {
    let Layout::BackToBack { depth, .. } = &mut town.blocks[1].layout else {
        unreachable!()
    };
    *depth = new;
}

fn set_building(town: &mut Town, building: Building) {
    set_lots(town, vec![Lot::new().building(building)]);
}

#[test]
fn a_description_with_one_identifier_twice_cannot_be_written() {
    let mut town = sample();
    town.households[0].id = "town-commune".into();
    assert!(matches!(town.build(), Err(Error::Save(_))));
}

#[test]
fn a_town_naming_a_holder_it_lacks_does_not_load() {
    let mut town = sample();
    town.households.clear();
    town.persons.clear();
    let Err(error) = town.layers() else {
        panic!("the town loaded");
    };
    assert!(matches!(error, Error::Load(_)));
    assert!(error.to_string().starts_with("the town does not load: "));
}

#[test]
fn errors_say_what_failed() {
    let messages = [
        Error::Description("why".into()).to_string(),
        sample_with_duplicate().unwrap_err().to_string(),
        unwritable("io").unwrap_err().to_string(),
    ];
    assert_eq!(messages[0], "the town cannot be laid out: why");
    assert!(messages[1].starts_with("the town cannot be written: "));
    assert!(messages[2].starts_with("the city directory cannot be created: "));
}

fn sample_with_duplicate() -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let mut town = sample();
    town.persons[0].id = "town-commune".into();
    town.build()
}

/// Writes the sample town beneath a file, where no directory can be made.
fn unwritable(name: &str) -> Result<(), Error> {
    let file = scratch(name);
    std::fs::write(&file, "").unwrap();
    let result = sample().write(&file.join("city"));
    std::fs::remove_file(&file).unwrap();
    result
}

#[test]
fn a_held_city_directory_cannot_be_written() {
    let root = scratch("held");
    std::fs::create_dir_all(&root).unwrap();
    let held = tenure_core::directory::CityDirectory::open(&root, None).unwrap();
    let error = sample().write(&root).unwrap_err();
    assert!(matches!(error, Error::Directory(_)));
    assert!(
        error
            .to_string()
            .starts_with("the city directory cannot be saved: ")
    );
    drop(held);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_mark_gives_its_status() {
    assert_eq!(Mark::Canon.status(), tenure_core::document::Status::Canon);
    assert_eq!(Mark::default(), Mark::Placeholder);
    assert_eq!(Face::North.opposite(), Face::South);
    assert_eq!(Face::East.opposite(), Face::West);
}
