//! The reference town of High Medieval France: a small market town of the Paris basin around
//! 1200, with a commune, from the ruleset's sketch in `docs/rulesets/high-medieval-france.md`.

use tenure_core::geom::Point;
use tenure_core::layers::actors::{ActorRecord, HouseholdRecord, PersonRecord, Sex};
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::position::Side;

use super::{
    LANDLORD, LandHolder, OCCUPIER, Village, actor, block, family, institution, key, land_holding,
    manor, person, public_well, road, shop, tenant, whole, widths, yard_well,
};
use crate::reference_town::{
    Authored, Block, Building, Dwelling, Establishment, Face, FloorArea, Gate, Gateway, Holder,
    Lot, Mark, Operator, Region, Spot, Street, Tenancy, Town, Wall, Water, WaterSite,
};

/// The lord's holding of the town's fields, of which the lots of the town are held.
const TOWN_MANOR: &str = "town-fields-manor";

/// The depth of a house at the street, in decimetres.
const HOUSE: u32 = 100;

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
/// priory and 12 in the hospital, that is about 420 people, or a little over 100 a hectare on
/// the 4 ha inside the wall. Only the lord's, provost's, mayor's and priest's households, the
/// two institutions' and one or two persons of each are in the document.
///
/// A household holds the lot it lives on, or, if it is a tenant, the dwelling. A lot let whole
/// is held by a landlord, who lives elsewhere in the town.
///
/// # Food
///
/// The sum of the grain its region can send it is in the documentation of the function `region`.
///
/// # Upkeep
///
/// At the ruleset's wages and prices, in livres of 24,000 units a year:
///
/// - The commune needs 20.2 livres: 17 for the 814 m of wall, 2.3 for the twelve towers, 0.5 for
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
///   champart alone is worth about 60 livres.
/// - The parish needs 0.37 livres for the church, the cemetery, the tithe barn, and the priest's
///   house and cesspit. The tithe of the town's fields is worth about 19 livres.
/// - The priory needs 0.57 livres for its house, and the chapter 0.16 for the hospital, each with
///   a well and a cesspit. The rent of a farm of 40 ha brings each 11.4 livres, and alms bring 1.5
///   and 3. That covers the upkeep, but not the 16 and 18 livres that the ruleset gives their
///   households a year as well, so the income of both falls short, by 5 and 3.8 livres. The sketch
///   gives such houses tithes, but no share.
#[must_use]
pub fn high_medieval_france() -> Town {
    let street = |id: &str, at, width, rank: &str, name: &str| {
        Street::new(id, at, width, "road").rank(rank).name(name)
    };
    Town {
        mark: Mark::Canon,
        district: Some("town".into()),
        north_south: vec![
            street("west-street", 0, 50, "street", "West Street"),
            street("church-street", 680, 60, "street", "Church Street"),
            Street::new("well-lane", 1360, 18, "footpath")
                .rank("lane")
                .name("Well Lane"),
            street("east-street", 2040, 50, "street", "East Street"),
        ],
        east_west: vec![
            street("water-street", 0, 70, "street", "Water Street"),
            street("market-street", 600, 100, "main", "Market Street").work("paving"),
            street("priory-street", 1210, 50, "street", "Priory Street"),
            street("north-street", 1800, 50, "street", "North Street"),
        ],
        blocks: blocks(),
        ways: vec![],
        junctions: vec![],
        plots: vec![],
        strips: vec![],
        wall: Some(
            Wall::new("town-wall", "town-wall", 20, 20)
                .name("The Town Wall")
                .towers("tower", 700)
                .gate(Gate::new("market-street", Face::West, "gate").name("West Gate"))
                .gate(Gate::new("market-street", Face::East, "gate").name("East Gate")),
        ),
        water: vec![
            // It runs down the south side of Water Street, past the mill and the tannery.
            Water::new(
                "river",
                WaterSite::Line {
                    line: vec![Point::new(-300, -20), Point::new(2340, -20)],
                    width: 20,
                },
            )
            .id("mill-stream")
            .name("The Mill Stream"),
            public_well(
                "public-well",
                "market-well",
                "market-street",
                900,
                Side::Left,
            )
            .name("Market Well"),
            public_well(
                "public-well",
                "priory-well",
                "priory-street",
                1500,
                Side::Centre,
            )
            .name("Priory Well"),
        ],
        actors: actors(),
        households: households(),
        persons: persons(),
        region: region(),
    }
}

/// The city blocks, from the south-west.
fn blocks() -> Vec<Block> {
    let small = || small_house(258, "artisans");
    let small_let = || {
        let dwelling = whole().held(tenant("house-lease", "artisans"));
        let building = Building::new("small-house", 400).depth(80);
        let_out(258, building.dwelling(dwelling))
    };
    let holding = || small_house(258, "smallholders");
    let shop_257 = |kind: &str| trade(artisan(257), kind);
    let lodger_257 = |kind: &str| trade(lodger(artisan(257)), kind);
    let merchant = |kind: &str| trade(notable(257), kind);
    let west = block(
        ("water-west", 0, 0),
        (Face::North, 257),
        widths(
            [80, 70, 75, 90, 72, 78, 70, 90],
            [
                shop_257("farriery"),
                lodger_257("butchery"),
                shop_257("shoemaker-shop"),
                merchant("grain-shop"),
                lodger_257("smithy"),
                shop_257("saddler-shop"),
                lodger_257("tailor-shop"),
                notable(257),
            ],
        ),
        widths(
            [85, 66, 70, 64, 68, 72, 65, 70, 65],
            [
                trade(artisan(258), "tannery"),
                small_let(),
                small(),
                small(),
                small_let(),
                small(),
                small(),
                holding(),
                holding(),
            ],
        ),
    );
    let mayor = Operator::party("mayor-household");
    let middle = block(
        ("water-middle", 1, 0),
        (Face::North, 257),
        widths(
            [90, 72, 95, 70, 85, 74, 85, 70],
            [
                merchant("mercery"),
                lodger_257("shoemaker-shop"),
                shop(notable(257), "drapery", mayor).held(owned_by("mayor-household")),
                shop_257("barber-shop"),
                shop_257("scribe-office"),
                lodger_257("tavern"),
                notable(257),
                shop_257("bakery"),
            ],
        ),
        widths(
            [150, 100, 62, 68, 64, 66, 65, 66],
            [
                lords_monopoly(
                    "The Mill",
                    &["banal-mill", "mill"],
                    Building::new("mill", 550).depth(90),
                ),
                lords_monopoly(
                    "The Common Oven",
                    &["bakehouse"],
                    Building::new("bakehouse", 300).depth(80),
                ),
                small(),
                small(),
                small_let(),
                small(),
                holding(),
                holding(),
            ],
        ),
    );
    let east = block(
        ("water-east", 2, 0),
        (Face::North, 257),
        widths(
            [74, 92, 78, 76, 84, 80, 76, 86],
            [
                lodger_257("weaving-shop"),
                notable(257),
                shop_257("cooperage"),
                lodger_257("chandlery"),
                merchant("spice-shop"),
                shop_257("used-clothing-shop"),
                lodger_257("weaving-shop"),
                shop_257("roofing-yard"),
            ],
        ),
        widths(
            [85, 78, 84, 76, 82, 80, 79, 82],
            [
                small(),
                small(),
                small_let(),
                small(),
                holding(),
                holding(),
                holding(),
                holding(),
            ],
        ),
    );
    vec![
        west,
        middle,
        east,
        halls_block(),
        market_block(),
        great_houses_block(),
        farms_block(),
        priory_block(),
        gardens_block(),
    ]
}

/// The town hall, the prévôté and the lodging house by the West Gate, with houses let in rooms
/// and the lord's wine press behind them.
fn halls_block() -> Block {
    let hall = |holder: &str, name: &str| {
        let building = Building::new("town-hall", 750).depth(130).name(name);
        actors_lot(holder).building(building)
    };
    let beds = (0..5).fold(
        Building::new("lodging-house", 550).depth(110),
        |building, _| {
            let bed = Dwelling::new("bed", FloorArea::SquareMetres(6));
            building.dwelling(bed.held(tenant("night-lodging", "destitute")))
        },
    );
    block(
        ("market-west", 0, 1),
        (Face::South, 270),
        widths(
            [105, 130, 120, 90, 80, 100],
            [
                let_out(270, beds),
                hall("commune", "Town Hall"),
                hall("crown", "The Prévôté"),
                notable(270).held(owned_by("provost-household")),
                trade(artisan(270), "brewery"),
                notable(270),
            ],
        ),
        widths(
            [78, 74, 82, 76, 80, 75, 160],
            [
                rooming_house(),
                rooming_house(),
                rooming_house(),
                rooming_house(),
                rooming_house(),
                rooming_house(),
                lords_monopoly(
                    "The Press",
                    &["banal-press"],
                    Building::new("press-house", 450).depth(100),
                ),
            ],
        ),
    )
}

/// The market place and its hall, with the parish church, its cemetery and its priest's house,
/// and the lord's granary, behind them.
fn market_block() -> Block {
    let priest = whole().held(Tenancy::new(
        "house-lease",
        Holder::party("priest-household"),
    ));
    block(
        ("market", 1, 1),
        (Face::South, 270),
        widths(
            [391, 250],
            [
                actors_lot("lordship")
                    .id("market-place")
                    .name("Market Place")
                    .ground("market-place"),
                actors_lot("lordship").building(
                    Building::new("market-hall", 450)
                        .depth(130)
                        .name("Market Hall"),
                ),
            ],
        ),
        widths(
            [150, 255, 90, 146],
            [
                actors_lot("parish")
                    .building(Building::new("parish-church", 1200).name("Parish Church")),
                actors_lot("parish")
                    .id("cemetery")
                    .name("Cemetery")
                    .ground("cemetery"),
                cesspit(actors_lot("parish"), 265).building(house().dwelling(priest)),
                actors_lot("lordship").building(Building::new("granary", 600).depth(110)),
            ],
        ),
    )
}

/// The great houses, among notables' and artisans'.
fn great_houses_block() -> Block {
    let great = |depth| {
        let dwelling = Dwelling::new("whole", FloorArea::SquareMetres(500));
        let building = Building::new("great-house", 900).depth(GREAT_HOUSE);
        cesspit(yard_well(Lot::new(), GREAT_HOUSE), depth)
            .held(owned("great", "burgage"))
            .building(building.dwelling(dwelling))
    };
    block(
        ("market-east", 2, 1),
        (Face::South, 270),
        widths(
            [270, 92, 98, 90, 96],
            [
                great(270).held(owned_by("lord-household")),
                notable(270),
                trade(artisan(270), "plastering-yard"),
                notable(270),
                trade(lodger(artisan(270)), "locksmith-shop"),
            ],
        ),
        widths(
            [240, 226, 88, 92],
            [great(265), great(265), rooming_house(), rooming_house()],
        ),
    )
}

/// The farmhouses of the peasants who farm most, with smallholders' cottages behind them.
fn farms_block() -> Block {
    block(
        ("north-west", 0, 2),
        (Face::West, 312),
        vec![farmhouse(312); 3],
        vec![cottage(313); 6],
    )
}

/// The priory and its garden, with the hospital and the tithe barn behind them.
fn priory_block() -> Block {
    let alms = Establishment::new("alms-house", Operator::party("priory"));
    let priory = Building::new("religious-house", 900).depth(150);
    let hospital = Building::new("hospital", 550).depth(110);
    block(
        ("priory-close", 1, 2),
        (Face::South, 290),
        widths(
            [330, 311],
            [
                cesspit(yard_well(actors_lot("priory"), 150), 290)
                    .building(priory.name("The Cloister").establishment(alms)),
                actors_lot("priory").name("Priory Garden"),
            ],
        ),
        widths(
            [240, 180, 221],
            [
                cesspit(yard_well(actors_lot("chapter"), 110), 250)
                    .building(hospital.name("The Hospital")),
                actors_lot("parish")
                    .building(Building::new("barn", 500).depth(110).name("Tithe Barn")),
                actors_lot("chapter").name("Hospital Garden"),
            ],
        ),
    )
}

/// The other farmhouses and a barn, with gardens and a cottage behind them.
fn gardens_block() -> Block {
    let barn = Lot::new()
        .held(owned("substantial-peasants", "censive"))
        .building(Building::new("barn", 500).depth(110));
    block(
        ("north-east", 2, 2),
        (Face::East, 323),
        widths([190, 190, 160], [farmhouse(323), farmhouse(323), barn]),
        widths(
            [90, 150, 150, 150],
            [cottage(323), garden(), garden(), garden()],
        ),
    )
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
fn owned_by(household: &str) -> Tenancy {
    of_the_lord("burgage", Holder::party(household))
}

/// A room let to a labourer.
fn room() -> Dwelling {
    Dwelling::new("room", FloorArea::SquareMetres(25)).held(tenant("house-lease", "labourers"))
}

/// A timber-framed house of two storeys.
fn house() -> Building {
    Building::new("house", 550).depth(HOUSE)
}

/// `lot`, `depth` decimetres deep, with a cesspit at the back.
fn cesspit(lot: Lot, depth: u32) -> Lot {
    let at = Spot {
        along: 10,
        back: depth - 15,
    };
    lot.point("cesspit", at)
}

/// A lot held outright by an actor.
fn actors_lot(actor: &str) -> Lot {
    Lot::new().held(Tenancy::new("allod", Holder::party(actor)))
}

/// A lot of the lord's with the building of a monopoly, in which the lord runs establishments of
/// the kinds `kinds`.
fn lords_monopoly(name: &str, kinds: &[&str], building: Building) -> Lot {
    let building = kinds.iter().fold(building.name(name), |building, kind| {
        building.establishment(Establishment::new(*kind, Operator::party("lordship")))
    });
    actors_lot("lordship").building(building)
}

/// A garden plot of the townspeople.
fn garden() -> Lot {
    Lot::new().held(of_the_lord("censive", Holder::open(OCCUPIER)))
}

/// A lot let whole by a landlord, with `building` on it.
fn let_out(depth: u32, building: Building) -> Lot {
    cesspit(Lot::new(), depth)
        .held(of_the_lord("censive", Holder::open(LANDLORD)))
        .building(building)
}

/// A house on Priory Street let to two labourers, a room each.
fn rooming_house() -> Lot {
    let_out(265, house().dwelling(room()).dwelling(room()))
}

/// A notable's house, with its own well.
fn notable(depth: u32) -> Lot {
    cesspit(yard_well(Lot::new(), HOUSE), depth)
        .held(owned("notables", "burgage"))
        .building(house().dwelling(whole()))
}

/// An artisan's house: the workshop below and the household on the floor above.
fn artisan(depth: u32) -> Lot {
    cesspit(Lot::new(), depth)
        .held(owned("artisans", "burgage"))
        .building(house().dwelling(Dwelling::new("floor", FloorArea::Storey)))
}

/// `lot` with a room of its house let to a labourer.
fn lodger(mut lot: Lot) -> Lot {
    lot.building = lot.building.map(|building| building.dwelling(room()));
    lot
}

/// `lot` with an establishment of the kind `kind`, run by the household that owns the house.
fn trade(lot: Lot, kind: &str) -> Lot {
    shop(lot, kind, Operator::open("burgage", OCCUPIER))
}

/// A small house, held by a household of the class `class`.
fn small_house(depth: u32, class: &str) -> Lot {
    cesspit(Lot::new(), depth)
        .held(owned(class, "censive"))
        .building(
            Building::new("small-house", 400)
                .depth(80)
                .dwelling(whole()),
        )
}

/// A smallholder's cottage.
fn cottage(depth: u32) -> Lot {
    cesspit(Lot::new(), depth)
        .held(owned("smallholders", "censive"))
        .building(Building::new("cottage", 280).depth(60).dwelling(whole()))
}

/// A substantial peasant's farmhouse and yard, with its own well.
fn farmhouse(depth: u32) -> Lot {
    let building = Building::new("farmhouse", 450).depth(FARMHOUSE);
    cesspit(yard_well(Lot::new(), FARMHOUSE), depth)
        .held(owned("substantial-peasants", "censive"))
        .building(building.dwelling(whole()))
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
        "market-street-west-gateway",
        "market-street-east-gateway",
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
    let mut lords = family("lord-household", "great");
    lords.record.family_of = Some(key("lordship"));
    vec![
        lords,
        family("provost-household", "notables"),
        family("mayor-household", "notables"),
        family("priest-household", "notables"),
        institution("priory-household", "priory-household", "priory", 8),
        institution("hospital-household", "hospital-household", "chapter", 12),
    ]
}

/// The persons of the authored households.
fn persons() -> Vec<Authored<PersonRecord>> {
    let person = |id: &str, household: &str, sex, estate: &str, town: &str, occupation| {
        let statuses = [("freedom", "free"), ("estate", estate), ("town", town)];
        person(
            id,
            (household, sex == Sex::Male),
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
    let (west, east) = ("market-street-west-gateway", "market-street-east-gateway");
    let village = |id, name, households, gateway, legs| {
        let of = u64::from(households);
        Village {
            id,
            name,
            households,
            slaves: 0,
            land: vec![
                ("wheat-arable", of * 35_000),
                ("maslin-arable", of * 9_000),
                ("barley-arable", of * 2_000),
                ("garden", of * 1_000),
                ("meadow", of * 4_000),
                ("vineyard", of * 3_000),
                ("pasture", of * 11_000),
                ("wood-pasture", of * 4_000),
                ("woodland", of * 21_000),
            ],
            gateway,
            legs,
        }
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
    let fields = Village {
        id: "town-fields",
        name: "Town Fields",
        // Those who work them live in the town.
        households: 0,
        slaves: 0,
        land: vec![
            ("wheat-arable", 840_000),
            ("maslin-arable", 300_000),
            ("barley-arable", 100_000),
            ("garden", 30_000),
            ("meadow", 100_000),
            ("vineyard", 50_000),
            ("pasture", 150_000),
        ],
        gateway: east,
        legs: &["field-road"],
    };
    let mut holdings = field_holdings();
    for village in &villages {
        holdings.extend(village_holdings(village));
    }
    let places = || villages.iter().chain([&fields]);
    Region {
        rural_units: places().map(Village::unit).collect(),
        gateways: vec![
            Gateway::new("market-street", Face::West, "road-gate"),
            Gateway::new("market-street", Face::East, "road-gate"),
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

/// The holdings of a village: the manor, and held of it, in every 20 households, the arable of 3 of
/// substantial peasants, 12 of smallholders, of whom 4 grow barley too, and 5 of labourers, with
/// the smallholders' vines. A demesne of 1 ha for each household is left. The lord has it in hand
/// with the manor, but in two villages it was given in alms, to the priory and the chapter, which
/// let it to farmers.
fn village_holdings(village: &Village<'_>) -> Vec<Authored<HoldingRecord>> {
    let twenties = village.households / 20;
    let (tenure, lord, alms) = match village.id {
        "hill-village" => ("censive", "vale-lordship", Some("priory")),
        "vale-village" => ("censive", "vale-lordship", None),
        "east-village" => ("customary-tenure", "vale-lordship", Some("chapter")),
        _ => ("customary-tenure", "lordship", None),
    };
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

/// The holdings of the town's fields: the lord's manor, which has 15 ha of the arable in hand, and
/// held of it, those of the town's 5 substantial peasants and 15 smallholders, with the parish's
/// glebe.
fn field_holdings() -> Vec<Authored<HoldingRecord>> {
    let held = |id: &str, land, hectares: u32, class, number| {
        let land = (land, hectares * 10_000);
        let holder = LandHolder::Class(class, number);
        let of = Some(TOWN_MANOR);
        land_holding(id.into(), "town-fields", land, "censive", of, holder)
    };
    let (farmers, small) = ("substantial-peasants", "smallholders");
    let glebe = land_holding(
        "glebe".into(),
        "town-fields",
        ("wheat-arable", 40_000),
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
