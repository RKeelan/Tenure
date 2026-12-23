//! An invented place where four streets meet: a lane that crosses the high street at a slant, one
//! that ends part-way along it, and one that forks from it at a sharp angle. The high street narrows
//! past the crossing, and strips of lots along the streets stop short of one another. It validates
//! the place and writes its map as SVG:
//!
//! ```text
//! cargo run -p tenure-gen --features test-support --example street-junctions -- <map.svg>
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
    Building, Dwelling, FloorArea, Holder, Junction, Lot, Place, Spot, Strip, Tenancy, Town, Water,
    Way,
};

/// The width of a lane, in decimetres.
const LANE: u32 = 40;

/// The scale of the map, 1:N.
const SCALE: u32 = 1000;

/// A strip of houses along `from` to `to` of the street `way`, with a garden at each end that can
/// give way to other streets and strips. The last garden takes what the houses leave.
fn row(id: &str, way: &str, side: Side, (from, to): (u32, u32)) -> Strip {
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
        let building = Building::new(kind, 600)
            .depth(90 + 10 * (n as u32 * 2 % 5))
            .dwelling(Dwelling::new("whole", FloorArea::Storey));
        lots.push(
            Lot::new()
                .width(width)
                .depth(265 + 15 * (n as u32 % 3))
                .held(Tenancy::new("burgage", Holder::open("owner-occupied")))
                .building(building),
        );
        left -= width;
    }
    // The row shares a well in the yard of its second house.
    let spot = Spot {
        along: 30,
        back: 180,
    };
    lots[2] = lots[2].clone().water(Water::new("well", spot));
    lots.push(garden);
    Strip::new(id, way, side, (from, to), 265).lots(lots)
}

/// The place.
fn place() -> Town {
    let p = Point::new;
    let high_street = Way::new("high-street", p(0, 0))
        .straight("crossing", 110, "road")
        .curve([p(1500, 20), p(2400, -150)], 80, "road")
        .rank("main")
        .name("High Street");
    let cross_lane = Way::new("cross-lane", p(700, -1000))
        .straight("crossing", LANE, "road")
        .straight(p(1180, 1000), LANE, "road")
        .name("Cross Lane");
    let mill_lane = Way::new("mill-lane", "mill-corner")
        .straight(p(1900, 1000), LANE, "road")
        .name("Mill Lane");
    let fork_lane = Way::new("fork-lane", "fork")
        .straight(p(2400, -900), LANE, "road")
        .name("Fork Lane");
    let (left, right) = (Side::Left, Side::Right);
    Town {
        junctions: vec![
            Junction::new("crossing", Place::Point(p(900, 60))),
            Junction::along("fork", "high-street", 1300),
            Junction::along("mill-corner", "high-street", 1700),
        ],
        ways: vec![high_street, cross_lane, mill_lane, fork_lane],
        strips: vec![
            row("high-street-north-west", "high-street", left, (40, 880)),
            row("high-street-north", "high-street", left, (990, 1690)),
            row("high-street-north-east", "high-street", left, (1740, 2380)),
            row("high-street-south-west", "high-street", right, (40, 840)),
            row("high-street-south", "high-street", right, (910, 1310)),
            row("high-street-south-east", "high-street", right, (1800, 2380)),
            row("cross-lane-north-west", "cross-lane", left, (1490, 2040)),
            row("cross-lane-north-east", "cross-lane", right, (1550, 2040)),
            row("cross-lane-south-west", "cross-lane", left, (40, 620)),
            row("cross-lane-south-east", "cross-lane", right, (40, 710)),
            row("mill-lane-west", "mill-lane", left, (400, 980)),
            row("mill-lane-east", "mill-lane", right, (400, 980)),
            row("fork-lane-south", "fork-lane", right, (240, 1400)),
        ],
        ..Town::default()
    }
}

/// The place's layers, if they validate with no findings.
fn checked() -> Result<Layers, Box<dyn Error>> {
    let layers = place().layers()?;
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
fn the_junctions_validate_and_draw() {
    let layers = checked().unwrap();
    let sheet = map::draw(&layers.physical, Scale::new(SCALE).unwrap()).unwrap();
    assert!(sheet.svg.contains("<svg"));
}

#[test]
fn only_gardens_give_way() {
    let town = place();
    let shortened = town.shortened().unwrap();
    assert!(!shortened.is_empty());
    for lot in shortened {
        let strip = town.strips.iter().find(|strip| strip.id == lot.strip);
        let last = strip.unwrap().lots.len();
        let ends = [1, last].map(|n| format!("{}-{n}", lot.strip));
        assert!(ends.contains(&lot.lot), "{lot:?}");
    }
}
