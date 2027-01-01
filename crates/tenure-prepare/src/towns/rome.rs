//! The example town of Imperial Rome.

use crate::access::bounds;
use crate::city::{City, fortification_blocks, visual_seeds, water_blocks};
use crate::faulty;
use crate::layers::Structure;
use crate::project::{Fixture, Ruleset};
use tenure_buildings::catalogue::read;
use tenure_buildings::failure::Failure;
use tenure_buildings::names::Names;

const CITY: &str = "imperial-rome";

/// The ranges of a market hall or palaestra are six metres deep and at least five metres high.
/// The eaves of a portico or basilica need a little room beside the next building.
fn arrange(mut s: Structure, structures: &mut Vec<Structure>) {
    let b = bounds(&s.footprint, 0.0);
    let rectangle =
        |west, south, east, north| vec![[west, south], [east, south], [east, north], [west, north]];
    match s.kind.as_str() {
        "portico" => {
            s.entrances.clear();
            s.footprint = rectangle(b.west, b.south, b.east, b.north - 5.0);
        }
        "basilica" => s.footprint = rectangle(b.west + 1.0, b.south, b.east, b.north),
        "market-hall" | "palaestra" => {
            s.height = s.height.max(500.0);
            s.footprint = rectangle(b.west + 1.0, b.north - 60.0, b.east - 1.0, b.north);
            structures.push(s.clone());
            s.id.push_str("-rear");
            s.entrances.clear();
            s.footprint = rectangle(b.west + 1.0, b.south + 1.0, b.east - 1.0, b.south + 61.0);
        }
        _ => {}
    }
    structures.push(s);
}

pub(super) fn town(City { mut layers, water }: City) -> Result<Fixture, Failure> {
    let mut blocks = fortification_blocks(&layers.fortifications)?;
    blocks.extend(water_blocks(&water, &layers)?);
    layers.fortifications.clear();
    let mut structures = Vec::new();
    for s in layers.structures {
        arrange(s, &mut structures);
    }
    layers.structures = structures;
    let views = Names::new(vec![
        ("Town".into(), [112.0, 0.0, 58.0, 124.0, 142.0, 153.0]),
        ("Forum".into(), [93.0, 2.0, 72.0, -2.0, 18.0, 33.0]),
        ("Main street".into(), [60.0, 1.4, 52.0, -45.0, 0.35, 0.0]),
        ("North Street".into(), [82.0, 2.0, 151.5, -19.0, 3.0, -5.5]),
        ("Forum Street".into(), [142.0, 1.8, 52.0, -18.0, 2.4, 0.0]),
    ])
    .map_err(|e| faulty(e.to_string()))?;
    let surfaces = Names::new(vec![
        ("market-place".into(), "street".into()),
        ("paving".into(), "street".into()),
    ])
    .map_err(|e| faulty(e.to_string()))?;
    Ok(Fixture {
        city: CITY.into(),
        ruleset: Some(Ruleset {
            id: CITY.into(),
            settlements: read(include_str!(
                "../../../../rulesets/imperial-rome/settlements.json"
            ))?,
        }),
        seeds: visual_seeds(CITY, &layers.structures)?,
        blocks,
        layers,
        views,
        surfaces,
        plain: [
            "basilica",
            "baths",
            "guild-hall",
            "latrine",
            "shrine",
            "temple",
            "town-hall",
            "warehouse",
        ]
        .map(String::from)
        .to_vec(),
        undressed: true,
        ..Fixture::default()
    })
}
