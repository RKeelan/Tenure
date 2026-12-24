//! An invented place whose lots have several buildings: cottages behind houses, houses with a wing in
//! the yard, and yards with a barn, a bakehouse and a cottage. There is a strip of them on one side of a
//! curved street. On the other is a block cut from a mix of them, with barns on the open ground in its
//! middle. It validates the place and writes its map as SVG:
//!
//! ```text
//! cargo run -p tenure-gen --features test-support --example yard-buildings -- <map.svg>
//! ```

use std::error::Error;
use std::path::Path;

use tenure_core::geom::Point;
use tenure_core::layers::Layers;
use tenure_core::layers::position::Side;
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::plausibility::{PLOT_DEPTH_UNUSUAL, PLOT_FRONTAGE_UNUSUAL};
use tenure_core::validate::validate;
use tenure_draw::{Scale, map};
use tenure_gen::block::Kind;
use tenure_gen::reference_town::{
    Building, Dwelling, FloorArea, Holder, Junction, Lot, Place, PlotKind, Plots, Spot, Stop,
    Strip, Tenancy, Town, Water, Way,
};

/// The scale of the map, 1:N.
const SCALE: u32 = 500;

/// The width of the street, in decimetres.
const STREET: u32 = 80;

/// The width of a lane, in decimetres.
const LANE: u32 = 40;

/// A lot that its household owns, with `buildings` on it.
fn lot(buildings: Vec<Building>) -> Lot {
    Lot::new()
        .held(Tenancy::new("burgage", Holder::open("owner-occupied")))
        .buildings(buildings)
}

/// A building of the kind `kind` with one dwelling.
fn home(kind: &str) -> Building {
    Building::new(kind, 550).dwelling(Dwelling::new("whole", FloorArea::Storey))
}

/// A house with a cottage in the yard behind it, and an alley to the cottage.
fn with_cottage() -> Lot {
    let cottage = home("cottage").along(30).width(50).back(150).depth(60);
    lot(vec![home("house").along(15).depth(90), cottage])
}

/// A house with a wing back from one end of it, whose footprint is given as points.
fn with_wing() -> Lot {
    let corners = [(10, 0), (95, 0), (95, 80), (55, 80), (55, 180), (10, 180)];
    let corners = corners.map(|(along, back)| Spot { along, back });
    lot(vec![home("house").footprint(corners.to_vec())])
}

/// A house with a yard behind it that has a barn on one side, a bakehouse on the other and a cottage at
/// the rear, round a well.
fn with_yard() -> Lot {
    let bakehouse = Building::new("bakehouse", 300);
    let well = Spot {
        along: 72,
        back: 170,
    };
    lot(vec![
        home("house").along(20).depth(90),
        Building::new("barn", 500).width(50).back(125).depth(90),
        bakehouse.along(95).width(40).back(135).depth(50),
        home("cottage").along(35).width(65).back(240).depth(50),
    ])
    .water(Water::new("well", well))
}

/// The place. The street runs from west to east, with the block to the north of it.
fn place() -> Town {
    let p = Point::new;
    let at = |id: &str, x, y| Junction::new(id, Place::Point(p(x, y)));
    let kind = |lot, width, weight| PlotKind {
        size: Kind {
            width,
            depth: (310, 330),
            weight,
        },
        lot,
    };
    let mix = vec![
        kind(with_cottage(), (85, 100), 3),
        kind(with_wing(), (105, 120), 2),
        kind(with_yard(), (140, 160), 2),
    ];
    let barns = lot(vec![
        Building::new("barn", 500).width(140).depth(80),
        Building::new("barn", 500).along(200).width(70).depth(120),
    ]);
    let along = [with_cottage(), with_wing(), with_yard()];
    let widths = [100, 120, 150];
    let lots = along.into_iter().zip(widths).cycle().take(9);
    Town {
        junctions: vec![
            at("west-end", 0, 0),
            at("east-end", 1280, 160),
            at("north-west", -60, 1100),
            at("north-east", 1240, 1180),
        ],
        ways: vec![
            Way::new("bow-street", "west-end")
                .curve(
                    [Stop::from(p(430, -50)), p(870, 0).into(), "east-end".into()],
                    STREET,
                    "road",
                )
                .rank("main")
                .name("Bow Street"),
            Way::new("west-lane", "west-end").straight("north-west", LANE, "road"),
            Way::new("back-lane", "north-west").straight("north-east", LANE, "road"),
            Way::new("east-lane", "north-east").straight("east-end", LANE, "road"),
        ],
        strips: vec![
            Strip::new("south-side", "bow-street", Side::Right, (40, 1150), 330)
                .lots(lots.map(|(lot, width)| lot.width(width)).collect()),
        ],
        plots: vec![Plots::new("north-block", p(600, 600), mix).open(barns)],
        ..Town::default()
    }
}

/// The place's layers, if they validate with no findings except of plots of an unusual size.
fn checked() -> Result<Layers, Box<dyn Error>> {
    let layers = place().layers()?;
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
    for building in place().buildings_left_out()? {
        println!("There was no room for the building {building}.");
    }
    Ok(())
}

#[test]
fn the_yards_validate_and_draw() {
    let layers = checked().unwrap();
    let sheet = map::draw(&layers.physical, Scale::new(SCALE).unwrap()).unwrap();
    assert!(sheet.svg.contains("<svg"));
}

#[test]
fn most_lots_have_all_their_buildings() {
    let left_out = place().buildings_left_out().unwrap();
    let built = place().layers().unwrap().physical.structures.len();
    assert!(5 * left_out.len() < built, "{built}: {left_out:?}");
}
