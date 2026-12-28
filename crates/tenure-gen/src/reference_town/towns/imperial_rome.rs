//! The reference town of Imperial Rome: a small self-governing town of Italy about AD 79, with a
//! council and magistrates, from the ruleset's sketch in `docs/rulesets/imperial-rome.md`.

use tenure_core::geom::Point;
use tenure_core::layers::actors::{ActorRecord, HouseholdRecord, PersonRecord, Relation, Sex};
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::position::Side;
use tenure_core::layers::region::ChannelRecord;

use super::{
    LANDLORD, LandHolder, OCCUPIER, Village, actor, block, family, institution, key, land_holding,
    manor, person, public_well, road, shop, tenant, whole, widths, yard_well,
};
use crate::reference_town::{
    Authored, Block, Building, Dwelling, Face, FloorArea, Gate, Gateway, Holder, Lot, Mark,
    Operator, Region, Spot, Street, Tenancy, Town, Wall, Water, WaterSite,
};

/// The depth of the front row of each block, in decimetres. The back row has 200 dm.
const FRONT: u32 = 250;

/// The depth of an atrium house, in decimetres.
const DOMUS: u32 = 200;

/// The reference town of Imperial Rome.
///
/// # People
///
/// It has 107 dwellings, each of one household: 4 of notables, 3 of rich traders, 32 of
/// shopkeepers, 29 of smallholders, 35 of labourers and 4 of the destitute, shares within the
/// sketch's for a country town. At the start of a run its households average the sketch's mean of 4
/// people, slaves included. With 4 slaves of the town, that is 428 + 4, or 432 people, about 130 a
/// hectare on the 3.4 ha inside the wall. A fifth of them, 86, are slaves: 46 in the 7 households of
/// the notables and rich traders, 36 in the 61 of the shopkeepers and smallholders, and the town's
/// 4. Only the two magistrates', a merchant's and the town slaves' households, and from one to three
/// persons of each, are in the document.
///
/// A household holds the lot it lives on, or, if it is a tenant, the dwelling. A lot let whole or
/// in parts is held by a landlord, who lives elsewhere in the town.
///
/// # Food and water
///
/// The sums of the grain, wine and wool its region can send it are in the documentation of the
/// function `region`. A grown man drinks, cooks and washes with 10.5 L of water a day, so at the
/// equivalent of three-quarters of a man to each of its people, the town needs about 3,400 L a
/// day. The ruleset gives an aqueduct, a fountain and a well no yield to set against that. The
/// three fountains and two public wells leave no house more than 80 m from one of them, the
/// sketch's limit.
#[must_use]
pub fn imperial_rome() -> Town {
    let street = |id: &str, at, width, rank: &str, name: &str| {
        let street = Street::new(id, at, width, "road").rank(rank).name(name);
        street.work("paving")
    };
    let gate = |street: &str, side, name: &str| Gate::new(street, side, "gate").name(name);
    Town {
        mark: Mark::Canon,
        district: Some("town".into()),
        districts: Vec::new(),
        north_south: vec![
            street("west-street", 0, 50, "street", "West Street"),
            street("bakers-street", 640, 40, "street", "Bakers' Street"),
            street("cross-street", 1290, 80, "main", "Cross Street"),
            street("east-street", 1940, 50, "street", "East Street"),
        ],
        east_west: vec![
            street("south-street", 0, 50, "street", "South Street"),
            street("forum-street", 520, 90, "main", "Forum Street"),
            street("baths-street", 1040, 50, "street", "Baths Street"),
            street("north-street", 1540, 50, "street", "North Street"),
        ],
        blocks: blocks(),
        ways: vec![],
        junctions: vec![],
        plots: vec![],
        quarters: vec![],
        strips: vec![],
        wall: Some(
            Wall::new("town-wall", "town-wall", 30, 20)
                .name("The Town Wall")
                .towers("tower", 700)
                .gate(gate("forum-street", Face::West, "West Gate"))
                .gate(gate("forum-street", Face::East, "East Gate"))
                .gate(gate("cross-street", Face::South, "South Gate"))
                .gate(gate("cross-street", Face::North, "North Gate")),
        ),
        water: water(),
        actors: actors(),
        households: households(),
        persons: persons(),
        region: region(),
    }
}

/// The water of the streets. The aqueduct comes in beside the North Gate, the highest point of the
/// town, to a tank from which pipes run to a water tower, and from that to the fountains.
fn water() -> Vec<Water<WaterSite>> {
    let on = |street: &str, offset, side| WaterSite::Street {
        street: street.into(),
        offset,
        side,
    };
    let fountain = |id: &str, street, offset, side| {
        let fountain = Water::new("fountain", on(street, offset, side)).id(id);
        fountain.work("fountain").fed_by("water-tower")
    };
    let aqueduct = WaterSite::Line {
        line: vec![Point::new(1255, 1900), Point::new(1255, 1535)],
        width: 6,
    };
    vec![
        Water::new("aqueduct", aqueduct)
            .conduit()
            .id("town-aqueduct")
            .name("The Aqueduct")
            .work("aqueduct"),
        Water::new("distribution-tank", on("cross-street", 1530, Side::Left))
            .id("distribution-tank")
            .name("The Distribution Tank")
            .work("distribution-tank")
            .fed_by("town-aqueduct"),
        Water::new("water-tower", on("cross-street", 580, Side::Right))
            .id("water-tower")
            .work("water-tower")
            .fed_by("distribution-tank"),
        fountain("west-fountain", "forum-street", 500, Side::Left),
        fountain("east-fountain", "forum-street", 1560, Side::Left),
        fountain("baths-fountain", "baths-street", 970, Side::Right),
        public_well(
            "public-well",
            "north-west-well",
            "north-street",
            250,
            Side::Centre,
        ),
        public_well(
            "public-well",
            "north-east-well",
            "north-street",
            1650,
            Side::Centre,
        ),
    ]
}

/// The city blocks, from the south-west.
fn blocks() -> Vec<Block> {
    let merchant = domus(owned_by("merchant-household"));
    let banker = Operator::open("urban-ownership", OCCUPIER);
    vec![
        block(
            ("south-west", 0, 0),
            (Face::North, FRONT),
            widths(
                [80, 85, 120, 85, 85, 140],
                [
                    shop_house(Some("tavern")),
                    rented_shop(Some("weaving-shop")),
                    insula(Some("tavern")),
                    rented_shop(Some("smithy")),
                    shop_house(Some("carpenter-shop")),
                    shop(
                        merchant,
                        "grain-shop",
                        Operator::party("merchant-household"),
                    ),
                ],
            ),
            vec![home(); 5],
        ),
        block(
            ("south-middle", 1, 0),
            (Face::North, FRONT),
            widths(
                [85, 80, 150, 90, 65, 120],
                [
                    shop_house(Some("bakery")),
                    shop_house(Some("tax-office")),
                    piped(domus(owned_by("first-magistrate-household"))),
                    rented_shop(Some("tavern")),
                    rented_shop(Some("pottery")),
                    insula(Some("tavern")),
                ],
            ),
            vec![home(); 5],
        ),
        block(
            ("south-east", 2, 0),
            (Face::North, FRONT),
            widths(
                [120, 90, 145, 80, 75, 75],
                [
                    insula(None),
                    rented_shop(Some("tavern")),
                    shop(domus(owned("rich-traders")), "bank", banker),
                    shop_house(Some("weaving-shop")),
                    rented_shop(Some("shoemaker-shop")),
                    shop_house(Some("builders-yard")),
                ],
            ),
            widths(
                [110, 120, 115, 120, 120],
                [lodging_house(), home(), home(), home(), home()],
            ),
        ),
        block(
            ("forum-west", 0, 1),
            (Face::South, FRONT),
            widths(
                [80, 85, 150, 75, 85, 120],
                [
                    shop_house(Some("butchery")),
                    rented_shop(Some("weaving-shop")),
                    piped(domus(owned_by("second-magistrate-household"))),
                    rented_shop(None),
                    shop_house(Some("salt-shop")),
                    insula(Some("tavern")),
                ],
            ),
            widths(
                [120, 115, 120, 130, 110],
                [
                    home(),
                    home(),
                    home(),
                    held_by("merchant-household")
                        .building(Building::new("warehouse", 500).name("The Storehouse")),
                    home(),
                ],
            ),
        ),
        forum_block(),
        baths_block(),
        block(
            ("north-west", 0, 2),
            (Face::South, FRONT),
            widths(
                [120, 120, 80, 150, 125],
                [
                    home(),
                    home(),
                    shop_house(Some("bakery")),
                    domus(owned("notables")),
                    home(),
                ],
            ),
            widths([120, 115, 180, 180], [home(), home(), garden(), garden()]),
        ),
        block(
            ("north-middle", 1, 2),
            (Face::South, FRONT),
            widths(
                [85, 125, 130, 125, 125],
                [
                    shop_house(Some("weaving-shop")),
                    home(),
                    home(),
                    home(),
                    home(),
                ],
            ),
            widths([190, 200, 200], [garden(), garden(), garden()]),
        ),
        block(
            ("north-east", 2, 2),
            (Face::South, FRONT),
            widths(
                [85, 120, 125, 125, 130],
                [rented_shop(None), home(), home(), garden(), garden()],
            ),
            vec![garden(); 3],
        ),
    ]
}

/// The forum with the temple, a portico and the basilica along Forum Street, and behind them the
/// market hall, the council's hall, the hall of the Augustales, a latrine and a shrine.
fn forum_block() -> Block {
    let public = |kind: &str, height, name: &str| {
        held_by("municipality").building(Building::new(kind, height).name(name))
    };
    let augustales = Building::new("guild-hall", 600).depth(150);
    block(
        ("forum-block", 1, 1),
        (Face::South, FRONT),
        widths(
            [120, 290, 40, 140],
            [
                public("temple", 1200, "The Temple"),
                held_by("municipality")
                    .id("forum")
                    .name("The Forum")
                    .ground("market-place"),
                public("portico", 500, "The Portico"),
                public("basilica", 1200, "The Basilica"),
            ],
        ),
        widths(
            [200, 120, 110, 60, 100],
            [
                public("market-hall", 500, "The Market Hall"),
                public("town-hall", 700, "The Council House"),
                held_by("augustales").building(augustales.name("The Hall of the Augustales")),
                public("latrine", 350, "The Latrine"),
                public("shrine", 400, "The Crossroads Shrine"),
            ],
        ),
    )
}

/// Two atrium houses, an insula and shops on Forum Street, and the baths and their exercise court
/// behind them.
fn baths_block() -> Block {
    let pipe = Spot {
        along: 20,
        back: 10,
    };
    let pipe = Water::new("bath-pipe", pipe).fed_by("distribution-tank");
    let baths = Building::new("baths", 800).name("The Baths");
    let court = Building::new("palaestra", 450).name("The Palaestra");
    block(
        ("baths-block", 2, 1),
        (Face::South, FRONT),
        widths(
            [120, 80, 150, 150, 85],
            [
                insula(Some("weaving-shop")),
                shop_house(Some("tavern")),
                domus(owned("notables")),
                domus(owned("rich-traders")),
                rented_shop(None),
            ],
        ),
        widths(
            [300, 200, 85],
            [
                held_by("municipality").water(pipe).building(baths),
                held_by("municipality").building(court),
                rented_shop(Some("fullery")),
            ],
        ),
    )
}

/// The tenancy of an ordinary household of the class `class` that owns the lot it lives on.
pub(super) fn owned(class: &str) -> Tenancy {
    Tenancy::new("urban-ownership", Holder::open_to(OCCUPIER, class))
}

/// The tenancy of an actor or authored household that owns its lot.
pub(super) fn owned_by(holder: &str) -> Tenancy {
    Tenancy::new("urban-ownership", Holder::party(holder))
}

/// A lot owned by an actor or authored household.
pub(super) fn held_by(holder: &str) -> Lot {
    Lot::new().held(owned_by(holder))
}

/// A lot owned by a landlord, who lets what is in `building`.
pub(super) fn let_out(building: Building) -> Lot {
    Lot::new()
        .held(Tenancy::new("urban-ownership", Holder::open(LANDLORD)))
        .building(building)
}

/// An atrium house, with a well in the garden behind it.
pub(super) fn domus(tenancy: Tenancy) -> Lot {
    let building = Building::new("domus", 700).depth(DOMUS).dwelling(whole());
    yard_well(Lot::new(), DOMUS)
        .held(tenancy)
        .building(building)
}

/// `lot` with a private pipe to the pool in the atrium of its house.
fn piped(lot: Lot) -> Lot {
    let atrium = Spot {
        along: 75,
        back: 60,
    };
    lot.water(Water::new("private-pipe", atrium).fed_by("water-tower"))
}

/// A house of one or two storeys.
fn house() -> Building {
    Building::new("house", 550).depth(130)
}

/// A shop on the street with its household's rooms behind and above.
fn shop_dwelling() -> Dwelling {
    Dwelling::new("shop", FloorArea::Storey)
}

/// The house of a shopkeeper who owns it, with an establishment of the kind `kind`, if given.
pub(super) fn shop_house(kind: Option<&str>) -> Lot {
    let lot = Lot::new()
        .held(owned("shopkeepers"))
        .building(house().dwelling(shop_dwelling()));
    with_trade(lot, kind, "urban-ownership")
}

/// The house of a shopkeeper who rents it.
pub(super) fn rented_shop(kind: Option<&str>) -> Lot {
    let dwelling = shop_dwelling().held(tenant("dwelling-lease", "shopkeepers"));
    with_trade(let_out(house().dwelling(dwelling)), kind, "dwelling-lease")
}

/// `lot` with an establishment of the kind `kind`, if given, run by a household that lives there
/// on `tenure`.
fn with_trade(lot: Lot, kind: Option<&str>, tenure: &str) -> Lot {
    match kind {
        Some(kind) => shop(lot, kind, Operator::open(tenure, OCCUPIER)),
        None => lot,
    }
}

/// An insula of three storeys: two shops on the street, one of them with an establishment if
/// `kind` is given, two flats above them and five rooms at the top, all let.
pub(super) fn insula(kind: Option<&str>) -> Lot {
    let homes = [
        ("shop", 60, "shopkeepers", 2),
        ("upper-floor", 70, "labourers", 2),
        ("room", 30, "labourers", 5),
    ];
    let mut building = Building::new("insula", 900).depth(160);
    for (share, area, class, number) in homes {
        for _ in 0..number {
            let dwelling = Dwelling::new(share, FloorArea::SquareMetres(area));
            building = building.dwelling(dwelling.held(tenant("dwelling-lease", class)));
        }
    }
    with_trade(let_out(building), kind, "dwelling-lease")
}

/// The lodging house by the South Gate, which lets four beds by the night.
fn lodging_house() -> Lot {
    let building = (0..4).fold(
        Building::new("lodging-house", 550).depth(110),
        |building, _| {
            let bed = Dwelling::new("bed", FloorArea::SquareMetres(6));
            building.dwelling(bed.held(tenant("lodging", "destitute")))
        },
    );
    let_out(building)
}

/// The house of a smallholder who owns it and farms land outside the town.
pub(super) fn home() -> Lot {
    Lot::new()
        .held(owned("smallholders"))
        .building(house().dwelling(whole()))
}

/// A garden or small vineyard of the townspeople inside the wall.
pub(super) fn garden() -> Lot {
    Lot::new().held(Tenancy::new("urban-ownership", Holder::open(OCCUPIER)))
}

/// The corporate actors. The town's territory is in the jurisdiction of its magistrates. The
/// emperor is seated outside the map, and his taxes on inheritances, manumissions and sales of
/// slaves fall on the town and its territory.
fn actors() -> Vec<Authored<ActorRecord>> {
    let everywhere = [
        "town",
        "town-fields",
        "west-village",
        "south-village",
        "east-village",
        "hill-estate",
        "forum-street-west-gateway",
        "forum-street-east-gateway",
        "cross-street-south-gateway",
        "cross-street-north-gateway",
    ];
    vec![
        actor(
            ("emperor", "emperor", "The Emperor"),
            None,
            true,
            &everywhere,
        ),
        actor(
            ("municipality", "municipality", "The Municipality"),
            Some("emperor"),
            false,
            &everywhere,
        ),
        actor(
            ("augustales", "augustales", "The Augustales"),
            None,
            false,
            &["town"],
        ),
    ]
}

/// The authored households: the exceptional ones, and the slaves of the town.
fn households() -> Vec<Authored<HouseholdRecord>> {
    vec![
        family("first-magistrate-household", "notables"),
        family("second-magistrate-household", "notables"),
        family("merchant-household", "rich-traders"),
        institution("town-slaves", "public-slaves", "municipality", 4),
    ]
}

/// The persons of the authored households: the two chief magistrates and the first's wife and
/// slave, a freedman who deals in grain and his freed clerk, and a slave of the town who tends its
/// water.
pub(super) fn persons() -> Vec<Authored<PersonRecord>> {
    let person = |id: &str, household: &str, sex, (legal, order): (&str, &str), occupation| {
        let statuses = [("legal-status", legal), ("order", order)];
        let head = ["first-magistrate", "second-magistrate", "merchant"].contains(&id);
        let relation = match id {
            "first-magistrates-wife" => Some(Relation::Spouse),
            "house-slave" | "merchants-clerk" => Some(Relation::Dependant),
            _ => None,
        };
        person(id, (household, head, relation), sex, &statuses, occupation)
    };
    let (male, female) = (Sex::Male, Sex::Female);
    let (councillor, citizen) = (("citizen", "decurion"), ("citizen", "no-order"));
    let (freedman, slave) = (("freedman", "no-order"), ("slave", "no-order"));
    let (first, second) = ("first-magistrate-household", "second-magistrate-household");
    let merchants = "merchant-household";
    vec![
        person("first-magistrate", first, male, councillor, None),
        person("first-magistrates-wife", first, female, citizen, None),
        person("house-slave", first, female, slave, Some("servant")),
        person("second-magistrate", second, male, councillor, None),
        person("merchant", merchants, male, freedman, Some("merchant")),
        person("merchants-clerk", merchants, male, freedman, Some("clerk")),
        person(
            "water-slave",
            "town-slaves",
            male,
            slave,
            Some("water-worker"),
        ),
    ]
}

/// The region: three villages with 150 households between them, an estate, and the fields the
/// townspeople work. Its gateways are of the kind `road-gate`, which brings migrants from outside
/// the map in proportion to the town's size, besides those who come from its villages. The slaves
/// it buys may come through a gateway of any kind.
///
/// # The estate's slaves
///
/// The estate has no households: slaves of the first magistrate, who holds it, do all its work. By
/// the ruleset's labour, in days of eight hours, a year of it takes:
///
/// - 1,513 days for the wheat, pulses, coarse grain and hay, threshing included;
/// - 4,637 for 30 ha of vines and their wine;
/// - 1,040 for 20 ha of olives, and 54 for the garden;
/// - 578 for 240 sheep and goats on the pasture and their cheese, and 190 for 80 pigs;
/// - 1,000 for the 300 cubic metres of stone the town needs from the quarry;
/// - 907 to grind and bake the slaves' own bread;
/// - 293 for a tenth of the firewood the town and country burn, since it has a tenth of the woods.
///
/// The firewood is about 351 t: 226 t for cooking and heating, 11 t for the bakeries, 101 t for
/// bread baked at home by the country and the town's smallholders, and 13 t for the kiln, the
/// smithy and the carpenter.
///
/// The 10,212 days are the work of 41 people at 250 days a year. At the grain harvest, when the
/// vines and olives are tended too, they work about 12 hours a day with the baking and the
/// animals, within the 14 of a summer day. The sketch agrees: its vinedresser to 1.8 ha and Cato's
/// 13 people to 60 ha of olives make 21 for the vines and olives, where the ruleset's labour makes
/// 22. Taking three in five of the slaves to be grown and fit for work, and the rest children, the
/// old and the sick, the estate has 68.
///
/// # The town's bread
///
/// Wheat land bears wheat one year and pulses the next. After seed, a hectare under wheat leaves
/// 650 kg, so a hectare of wheat land gives 325 kg a year. A tenth of what is stored on a farm is
/// lost. A person eats 200 kg a year, in the middle of the sketch's range, and households of the
/// country are taken at 4 people.
///
/// - The villages' 675 ha give 219 t, or 197 t after losses. Their 600 people eat 120 t, which
///   leaves 77 t.
/// - The estate's 100 ha give 32 t, or 29 t after losses. Its 68 slaves eat 14 t, which leaves
///   almost 16 t.
/// - The town's own 90 ha give 29 t, or 26 t after losses.
///
/// The 119 t covers the 86 t the town's 432 people eat, with 33 t to spare against a poor harvest.
/// The pulses, 425 kg a hectare after seed, are not counted.
///
/// # Its drink and cloth
///
/// The 85 ha of vines give 178,000 litres of wine. At the equivalent of three-quarters of a man to
/// each of 1,100 people, and the 410 mL a day the ruleset has a man want, the town and country drink
/// about 123,000 litres a year, and the rest is sold through the gateways. The town wants about
/// 470 kg of cloth a year, and the estate's slaves 75 kg, from 660 kg of wool. The 390 ha of
/// pasture carry the sheep for that on 78 ha, at 6 to a hectare and 1.4 kg of wool from each.
///
/// # Its stone
///
/// At one per cent of what they took to build, the upkeep of the town's buildings and works takes
/// about 300 cubic metres of stone a year. The estate's quarry is one site, of a hectare, which
/// yields up to 2 cubic metres a day, so 150 days' work supplies the town.
///
/// # Its trades
///
/// The sketch gives a few dozen shops and workshops for every 1,000 people, beside bakeries and
/// bars. The town has 16, or 37 for every 1,000, and 9 of its 32 shops have no trade. If every
/// household of the town, and each of the 150 in the villages as a smallholder's, buys what its
/// ladder of wants gives in a year, the work at 250 days a year to a worker is:
///
/// - shoes: 759 pairs, or 427 days, for one shoemaker's shop of two workers;
/// - iron tools: 436 kg, or 163 days, for a smith alone;
/// - pots and lamps: 3,795, or 114 days, for a potter alone;
/// - buckets: 260, or 114 days, for a carpenter alone;
/// - cloth: the 1,250 kg that the five weavers can make, or 125 days, for a fuller alone.
///
/// So these workshops are at or below the least of the sketch's sizes, which suit a larger town.
/// The shoes take 607 kg of leather. That is 61 days' work, too little for a tanner, so the town
/// has no tannery and buys its leather from outside. The upkeep of the town's buildings and works
/// takes about 2,300 days of builders a year, within the 2,500 of the yard's ten, and 770 of
/// labourers who fetch and carry for them.
fn region() -> Region {
    let (west, east) = ("forum-street-west-gateway", "forum-street-east-gateway");
    let (south, north) = ("cross-street-south-gateway", "cross-street-north-gateway");
    let village = |id, name, households, gateway, legs| {
        let of = u64::from(households);
        Village {
            id,
            name,
            households,
            slaves: 0,
            land: vec![
                ("wheat-arable", of * 45_000),
                ("coarse-arable", of * 5_000),
                ("vineyard", of * 3_000),
                ("olive-grove", of * 2_000),
                ("garden", of * 1_000),
                ("meadow", of * 3_000),
                ("pasture", of * 20_000),
                ("wood-pasture", of * 10_000),
                ("woodland", of * 20_000),
            ],
            gateway,
            legs,
        }
    };
    let villages = [
        village("west-village", "West Village", 50, west, &["west-road"]),
        village("south-village", "South Village", 60, south, &["south-road"]),
        village("east-village", "East Village", 40, east, &["east-road"]),
    ];
    let estate = Village {
        id: "hill-estate",
        name: "Hill Estate",
        // Its slaves, whose number is worked out above, do all its work.
        households: 0,
        slaves: 68,
        land: vec![
            ("wheat-arable", 1_000_000),
            ("coarse-arable", 100_000),
            ("vineyard", 300_000),
            ("olive-grove", 200_000),
            ("garden", 20_000),
            ("meadow", 100_000),
            ("pasture", 400_000),
            ("wood-pasture", 200_000),
            ("woodland", 400_000),
            ("quarry", 10_000),
        ],
        gateway: north,
        legs: &["hill-road"],
    };
    let fields = Village {
        id: "town-fields",
        name: "Town Fields",
        // Those who work them live in the town.
        households: 0,
        slaves: 0,
        land: vec![
            ("wheat-arable", 900_000),
            ("coarse-arable", 100_000),
            ("vineyard", 100_000),
            ("olive-grove", 80_000),
            ("garden", 50_000),
            ("meadow", 100_000),
            ("pasture", 500_000),
            ("woodland", 600_000),
        ],
        gateway: south,
        legs: &["field-road"],
    };
    let (first, second) = ("first-magistrate-household", "second-magistrate-household");
    // Of every 10 households of a village, 4 own land and 4 are tenants of a rich household of the
    // town. The others are labourers, with a few shopkeepers.
    let mut holdings = vec![manor(
        "hill-estate-holding".into(),
        "hill-estate",
        "private-land",
        first,
    )];
    for (village, landlord, lease) in [
        (&villages[0], first, "cash-lease"),
        (&villages[1], second, "share-lease"),
        (&villages[2], "merchant-household", "cash-lease"),
    ] {
        let tens = village.households / 10;
        let farmers = (4 * tens, 4 * tens);
        holdings.extend(farms(village, farmers, tens * 250_000, landlord, lease));
        holdings.extend(public_land(village, 8 * tens));
    }
    // The town's 29 smallholders.
    holdings.extend(farms(&fields, (19, 10), 300_000, second, "cash-lease"));
    holdings.extend(public_land(&fields, 10));
    let places = || villages.iter().chain([&estate, &fields]);
    let gateway = |street: &str, side| Gateway::new(street, side, "road-gate");
    Region {
        rural_units: places().map(Village::unit).collect(),
        gateways: vec![
            gateway("forum-street", Face::West),
            gateway("forum-street", Face::East),
            gateway("cross-street", Face::South),
            gateway("cross-street", Face::North),
        ],
        route_legs: vec![
            road("west-road", 3000),
            road("south-road", 3500),
            road("east-road", 2500),
            road("hill-road", 4000),
            road("field-road", 700),
        ],
        routes: places().map(Village::route).collect(),
        channels: vec![
            channel("hill-spring", "spring", &[], &[]),
            channel(
                "hill-aqueduct",
                "aqueduct",
                &["hill-spring"],
                &["town-aqueduct"],
            ),
        ],
        holdings,
        ..Region::default()
    }
}

/// A channel of the region, fed by other channels, that feeds water of the town.
pub(super) fn channel(
    id: &str,
    kind: &str,
    fed_by: &[&str],
    feeds: &[&str],
) -> Authored<ChannelRecord> {
    let record = ChannelRecord {
        kind: key(kind),
        fed_by: fed_by.iter().map(|id| key(id)).collect(),
        fed_by_water: Vec::new(),
        waters: Vec::new(),
        feeds: feeds.iter().map(|id| key(id)).collect(),
    };
    Authored::new(id, record)
}

/// The land of the kind `kind` in a place, in square metres.
fn area(place: &Village<'_>, kind: &str) -> u32 {
    let land = place.land.iter().find(|(land, _)| *land == kind);
    land.map_or(0, |&(_, area)| {
        u32::try_from(area).expect("a place's land fits a holding")
    })
}

/// The private land of a place: `estate` square metres of the wheat land, which `landlord` lets to
/// tenants on `lease`, and the rest of the wheat land and all the other land under crops, which
/// smallholders own. `farmers` are the numbers of owners and of tenants.
pub(super) fn farms(
    place: &Village<'_>,
    (owners, tenants): (u32, u32),
    estate: u32,
    landlord: &str,
    lease: &str,
) -> Vec<Authored<HoldingRecord>> {
    let id = |what: &str| format!("{}-{what}", place.id);
    let own = |what: &str, land: (&str, u32), holder| {
        land_holding(id(what), place.id, land, "private-land", None, holder)
    };
    let smallholders = |number| LandHolder::Class("smallholders", number);
    let wheat = "wheat-arable";
    let estates = id("estate");
    let let_land = (wheat, estate);
    let mut holdings = vec![
        own(
            "smallholdings",
            (wheat, area(place, wheat) - estate),
            smallholders(owners),
        ),
        own("estate", let_land, LandHolder::Party(landlord)),
        land_holding(
            id("tenancies"),
            place.id,
            let_land,
            lease,
            Some(&estates),
            smallholders(tenants),
        ),
    ];
    for land in [
        "coarse-arable",
        "vineyard",
        "olive-grove",
        "garden",
        "meadow",
    ] {
        let whole = (land, area(place, land));
        holdings.push(own(land, whole, smallholders(owners)));
    }
    holdings
}

/// The public land of a place, its pasture and woods, which the town owns and lets to `tenants`
/// smallholders.
pub(super) fn public_land(place: &Village<'_>, tenants: u32) -> Vec<Authored<HoldingRecord>> {
    let mut holdings = Vec::new();
    for kind in ["pasture", "wood-pasture", "woodland"] {
        let land = (kind, area(place, kind));
        if land.1 == 0 {
            continue;
        }
        let public = format!("{}-public-{kind}", place.id);
        let leases = land_holding(
            format!("{public}-leases"),
            place.id,
            land,
            "public-land-lease",
            Some(&public),
            LandHolder::Class("smallholders", tenants),
        );
        let town = LandHolder::Party("municipality");
        let own = land_holding(public, place.id, land, "private-land", None, town);
        holdings.extend([own, leases]);
    }
    holdings
}
