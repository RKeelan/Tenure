//! The large reference town of Imperial Rome: a self-governing town of Italy about AD 79, of the size that
//! the ruleset's sketch in `docs/rulesets/imperial-rome.md` gives its reference town.

use tenure_core::geom::Point;
use tenure_core::layers::actors::{ActorRecord, HouseholdRecord};
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::position::Side;

use super::imperial_rome::{
    channel, domus, farms, garden, held_by, home, insula, let_out, owned, owned_by, persons,
    public_land, rented_shop, shop_house,
};
use super::{
    LANDLORD, LandHolder, OCCUPIER, Village, actor, family, institution, key, land_holding, manor,
    public_well, road, shop, tenant,
};
use crate::reference_town::{
    Authored, Building, Centreline, Dwelling, FloorArea, Gate, GatePlace, Gateway, GatewayPlace,
    In, Junction, Lot, Mark, Operator, Place, Plots, Quarter, QuarterBlock, Region, SlopedGrid,
    SlopedParts, Spot, Stop, Street, StreetEnd, Town, Wall, Water, WaterSite, Way,
};

/// The depth of an ordinary lot, in decimetres.
const DEPTH: u32 = 300;

/// The width of the lot of an atrium house, an insula or a lodging house, in decimetres.
const WIDE: u32 = 120;

/// The width of the lot of a house without a shop, in decimetres.
const HOME: u32 = 115;

/// The width of the lot of a house with a shop, in decimetres.
const SHOP: u32 = 85;

/// The streets that run east through the whole town, from the south: the identifier, name, width in
/// decimetres and rank of each. The western part of one has its identifier after `west-`, and the eastern
/// part after `east-`.
const ROWS: [(&str, &str, u32, &str); 8] = [
    ("south-row", "South Row", 50, "street"),
    ("well-street", "Well Street", 50, "street"),
    ("baths-street", "Baths Street", 50, "street"),
    ("forum-street", "Forum Street", 90, "main"),
    ("mill-street", "Mill Street", 50, "street"),
    ("garden-street", "Garden Street", 60, "street"),
    ("hill-street", "Hill Street", 50, "street"),
    ("north-row", "North Row", 50, "street"),
];

/// A street of the old town that runs north.
struct OldStreet {
    id: &'static str,
    name: &'static str,
    width: u32,
    rank: &'static str,
    /// The first of the [`ROWS`] that it crosses.
    first: usize,
    /// Where it crosses that and those after it.
    crossings: &'static [(i32, i32)],
}

/// The streets of the old town that run north, from the west. Bankers' Lane and Temple Lane are on either
/// side of the forum.
const OLD_STREETS: [OldStreet; 5] = [
    OldStreet {
        id: "smiths-lane",
        name: "Smiths' Lane",
        width: 40,
        rank: "lane",
        first: 0,
        crossings: &[
            (4440, 330),
            (4500, 1180),
            (4430, 2230),
            (4520, 3060),
            (4580, 4080),
            (4700, 4890),
            (4790, 5900),
            (4830, 6780),
        ],
    },
    OldStreet {
        id: "cross-street",
        name: "Cross Street",
        width: 80,
        rank: "main",
        first: 0,
        crossings: &[
            (5260, 290),
            (5230, 1290),
            (5190, 2150),
            (5210, 3130),
            (5290, 3990),
            (5400, 4980),
            (5480, 5830),
            (5540, 6780),
        ],
    },
    OldStreet {
        id: "bankers-lane",
        name: "Bankers' Lane",
        width: 40,
        rank: "lane",
        first: 0,
        crossings: &[(6080, 320), (6010, 1220), (5960, 2080)],
    },
    OldStreet {
        id: "temple-lane",
        name: "Temple Lane",
        width: 40,
        rank: "lane",
        first: 3,
        crossings: &[
            (5990, 3090),
            (6010, 4060),
            (6060, 4900),
            (6230, 5880),
            (6240, 6740),
        ],
    },
    OldStreet {
        id: "theatre-street",
        name: "Theatre Street",
        width: 50,
        rank: "street",
        first: 0,
        crossings: &[
            (6900, 250),
            (6830, 1260),
            (6760, 2160),
            (6720, 3010),
            (6640, 3930),
            (6590, 4920),
        ],
    },
];

/// A water tower, and the street fountains that it feeds.
struct Tower {
    /// Its street, and how far along it is, in decimetres.
    at: (&'static str, u32),
    /// The streets of its fountains, and how far along them they are.
    fountains: &'static [(&'static str, u32)],
}

/// The water towers, from the west. The offsets along a street that comes in from a gate count the road
/// outside it, which is 170 to 260 m long.
const TOWERS: [Tower; 12] = [
    Tower {
        at: ("fullers-street", 2200),
        fountains: &[
            ("fullers-street", 150),
            ("fullers-street", 1500),
            ("fullers-street", 2850),
            ("fullers-street", 4200),
        ],
    },
    Tower {
        at: ("field-street", 3038),
        fountains: &[("field-street", 2338), ("field-street", 3688)],
    },
    Tower {
        at: ("field-street", 7038),
        fountains: &[
            ("field-street", 5038),
            ("field-street", 6388),
            ("field-street", 7738),
        ],
    },
    Tower {
        at: ("founders-street", 3000),
        fountains: &[
            ("founders-street", 100),
            ("founders-street", 1075),
            ("founders-street", 2425),
            ("founders-street", 3775),
            ("founders-street", 5125),
            ("founders-street", 6400),
        ],
    },
    Tower {
        at: ("cross-street", 3700),
        fountains: &[
            ("cross-street", 2990),
            ("cross-street", 4340),
            ("cross-street", 5690),
            ("forum-street", 2150),
        ],
    },
    Tower {
        at: ("cross-street", 7700),
        fountains: &[
            ("cross-street", 7040),
            ("cross-street", 8390),
            ("temple-lane", 2450),
            ("temple-lane", 3350),
        ],
    },
    Tower {
        at: ("theatre-street", 2000),
        fountains: &[
            ("theatre-street", 250),
            ("theatre-street", 1500),
            ("theatre-street", 2700),
            ("theatre-street", 3900),
        ],
    },
    Tower {
        at: ("arena-street", 2958),
        fountains: &[("arena-street", 2258), ("arena-street", 3608)],
    },
    Tower {
        at: ("arena-street", 6958),
        fountains: &[
            ("arena-street", 4958),
            ("arena-street", 6308),
            ("arena-street", 7658),
        ],
    },
    Tower {
        at: ("weavers-street", 1500),
        fountains: &[("weavers-street", 800), ("weavers-street", 2200)],
    },
    Tower {
        at: ("weavers-street", 4300),
        fountains: &[
            ("weavers-street", 3600),
            ("weavers-street", 5000),
            ("weavers-street", 6300),
        ],
    },
    Tower {
        at: ("laurel-street", 1300),
        fountains: &[
            ("laurel-street", 400),
            ("laurel-street", 1400),
            ("laurel-street", 2400),
        ],
    },
];

/// The street of the public well, and how far along it the well is, in decimetres. It is where two houses
/// would otherwise be more than 80 m from water.
const WELL: (&str, u32) = ("bankers-lane", 800);

/// A road into the town, and what is along it.
struct Road {
    id: &'static str,
    name: &'static str,
    /// The gateway where it reaches the town.
    gateway: &'static str,
    /// How many villages are along it, and as many estates.
    places: u32,
    /// How many of the town's smallholders own and how many rent the fields beside it.
    farmers: (u32, u32),
}

/// The roads into the town, but for that from the harbour.
const ROADS: [Road; 6] = [
    Road {
        id: "west",
        name: "West",
        gateway: "west-forum-street-start-gateway",
        places: 4,
        farmers: (64, 33),
    },
    Road {
        id: "south-west",
        name: "South West",
        gateway: "field-street-start-gateway",
        places: 3,
        farmers: (64, 33),
    },
    Road {
        id: "south-east",
        name: "South East",
        gateway: "arena-street-start-gateway",
        places: 3,
        farmers: (63, 33),
    },
    Road {
        id: "east",
        name: "East",
        gateway: "east-forum-street-end-gateway",
        places: 4,
        farmers: (64, 33),
    },
    Road {
        id: "north",
        name: "North",
        gateway: "cross-street-end-gateway",
        places: 3,
        farmers: (64, 33),
    },
    Road {
        id: "north-west",
        name: "North West",
        gateway: "field-street-end-gateway",
        places: 3,
        farmers: (63, 33),
    },
];

/// The gateway of the harbour.
const HARBOUR: &str = "cross-street-start-gateway";

/// How many households a village has.
const VILLAGE: u32 = 50;

/// The large reference town of Imperial Rome.
///
/// It is a generic town made from the sketch. Where the sketch has no figure, the one here is a guess, and
/// is called one.
///
/// # People
///
/// It has 2,140 dwellings, each of one household, twenty times as many as the small town
/// [`imperial_rome`](super::imperial_rome()), and in shares within the sketch's for a country town:
/// 80 of notables, 60 of rich traders, 640 of shopkeepers, 580 of smallholders, 700 of labourers and 80 of
/// the destitute. At the start of a run its households average the sketch's mean of 4
/// people, slaves included. With 40 slaves of the town, that is 8,560 + 40, or 8,600 people. The sketch has
/// 8,000 to 12,000 people on 66 ha, or 120 to 180 a hectare, and starts from 10,000 people and 150 a hectare.
/// It has 20 to 60 slaves of the town. The wall is round 65 ha, so this one has 132 people a hectare. A fifth
/// of them, about 1,720, are slaves: 943 in the 140 households of the notables and rich traders, which average
/// 9.9 people, 737 in the 1,220 of the shopkeepers and smallholders, and the town's 40.
///
/// # Homes
///
/// The notables and rich traders have the 140 atrium houses, 440 shopkeepers a house with a shop and the
/// smallholders 580 without one. Each of 100 insulae has two shops, two flats and five rooms, for the
/// other 200 shopkeepers and the 700 labourers. Eight lodging houses, near the gates as in the sketch,
/// have ten beds each, one to a household of the destitute. Those 1,268 buildings and the 47 public ones
/// make 1,315, of which 78% are houses, 11% atrium houses and 8% insulae. The ruleset expects 60 to 80%, 8
/// to 20% and 4 to 10%. About half of the houses with shops are rented, which is a guess.
///
/// # Trades
///
/// It has 368 establishments. The sketch gives about three bakeries, over ten bars and cookshops and a few
/// dozen shops and workshops for every 1,000 people. The town has 30 bakeries, 120 taverns and 218 others,
/// or 3.5, 14 and 25 for every 1,000. The numbers of the weaving shops, tanneries, shoemakers' shops and
/// builders' yards are set beside demand in the documentation of the function `region`. There are ten each of
/// the smithies, potteries, carpenters' shops and fulleries, the ruleset's least for the 10,000 people that
/// the sketch starts from. The 20 butcheries, 10 grain shops, 3 banks and 3 tax offices are guesses.
/// Of the 640 shops, 276 have no establishment, some of them for the sketch's physicians, teachers and
/// scribes, whose trades the ruleset gives no kind of establishment.
///
/// # Plan
///
/// The old town, in the middle, has bent streets round the forum. Regular quarters on sloped grids lie to
/// the west and the east of it, at an angle of about 12° to each other. Every street that runs east goes on
/// through all three. Forum Street, the widest, leads from the West Gate to the East Gate, and Cross Street
/// from the Harbour Gate to the North Gate. Three more roads come in through gates in the regular quarters.
/// The wall is about 3.1 km long, about 7 m outside the outer streets. It cuts straight across the stepped
/// corners of the grids, and the ground between them and it is open and empty. The sea is about 260 m south
/// of the wall, along the whole southern edge of the map, and the roads from the Field Gate and the Arena
/// Gate leave the map before they reach it. The plan is a guess, with the line of the wall, its 19 towers
/// and the shore. The sketch gives a town of this kind an irregular old centre beside regular blocks. Lanes
/// are 4 m wide, streets 5 or 6 m and main streets 8 or 9 m, all within the sketch's ranges.
///
/// The lots of the atrium houses are about 30 m deep and 9.7 to 17.4 m wide, where the sketch has 25 to 40 m
/// by 8 to 15 m. Three in 100 are wider than that, and four in 100 are shallower, for the shape of their
/// blocks. An insula covers 170 to 300 square metres, which is less than the 300 to 1,000 of those at Rome
/// and Ostia. That it is smaller in a country town is a guess.
///
/// Ground is kept for a theatre, a large garden by the South Row of the old town, and for an amphitheatre,
/// the open ground in the south-eastern corner. Both are public land. The verges of the roads outside the
/// gates are empty, as room for tombs.
///
/// # Water
///
/// The aqueduct comes in beside the North Gate to a tank, from which pipes run to twelve water towers,
/// about as many as the sketch gives Pompeii, to the three baths and, through the towers, to 40 street
/// fountains and to the houses of 40 notables, which is a guess at how many have piped water. The pipe of
/// each house comes from the nearest tower, which is at most 150 m away. That is a fountain to about 215
/// people, and the sketch has one for 200 to 300, none more than 80 m from a house. Two houses are further
/// than that from any, each with a shop, and rely on a public well. Each atrium house has a well of its
/// own. At the equivalent of three-quarters of a man to each of its people, and 10.5 L a day to a man, the
/// town needs about 68,000 L a day. The ruleset gives the aqueduct no yield to set against that.
///
/// # Food
///
/// The sums of the grain, wine and wool of its region, and of the grain it buys by sea, are in the
/// documentation of the function `region`.
///
/// # Upkeep
///
/// The municipality's leases of public land bring about 222,000 HS a year, within the 100,000 to
/// 300,000 HS that the sketch gives a town of 10,000. To stay within that, the town owns half of the
/// pasture and woods of its territory, where the small town owns two fifths outside the estate. The
/// half is a guess. The slaves of the town cost 16,000 HS and the games of its chief magistrates 4,000.
/// The ruleset's charges for the upkeep of the kinds of work that the town has, and for its cults, take
/// less than two-thirds of the revenue. The town keeps two of the three warehouses, and the merchant the
/// third.
#[must_use]
pub fn imperial_rome_large() -> Town {
    let (west, east) = (west_streets(), east_streets());
    let mut junctions = junctions();
    junctions.extend(west.junctions);
    junctions.extend(east.junctions);
    let [theatre, forum] = [(0, 4), (2, 2)].map(|(row, column)| middle(&junctions, row, column));
    let quarters = vec![
        old_town(&junctions),
        upper_town(&junctions),
        west_quarter(west.blocks),
        east_quarter(east.blocks),
    ];
    let mut ways = old_streets();
    ways.extend(west.ways);
    ways.extend(east.ways);
    let ground = |id: &str, name: &str, inside| {
        Plots::listed(id, inside).open(held_by("municipality").name(name))
    };
    Town {
        mark: Mark::Canon,
        district: Some("town".into()),
        ways,
        junctions,
        plots: vec![
            forum_block(forum),
            ground("theatre-garden", "The Theatre Garden", theatre),
            ground("arena-field", "The Arena Field", at(10_200, 1700)),
        ],
        quarters,
        wall: Some(wall()),
        water: water(),
        actors: actors(),
        households: households(),
        persons: persons(),
        region: region(),
        ..Town::default()
    }
}

/// The point at `x` and `y`, in decimetres.
const fn at(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

/// The junctions that are not of the regular quarters: the crossings of the old town, and the ends of the
/// roads that go on from streets of those quarters.
fn junctions() -> Vec<Junction> {
    let junction = |id: String, (x, y)| Junction::new(id, Place::Point(at(x, y)));
    let old = OLD_STREETS.iter().flat_map(|street| {
        let rows = &ROWS[street.first..];
        street
            .crossings
            .iter()
            .zip(rows)
            .map(move |(&at, row)| junction(format!("{}-x-{}", street.id, row.0), at))
    });
    let roads = [
        ("west-road-end", (-2110, 3600)),
        ("field-road-end", (2117, -1500)),
        ("hill-road-end", (3035, 9514)),
        ("arena-road-end", (8602, -1500)),
        ("east-road-end", (13_310, 3772)),
    ];
    old.chain(roads.map(|(id, at)| junction(id.into(), at)))
        .collect()
}

/// The crossings along the old town's part of the street `row` of [`ROWS`], from the west. The first and
/// the last are on the edges of the regular quarters.
fn crossings(row: usize) -> Vec<String> {
    let id = ROWS[row].0;
    let old = OLD_STREETS.iter().filter(|street| {
        let rows = street.first..street.first + street.crossings.len();
        rows.contains(&row)
    });
    let old = old.map(|street| format!("{}-x-{id}", street.id));
    let west = format!("founders-street-x-west-{id}");
    let east = format!("new-lane-x-east-{id}");
    [west].into_iter().chain(old).chain([east]).collect()
}

/// The streets of the old town, and the row round the ground in the south-eastern corner.
fn old_streets() -> Vec<Way> {
    let mut ways: Vec<Way> = OLD_STREETS
        .iter()
        .map(|street| {
            let rows = &ROWS[street.first..];
            let crossings = street.crossings.iter().zip(rows);
            let crossings = crossings.map(|(_, row)| format!("{}-x-{}", street.id, row.0));
            let mut stops: Vec<Stop> = crossings.map(Stop::Junction).collect();
            if street.id == "cross-street" {
                // It comes in from the harbour, and goes on as the north road.
                stops.insert(0, at(5300, -2300).into());
                stops.push(at(5600, 9300).into());
            }
            through(street.id, street.name, (street.width, street.rank), stops)
        })
        .collect();
    ways.extend(
        ROWS.iter()
            .enumerate()
            .map(|(n, &(id, name, width, rank))| {
                let stops = crossings(n).into_iter().map(Stop::Junction).collect();
                through(id, name, (width, rank), stops)
            }),
    );
    let arena = [
        Stop::Junction("weavers-street-x-east-south-row".into()),
        at(10_380, 850).into(),
        at(10_780, 1560).into(),
        Stop::Junction("laurel-street-x-east-baths-street".into()),
    ];
    ways.push(through(
        "arena-row",
        "Arena Row",
        (50, "street"),
        arena.into(),
    ));
    ways
}

/// The paved street `id`, called `name`, that curves through `stops`.
fn through(id: &str, name: &str, (width, rank): (u32, &str), mut stops: Vec<Stop>) -> Way {
    let start = stops.remove(0);
    Way::new(id, start)
        .curve(stops, width, "road")
        .rank(rank)
        .name(name)
        .work("paving")
}

/// A point in the block of the old town that is north of the street `row` of [`ROWS`] and in the column
/// `column` from the west, both counted from 0.
fn middle(junctions: &[Junction], row: usize, column: usize) -> Point {
    let (south, north) = (crossings(row), crossings(row + 1));
    // A street that starts or ends at one of the rows has no part in some of the blocks beside it.
    let streets: Vec<(&String, &String)> = south
        .iter()
        .filter_map(|id| {
            let street = |id: &String| id.split_once("-x-").map(|(street, _)| street.to_owned());
            let same = north.iter().find(|other| street(other) == street(id))?;
            Some((id, same))
        })
        .collect();
    let corners = [streets[column], streets[column + 1]].map(|(south, north)| [south, north]);
    let corners = corners.as_flattened().iter().map(|&id| {
        let found = junctions.iter().find(|junction| junction.id == *id);
        match found.map(|junction| &junction.place) {
            Some(&Place::Point(at)) => at,
            _ => panic!("the crossing `{id}` is at a point"),
        }
    });
    let sum = corners.fold((0, 0), |(x, y), at| (x + at.x, y + at.y));
    at(sum.0 / 4, sum.1 / 4)
}

/// The streets of a regular quarter that run east, `apart` decimetres from one to the next, with
/// identifiers that start with `side`.
fn rows(side: &str, side_name: &str, apart: i32) -> Vec<Street> {
    let rows = ROWS.iter().zip(0..);
    rows.map(|(&(id, name, width, rank), n)| {
        Street::new(format!("{side}-{id}"), n * apart, width, "road")
            .rank(rank)
            .name(format!("{side_name} {name}"))
            .work("paving")
    })
    .collect()
}

/// The streets of a regular quarter that run north, 68 m from one to the next.
fn columns(streets: [(&str, &str, u32); 6]) -> Vec<Street> {
    let streets = streets.into_iter().zip(0..);
    streets
        .map(|((id, name, width), n)| {
            let rank = if width > 40 { "street" } else { "lane" };
            Street::new(id, n * 680, width, "road")
                .rank(rank)
                .name(name)
                .work("paving")
        })
        .collect()
}

/// The regular streets to the west, at a slope of 12 to 1 down to the east.
fn west_streets() -> SlopedParts {
    let parts = SlopedGrid::new(at(250, 600), (12, -1))
        .north(columns([
            ("willow-lane", "Willow Lane", 40),
            ("fullers-street", "Fullers' Street", 50),
            ("vine-lane", "Vine Lane", 40),
            ("field-street", "Field Street", 60),
            ("potters-lane", "Potters' Lane", 40),
            ("founders-street", "Founders' Street", 50),
        ]))
        .east(rows("west", "West", 930))
        .within(vec![
            at(1540, 420),
            at(3700, 250),
            at(4240, 6870),
            at(2090, 7050),
            at(2000, 6110),
            at(1325, 6170),
            at(1245, 5245),
            at(575, 5300),
            at(340, 2385),
            at(1015, 2325),
            at(935, 1405),
            at(1620, 1345),
        ])
        .meets("west-forum-street", StreetEnd::Start, "west-road-end")
        .meets("field-street", StreetEnd::Start, "field-road-end")
        .meets("field-street", StreetEnd::End, "hill-road-end")
        .lay();
    parts.expect("the streets of the western quarter are inside its outline")
}

/// The regular streets to the east, at a slope of 8 to 1 up to the east.
fn east_streets() -> SlopedParts {
    let parts = SlopedGrid::new(at(7700, 260), (8, 1))
        .north(columns([
            ("new-lane", "New Lane", 40),
            ("arena-street", "Arena Street", 60),
            ("fig-lane", "Fig Lane", 40),
            ("weavers-street", "Weavers' Street", 50),
            ("olive-lane", "Olive Lane", 40),
            ("laurel-street", "Laurel Street", 50),
        ]))
        .east(rows("east", "East", 930))
        .within(vec![
            at(7640, 180),
            at(9790, 440),
            at(9560, 2300),
            at(10_910, 2460),
            at(10_560, 5370),
            at(9890, 5290),
            at(9770, 6210),
            at(9100, 6130),
            at(8980, 7050),
            at(6820, 6780),
        ])
        .meets("arena-street", StreetEnd::Start, "arena-road-end")
        .meets("east-forum-street", StreetEnd::End, "east-road-end")
        .lay();
    parts.expect("the streets of the eastern quarter are inside its outline")
}

/// The wall, with a gate on each of the seven roads.
fn wall() -> Wall {
    let line = Centreline::new(at(1560, 385))
        .straight(at(3640, 215))
        .straight(at(7713, 156))
        .straight(at(9737, 409))
        .curve([at(10_440, 760), at(10_885, 1530), at(10_950, 2540)])
        .straight(at(10_600, 5330))
        .straight(at(9790, 6230))
        .straight(at(9010, 7080))
        .straight(at(6880, 6822))
        .straight(at(4184, 6915))
        .straight(at(2080, 7085))
        .straight(at(1310, 6190))
        .straight(at(545, 5300))
        .straight(at(300, 2400))
        .straight(at(925, 1390))
        .straight(at(1560, 385));
    let gates = [
        ("cross-street", 1, "Harbour Gate"),
        ("arena-street", 1, "Arena Gate"),
        ("east-forum-street", 1, "East Gate"),
        ("cross-street", 2, "North Gate"),
        ("field-street", 2, "Hill Gate"),
        ("west-forum-street", 1, "West Gate"),
        ("field-street", 1, "Field Gate"),
    ];
    let wall = Wall::along("town-wall", "town-wall", line, 30)
        .name("The Town Wall")
        .towers("tower", 2200);
    gates.into_iter().fold(wall, |wall, (street, n, name)| {
        wall.gate(Gate::new(street, GatePlace::Crossing(n), "gate").name(name))
    })
}

/// The sea and the harbour, and the water of the streets. The sea is two strips that overlap: a straight one
/// along the southern edge of the map, and a narrower one that bends, which gives it an uneven shore. They
/// are of the same kind of water as the harbour, since the ruleset has none for the sea. The harbour is a
/// basin in the shore, at the end of the road from the Harbour Gate, and has the works. The aqueduct comes in
/// beside the North Gate, the highest point of the town.
fn water() -> Vec<Water<WaterSite>> {
    let on = |street: &str, offset, side| WaterSite::Street {
        street: street.into(),
        offset,
        side,
    };
    let line = |line: [Point; 2], width| WaterSite::Line {
        line: line.into(),
        width,
    };
    let shore = Centreline::new(at(-2800, -2610)).curve([
        at(-2100, -2610),
        at(-1250, -2660),
        at(-600, -2590),
        at(350, -2570),
        at(1250, -2640),
        at(2150, -2720),
        at(3000, -2700),
        at(3900, -2620),
        at(4800, -2630),
        at(5700, -2640),
        at(6600, -2690),
        at(7300, -2620),
        at(8000, -2640),
        at(8900, -2560),
        at(9800, -2570),
        at(10_700, -2680),
        at(11_600, -2700),
        at(12_300, -2620),
        at(13_200, -2600),
        at(14_000, -2600),
    ]);
    let shore = WaterSite::Along {
        centreline: shore,
        width: 300,
    };
    let sea = line([at(-2800, -3050), at(14_000, -3050)], 800);
    let harbour = line([at(4800, -2430), at(5800, -2430)], 200);
    let aqueduct = line([at(5730, 9300), at(5620, 6850)], 6);
    let mut water = vec![
        Water::new("harbour", sea).id("sea").name("The Sea"),
        Water::new("harbour", shore).id("shore"),
        Water::new("harbour", harbour)
            .id("harbour")
            .name("The Harbour")
            .work("harbour"),
        Water::new("aqueduct", aqueduct)
            .conduit()
            .id("town-aqueduct")
            .name("The Aqueduct")
            .work("aqueduct"),
        Water::new("distribution-tank", on("cross-street", 9130, Side::Right))
            .id("distribution-tank")
            .name("The Distribution Tank")
            .work("distribution-tank")
            .fed_by("town-aqueduct"),
    ];
    let mut fountains = 0;
    for (tower, n) in TOWERS.iter().zip(1..) {
        let id = format!("water-tower-{n}");
        for &(street, offset) in tower.fountains {
            fountains += 1;
            let fountain = Water::new("fountain", on(street, offset, Side::Left))
                .id(format!("fountain-{fountains}"))
                .work("fountain")
                .fed_by(id.clone());
            water.push(fountain);
        }
        let (street, offset) = tower.at;
        let tower = Water::new("water-tower", on(street, offset, Side::Right))
            .id(id)
            .work("water-tower")
            .fed_by("distribution-tank");
        water.push(tower);
    }
    let (street, offset) = WELL;
    let well = public_well("public-well", "bankers-well", street, offset, Side::Left);
    water.push(well.name("The Bankers' Well"));
    water
}

/// A lot of the municipality's with a public building of the kind `kind`, `height` centimetres high.
fn public(kind: &str, height: u32) -> Lot {
    held_by("municipality").building(Building::new(kind, height))
}

/// The forum, open to the streets on all four sides between the public buildings along Forum Street and those
/// along Baths Street. `inside` is a point in it.
fn forum_block(inside: Point) -> Plots {
    let named = |kind: &str, height, name: &str| {
        held_by("municipality").building(Building::new(kind, height).name(name))
    };
    let augustales = Building::new("guild-hall", 600).name("The Hall of the Augustales");
    let north = [
        (
            named("market-hall", 500, "The Market Hall"),
            300,
            at(5400, 2950),
        ),
        (
            named("temple", 1200, "The Forum Temple"),
            260,
            at(5670, 2940),
        ),
        (named("basilica", 1200, "The Basilica"), 280, at(6370, 2900)),
        (
            named("portico", 500, "The Bankers' Portico"),
            160,
            at(6590, 2880),
        ),
    ];
    let south = [
        (
            named("town-hall", 700, "The Council House"),
            220,
            at(5350, 2270),
        ),
        (
            held_by("augustales").building(augustales),
            160,
            at(5540, 2260),
        ),
        (
            named("portico", 500, "The West Portico"),
            300,
            at(5770, 2250),
        ),
        (
            named("temple", 1200, "The Emperor's Temple"),
            260,
            at(6050, 2230),
        ),
        (
            named("portico", 500, "The East Portico"),
            300,
            at(6330, 2240),
        ),
        (
            named("latrine", 350, "The Forum Latrine"),
            90,
            at(6525, 2260),
        ),
    ];
    let north = north.map(|(lot, width, at)| (lot.width(width).depth(400), at));
    let south = south.map(|(lot, width, at)| (lot.width(width).depth(250), at));
    let lots = north.into_iter().chain(south);
    let block = lots.fold(Plots::listed("forum", inside), |block, (lot, at)| {
        block.lot_at(lot, at)
    });
    block.open(
        held_by("municipality")
            .name("The Forum")
            .ground("market-place"),
    )
}

/// `lot` at the size of the lot of an atrium house.
fn great(lot: Lot) -> Lot {
    lot.width(WIDE).depth(DEPTH)
}

/// `lot`, which has an atrium house, with a private pipe from the water tower `tower` to the pool in its
/// atrium.
fn piped(lot: Lot, tower: &str) -> Lot {
    let atrium = Spot {
        along: 50,
        back: 60,
    };
    lot.water(Water::new("private-pipe", atrium).fed_by(tower))
}

/// `quarter` with atrium houses of notables that have a private pipe. Each of `houses` is the number of a
/// water tower, a block beside it and how many of the houses are there, which that tower feeds.
fn piped_houses(quarter: Quarter, houses: &[(u32, &str, usize)]) -> Quarter {
    houses
        .iter()
        .fold(quarter, |quarter, &(tower, block, count)| {
            let lot = piped(domus(owned("notables")), &format!("water-tower-{tower}"));
            quarter.lots_in("notable", count, great(lot), In::Block(block.into()))
        })
}

/// `quarter` with `count` atrium houses of the kind `kind`, like `lot`, along the street `street`.
fn great_houses(quarter: Quarter, kind: &str, count: usize, lot: Lot, street: &str) -> Quarter {
    quarter.lots_in(kind, count, great(lot), In::Street(street.into()))
}

/// `quarter` with a house with a shop for each establishment of `trades`, which are a kind and how many there
/// are of it, and with `idle` more that have none. Half of those of each kind are rented, and of the odd ones
/// left over, every second one.
fn shops(quarter: Quarter, trades: &[(&str, usize)], idle: usize) -> Quarter {
    let trades = trades.iter().map(|&(kind, count)| (Some(kind), count));
    let mut odd = false;
    trades
        .chain([(None, idle)])
        .fold(quarter, |quarter, (trade, count)| {
            let kind = trade.unwrap_or("shop-house");
            let size = |lot: Lot| lot.width(SHOP).depth(DEPTH);
            let rented = (count + usize::from(odd)) / 2;
            odd ^= !count.is_multiple_of(2);
            quarter.lots(kind, rented, size(rented_shop(trade))).lots(
                kind,
                count - rented,
                size(shop_house(trade)),
            )
        })
}

/// `quarter` with insulae, with a tavern in each of `taverns`, a weaving shop in each of `weavers` and no
/// establishment in each of `idle`, where `place` says.
fn insulae(quarter: Quarter, [taverns, weavers, idle]: [usize; 3], place: &In) -> Quarter {
    let trades = [
        (Some("tavern"), taverns),
        (Some("weaving-shop"), weavers),
        (None, idle),
    ];
    trades.into_iter().fold(quarter, |quarter, (trade, count)| {
        let mut lot = insula(trade).width(WIDE).depth(DEPTH);
        // Deep enough for its dwellings on the narrowest of its lots.
        for building in &mut lot.buildings {
            building.depth = Some(180);
        }
        quarter.lots_in("insula", count, lot, place.clone())
    })
}

/// A lodging house, which lets ten beds by the night.
fn lodging_house() -> Lot {
    let building = Building::new("lodging-house", 550).depth(110);
    let building = (0..10).fold(building, |building, _| {
        let bed = Dwelling::new("bed", FloorArea::SquareMetres(6));
        building.dwelling(bed.held(tenant("lodging", "destitute")))
    });
    let_out(building).width(WIDE).depth(DEPTH)
}

/// `quarter` with a lodging house at each of `places`, which are just inside the gates, close to the street
/// that comes in there.
fn lodging_houses(quarter: Quarter, places: &[(i32, i32)]) -> Quarter {
    places.iter().fold(quarter, |quarter, &(x, y)| {
        quarter.lots_in("lodging-house", 1, lodging_house(), In::Place(at(x, y)))
    })
}

/// `quarter` with `homes` houses of smallholders and `shrines` street shrines. The ground that its lots
/// leave, beside the streets and in the middle of its blocks, is gardens.
fn homes(quarter: Quarter, homes: usize, shrines: usize) -> Quarter {
    let shrine = held_by("municipality").building(Building::new("shrine", 400).depth(50));
    quarter
        .lots("home", homes, home().width(HOME).depth(DEPTH))
        .lots("shrine", shrines, shrine.width(40).depth(DEPTH))
        .open(garden())
}

/// A public baths, with its pipe from the distribution tank.
fn baths() -> Lot {
    let pipe = Spot {
        along: 20,
        back: 10,
    };
    let pipe = Water::new("bath-pipe", pipe).fed_by("distribution-tank");
    public("baths", 800).water(pipe).width(300).depth(DEPTH)
}

/// The older part of the town, from the Harbour Gate to two blocks beyond the forum, with more shops
/// and insulae than any other quarter. The merchant's warehouse and two of the town's are by the Harbour Gate.
fn old_town(junctions: &[Junction]) -> Quarter {
    let forum = In::Street("forum-street".into());
    let harbour = In::Street("south-row".into());
    let mut quarter = Quarter::new("old-town");
    for row in 0..5 {
        // The forum takes the place of two blocks.
        let columns = if row == 2 { 4 } else { 5 };
        for column in 0..columns {
            if ![(0, 4), (2, 2)].contains(&(row, column)) {
                let name = format!("{}-{}", column + 1, row + 1);
                quarter = quarter.block(name, middle(junctions, row, column));
            }
        }
    }
    let warehouse = || Building::new("warehouse", 500);
    let merchant = shop(
        domus(owned_by("merchant-household")),
        "grain-shop",
        Operator::party("merchant-household"),
    );
    let banker = Operator::open("urban-ownership", OCCUPIER);
    let bank = shop(domus(owned("rich-traders")), "bank", banker);
    let cross = "cross-street";
    let quarter = quarter
        .lots_in("baths", 1, baths(), In::Street(cross.into()))
        .lots("temple", 2, public("temple", 1200).width(200).depth(DEPTH))
        .lots("portico", 1, public("portico", 500).width(200).depth(DEPTH))
        .lots_in(
            "warehouse",
            2,
            public("warehouse", 500).width(150).depth(DEPTH),
            harbour.clone(),
        )
        .lots_in(
            "warehouse",
            1,
            held_by("merchant-household")
                .building(warehouse())
                .width(150)
                .depth(DEPTH),
            harbour,
        );
    let quarter = lodging_houses(quarter, &[(5150, 480), (5390, 500)]);
    // The chief magistrates' houses are on either side of Cross Street, by the water tower.
    let magistrates = [
        ("first-magistrate-household", at(5400, 1700)),
        ("second-magistrate-household", at(5060, 1700)),
    ];
    let quarter = magistrates
        .into_iter()
        .fold(quarter, |quarter, (household, place)| {
            let lot = great(piped(domus(owned_by(household)), "water-tower-5"));
            quarter.lots_in("notable", 1, lot, In::Place(place))
        });
    let traders = [(1, merchant), (3, bank), (14, domus(owned("rich-traders")))];
    let quarter = traders.into_iter().fold(quarter, |quarter, (count, lot)| {
        great_houses(quarter, "trader", count, lot, cross)
    });
    let piped = [(4, "1-4", 2), (5, "2-1", 2), (5, "3-1", 1), (7, "4-3", 3)];
    let quarter = piped_houses(quarter, &piped).lots("notable", 6, great(domus(owned("notables"))));
    let quarter = insulae(quarter, [30, 0, 0], &forum);
    let quarter = insulae(quarter, [0, 8, 8], &In::Any);
    let quarter = shops(
        quarter,
        &[
            ("bakery", 9),
            ("tavern", 22),
            ("butchery", 8),
            ("weaving-shop", 19),
            ("shoemaker-shop", 8),
            ("builders-yard", 3),
            ("fullery", 3),
            ("pottery", 1),
            ("smithy", 3),
            ("carpenter-shop", 3),
            ("grain-shop", 5),
            ("tax-office", 3),
        ],
        63,
    );
    homes(quarter, 70, 6)
}

/// The part of the old town towards the North Gate, with larger houses and gardens.
fn upper_town(junctions: &[Junction]) -> Quarter {
    let mut quarter = Quarter::new("upper-town");
    for row in 5..7 {
        for column in 0..4 {
            let name = format!("{}-{}", column + 1, row - 4);
            quarter = quarter.block(name, middle(junctions, row, column));
        }
    }
    let quarter = quarter
        .lots("temple", 1, public("temple", 1200).width(200).depth(DEPTH))
        .lots("notable", 4, great(domus(owned("notables"))))
        .lots("trader", 6, great(domus(owned("rich-traders"))));
    let quarter = lodging_houses(quarter, &[(5650, 6590)]);
    let piped = [(6, "2-1", 2), (6, "3-1", 2), (6, "2-2", 1), (6, "3-2", 1)];
    let quarter = piped_houses(quarter, &piped);
    let quarter = insulae(quarter, [4, 2, 2], &In::Any);
    let quarter = shops(
        quarter,
        &[
            ("bakery", 2),
            ("tavern", 3),
            ("butchery", 1),
            ("weaving-shop", 5),
            ("shoemaker-shop", 1),
            ("builders-yard", 2),
            ("fullery", 1),
            ("carpenter-shop", 1),
        ],
        14,
    );
    homes(quarter, 55, 2)
}

/// What the two regular quarters each have on the street `main`: baths with an exercise court, and the
/// insulae. They also each have a latrine and a tannery.
fn regular(id: &str, blocks: Vec<QuarterBlock>, main: &str, insula: [usize; 3]) -> Quarter {
    let along = In::Street(main.into());
    let latrine = held_by("municipality").building(Building::new("latrine", 350).depth(120));
    let quarter = Quarter::new(id)
        .blocks(blocks)
        .lots_in("baths", 1, baths(), along.clone())
        .lots_in(
            "palaestra",
            1,
            public("palaestra", 450).width(200).depth(DEPTH),
            along.clone(),
        )
        .lots("latrine", 1, latrine.width(100).depth(DEPTH));
    insulae(quarter, insula, &along)
}

/// The regular quarter to the west, whose blocks are `blocks`.
fn west_quarter(blocks: Vec<QuarterBlock>) -> Quarter {
    let main = "west-forum-street";
    let quarter = regular("west-quarter", blocks, main, [14, 8, 2])
        .lots("temple", 2, public("temple", 1200).width(200).depth(DEPTH))
        .lots("notable", 16, great(domus(owned("notables"))));
    let quarter = lodging_houses(quarter, &[(710, 3560), (2190, 650), (2910, 6690)]);
    let piped = [
        (1, "1-4", 2),
        (1, "2-4", 2),
        (2, "3-2", 2),
        (2, "4-2", 1),
        (3, "3-6", 2),
        (3, "4-6", 2),
        (4, "5-4", 1),
    ];
    let quarter = piped_houses(quarter, &piped);
    let quarter = great_houses(quarter, "trader", 18, domus(owned("rich-traders")), main);
    let quarter = shops(
        quarter,
        &[
            ("bakery", 10),
            ("tavern", 18),
            ("butchery", 6),
            ("weaving-shop", 25),
            ("shoemaker-shop", 6),
            ("tannery", 1),
            ("builders-yard", 8),
            ("fullery", 3),
            ("pottery", 5),
            ("smithy", 4),
            ("carpenter-shop", 3),
            ("grain-shop", 2),
        ],
        44,
    );
    homes(quarter, 230, 6)
}

/// The regular quarter to the east, whose blocks are `blocks`.
fn east_quarter(blocks: Vec<QuarterBlock>) -> Quarter {
    let main = "east-forum-street";
    let quarter = regular("east-quarter", blocks, main, [12, 7, 3])
        .lots("temple", 1, public("temple", 1200).width(200).depth(DEPTH))
        .lots("notable", 14, great(domus(owned("notables"))));
    let quarter = lodging_houses(quarter, &[(8450, 560), (10_480, 3660)]);
    let piped = [
        (8, "1-1", 1),
        (8, "2-1", 1),
        (9, "1-6", 2),
        (9, "2-6", 2),
        (11, "3-5", 2),
        (11, "4-5", 2),
        (12, "5-4", 2),
    ];
    let quarter = piped_houses(quarter, &piped);
    let quarter = great_houses(quarter, "trader", 18, domus(owned("rich-traders")), main);
    let quarter = shops(
        quarter,
        &[
            ("bakery", 9),
            ("tavern", 17),
            ("butchery", 5),
            ("weaving-shop", 25),
            ("shoemaker-shop", 5),
            ("tannery", 1),
            ("builders-yard", 8),
            ("fullery", 3),
            ("pottery", 4),
            ("smithy", 3),
            ("carpenter-shop", 3),
            ("grain-shop", 2),
        ],
        40,
    );
    homes(quarter, 225, 6)
}

/// The corporate actors, whose powers are those of the small town's. The emperor is seated outside the map.
fn actors() -> Vec<Authored<ActorRecord>> {
    let mut everywhere = vec!["town".to_owned(), HARBOUR.into()];
    for road in &ROADS {
        everywhere.push(road.gateway.into());
        everywhere.push(format!("{}-fields", road.id));
        for n in 1..=road.places {
            everywhere.push(format!("{}-village-{n}", road.id));
            everywhere.push(format!("{}-estate-{n}", road.id));
        }
    }
    let everywhere: Vec<&str> = everywhere.iter().map(String::as_str).collect();
    let municipality = ("municipality", "municipality", "The Municipality");
    vec![
        actor(
            ("emperor", "emperor", "The Emperor"),
            None,
            true,
            &everywhere,
        ),
        actor(municipality, Some("emperor"), false, &everywhere),
        actor(
            ("augustales", "augustales", "The Augustales"),
            None,
            false,
            &["town"],
        ),
    ]
}

/// The authored households: the exceptional ones, which are the small town's, and the slaves of the town, in
/// the middle of the 20 to 60 that the sketch gives a town of 10,000.
fn households() -> Vec<Authored<HouseholdRecord>> {
    vec![
        family("first-magistrate-household", "notables"),
        family("second-magistrate-household", "notables"),
        family("merchant-household", "rich-traders"),
        institution("town-slaves", "public-slaves", "municipality", 40),
    ]
}

/// The region: along each of six roads, three or four villages of 50 households, as many estates and a tract
/// of the fields that the townspeople work. There are 20 villages, 20 estates and 6 tracts, on 226 square
/// kilometres. The sketch gives a territory of a few hundred, within 15 km. The furthest places are 14 km
/// away. How many places there are, and how far away each is, is a guess.
///
/// # The town's bread
///
/// As in the small town, a hectare of wheat land gives 325 kg of wheat a year, a tenth of what is stored on a
/// farm is lost, a person eats 200 kg a year, and a household of the country has 4 people.
///
/// - The villages' 4,500 ha give 1,463 t, or 1,316 t after losses. Their 4,000 people eat 800 t, which
///   leaves 516 t.
/// - The estates' 2,000 ha give 650 t, or 585 t after losses. Their 1,331 slaves eat 266 t, which leaves
///   319 t.
/// - The 1,800 ha of the town's fields give 585 t, or 527 t after losses.
///
/// That is 1,362 t, and the town's 8,600 people eat 1,720 t. The other 358 t, or 21%, is bought in the
/// Campanian market and comes by sea. The pulses are not counted.
///
/// # What comes and goes by sea
///
/// The sketch has the reference town fed "from within 15 km and by sea", buy from the Campanian market and
/// export wine. It does not describe a shore or a harbour. These are guesses: a shore along the south of the
/// map, and a basin in it 250 m from the Harbour Gate, with 100 m of harbour works.
///
/// - The ruleset's Campanian market sells wheat without limit at 0.45 HS a kilogram, so 358 t costs about
///   161,000 HS. A `sea-port` passes 300 t a day in the open season and 1,500 t in the safe one, and a
///   merchant ship carries 100 t. The wheat is four loads, and two days' work for the port at its lower
///   rate. At the ruleset's 0.06 HS a tonne-kilometre, and over 50 km of sea, which is a guess, it costs
///   about 1,100 HS to carry.
/// - The 1,098 ha of vines give 2,306,000 litres of wine. By the ladders of wants, a man drinks 410 mL a day,
///   or 275 mL if a labourer, and the destitute drink none. The town has 2,240 people in the households of
///   labourers and 250 in those of the destitute. The other 6,110, the 4,000 of the villages, taken as
///   smallholders, and the estates' 1,331 slaves drink the 410 mL. At the equivalent of three-quarters of a
///   man to each person, they all drink about 1,453,000 litres. The other 853,000 litres, or 853 t, are nine
///   loads, and go out through the same port. The Campanian market buys wine without limit at 0.55 HS a litre,
///   so they bring about 469,000 HS, and cost about 2,600 to carry. That pays for the wheat, with about
///   305,000 HS to spare.
///
/// The ruleset lets a bakery buy wheat at a gateway, and has those who make wine send out what the town is
/// not short of.
///
/// # The estates' slaves
///
/// By the ruleset's labour, in days of eight hours, a year of an estate takes:
///
/// - 1,513 days for the wheat, pulses, coarse grain and hay, threshing included;
/// - 4,637 for 30 ha of vines and their wine;
/// - 1,040 for 20 ha of olives, and 54 for the garden;
/// - 597 for the pasture, which carries 180 sheep and goats on half of it and 30 cattle on the other, and
///   their cheese, and 190 for 80 pigs;
/// - 1,000 for 300 cubic metres of stone, if it has a quarry, as 13 of the 20 have;
/// - about 900 to grind and bake the slaves' own bread.
///
/// An estate has a hundredth of the woods, so it cuts 42 t of
/// the 4,200 t of firewood that the town and country burn: 2,860 t for cooking and heating, 210 t for the
/// bakeries, 980 t for bread baked at home and 149 t for the kilns, smithies and carpenters. That is 350
/// days' work, and the whole is about 10,300 days for an estate with a quarry and 9,200 for one without. At
/// 250 days a year, that is 41 people and 37, and with three in five of the slaves fit for work, 69 slaves
/// and 62.
///
/// # Cloth
///
/// The town wants about 9,400 kg of cloth a year and the estates' slaves 1,450 kg, which take 13.0 t of
/// wool. At 6 sheep to a hectare and 1.4 kg of wool from each, that is the wool of 1,550 of the 5,200 ha of
/// pasture. It is the work of 43 weavers. The town has 99, who can make more than twice what is wanted. They
/// are 11.5 for every 1,000 people, where the ruleset expects at most ten, for a town that sells cloth. The
/// households of the villages are taken to make their own.
///
/// # Stone
///
/// At the ruleset's one per cent of what they took to build, or one and a half for the baths, the upkeep of
/// the town's buildings and works takes about 3,570 cubic metres of stone a year, 37,460 days of builders and
/// 12,490 of labourers. The 18 km of paved streets are 190 cubic metres, 600 days and 200 of that. The
/// quarry of an estate yields 300 cubic metres in 150 days, so the 13 give 3,900. The 21 builders' yards,
/// of ten builders each, work 52,500 days, at 250 to a builder. That is 9% more stone and 40% more days
/// than the upkeep takes, which is the work of 15 yards. The yards are 2.4 for every 1,000 people, where
/// the ruleset expects at most two.
///
/// # Its trades
///
/// If every household of the town, and each of the 1,000 in the villages as a smallholder's, buys what its
/// ladder of wants gives in a year, the work at 250 days a year to a worker is:
///
/// - bread for all but the smallholders, from 1,279 t of wheat: 10,000 days, or 40 bakers, where 30 bakeries
///   have 60;
/// - shoes: 9,180 pairs, or 5,160 days, for 21 workers in 20 shoemakers' shops;
/// - leather for them: 7,340 kg, or 3,670 hides and 730 days, for 3 workers in two tanneries;
/// - iron tools: 4,710 kg, or 1,770 days, for 7 workers in ten smithies;
/// - pots and lamps: 45,900, or 1,380 days, for 6 workers in ten potteries;
/// - buckets: 3,200, or 1,400 days, for 6 workers in ten carpenters' shops;
/// - cloth: 10,850 kg for the town and the estates, or 1,085 days, for 5 workers in ten fulleries.
///
/// There are ten each of the smithies, potteries, carpenters' shops and fulleries because that is the
/// ruleset's least for a town of 10,000, not because of demand. The sketch has more workers in fewer of
/// them. A smith, potter or carpenter is therefore busy for 140 to 180 days a year. The
/// ruleset allows that. These posts are as many as the output needs, and are filled from the operator's own
/// household before anyone is hired. A household gives its own establishment the hours that it needs, and can
/// hire out by the day for the rest.
fn region() -> Region {
    let mut region = Region::default();
    let road_gate = |street: &str, at: GatewayPlace| Gateway::new(street, at, "road-gate");
    let (start, end) = (GatewayPlace::Start, GatewayPlace::End);
    region.gateways = vec![
        Gateway::new("cross-street", start, "sea-port").name("The Harbour Road"),
        road_gate("cross-street", end),
        road_gate("west-forum-street", start),
        road_gate("east-forum-street", end),
        road_gate("field-street", start),
        road_gate("field-street", end),
        road_gate("arena-street", start),
    ];
    region.channels = vec![
        channel("hill-spring", "spring", &[], &[]),
        channel(
            "hill-aqueduct",
            "aqueduct",
            &["hill-spring"],
            &["town-aqueduct"],
        ),
    ];
    let mut villages = 0;
    for highway in &ROADS {
        let legs: Vec<String> = (1..=highway.places)
            .map(|n| format!("{}-road-{n}", highway.id))
            .collect();
        let legs: Vec<&str> = legs.iter().map(String::as_str).collect();
        region
            .route_legs
            .extend(legs.iter().map(|leg| road(leg, 3500)));
        for n in 1..=highway.places {
            let way = &legs[..n as usize];
            villages += 1;
            add_village(&mut region, highway, n, way, villages % 2 == 0);
            add_estate(&mut region, highway, n, way);
        }
        add_fields(&mut region, highway);
    }
    region
}

/// Adds the rural unit and the route of `place` to `region`.
fn add_place(region: &mut Region, place: &Village<'_>) {
    region.rural_units.push(place.unit());
    region.routes.push(place.route());
}

/// Turns the holding `id` of `region`, which a party has, into those of `number` households of notables
/// whose kind of owner is `owner_kind`.
fn give_to_notables(region: &mut Region, id: &str, owner_kind: &str, number: Option<u32>) {
    let holding = region.holdings.iter_mut().find(|holding| holding.id == id);
    let holding = holding.expect("the region has the holding");
    holding.record = HoldingRecord {
        holder: None,
        owner_kind: Some(key(owner_kind)),
        class: Some(key("notables")),
        number,
        ..holding.record.clone()
    };
}

/// Adds the village numbered `n` along `road` to `region`, by the route legs `legs`. Of every 10 of its
/// households, 4 own land and 4 are tenants of notables, who have 25 ha each to let. The others are
/// labourers, with a few shopkeepers. Its pasture and woods are the town's, let to its farmers, if it is
/// `public`, and otherwise belong to those who own land.
fn add_village(region: &mut Region, road: &Road, n: u32, legs: &[&str], public: bool) {
    let of = u64::from(VILLAGE);
    let (id, name) = (
        format!("{}-village-{n}", road.id),
        format!("{} Village {n}", road.name),
    );
    let village = Village {
        id: &id,
        name: &name,
        households: VILLAGE,
        slaves: 0,
        land: vec![
            ("wheat-arable", of * 45_000),
            ("coarse-arable", of * 5_000),
            ("vineyard", of * 3_000),
            ("olive-grove", of * 2_000),
            ("garden", of * 1_000),
            ("meadow", of * 3_000),
            ("pasture", of * 30_000),
            ("wood-pasture", of * 10_000),
            ("woodland", of * 20_000),
        ],
        gateway: road.gateway,
        legs,
    };
    add_place(region, &village);
    let tens = VILLAGE / 10;
    let (owners, tenants) = (4 * tens, 4 * tens);
    let lease = if n.is_multiple_of(2) {
        "share-lease"
    } else {
        "cash-lease"
    };
    let landlord = "first-magistrate-household";
    let farms = farms(&village, (owners, tenants), tens * 250_000, landlord, lease);
    region.holdings.extend(farms);
    give_to_notables(region, &format!("{id}-estate"), LANDLORD, Some(tens));
    if public {
        region
            .holdings
            .extend(public_land(&village, owners + tenants));
        return;
    }
    for (kind, each) in [
        ("pasture", 30_000),
        ("wood-pasture", 10_000),
        ("woodland", 20_000),
    ] {
        let land = (kind, VILLAGE * each);
        let holders = LandHolder::Class("smallholders", owners);
        let own = land_holding(
            format!("{id}-{kind}"),
            &id,
            land,
            "private-land",
            None,
            holders,
        );
        region.holdings.push(own);
    }
}

/// Adds the estate numbered `n` along `road` to `region`, by the route legs `legs`. It belongs to a notable,
/// whose slaves do all its work. The first two along each road have a quarry, and so has the third along the
/// West Road.
fn add_estate(region: &mut Region, road: &Road, n: u32, legs: &[&str]) {
    let (id, name) = (
        format!("{}-estate-{n}", road.id),
        format!("{} Estate {n}", road.name),
    );
    let mut land = vec![
        ("wheat-arable", 1_000_000),
        ("coarse-arable", 100_000),
        ("vineyard", 300_000),
        ("olive-grove", 200_000),
        ("garden", 20_000),
        ("meadow", 100_000),
        ("pasture", 600_000),
        ("wood-pasture", 200_000),
        ("woodland", 400_000),
    ];
    let quarry = n <= 2 || (road.id, n) == ("west", 3);
    if quarry {
        land.push(("quarry", 10_000));
    }
    let estate = Village {
        id: &id,
        name: &name,
        households: 0,
        slaves: if quarry { 69 } else { 62 },
        land,
        gateway: road.gateway,
        legs,
    };
    add_place(region, &estate);
    let holding = format!("{id}-holding");
    let owner = "first-magistrate-household";
    region
        .holdings
        .push(manor(holding.clone(), &id, "private-land", owner));
    if (road.id, n) != ("north", 1) {
        give_to_notables(region, &holding, OCCUPIER, None);
    }
}

/// Adds the tract of the townspeople's fields beside `road` to `region`. Notables let a third of its wheat
/// land, and the town its pasture and woods.
fn add_fields(region: &mut Region, highway: &Road) {
    let (id, name) = (
        format!("{}-fields", highway.id),
        format!("{} Fields", highway.name),
    );
    let leg = format!("{}-field-road", highway.id);
    let fields = Village {
        id: &id,
        name: &name,
        // Those who work them live in the town.
        households: 0,
        slaves: 0,
        land: vec![
            ("wheat-arable", 3_000_000),
            ("coarse-arable", 330_000),
            ("vineyard", 330_000),
            ("olive-grove", 270_000),
            ("garden", 170_000),
            ("meadow", 330_000),
            ("pasture", 1_670_000),
            ("woodland", 2_000_000),
        ],
        gateway: highway.gateway,
        legs: &[&leg],
    };
    add_place(region, &fields);
    region.route_legs.push(road(&leg, 1500));
    let landlord = "second-magistrate-household";
    let farms = farms(&fields, highway.farmers, 1_000_000, landlord, "cash-lease");
    region.holdings.extend(farms);
    give_to_notables(region, &format!("{id}-estate"), LANDLORD, Some(4));
    region.holdings.extend(public_land(&fields, 33));
}
