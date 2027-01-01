//! The French market town, its mill and its countryside.

use crate::layers::{Establishment, Survey, metres};
use crate::outdoors::{Outdoors, Stance};
use crate::project::Fixture;
use tenure_buildings::catalogue::Vector;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, centre, length, sub};
use tenure_buildings::numbers::sin;
use tenure_town::town::{Market, Object, Terrain, Work};

const HEAD: f64 = -5.95;
const TAIL: f64 = HEAD - 0.6;
const FLOOR: f64 = TAIL - 0.07;
const GRADE: f64 = -0.04;

fn bend(x: f64) -> f64 {
    if (145.0..=236.0).contains(&x) {
        0.0
    } else {
        9.0 * sin(x / 70.0)
    }
}

/// The two banks and the surface of the river at one easting.
struct Profile {
    south: [Vector; 4],
    water: [Vector; 17],
    bank: [Vector; 9],
}

fn profile(x: f64) -> Profile {
    let level = if x <= 188.0 { HEAD } else { TAIL };
    let bend = bend(x);
    let south = -86.0 + bend;
    let north = -38.0 + bend * 0.6;
    let bank = if (178.08..=224.0).contains(&x) {
        FLOOR - 0.04
    } else {
        GRADE
    };
    let ramp = GRADE + (FLOOR - GRADE) * ((x - 175.0) / 40.0).clamp(0.0, 1.0);
    let road = if (175.0..=224.0).contains(&x) {
        ramp
    } else {
        GRADE
    };
    Profile {
        south: [
            [x, -1500.0, GRADE],
            [x, -112.0, GRADE],
            [x, -90.0 + bend, GRADE],
            [x, south, level],
        ],
        water: std::array::from_fn(|i| [x, south + ((north - south) * i as f64) / 16.0, level]),
        bank: [
            [x, north, level],
            [x, -34.0 + bend * 0.6, bank],
            [x, -29.7, bank],
            [x, -21.7, bank],
            [x, -18.6, bank],
            [x, -18.0, road],
            [x, -14.0, road],
            [x, -13.3, GRADE],
            [x, 1500.0, GRADE],
        ],
    }
}

fn strip(surface: &str, a: &[Vector], b: &[Vector]) -> Terrain {
    Terrain {
        surface: surface.into(),
        a: a.to_vec(),
        b: b.to_vec(),
    }
}

fn slab(surface: &str, [x, u]: Point, [y, v]: Point, [h, k]: Point) -> Terrain {
    strip(surface, &[[x, y, h], [x, v, h]], &[[u, y, k], [u, v, k]])
}

fn riverside(works: &mut Vec<Work>) -> Vec<Terrain> {
    let mut terrain = Vec::new();
    let mut previous = profile(-1500.0);
    for x in [
        -800.0, -500.0, -300.0, -150.0, -70.0, -10.0, 52.0, 100.0, 145.0, 165.0, 175.0, 178.08,
        181.0, 188.0, 193.0, 201.0, 203.92, 215.0, 224.0, 236.0, 280.0, 320.0, 370.0, 460.0, 580.0,
        720.0, 940.0, 1500.0,
    ] {
        let next = profile(x);
        terrain.push(strip("ground", &previous.south, &next.south));
        terrain.push(strip("water", &previous.water, &next.water));
        // Retaining walls on the steep faces either side of the cart road.
        if x > 175.0 && x <= 224.0 {
            for (surface, range) in [
                ("ground", 0..5),
                ("stone", 4..6),
                ("ground", 5..7),
                ("stone", 6..8),
                ("ground", 7..9),
            ] {
                terrain.push(strip(
                    surface,
                    &previous.bank[range.clone()],
                    &next.bank[range],
                ));
            }
        } else {
            terrain.push(strip("ground", &previous.bank, &next.bank));
        }
        previous = next;
    }
    terrain.extend([
        slab("street", [174.7, 175.0], [-18.0, -14.0], [0.015; 2]),
        slab(
            "street",
            [175.0, 215.0],
            [-18.0, -14.0],
            [0.015, FLOOR + 0.055],
        ),
        slab("earth", [215.0, 224.0], [-28.0, -14.0], [FLOOR + 0.06; 2]),
        slab("earth", [183.0, 215.0], [-21.7, -18.6], [FLOOR + 0.015; 2]),
    ]);
    for (west, east, level) in [(181, 186, HEAD), (194, 201, TAIL)] {
        let count = (east - west + 1) / 2;
        let bay = f64::from(east - west) / f64::from(count);
        for i in 0..count {
            works.push(Work::Object(Object {
                kind: "decoration".into(),
                part: Some("channel".into()),
                id: format!("race-{west}-{i}"),
                position: [f64::from(west) + (f64::from(i) + 0.5) * bay, -31.32, level],
                axis: [1.0, 0.0],
                scale: Some([bay / 2.0, 1.0, 1.0]),
                market: None,
                length: 0.0,
                width: 0.0,
            }));
        }
    }
    // The intake stands above the mill yard, with masonry on all three exposed edges.
    let bottom = FLOOR - 0.04;
    for (x, y) in [(178.08, -29.86), (181.0, -32.78)] {
        terrain.push(strip(
            "stone",
            &[[x, -38.0, HEAD], [x, y, HEAD]],
            &[[x, -38.0, bottom], [x, y, bottom]],
        ));
    }
    terrain.extend([
        strip(
            "stone",
            &[[178.08, -29.86, bottom], [178.08, -29.86, HEAD]],
            &[[181.0, -29.86, bottom], [181.0, -29.86, HEAD]],
        ),
        slab("water", [178.08, 181.0], [-38.0, -29.86], [HEAD; 2]),
        slab("water", [201.0, 203.92], [-38.0, -29.86], [TAIL; 2]),
    ]);
    terrain
}

fn trades(source: &mut Fixture) {
    for s in &source.layers.structures {
        let kind = match s.id.as_str() {
            "block-1-1-1-building" => "drapery",
            "block-1-1-2-building" => "bakery",
            "block-1-1-3-building" => "tavern",
            "block-1-1-11-building" => "smithy",
            "block-1-1-12-building" => "shoemaker-shop",
            _ => continue,
        };
        source.layers.establishments.push(Establishment {
            id: format!("sample-{}", s.id),
            kind: kind.into(),
            structure: Some(s.id.clone()),
            parcel: Some(s.parcel.clone()),
            frontage: None,
        });
    }
}

fn landscape(yard: &mut Outdoors<'_>) -> Result<(), Failure> {
    let east = [1.0, 0.0];
    let north = [0.0, 1.0];
    let place = |axis, scale, height| Stance {
        axis,
        scale,
        height,
        market: None,
    };
    yard.place("abutment", [172.0, -34.0], place(north, None, 0.02));
    yard.place("abutment", [172.0, -90.0], place([0.0, -1.0], None, 0.02));
    yard.place(
        "bank-stair",
        [166.0, -38.0],
        place(north, Some([0.56, 5.8 / 4.5, 1.0]), -5.8),
    );
    yard.strip([166.0, -33.5], [166.0, -20.0], 1.8, 0.0)?;
    yard.strip([166.0, -20.0], [169.3, -20.0], 1.8, 0.0)?;
    for x in [
        28.0, 57.0, 90.0, 115.0, 145.0, 244.0, 263.0, 278.0, 303.0, 315.0, 355.0,
    ] {
        yard.place(
            "willow",
            [x, -26.0],
            place(east, Some([1.0, 1.0 + (x % 5.0) * 0.06, 1.0]), 0.0),
        );
        yard.place(
            "reeds",
            [x, -38.5 + bend(x) * 0.6],
            place(east, None, if x < 188.0 { -5.95 } else { -6.55 }),
        );
    }
    for x in [-80_i32, -34, 24, 65, 99, 137, 209, 255, 310, 350, 380, 415] {
        for y in [289, -158] {
            let kinds = ["pasture", "winter", "spring", "fallow", "tilled", "hay"];
            let kind = kinds[(x + y).rem_euclid(6) as usize];
            yard.place(
                &format!("field-{kind}"),
                [x.into(), y.into()],
                place(east, Some([2.15, 1.0, 1.86]), 0.0),
            );
        }
    }
    for x in [-62_i32, 420] {
        for i in 0..10 {
            let y = 12 + 23 * i;
            let kinds = ["winter", "spring", "hay", "pasture", "fallow"];
            let kind = kinds[(i + x).rem_euclid(5) as usize];
            yard.place(
                &format!("field-{kind}"),
                [x.into(), y.into()],
                place(north, Some([1.76, 1.0, 1.95]), 0.0),
            );
            if i % 3 == 0 {
                for j in 0..4 {
                    yard.place(
                        "scrub",
                        [(x - 33 + j * 4).into(), (y + 11).into()],
                        Stance::default(),
                    );
                }
            }
        }
    }
    for y in [-171.0, 318.0] {
        yard.place(
            "track",
            [172.0, y],
            place(north, Some([22.0, 1.0, 1.0]), 0.0),
        );
    }
    Ok(())
}

fn stalls(yard: &mut Outdoors<'_>, wells: &[Point]) {
    let goods = ["grain", "bakery", "butchery", "drapery"];
    for x in [
        178.0, 182.0, 190.0, 194.0, 199.3, 212.7, 218.0, 222.0, 232.0, 236.0,
    ] {
        for i in 0..7 {
            let p = [x, 89.3 + f64::from(i * 32) / 7.0];
            if wells.iter().any(|&w| length(sub(w, p)) < 5.0) {
                continue;
            }
            let market = if [178.0, 194.0, 218.0, 236.0].contains(&x) {
                "fair"
            } else {
                "weekly"
            };
            let stance = Stance {
                axis: if x < 206.0 { [0.0, 1.0] } else { [0.0, -1.0] },
                scale: None,
                height: 0.013,
                market: Some(market.into()),
            };
            let kind = goods[(x.floor() as usize + i as usize) % goods.len()];
            yard.place(&format!("table-{kind}"), p, stance.clone());
            if !(197.0..=215.0).contains(&x) {
                yard.place("awning", p, stance);
            }
        }
    }
}

pub(super) fn market_town(mut source: Fixture, has_trades: bool) -> Result<Fixture, Failure> {
    if !has_trades {
        trades(&mut source);
    }
    let layers = &mut source.layers;
    let wells: Vec<_> = layers
        .water
        .iter()
        .filter_map(|w| match w.survey {
            Some(Survey::Well { at }) => Some(metres(at)),
            _ => None,
        })
        .collect();
    for lot in &mut layers.parcels {
        if matches!(
            lot.id.as_str(),
            "lane" | "court" | "green" | "farmyard" | "garden" | "field"
        ) {
            lot.purpose.get_or_insert_with(|| lot.id.clone());
        }
    }
    let mut works = Vec::new();
    let mut yard = Outdoors::new(&mut works, 0, &[]);
    if let Some(burial) = layers.parcels.iter_mut().find(|p| p.id == "burial-ground") {
        burial.purpose = Some("cemetery".into());
        let ring: Vec<_> = burial.ring.iter().copied().map(metres).collect();
        if ring.is_empty() {
            return Err(crate::faulty("Empty sequence"));
        }
        yard.place(
            "cemetery-yard",
            centre(&ring),
            Stance {
                axis: [-1.0, 0.0],
                height: 0.013,
                ..Stance::default()
            },
        );
        yard.strip([137.0, 158.0], [142.0, 158.0], 1.8, 0.005)?;
        yard.strip([142.0, 158.0], [142.0, 151.0], 1.8, 0.005)?;
    }
    if let Some(lane) = layers
        .street_segments
        .iter_mut()
        .find(|r| r.id == "mill-lane")
    {
        lane.surveyed = true;
    }
    if let Some(mill) = layers.structures.iter_mut().find(|s| s.id == "mill") {
        mill.floor = Some(FLOOR);
    }
    landscape(&mut yard)?;
    stalls(&mut yard, &wells);
    source.views = tenure_buildings::catalogue::read(include_str!("views.json"))?;
    source.walk_stairs = true;
    source.markets = [
        ("Weekly market", vec!["weekly".into()]),
        ("Ordinary day", vec![]),
        ("Annual fair", vec!["weekly".into(), "fair".into()]),
    ]
    .into_iter()
    .map(|(label, groups)| Market {
        label: label.into(),
        groups,
    })
    .collect();
    source.terrain = Some(riverside(&mut works));
    source.works = works;
    Ok(source)
}
