//! An invented town of two quarters: an old one of four blocks among bent streets, and a new one of eight
//! on a regular grid at an angle beside it. Each has a list of lots that its blocks share out. It
//! validates the town, writes its map as SVG, and prints what each block was given:
//!
//! ```text
//! cargo run -p tenure-gen --features test-support --example two-quarters -- <map.svg>
//! ```

use std::error::Error;
use std::path::Path;

use tenure_core::geom::Point;
use tenure_core::layers::Layers;
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::plausibility::{PLOT_DEPTH_UNUSUAL, PLOT_FRONTAGE_UNUSUAL};
use tenure_core::validate::validate;
use tenure_draw::{Scale, map};
use tenure_gen::reference_town::{
    Building, Dwelling, FloorArea, Holder, In, Junction, Lot, Place, Quarter, SlopedGrid,
    SlopedParts, Spot, Stop, Street, StreetEnd, Tenancy, Town, Water, Way,
};

/// The width of the high street, in decimetres.
const HIGH: u32 = 80;

/// The width of a street, in decimetres.
const STREET: u32 = 50;

/// The scale of the map, 1:N.
const SCALE: u32 = 2000;

/// A lot of the size `width` by `depth`, with a building of the kind `kind`, `back` decimetres deep.
fn house(kind: &str, (width, depth): (u32, u32), back: u32) -> Lot {
    let dwelling = Dwelling::new("whole", FloorArea::Storey);
    let building = Building::new(kind, 600).depth(back).dwelling(dwelling);
    held().width(width).depth(depth).building(building)
}

/// `lot`, which has a building up to 14 m deep, with a well in the yard behind it.
fn with_well(lot: Lot) -> Lot {
    let yard = Spot {
        along: 40,
        back: 200,
    };
    lot.water(Water::new("well", yard))
}

/// A lot held by the person who uses it.
fn held() -> Lot {
    Lot::new().held(Tenancy::new("burgage", Holder::open("owner-occupied")))
}

/// The regular streets, at a slope of 8 to 1. Its north-eastern corner is outside its outline.
fn new_streets() -> Result<SlopedParts, Box<dyn Error>> {
    let p = Point::new;
    let street = |id: &str, at| Street::new(id, at, STREET, "road");
    let parts = SlopedGrid::new(p(2000, 0), (8, 1))
        .north([
            street("first-street", 0),
            street("second-street", 600),
            street("third-street", 1250),
            street("fourth-street", 1850),
        ])
        .east([
            street("south-row", 0),
            Street::new("broad-street", 650, 100, "road").name("Broad Street"),
            street("middle-row", 1250),
            street("north-row", 1900),
        ])
        .within(vec![
            p(1900, -100),
            p(3900, 100),
            p(3700, 1600),
            p(3100, 2200),
            p(1700, 2000),
        ])
        .meets("south-row", StreetEnd::Start, "fish-corner")
        .lay()?;
    Ok(parts)
}

/// The bent streets. The high street goes on as Broad Street, and Back Lane as Middle Row.
fn old_streets() -> Vec<Way> {
    let stop = |x, y| Stop::from(Point::new(x, y));
    let street = |id: &str, from: &str, through: Vec<Stop>| {
        Way::new(id, from).curve(through, STREET, "road")
    };
    vec![
        Way::new("high-street", "west-end")
            .curve([stop(500, 800), "old-cross".into()], HIGH, "road")
            .curve(
                [stop(1450, 690), "first-street-x-broad-street".into()],
                HIGH,
                "road",
            )
            .rank("main")
            .name("High Street"),
        street(
            "west-lane",
            "south-west",
            vec![stop(60, 250), "west-end".into()],
        ),
        street(
            "mill-lane",
            "west-end",
            vec![stop(40, 1050), "north-west".into()],
        ),
        street(
            "tanners-row",
            "south-west",
            vec![stop(620, -180), "fish-corner".into()],
        ),
        street(
            "fish-lane",
            "fish-corner",
            vec![stop(1080, 350), "old-cross".into()],
        ),
        street(
            "church-lane",
            "old-cross",
            vec![stop(1040, 1020), "north-cross".into()],
        ),
        street(
            "back-lane",
            "north-west",
            vec![stop(560, 1420), "north-cross".into()],
        ),
        street(
            "elm-lane",
            "north-cross",
            vec![stop(1400, 1230), "first-street-x-middle-row".into()],
        ),
    ]
}

/// The old quarter. Its inns are on the high street, and a church has a place of its own. The ground
/// that its lots leave is open.
fn old_town() -> Quarter {
    let p = Point::new;
    let church = Lot::new()
        .id("church")
        .name("The Church")
        .width(200)
        .depth(320)
        .building(Building::new("parish-church", 1200).depth(260));
    Quarter::new("old-town")
        .block("tanners", p(550, 300))
        .block("fishers", p(1500, 300))
        .block("mill", p(500, 1080))
        .block("elm", p(1450, 960))
        .lots("house", 50, house("house", (75, 260), 100))
        .lots("cottage", 30, house("small-house", (60, 200), 80))
        .lots_in(
            "inn",
            3,
            with_well(house("house", (150, 320), 140)),
            In::Street("high-street".into()),
        )
        .lots_in("church", 1, church, In::Place(p(1250, 850)))
}

/// The new quarter. Its great houses are on Broad Street, and gardens fill the streets that its houses
/// leave.
fn new_town(streets: &SlopedParts) -> Quarter {
    Quarter::new("new-town")
        .blocks(streets.blocks.clone())
        .lots("house", 64, house("house", (80, 220), 100))
        .lots("cottage", 16, house("small-house", (60, 220), 80))
        .lots_in(
            "great-house",
            6,
            with_well(house("great-house", (160, 280), 140)),
            In::Street("broad-street".into()),
        )
        .filler("garden", held().width(100).depth(220))
}

/// The town.
fn town() -> Result<Town, Box<dyn Error>> {
    let at = |id: &str, x, y| Junction::new(id, Place::Point(Point::new(x, y)));
    let new = new_streets()?;
    let quarters = vec![old_town(), new_town(&new)];
    let mut town = Town {
        junctions: vec![
            at("west-end", 0, 700),
            at("south-west", 120, -150),
            at("fish-corner", 1150, -60),
            at("old-cross", 980, 740),
            at("north-west", 150, 1350),
            at("north-cross", 1000, 1300),
        ],
        ways: old_streets(),
        quarters,
        ..Town::default()
    };
    town.junctions.extend(new.junctions);
    town.ways.extend(new.ways);
    Ok(town)
}

/// The layers of `town`, if they validate with no findings except of plots of an unusual size. Some
/// lots are, where a row is fitted to its street or stops at a corner.
fn checked(town: &Town) -> Result<Layers, Box<dyn Error>> {
    let layers = town.layers()?;
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rulesets/high-medieval-france");
    let mut findings = validate(&layers, Some(&Ruleset::read_dir(&rules)?));
    findings.retain(|finding| ![PLOT_FRONTAGE_UNUSUAL, PLOT_DEPTH_UNUSUAL].contains(&finding.code));
    if findings.is_empty() {
        Ok(layers)
    } else {
        Err(format!("{} findings: {findings:#?}", findings.len()).into())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected an SVG file to write")?;
    let scale = Scale::new(SCALE).ok_or("the scale is out of range")?;
    let town = town()?;
    std::fs::write(path, map::draw(&checked(&town)?.physical, scale)?.svg)?;
    for report in town.quarter_reports()? {
        let lots = report.lots.iter();
        let lots: Vec<String> = lots
            .map(|(kind, count)| format!("{count} {kind}"))
            .collect();
        println!(
            "{}: {}, {} filler, {} open; {} dm of {} dm of frontage is open",
            report.block,
            lots.join(", "),
            report.filler,
            report.open,
            report.gaps,
            report.frontage
        );
    }
    Ok(())
}

#[test]
fn the_town_validates_and_draws() {
    let layers = checked(&town().unwrap()).unwrap();
    let sheet = map::draw(&layers.physical, Scale::new(SCALE).unwrap()).unwrap();
    assert!(sheet.svg.contains("<svg"));
}
