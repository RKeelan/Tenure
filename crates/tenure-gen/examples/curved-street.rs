//! An invented place of one street, which runs straight, curves and goes on at a slant, with lots
//! and buildings on both sides. It validates the place and writes its map as SVG:
//!
//! ```text
//! cargo run -p tenure-gen --features test-support --example curved-street -- <map.svg>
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
    Building, Dwelling, FloorArea, Holder, Lot, Spot, Strip, Tenancy, Town, Water, Way,
};

/// The width of the street, in decimetres.
const WIDTH: u32 = 80;

/// The scale of the map, 1:N.
const SCALE: u32 = 500;

/// A lot `width` wide and `depth` deep that its household owns, with a house `house` deep on it.
fn house(width: u32, depth: u32, house: u32) -> Lot {
    let kind = if width < 75 { "small-house" } else { "house" };
    Lot::new()
        .width(width)
        .depth(depth)
        .held(Tenancy::new("burgage", Holder::open("owner-occupied")))
        .building(
            Building::new(kind, 600)
                .depth(house)
                .dwelling(Dwelling::new("whole", FloorArea::Storey)),
        )
}

/// Houses along `length` of a street, with a garden after each `run` of them. They vary in width,
/// in the depth of their lots by up to `spread`, and in their own depth. The last lot is a garden
/// that takes what is left.
fn houses(length: u32, run: usize, depth: u32, spread: u32) -> Vec<Lot> {
    let widths = [90, 70, 80, 100, 65, 85, 75];
    let mut lots = Vec::new();
    let mut left = length;
    for n in 0.. {
        let width = widths[n * 3 % widths.len()];
        // Room for this lot and a last garden.
        if left < width + 60 {
            break;
        }
        let depth = depth + spread * (n as u32 * 5 % 4) / 3;
        lots.push(if n % (run + 1) == run {
            Lot::new().width(width).depth(depth)
        } else {
            house(width, depth, 90 + 10 * (n as u32 * 2 % 5))
        });
        left -= width;
    }
    lots.push(Lot::new());
    lots
}

/// The place.
fn place() -> Town {
    let p = Point::new;
    let way = Way::new("bow-street", p(0, 0))
        .straight(p(600, 0), WIDTH, "road")
        .curve([p(1010, 72), p(1371, 281)], WIDTH, "road")
        .straight(p(1831, 667), WIDTH, "road")
        .rank("main")
        .name("Bow Street");
    let mut inside = houses(1950, 9, 270, 60);
    inside[2] = inside[2].clone().water(Water::new(
        "well",
        Spot {
            along: 30,
            back: 180,
        },
    ));
    let outside = houses(1900, 7, 270, 150);
    let strip = |id, side, along| Strip::new(id, "bow-street", side, along, 260);
    Town {
        ways: vec![way],
        strips: vec![
            strip("north-side", Side::Left, (40, 1990)).lots(inside),
            strip("south-side", Side::Right, (60, 1960)).lots(outside),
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
fn the_curved_street_validates_and_draws() {
    let layers = checked().unwrap();
    let sheet = map::draw(&layers.physical, Scale::new(SCALE).unwrap()).unwrap();
    assert!(sheet.svg.contains("<svg"));
}
