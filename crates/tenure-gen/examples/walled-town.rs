//! An invented small town with a wall of no regular shape. It has a gate for each of its three roads,
//! one of which goes on from its gate over a bridge across the river to the east, and strips of lots
//! along its streets that stop short of the wall, the river and one another. It validates the town
//! and writes its map as SVG:
//!
//! ```text
//! cargo run -p tenure-gen --features test-support --example walled-town -- <map.svg>
//! ```

use std::error::Error;
use std::path::Path;

use tenure_core::geom::Point;
use tenure_core::layers::Layers;
use tenure_core::layers::position::Side;
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::validate;
use tenure_draw::{Scale, map};
use tenure_gen::reference_town::{
    Bridge, Building, Centreline, Dwelling, FloorArea, Gate, GatePlace, Gateway, GatewayPlace,
    Holder, Junction, Lot, Region, Spot, Strip, Tenancy, Town, Wall, Water, WaterSite, Way,
};

/// The width of a lane, in decimetres.
const LANE: u32 = 40;

/// The scale of the map, 1:N.
const SCALE: u32 = 2000;

/// A strip of houses along `from` to `to` of the street `way`, with a garden at each end that can
/// give way to other streets, the wall and the river. The last garden takes what the houses leave.
/// Lots are from `depth` to 3 m more deep.
fn row(id: &str, way: &str, side: Side, (from, to): (u32, u32), depth: u32) -> Strip {
    let garden = Lot::new();
    let mut lots = vec![garden.clone().width(80)];
    let mut left = to - from - 80;
    for (n, width) in [90, 80, 65, 75, 100, 70, 85]
        .into_iter()
        .cycle()
        .enumerate()
    {
        // Room for this lot and a last garden.
        if left < width + 60 {
            break;
        }
        let kind = if width < 75 { "small-house" } else { "house" };
        let building = Building::new(kind, 550)
            .depth(80 + 10 * (n as u32 * 2 % 5))
            .dwelling(Dwelling::new("whole", FloorArea::Storey));
        lots.push(
            Lot::new()
                .width(width)
                .depth(depth + 15 * (n as u32 % 3))
                .held(Tenancy::new("burgage", Holder::open("owner-occupied")))
                .building(building),
        );
        left -= width;
    }
    // The row shares a well in the yard of its second house.
    let spot = Spot {
        along: 30,
        back: 125,
    };
    lots[2] = lots[2].clone().water(Water::new("well", spot));
    lots.push(garden);
    Strip::new(id, way, side, (from, to), depth).lots(lots)
}

/// The town's wall, which runs round it counter-clockwise from its south-east corner.
fn wall() -> Wall {
    let p = Point::new;
    let line = Centreline::new(p(800, -750))
        .curve([p(1000, -300), p(1020, 200), p(850, 700)])
        .straight(p(250, 980))
        .straight(p(-600, 850))
        .curve([p(-1000, 400), p(-1050, -150)])
        .straight(p(-750, -700))
        .straight(p(800, -750));
    let gate = |street: &str, crossing, name: &str| {
        Gate::new(street, GatePlace::Crossing(crossing), "gate").name(name)
    };
    Wall::along("town-wall", "town-wall", line, 20)
        .name("The Town Wall")
        .towers("tower", 400)
        .gate(gate("high-street", 1, "West Gate"))
        .gate(gate("high-street", 2, "Bridge Gate"))
        .gate(gate("north-street", 1, "North Gate"))
}

/// The town.
fn town() -> Town {
    let p = Point::new;
    let high_street = Way::new("high-street", p(-2000, -60))
        .straight(p(-500, -40), 80, "road")
        .curve([p(100, 60), p(600, 0)], 80, "road")
        .straight(p(2200, -60), 80, "road")
        .bridge(Bridge::new("river", "bridge"))
        .work("paving")
        .rank("main")
        .name("High Street");
    let north_street = Way::new("north-street", "market-cross")
        .curve([p(-260, 400)], 60, "road")
        .straight(p(-120, 1700), 60, "road")
        .rank("street")
        .name("North Street");
    let mill_lane = Way::new("mill-lane", "well-corner")
        .straight(p(200, 520), LANE, "road")
        .curve([p(600, 430), p(760, 250)], LANE, "road")
        .straight("mill-corner", LANE, "road")
        .name("Mill Lane");
    let back_lane = Way::new("back-lane", "lane-top")
        .straight(p(330, -300), LANE, "road")
        .curve([p(180, -470), p(-100, -500)], LANE, "road")
        .straight(p(-700, -490), LANE, "road")
        .name("Back Lane");
    let river = Centreline::new(p(1250, -1500)).curve([
        p(1400, -600),
        p(1430, 200),
        p(1280, 900),
        p(1300, 1500),
    ]);
    let river = WaterSite::Along {
        centreline: river,
        width: 200,
    };
    let well = WaterSite::Street {
        street: "high-street".into(),
        offset: 1800,
        side: Side::Left,
    };
    let (left, right) = (Side::Left, Side::Right);
    let gateway = |street: &str, at: GatewayPlace| Gateway::new(street, at, "road-gate");
    Town {
        wall: Some(wall()),
        junctions: vec![
            Junction::along("market-cross", "high-street", 1700),
            Junction::along("lane-top", "high-street", 2360),
            Junction::along("mill-corner", "high-street", 2820),
            Junction::along("well-corner", "north-street", 460),
        ],
        ways: vec![high_street, north_street, mill_lane, back_lane],
        strips: vec![
            row("west-road-north", "high-street", left, (300, 980), 200),
            row("west-road-south", "high-street", right, (300, 980), 200),
            row(
                "high-street-north-west",
                "high-street",
                left,
                (920, 1690),
                200,
            ),
            row("high-street-north", "high-street", left, (1760, 2820), 200),
            row("high-street-south", "high-street", right, (960, 2360), 160),
            row(
                "high-street-south-east",
                "high-street",
                right,
                (2370, 3070),
                200,
            ),
            row("east-road-north", "high-street", left, (3500, 4180), 200),
            row("north-street-west", "north-street", left, (160, 900), 200),
            row("north-street-east", "north-street", right, (480, 960), 200),
            row("north-road-east", "north-street", right, (930, 1700), 200),
            row("mill-lane-north", "mill-lane", left, (260, 900), 200),
            row("back-lane-south", "back-lane", left, (420, 1440), 130),
            row("back-lane-north", "back-lane", right, (700, 1440), 130),
        ],
        water: vec![
            Water::new("river", river).id("river").name("The River"),
            Water::new("public-well", well)
                .id("market-well")
                .work("public-well")
                .name("The Market Well"),
        ],
        region: Region {
            gateways: vec![
                gateway("high-street", GatewayPlace::Start),
                gateway("high-street", GatewayPlace::End),
                gateway("north-street", GatewayPlace::End),
            ],
            ..Region::default()
        },
        ..Town::default()
    }
}

/// The town's layers, if they validate with no findings.
fn checked() -> Result<Layers, Box<dyn Error>> {
    let layers = town().layers()?;
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rulesets/high-medieval-france");
    let findings = validate(&layers, Some(&Ruleset::read_dir(&rules)?));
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
fn the_town_validates_and_draws() {
    let layers = checked().unwrap();
    let sheet = map::draw(&layers.physical, Scale::new(SCALE).unwrap()).unwrap();
    assert!(sheet.svg.contains("<svg"));
}

#[test]
fn only_gardens_give_way() {
    let town = town();
    let shortened = town.shortened().unwrap();
    assert!(!shortened.is_empty());
    for lot in shortened {
        let strip = town.strips.iter().find(|strip| strip.id == lot.strip);
        let last = strip.unwrap().lots.len();
        let ends = [1, last].map(|n| format!("{}-{n}", lot.strip));
        assert!(ends.contains(&lot.lot), "{lot:?}");
    }
}
