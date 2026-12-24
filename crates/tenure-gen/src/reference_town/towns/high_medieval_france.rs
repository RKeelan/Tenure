//! The reference town of High Medieval France: a small market town of the Paris basin around
//! 1200, with a commune, from the ruleset's sketch in `docs/rulesets/high-medieval-france.md`.

use tenure_core::geom::Point;
use tenure_core::layers::actors::{ActorRecord, HouseholdRecord, PersonRecord, Relation, Sex};
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::position::Side;

use super::{
    LANDLORD, LandHolder, OCCUPIER, Village, actor, family, institution, key, land_holding, manor,
    person, public_well, road, shop, tenant, whole, widths, yard_well,
};
use crate::reference_town::{
    Authored, Building, Centreline, Dwelling, Establishment, FloorArea, Gate, GatePlace, Gateway,
    GatewayPlace, Holder, Junction, Lot, Mark, Operator, Place, Plots, Region, Spot, Stop, Strip,
    Tenancy, Town, Wall, Water, WaterSite, Way,
};

/// The lord's holding of the town's fields, of which the lots of the town are held.
const TOWN_MANOR: &str = "town-fields-manor";

/// The depth of a house at the street, in decimetres.
const HOUSE: u32 = 100;

/// Further back than any lot of a block is deep, in decimetres. A point there is moved to the back of
/// its lot.
const FAR_BACK: u32 = 1000;

/// The depth of a farmhouse, in decimetres.
const FARMHOUSE: u32 = 70;

/// The depth of a great house, in decimetres.
const GREAT_HOUSE: u32 = 120;

/// The reference town of High Medieval France.
///
/// # People
///
/// It has 100 dwellings, each of one household: 3 of the great, 12 of notables, 5 of substantial
/// peasants, 35 of artisans, 15 of smallholders, 25 of labourers and 5 of the destitute, the
/// sketch's shares for the reference town. At 4 people to an urban household, with 8 in the
/// priory and 12 in the hospital, that is about 420 people, or about 105 a hectare on
/// the 4 ha inside the wall. Only the lord's, provost's, mayor's and priest's households, the
/// two institutions' and one or two persons of each are in the document.
///
/// A household holds the lot it lives on, or, if it is a tenant, the dwelling. A lot let whole
/// is held by a landlord, who lives elsewhere in the town.
///
/// # Plan
///
/// The town was not laid out at one time, so its streets are not a grid. Market Street bends through
/// it from the West Gate to the East Gate and forks round the market place, and the lanes meet it at
/// different places and angles. The commune's wall goes round the outer streets, close behind them
/// except in the south, where the mill stream runs between. The stream comes under the wall in the
/// south-west and leaves in the south-east, south of Water Street and without crossing a street.
///
/// # Food
///
/// The sum of the grain its region can send it is in the documentation of the function `region`.
///
/// # Upkeep
///
/// At the ruleset's wages and prices, in livres of 24,000 units a year:
///
/// - The commune needs 18.4 livres: 15.5 for the 741 m of wall, 1.9 for the ten towers, 0.5 for
///   the two gates and 0.5 for the market hall, the market place, the town hall and the two public
///   wells. Its charges cover that out of a revenue of 25 livres. The excise on the 80,000 litres
///   the town drinks brings about 5, which leaves a taille of 20: 4 sous from each household but
///   the three great ones, or 6 if the labourers and the destitute pay nothing. The document has no
///   place for the sum, so the scenario sets it, and grants the charter under which it is levied.
///   Only the households of burgesses owe it. The document names one burgess, the mayor. Once the
///   charter is granted, a free commoner of 15 or over, who has lived in the town for a year and a
///   day and whose household has a livre of wealth, becomes one.
/// - The Crown needs 0.13 livres for the prévôté. The tolls on some 350 t a year through the gates
///   and the payments of a baker and a butcher bring about 5 livres, and the rest of the domain,
///   outside the map, 2,100. The court at its full strength takes 1,750 and the prince's family
///   100, which leaves enough for the prévôté's charge of 2.1. The Crown is seated outside the map,
///   so the outside world's account receives these sums and pays for the prévôté.
/// - The lordship needs 0.35 livres for the mill, the oven, the press and the granary. Its wheat
///   champart alone is worth about 57 livres.
/// - The parish needs 0.37 livres for the church, the cemetery, the tithe barn, and the priest's
///   house and cesspit. The tithe of the town's fields is worth about 18 livres.
/// - The priory needs 0.57 livres for its house, and the chapter 0.16 for the hospital, each with
///   a well and a cesspit. The rent of a farm of 40 ha brings each 11.4 livres, and alms bring 1.5
///   and 3. That covers the upkeep, but not the 16 and 18 livres that the ruleset gives their
///   households a year as well, so the income of both falls short, by 5 and 3.8 livres. The sketch
///   gives such houses tithes, but no share.
#[must_use]
pub fn high_medieval_france() -> Town {
    Town {
        mark: Mark::Canon,
        district: Some("town".into()),
        ways: streets(),
        junctions: junctions(),
        plots: blocks(),
        strips: stream_side(),
        wall: Some(wall()),
        water: vec![
            Water::new(
                "river",
                WaterSite::Along {
                    centreline: Centreline::new(at(-250, 150)).curve([
                        at(150, 190),
                        at(400, 218),
                        at(640, 248),
                        at(865, 268),
                        at(1130, 211),
                        at(1600, -70),
                        at(1850, 1),
                        at(2100, 69),
                        at(2320, 190),
                        at(2650, 240),
                    ]),
                    width: 20,
                },
            )
            .id("mill-stream")
            .name("The Mill Stream"),
            public_well(
                "public-well",
                "market-well",
                "market-street",
                1400,
                Side::Left,
            )
            .name("Market Well"),
            public_well(
                "public-well",
                "priory-well",
                "priory-street",
                780,
                Side::Centre,
            )
            .name("Priory Well"),
        ],
        actors: actors(),
        households: households(),
        persons: persons(),
        region: region(),
        ..Town::default()
    }
}

/// The point at `x` and `y`, in decimetres.
pub(super) const fn at(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

/// The places where the streets meet.
fn junctions() -> Vec<Junction> {
    [
        ("mill-corner", at(330, 902)),
        ("west-corner", at(440, 930)),
        ("oven-corner", at(980, 1025)),
        ("market-west-corner", at(1050, 1025)),
        ("well-corner", at(1620, 870)),
        ("market-east-corner", at(1690, 863)),
        ("east-corner", at(2230, 890)),
        ("mill-lane-end", at(360, 317)),
        ("oven-lane-end", at(920, 403)),
        ("well-lane-end", at(1540, 274)),
        ("east-street-end", at(2220, 269)),
        ("church-west-corner", at(1110, 1320)),
        ("church-east-corner", at(1640, 1234)),
        ("priory-west-corner", at(470, 1535)),
        ("cloister-corner", at(960, 1629)),
        ("church-lane-end", at(1100, 1632)),
        ("granary-lane-end", at(1650, 1507)),
        ("priory-east-corner", at(2180, 1449)),
        ("cloister-lane-end", at(940, 2093)),
        ("barn-lane-end", at(1680, 1964)),
    ]
    .map(|(id, at)| Junction::new(id, Place::Point(at)))
    .into()
}

/// The streets. Market Street runs from gate to gate and bends on the way, and Church Street leaves it
/// and comes back to it round the market place. Water Street and Priory Street run along the backs
/// of the blocks on either side of Market Street, and lanes join them to it.
fn streets() -> Vec<Way> {
    vec![
        street(
            "market-street",
            "Market Street",
            100,
            "main",
            &[
                at(-60, 845).into(),
                "mill-corner".into(),
                "west-corner".into(),
                "oven-corner".into(),
                "market-west-corner".into(),
                at(1350, 955).into(),
                "well-corner".into(),
                "market-east-corner".into(),
                "east-corner".into(),
                at(2640, 915).into(),
            ],
        )
        .work("paving"),
        street(
            "church-street",
            "Church Street",
            60,
            "street",
            &[
                "market-west-corner".into(),
                at(1060, 1203).into(),
                "church-west-corner".into(),
                at(1370, 1309).into(),
                "church-east-corner".into(),
                at(1680, 1059).into(),
                "market-east-corner".into(),
            ],
        ),
        street(
            "water-street",
            "Water Street",
            60,
            "street",
            &[
                "mill-lane-end".into(),
                at(640, 363).into(),
                "oven-lane-end".into(),
                at(1280, 356).into(),
                "well-lane-end".into(),
                at(1900, 235).into(),
                "east-street-end".into(),
            ],
        ),
        street(
            "priory-street",
            "Priory Street",
            50,
            "street",
            &[
                "priory-west-corner".into(),
                at(740, 1600).into(),
                "cloister-corner".into(),
                "church-lane-end".into(),
                at(1380, 1616).into(),
                "granary-lane-end".into(),
                "priory-east-corner".into(),
            ],
        ),
        street(
            "north-street",
            "North Street",
            50,
            "street",
            &[
                "priory-west-corner".into(),
                at(510, 1802).into(),
                at(680, 1997).into(),
                "cloister-lane-end".into(),
                at(1350, 2085).into(),
                "barn-lane-end".into(),
                at(2030, 1815).into(),
                at(2185, 1649).into(),
                "priory-east-corner".into(),
            ],
        ),
        street(
            "west-street",
            "West Street",
            50,
            "street",
            &[
                "west-corner".into(),
                at(425, 1228).into(),
                "priory-west-corner".into(),
            ],
        ),
        street(
            "east-street",
            "East Street",
            50,
            "street",
            &[
                "east-street-end".into(),
                at(2250, 580).into(),
                "east-corner".into(),
                at(2215, 1229).into(),
                "priory-east-corner".into(),
            ],
        ),
        street(
            "mill-lane",
            "Mill Lane",
            50,
            "street",
            &[
                "mill-corner".into(),
                at(310, 611).into(),
                "mill-lane-end".into(),
            ],
        ),
        street(
            "oven-lane",
            "Oven Lane",
            40,
            "street",
            &[
                "oven-corner".into(),
                at(990, 725).into(),
                "oven-lane-end".into(),
            ],
        ),
        Way::new("well-lane", "well-corner")
            .straight("well-lane-end", 18, "footpath")
            .rank("lane")
            .name("Well Lane"),
        street(
            "church-lane",
            "Church Lane",
            40,
            "street",
            &["church-west-corner".into(), "church-lane-end".into()],
        ),
        street(
            "granary-lane",
            "Granary Lane",
            40,
            "street",
            &["church-east-corner".into(), "granary-lane-end".into()],
        ),
        street(
            "cloister-lane",
            "Cloister Lane",
            40,
            "street",
            &["cloister-corner".into(), "cloister-lane-end".into()],
        ),
        street(
            "barn-lane",
            "Barn Lane",
            40,
            "street",
            &["granary-lane-end".into(), "barn-lane-end".into()],
        ),
    ]
}

/// The street `id`, called `name`, that curves through `stops`.
pub(super) fn street(id: &str, name: &str, width: u32, rank: &str, stops: &[Stop]) -> Way {
    Way::new(id, stops[0].clone())
        .curve(stops[1..].iter().cloned(), width, "road")
        .rank(rank)
        .name(name)
}

/// The commune's wall, with a gate at each end of Market Street. It is about 5 m behind the outer
/// streets, and further in the south, where the mill stream and the tannery are inside it.
fn wall() -> Wall {
    let line = Centreline::new(at(1390, 2140)).curve([
        at(1300, 2159),
        at(1150, 2183),
        at(720, 2099),
        at(432, 1830),
        at(380, 1520),
        at(335, 1230),
        at(290, 1030),
        at(238, 850),
        at(222, 620),
        at(262, 340),
        at(370, 190),
        at(720, 149),
        at(1130, 81),
        at(1640, -145),
        at(1950, -65),
        at(2280, 150),
        at(2330, 400),
        at(2336, 620),
        at(2316, 880),
        at(2302, 1200),
        at(2280, 1430),
        at(2278, 1600),
        at(2215, 1775),
        at(1850, 1996),
        at(1610, 2084),
        at(1390, 2140),
    ]);
    let gate = |crossing, name| {
        Gate::new("market-street", GatePlace::Crossing(crossing), "gate").name(name)
    };
    Wall::along("town-wall", "town-wall", line, 20)
        .name("The Town Wall")
        .towers("tower", 700)
        .gate(gate(1, "West Gate"))
        .gate(gate(2, "East Gate"))
}

/// The lots between Water Street and the mill stream. The stream is beside the street at the mill,
/// and further down it is behind the yard of the tannery.
fn stream_side() -> Vec<Strip> {
    let strip = |id: &str, along, depth, lot| {
        Strip::new(id, "water-street", Side::Right, along, depth).lots(vec![lot])
    };
    let mill = Building::new("mill", 550).depth(80);
    let tannery = Lot {
        points: vec![],
        ..trade(artisan(), "tannery")
    };
    let pit = Spot {
        along: 10,
        back: 235,
    };
    vec![
        strip(
            "mill-yard",
            (430, 580),
            85,
            lords_monopoly("The Mill", &["banal-mill", "mill"], mill),
        ),
        strip("tan-yard", (1260, 1345), 255, tannery.point("cesspit", pit)),
    ]
}

/// The blocks between the streets, from the south-west. A block's lots start along its widest
/// street, which is Market Street for those beside it, and go on along the others.
fn blocks() -> Vec<Plots> {
    let small = || small_house("artisans");
    let holding = || small_house("smallholders");
    let artisans = |kind: &str| trade(artisan(), kind);
    let lodgers = |kind: &str| trade(lodger(artisan()), kind);
    let merchant = |kind: &str| trade(notable(), kind);
    let west = Plots::listed("water-west", at(650, 665)).lots(widths(
        [
            80, 74, 76, 86, 74, 78, 74, 86, 70, 72, 70, 72, 74, 70, 72, 70,
        ],
        [
            artisans("farriery"),
            lodgers("butchery"),
            artisans("shoemaker-shop"),
            merchant("grain-shop"),
            lodgers("smithy"),
            artisans("saddler-shop"),
            lodgers("tailor-shop"),
            notable(),
            small_house_let(),
            small(),
            small(),
            small_house_let(),
            small(),
            small(),
            holding(),
            holding(),
        ],
    ));
    let mayor = Operator::party("mayor-household");
    let oven = lords_monopoly(
        "The Common Oven",
        &["bakehouse"],
        Building::new("bakehouse", 300).depth(80),
    );
    let middle = Plots::listed("water-middle", at(1300, 684))
        .lots(widths(
            [86, 74, 88, 74, 84, 76, 84, 74, 72, 74, 72, 72, 72, 72],
            [
                merchant("mercery"),
                lodgers("shoemaker-shop"),
                shop(notable(), "drapery", mayor).held(owned_by("mayor-household")),
                artisans("barber-shop"),
                artisans("scribe-office"),
                lodgers("tavern"),
                notable(),
                artisans("bakery"),
                small(),
                small(),
                small_house_let(),
                small(),
                holding(),
                holding(),
            ],
        ))
        // At the foot of Oven Lane.
        .lot_at(oven.width(100), at(1000, 459));
    let east = Plots::listed("water-east", at(1900, 545)).lots(widths(
        [
            72, 84, 76, 74, 80, 76, 74, 80, 78, 72, 76, 72, 76, 74, 74, 76,
        ],
        [
            lodgers("weaving-shop"),
            notable(),
            artisans("cooperage"),
            lodgers("chandlery"),
            merchant("spice-shop"),
            artisans("used-clothing-shop"),
            lodgers("weaving-shop"),
            artisans("roofing-yard"),
            small(),
            small(),
            small_house_let(),
            small(),
            holding(),
            holding(),
            holding(),
            holding(),
        ],
    ));
    vec![
        west,
        middle,
        east,
        halls_block(),
        market_block(),
        church_block(),
        great_houses_block(),
        farms_block(),
        priory_block(),
        gardens_block(),
    ]
}

/// The lodging house by the West Gate, and the prévôté and the town hall, which is beside the market
/// place, with houses let in rooms and the lord's wine press behind them.
fn halls_block() -> Plots {
    let press = Building::new("press-house", 450).depth(100);
    Plots::listed("market-west", at(740, 1300))
        .lots(widths(
            [105, 88, 80, 88, 120, 76, 78, 80, 76, 80, 76, 160],
            [
                lodging_house(),
                notable(),
                trade(artisan(), "brewery"),
                notable().held(owned_by("provost-household")),
                hall("crown", "The Prévôté"),
                rooming_house(),
                rooming_house(),
                rooming_house(),
                rooming_house(),
                rooming_house(),
                rooming_house(),
                lords_monopoly("The Press", &["banal-press"], press),
            ],
        ))
        .lot_at(hall("commune", "Town Hall").width(130), at(950, 1093))
}

/// The market place and its hall, between Market Street and Church Street.
fn market_block() -> Plots {
    let hall = Building::new("market-hall", 450).depth(130);
    let place = actors_lot("lordship")
        .id("market-place")
        .name("Market Place");
    Plots::listed("market", at(1370, 1129))
        .lots([place.ground("market-place").width(370)])
        .lot_at(
            actors_lot("lordship")
                .building(hall.name("Market Hall"))
                .width(210),
            at(1560, 963),
        )
}

/// The parish church, its cemetery and its priest's house, and the lord's granary, across Church
/// Street from the market place.
fn church_block() -> Plots {
    let church = Building::new("parish-church", 1200).name("Parish Church");
    let cemetery = actors_lot("parish").id("cemetery").name("Cemetery");
    let granary = Building::new("granary", 600).depth(110);
    Plots::listed("church-close", at(1380, 1430)).lots(widths(
        [150, 150, 78, 130],
        [
            actors_lot("parish").building(church),
            cemetery.ground("cemetery"),
            priests_house(),
            actors_lot("lordship").building(granary),
        ],
    ))
}

/// The great houses, among notables' and artisans'.
fn great_houses_block() -> Plots {
    Plots::listed("market-east", at(1950, 1120)).lots(widths(
        [212, 80, 80, 80, 78, 200, 195, 74, 74],
        [
            great_house().held(owned_by("lord-household")),
            notable(),
            trade(artisan(), "plastering-yard"),
            notable(),
            trade(lodger(artisan()), "locksmith-shop"),
            great_house(),
            great_house(),
            rooming_house(),
            rooming_house(),
        ],
    ))
}

/// The farmhouses of the peasants who farm most, with smallholders' cottages behind them.
fn farms_block() -> Plots {
    Plots::listed("north-west", at(720, 1769)).lots(widths(
        [170, 170, 170, 84, 84, 84, 84, 84, 84],
        [
            farmhouse(),
            farmhouse(),
            farmhouse(),
            cottage(),
            cottage(),
            cottage(),
            cottage(),
            cottage(),
            cottage(),
        ],
    ))
}

/// The priory and its garden, with the hospital and the tithe barn behind them.
fn priory_block() -> Plots {
    let alms = Establishment::new("alms-house", Operator::party("priory"));
    let priory = Building::new("religious-house", 900).depth(130);
    let hospital = Building::new("hospital", 550).depth(110);
    Plots::listed("priory-close", at(1350, 1835)).lots(widths(
        [330, 311, 240, 180, 221],
        [
            cesspit(wide_yard_well(actors_lot("priory"), 130, 130))
                .building(priory.name("The Cloister").establishment(alms)),
            actors_lot("priory").name("Priory Garden"),
            cesspit(wide_yard_well(actors_lot("chapter"), 95, 110))
                .building(hospital.name("The Hospital")),
            actors_lot("parish").building(Building::new("barn", 500).depth(110).name("Tithe Barn")),
            actors_lot("chapter").name("Hospital Garden"),
        ],
    ))
}

/// The other farmhouses and a barn, with gardens and a cottage behind them.
fn gardens_block() -> Plots {
    let barn = Lot::new()
        .held(owned("substantial-peasants", "censive"))
        .building(Building::new("barn", 500).depth(110));
    Plots::listed("north-east", at(1950, 1620)).lots(widths(
        [170, 170, 140, 84, 120, 120, 120],
        [
            farmhouse(),
            farmhouse(),
            barn,
            cottage(),
            garden(),
            garden(),
            garden(),
        ],
    ))
}

/// The tenancy of a lot held of the lord of the town.
fn of_the_lord(tenure: &str, holder: Holder) -> Tenancy {
    Tenancy::new(tenure, holder).held_of(TOWN_MANOR)
}

/// The tenancy of an ordinary household of the class `class` that lives on its own lot.
fn owned(class: &str, tenure: &str) -> Tenancy {
    of_the_lord(tenure, Holder::open_to(OCCUPIER, class))
}

/// The tenancy of an authored household that lives on its own lot.
pub(super) fn owned_by(household: &str) -> Tenancy {
    of_the_lord("burgage", Holder::party(household))
}

/// A room let to a labourer.
fn room() -> Dwelling {
    Dwelling::new("room", FloorArea::SquareMetres(25)).held(tenant("house-lease", "labourers"))
}

/// A timber-framed house of two storeys.
fn house() -> Building {
    Building::new("house", 600).depth(HOUSE)
}

/// `lot` with a cesspit in the corner at the back, wherever that is.
pub(super) fn cesspit(lot: Lot) -> Lot {
    let at = Spot {
        along: 10,
        back: FAR_BACK,
    };
    lot.point("cesspit", at)
}

/// `lot`, a wide one, with a private well 1 m behind a building `building` decimetres deep, and
/// `along` decimetres along the lot, which is far from its cesspit.
pub(super) fn wide_yard_well(lot: Lot, along: u32, building: u32) -> Lot {
    let spot = Spot {
        along,
        back: building + 10,
    };
    lot.water(Water::new("well", spot).work("well"))
}

/// A lot held outright by an actor.
pub(super) fn actors_lot(actor: &str) -> Lot {
    Lot::new().held(Tenancy::new("allod", Holder::party(actor)))
}

/// A lot of the lord's with the building of a monopoly, in which the lord runs establishments of
/// the kinds `kinds`.
pub(super) fn lords_monopoly(name: &str, kinds: &[&str], building: Building) -> Lot {
    let building = kinds.iter().fold(building.name(name), |building, kind| {
        building.establishment(Establishment::new(*kind, Operator::party("lordship")))
    });
    actors_lot("lordship").building(building)
}

/// A garden plot of the townspeople.
pub(super) fn garden() -> Lot {
    Lot::new().held(of_the_lord("censive", Holder::open(OCCUPIER)))
}

/// A lot let whole by a landlord, with `building` on it.
pub(super) fn let_out(building: Building) -> Lot {
    cesspit(Lot::new())
        .held(of_the_lord("censive", Holder::open(LANDLORD)))
        .building(building)
}

/// A house let to two labourers, a room each.
pub(super) fn rooming_house() -> Lot {
    let_out(house().dwelling(room()).dwelling(room()))
}

/// A notable's house, with its own well.
pub(super) fn notable() -> Lot {
    cesspit(yard_well(Lot::new(), HOUSE))
        .held(owned("notables", "burgage"))
        .building(house().dwelling(whole()))
}

/// An artisan's house: the workshop below and the household on the floor above.
pub(super) fn artisan() -> Lot {
    cesspit(Lot::new())
        .held(owned("artisans", "burgage"))
        .building(house().dwelling(Dwelling::new("floor", FloorArea::Storey)))
}

/// `lot` with a room of its house let to a labourer.
pub(super) fn lodger(mut lot: Lot) -> Lot {
    if let Some(house) = lot.buildings.first_mut() {
        house.dwellings.push(room());
    }
    lot
}

/// `lot` with an establishment of the kind `kind`, run by the household that owns the house.
pub(super) fn trade(lot: Lot, kind: &str) -> Lot {
    shop(lot, kind, Operator::open("burgage", OCCUPIER))
}

/// A small house, held by a household of the class `class`.
pub(super) fn small_house(class: &str) -> Lot {
    cesspit(Lot::new()).held(owned(class, "censive")).building(
        Building::new("small-house", 400)
            .depth(80)
            .dwelling(whole()),
    )
}

/// A small house let whole to an artisan.
pub(super) fn small_house_let() -> Lot {
    let dwelling = whole().held(tenant("house-lease", "artisans"));
    let building = Building::new("small-house", 400).depth(80);
    let_out(building.dwelling(dwelling))
}

/// A smallholder's cottage.
pub(super) fn cottage() -> Lot {
    cesspit(Lot::new())
        .held(owned("smallholders", "censive"))
        .building(Building::new("cottage", 280).depth(60).dwelling(whole()))
}

/// A substantial peasant's farmhouse and yard, with its own well.
pub(super) fn farmhouse() -> Lot {
    let building = Building::new("farmhouse", 450).depth(FARMHOUSE);
    cesspit(wide_yard_well(Lot::new(), 95, FARMHOUSE))
        .held(owned("substantial-peasants", "censive"))
        .building(building.dwelling(whole()))
}

/// A great house and its court, with its own well.
pub(super) fn great_house() -> Lot {
    let dwelling = Dwelling::new("whole", FloorArea::SquareMetres(500));
    let building = Building::new("great-house", 900).depth(GREAT_HOUSE);
    cesspit(wide_yard_well(Lot::new(), 95, GREAT_HOUSE))
        .held(owned("great", "burgage"))
        .building(building.dwelling(dwelling))
}

/// A lodging house with five beds.
pub(super) fn lodging_house() -> Lot {
    let beds = (0..5).fold(
        Building::new("lodging-house", 550).depth(110),
        |building, _| {
            let bed = Dwelling::new("bed", FloorArea::SquareMetres(6));
            building.dwelling(bed.held(tenant("night-lodging", "destitute")))
        },
    );
    let_out(beds)
}

/// A hall of the actor `holder`, called `name`.
pub(super) fn hall(holder: &str, name: &str) -> Lot {
    let building = Building::new("town-hall", 750).depth(130).name(name);
    actors_lot(holder).building(building)
}

/// The priest's house, on the parish's land.
pub(super) fn priests_house() -> Lot {
    let priest = whole().held(Tenancy::new(
        "house-lease",
        Holder::party("priest-household"),
    ));
    cesspit(actors_lot("parish")).building(house().dwelling(priest))
}

/// The corporate actors. The Crown and the chapter of the diocese, which keeps the hospital, are
/// seated outside the map. The Crown holds the prévôté, whose jurisdiction is the whole region and
/// the gates of the town. One lordship holds the town and the two villages nearest its west gate,
/// and another the rest. Each village is a parish.
fn actors() -> Vec<Authored<ActorRecord>> {
    let everywhere = [
        "town",
        "town-fields",
        "west-village",
        "wood-village",
        "hill-village",
        "east-village",
        "vale-village",
        "market-street-start-gateway",
        "market-street-end-gateway",
    ];
    let crown = Some("crown");
    let (towns, vales) = (&everywhere[..4], &everywhere[4..7]);
    let mut commune = actor(
        ("commune", "commune", "The Commune"),
        crown,
        false,
        &["town"],
    );
    commune.record.authorised = true;
    let mut actors = vec![
        actor(("crown", "crown", "The Crown"), None, true, &everywhere),
        actor(
            ("lordship", "lordship", "The Lordship"),
            crown,
            false,
            towns,
        ),
        actor(
            ("vale-lordship", "lordship", "The Lordship of the Vale"),
            crown,
            false,
            vales,
        ),
        commune,
        actor(
            ("parish", "parish", "The Parish"),
            None,
            false,
            &everywhere[..2],
        ),
        actor(("priory", "priory", "The Priory"), None, false, &["town"]),
        actor(
            ("chapter", "chapter", "The Cathedral Chapter"),
            None,
            true,
            &[],
        ),
    ];
    for (village, name) in [
        ("west-village", "The Parish of West Village"),
        ("wood-village", "The Parish of Wood Village"),
        ("hill-village", "The Parish of Hill Village"),
        ("east-village", "The Parish of East Village"),
        ("vale-village", "The Parish of Vale Village"),
    ] {
        let id = format!("{village}-parish");
        actors.push(actor((&id, "parish", name), None, false, &[village]));
    }
    actors
}

/// The authored households: the exceptional ones, and the two institutions.
fn households() -> Vec<Authored<HouseholdRecord>> {
    let mut households = families();
    households.extend([
        institution("priory-household", "priory-household", "priory", 8),
        institution("hospital-household", "hospital-household", "chapter", 12),
    ]);
    households
}

/// The exceptional households that are families.
pub(super) fn families() -> Vec<Authored<HouseholdRecord>> {
    let mut lords = family("lord-household", "great");
    lords.record.family_of = Some(key("lordship"));
    vec![
        lords,
        family("provost-household", "notables"),
        family("mayor-household", "notables"),
        family("priest-household", "notables"),
    ]
}

/// The persons of the authored households.
pub(super) fn persons() -> Vec<Authored<PersonRecord>> {
    let person = |id: &str, household: &str, sex, estate: &str, town: &str, occupation| {
        let statuses = [("freedom", "free"), ("estate", estate), ("town", town)];
        // The women are the wives of the men, who head their households.
        let head = sex == Sex::Male;
        person(
            id,
            (household, head, (!head).then_some(Relation::Spouse)),
            sex,
            &statuses,
            occupation,
        )
    };
    let (male, female) = (Sex::Male, Sex::Female);
    let (townsman, burgess) = ("inhabitant", "burgess");
    let provost = Some("provost");
    let (lords, mayors) = ("lord-household", "mayor-household");
    vec![
        person("lord", lords, male, "noble", townsman, None),
        person("lady", lords, female, "noble", townsman, None),
        person(
            "provost",
            "provost-household",
            male,
            "commoner",
            townsman,
            provost,
        ),
        person("mayor", mayors, male, "commoner", burgess, Some("draper")),
        person("mayors-wife", mayors, female, "commoner", townsman, None),
        person(
            "priest",
            "priest-household",
            male,
            "cleric",
            townsman,
            Some("priest"),
        ),
        person(
            "prior",
            "priory-household",
            male,
            "cleric",
            townsman,
            Some("priest"),
        ),
    ]
}

/// The region: five villages of 240 households, and the fields the townspeople work.
///
/// # The town's bread
///
/// Wheat and maslin land is in three courses, winter corn (wheat or rye), spring corn (oats, or
/// peas and beans) and fallow, and barley land is sown every spring. After seed, and after the
/// tithe on all but the peas and beans, a hectare of winter corn leaves 625 kg, one of oats
/// 486 kg, one of peas and beans 405 kg and one of barley 454 kg. A household needs 900 kg of
/// grain a year, and a tenth of what is stored is lost.
///
/// - The villages' 1,056 ha in three courses grow 352 ha of winter corn, or 220 t, 280 ha of oats,
///   or 136 t, of which half feeds animals or is sold for them, and 72 ha of peas and beans, or
///   29 t. Their 240 households need 216 t, 97 t of it from the spring corn and 119 t from the
///   winter corn. With 22 t lost, about 79 t of winter corn is left for the town.
/// - The town's 114 ha in three courses grow 38 ha of winter corn: 24 t, or 21 t after losses.
///
/// The 100 t covers the 90 t of the town's 100 households and the 5 t of the 20 people in the
/// priory and the hospital, before any of the 29 t of tithe on the winter corn.
///
/// The sum counts oats, peas and beans as food, as the sketch does. The ruleset's peasants have only
/// rye as their staple, and eat bread they buy when they have none, so a run draws more on wheat and
/// on grain from outside. The sum also takes the tithe off every harvest, though the document cannot
/// say which holdings owe it.
///
/// # Its drink
///
/// The 58 ha of barley leave 26 t, or 24 t after losses, which brews 86,000 litres of ale. The
/// 77 ha of vines give 148,000 litres of wine after the tithe. At the equivalent of 3.5 adults to a
/// household and the amount the ruleset has each class want, the town drinks about 80,000 litres a
/// year and the villages 160,000, a little more than the ale and the wine together.
fn region() -> Region {
    let (west, east) = ("market-street-start-gateway", "market-street-end-gateway");
    let village = |id, name, households, gateway, legs| Village {
        id,
        name,
        households,
        slaves: 0,
        land: village_land(households),
        gateway,
        legs,
    };
    let villages = [
        village("west-village", "West Village", 40, west, &["west-road"]),
        village(
            "wood-village",
            "Wood Village",
            60,
            west,
            &["wood-road", "west-road"],
        ),
        village(
            "hill-village",
            "Hill Village",
            40,
            west,
            &["hill-road", "west-road"],
        ),
        village("east-village", "East Village", 40, east, &["east-road"]),
        village(
            "vale-village",
            "Vale Village",
            60,
            east,
            &["vale-road", "east-road"],
        ),
    ];
    let fields = town_fields(1, east);
    let mut holdings = field_holdings(1);
    for village in &villages {
        let (tenure, lord, alms) = match village.id {
            "hill-village" => ("censive", "vale-lordship", Some("priory")),
            "vale-village" => ("censive", "vale-lordship", None),
            "east-village" => ("customary-tenure", "vale-lordship", Some("chapter")),
            _ => ("customary-tenure", "lordship", None),
        };
        holdings.extend(village_holdings(village, tenure, lord, alms));
    }
    let places = || villages.iter().chain([&fields]);
    Region {
        rural_units: places().map(Village::unit).collect(),
        gateways: vec![
            Gateway::new("market-street", GatewayPlace::Start, "road-gate"),
            Gateway::new("market-street", GatewayPlace::End, "road-gate"),
        ],
        route_legs: vec![
            road("west-road", 2500),
            road("wood-road", 3000),
            road("hill-road", 2200),
            road("east-road", 2800),
            road("vale-road", 2600),
            road("field-road", 700),
        ],
        routes: places().map(Village::route).collect(),
        holdings,
        ..Region::default()
    }
}

/// The land of a village of `households` households, in square metres.
pub(super) fn village_land(households: u32) -> Vec<(&'static str, u64)> {
    let of = u64::from(households);
    vec![
        ("wheat-arable", of * 35_000),
        ("maslin-arable", of * 9_000),
        ("barley-arable", of * 2_000),
        ("garden", of * 1_000),
        ("meadow", of * 4_000),
        ("vineyard", of * 3_000),
        ("pasture", of * 11_000),
        ("wood-pasture", of * 4_000),
        ("woodland", of * 21_000),
    ]
}

/// The fields that a town of `hundreds` hundred households works, reached from its gateway `gateway`.
pub(super) fn town_fields(hundreds: u32, gateway: &str) -> Village<'_> {
    let of = u64::from(hundreds);
    Village {
        id: "town-fields",
        name: "Town Fields",
        // Those who work them live in the town.
        households: 0,
        slaves: 0,
        land: vec![
            ("wheat-arable", of * 840_000),
            ("maslin-arable", of * 300_000),
            ("barley-arable", of * 100_000),
            ("garden", of * 30_000),
            ("meadow", of * 100_000),
            ("vineyard", of * 50_000),
            ("pasture", of * 150_000),
        ],
        gateway,
        legs: &["field-road"],
    }
}

/// The holdings of a village: the manor, and held of it, in every 20 households, the arable of 3 of
/// substantial peasants, 12 of smallholders, of whom 4 grow barley too, and 5 of labourers, with
/// the smallholders' vines. The manor is the actor `lord`'s, and the peasants' land is on `tenure`. A demesne
/// of 1 ha for each household is left. The lord has it in hand with the manor, unless it was given in alms
/// to the house `alms`, which lets it to farmers.
pub(super) fn village_holdings(
    village: &Village<'_>,
    tenure: &str,
    lord: &str,
    alms: Option<&str>,
) -> Vec<Authored<HoldingRecord>> {
    let twenties = village.households / 20;
    let id = |what: &str| format!("{}-{what}", village.id);
    let whole = id("manor");
    let held = |what, land, hectares, class, of_twenty| {
        let land = (land, twenties * hectares * 10_000);
        let holder = LandHolder::Class(class, of_twenty * twenties);
        land_holding(id(what), village.id, land, tenure, Some(&whole), holder)
    };
    let small = "smallholders";
    let mut holdings = vec![
        manor(whole.clone(), village.id, "fief", lord),
        held("farms", "wheat-arable", 32, "substantial-peasants", 3),
        held("smallholdings", "wheat-arable", 18, small, 12),
        held("rye-smallholdings", "maslin-arable", 14, small, 12),
        held("barley-smallholdings", "barley-arable", 4, small, 4),
        held("cottagers", "maslin-arable", 4, "labourers", 5),
        held("vines", "vineyard", 6, small, 12),
    ];
    if let Some(house) = alms {
        let land = ("wheat-arable", village.households * 10_000);
        let demesne = id("demesne");
        let holder = LandHolder::Party(house);
        let farmers = LandHolder::Class("substantial-peasants", twenties);
        let lease = land_holding(
            id("demesne-farms"),
            village.id,
            land,
            "farm-lease",
            Some(&demesne),
            farmers,
        );
        let own = land_holding(demesne, village.id, land, "allod", None, holder);
        holdings.extend([own, lease]);
    }
    holdings
}

/// The holdings of the fields of a town of `hundreds` hundred households: the lord's manor, and held of it,
/// those of the town's 5 substantial peasants and 15 smallholders in each hundred, with the parish's glebe.
/// The lord has 15 ha of the arable in hand for each hundred.
pub(super) fn field_holdings(hundreds: u32) -> Vec<Authored<HoldingRecord>> {
    let held = |id: &str, land, hectares: u32, class, number| {
        let land = (land, hundreds * hectares * 10_000);
        let holder = LandHolder::Class(class, hundreds * number);
        let of = Some(TOWN_MANOR);
        land_holding(id.into(), "town-fields", land, "censive", of, holder)
    };
    let (farmers, small) = ("substantial-peasants", "smallholders");
    let glebe = land_holding(
        "glebe".into(),
        "town-fields",
        ("wheat-arable", hundreds * 40_000),
        "allod",
        None,
        LandHolder::Party("parish"),
    );
    vec![
        manor(TOWN_MANOR.into(), "town-fields", "fief", "lordship"),
        held("town-farms", "wheat-arable", 50, farmers, 5),
        held("town-rye-farms", "maslin-arable", 10, farmers, 5),
        held("town-smallholdings", "wheat-arable", 15, small, 15),
        held("town-rye-smallholdings", "maslin-arable", 20, small, 15),
        held("town-barley-smallholdings", "barley-arable", 10, small, 10),
        held("town-vines", "vineyard", 5, small, 10),
        glebe,
    ]
}
