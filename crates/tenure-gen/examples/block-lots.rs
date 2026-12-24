//! An invented quarter of six blocks of different shapes among curved streets: a triangle, a block
//! with a corner turned in, a sliver between two lanes, one deep enough to have open ground in the
//! middle, and two with lots back to back. It validates the quarter and writes its map as SVG:
//!
//! ```text
//! cargo run -p tenure-gen --features test-support --example block-lots -- <map.svg>
//! ```

use std::error::Error;
use std::path::Path;

use tenure_core::geom::Point;
use tenure_core::layers::Layers;
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::plausibility::{PLOT_DEPTH_UNUSUAL, PLOT_FRONTAGE_UNUSUAL};
use tenure_core::validate::validate;
use tenure_draw::{Scale, map};
use tenure_gen::block::Kind;
use tenure_gen::reference_town::{
    Building, Dwelling, FloorArea, Holder, Junction, Lot, Place, PlotKind, Plots, Spot, Stop,
    Tenancy, Town, Water, Way,
};

/// The width of the high street, in decimetres.
const HIGH: u32 = 100;

/// The width of a lane, in decimetres.
const LANE: u32 = 40;

/// The scale of the map, 1:N.
const SCALE: u32 = 1250;

/// The kinds of lot that every block is cut into: small houses, houses, and a few wide ones with a
/// well in the yard.
fn mix() -> Vec<PlotKind> {
    let house = |kind: &str, depth| {
        let dwelling = Dwelling::new("whole", FloorArea::Storey);
        let building = Building::new(kind, 600).depth(depth).dwelling(dwelling);
        Lot::new()
            .held(Tenancy::new("burgage", Holder::open("owner-occupied")))
            .building(building)
    };
    let well = Water::new(
        "well",
        Spot {
            along: 45,
            back: 160,
        },
    );
    let kind = |lot, width, depth, weight| PlotKind {
        size: Kind {
            width,
            depth,
            weight,
        },
        lot,
    };
    vec![
        kind(house("small-house", 80), (55, 70), (160, 260), 3),
        kind(house("house", 100), (70, 95), (200, 320), 4),
        kind(house("house", 120).water(well), (85, 100), (240, 340), 2),
    ]
}

/// The quarter. The high street runs from west to east with three blocks on each side.
fn quarter() -> Town {
    let p = Point::new;
    let at = |id: &str, x, y| Junction::new(id, Place::Point(p(x, y)));
    let stop = |x, y| Stop::from(p(x, y));
    let lane = |id: &str, from: &str| Way::new(id, from);
    Town {
        junctions: vec![
            at("west-end", 0, 0),
            at("west-cross", 1100, 60),
            at("east-cross", 2000, -40),
            at("east-end", 3300, 140),
            at("north-west", 80, 1250),
            at("north-cross", 1180, 1180),
            at("north-east", 2050, 1000),
            at("south-west", 150, -760),
            at("south-cross", 1040, -820),
            at("south-east", 1190, -850),
            Junction::along("sliver-head", "high-street", 1260),
        ],
        ways: vec![
            Way::new("high-street", "west-end")
                .curve(
                    [
                        stop(520, 90),
                        "west-cross".into(),
                        "east-cross".into(),
                        stop(2700, 20),
                        "east-end".into(),
                    ],
                    HIGH,
                    "road",
                )
                .rank("main")
                .name("High Street"),
            // North of it: a deep block, one with a corner turned in, and a triangle.
            lane("west-lane", "west-end").curve(
                [stop(-40, 600), "north-west".into()],
                LANE,
                "road",
            ),
            lane("back-lane", "north-west")
                .curve([stop(600, 1330), "north-cross".into()], LANE, "road")
                .name("Back Lane"),
            lane("cross-lane", "west-cross").straight("north-cross", LANE, "road"),
            lane("elbow-lane", "north-cross")
                .straight(p(1500, 1190), LANE, "road")
                .straight(p(1560, 700), LANE, "road")
                .straight("north-east", LANE, "road"),
            lane("mill-lane", "north-east").straight("east-cross", LANE, "road"),
            lane("long-lane", "north-east").curve(
                [stop(2700, 700), "east-end".into()],
                LANE,
                "road",
            ),
            // South of it: two with lots back to back, and a sliver between them.
            lane("south-lane", "west-end").curve(
                [stop(40, -400), "south-west".into()],
                LANE,
                "road",
            ),
            lane("foot-lane", "south-west").curve(
                [stop(600, -850), "south-cross".into(), "south-east".into()],
                LANE,
                "road",
            ),
            lane("sliver-west", "south-cross").straight("west-cross", LANE, "road"),
            lane("sliver-east", "south-east").straight("sliver-head", LANE, "road"),
            lane("far-lane", "south-east").curve(
                [stop(1900, -800), stop(2300, -500), "east-cross".into()],
                LANE,
                "road",
            ),
        ],
        plots: vec![
            Plots::new("back-block", p(500, 600), mix()),
            // With this seed, every house in the block is large enough for a usual household.
            Plots::new("elbow-block", p(1300, 600), mix()).seed(6),
            Plots::new("long-block", p(2400, 400), mix()),
            Plots::new("south-block", p(500, -400), mix()),
            Plots::new("sliver", p(1145, -400), mix()),
            Plots::new("mill-block", p(1700, -400), mix()),
        ],
        ..Town::default()
    }
}

/// The quarter's layers, if they validate with no findings except of plots of an unusual size. Some
/// lots are, where a row is fitted to its street or stops at a corner.
fn checked() -> Result<Layers, Box<dyn Error>> {
    let layers = quarter().layers()?;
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
    std::fs::write(path, map::draw(&checked()?.physical, scale)?.svg)?;
    Ok(())
}

#[test]
fn the_blocks_validate_and_draw() {
    let layers = checked().unwrap();
    let sheet = map::draw(&layers.physical, Scale::new(SCALE).unwrap()).unwrap();
    assert!(sheet.svg.contains("<svg"));
}

#[test]
fn every_block_has_lots() {
    use tenure_gen::block::What;

    let reports = quarter().cut_reports().unwrap();
    assert!(reports.iter().all(|report| report.what != What::Whole));
}
