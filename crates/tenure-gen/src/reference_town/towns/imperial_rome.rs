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
/// It has 100 dwellings, each of one household: 4 of notables, 3 of rich traders, 17 of
/// shopkeepers, 59 of smallholders, 13 of labourers and 4 of the destitute. Most households farm, as
/// in the sketch's villages, since the town is hardly larger than one. At the start of a run its
/// households average the sketch's mean of 4 people, slaves included. With 4 slaves of the town, that
/// is 401 + 4, or 405 people, about 120 a hectare on the 3.4 ha inside the wall. A fifth of them, 81,
/// are slaves: 39 in the 7 households of the notables and rich traders, 38 in the 76 of the
/// shopkeepers and smallholders, and the town's 4. Only the two magistrates', a merchant's and the
/// town slaves' households, and from one to three persons of each, are in the document.
///
/// A household holds the lot it lives on, or, if it is a tenant, the dwelling. A lot let whole or
/// in parts is held by a landlord, who lives elsewhere in the town.
///
/// Of the smallholders, 20 live in houses of the first magistrate, who lets a house with a farm and
/// keeps it up. No money is paid for the house, only the third of the harvest that is the rent of
/// the farm. This is a simplification: nothing in a run ties a house to a farm, so a household may
/// have one of these houses and farm other land. That there are 20 is a guess.
///
/// There are two insulae, since the sketch gives a country town few of them. They are let to
/// labourers and shopkeepers, and to two smallholders.
///
/// # Food and water
///
/// The sums of the grain, wine and wool its region can send it are in the documentation of the
/// function `region`. A grown man drinks, cooks and washes with 10.5 L of water a day, so at the
/// equivalent of three-quarters of a man to each of its people, the town needs about 3,200 L a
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
                    home(),
                    rented_shop(Some("weaving-shop")),
                    farmers_insula(),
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
                    rented_home(),
                    rented_shop(Some("pottery")),
                    with_trade(
                        insula(Some("tavern")),
                        Some("weaving-shop"),
                        "dwelling-lease",
                    ),
                ],
            ),
            vec![home(); 5],
        ),
        block(
            ("south-east", 2, 0),
            (Face::North, FRONT),
            widths(
                [60, 60, 90, 145, 80, 75, 75],
                [
                    farm_home(),
                    farm_home(),
                    rented_home(),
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
                [80, 85, 150, 75, 85, 60, 60],
                [
                    home(),
                    rented_home(),
                    piped(domus(owned_by("second-magistrate-household"))),
                    rented_home(),
                    shop_house(Some("salt-shop")),
                    farm_home(),
                    farm_home(),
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
            widths(
                [120, 115, 90, 90, 90, 90],
                [
                    home(),
                    home(),
                    farm_home(),
                    farm_home(),
                    farm_home(),
                    farm_home(),
                ],
            ),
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
            widths(
                [85, 84, 84, 84, 84, 84, 85],
                std::array::from_fn(|_| farm_home()),
            ),
        ),
        block(
            ("north-east", 2, 2),
            (Face::South, FRONT),
            widths(
                [85, 120, 125, 85, 85, 85],
                [
                    rented_home(),
                    home(),
                    home(),
                    farm_home(),
                    farm_home(),
                    farm_home(),
                ],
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
            [60, 60, 80, 150, 150, 85],
            [
                farm_home(),
                farm_home(),
                shop_house(Some("tavern")),
                domus(owned("notables")),
                domus(owned("rich-traders")),
                rented_home(),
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
    insula_of(homes, kind)
}

/// An insula of three storeys with `homes`, each a dwelling share, its square metres of floor, the
/// class it is let to and how many of them there are, and an establishment if `kind` is given.
fn insula_of<const N: usize>(homes: [(&str, u32, &str, usize); N], kind: Option<&str>) -> Lot {
    let mut building = Building::new("insula", 900).depth(160);
    for (share, area, class, number) in homes {
        for _ in 0..number {
            let dwelling = Dwelling::new(share, FloorArea::SquareMetres(area));
            building = building.dwelling(dwelling.held(tenant("dwelling-lease", class)));
        }
    }
    with_trade(let_out(building), kind, "dwelling-lease")
}

/// An insula like [`insula`], with a tavern, that lets its second shop and one of its flats to
/// smallholders, who walk out to their fields.
fn farmers_insula() -> Lot {
    let homes = [
        ("shop", 60, "shopkeepers", 1),
        ("shop", 60, "smallholders", 1),
        ("upper-floor", 70, "smallholders", 1),
        ("upper-floor", 70, "labourers", 1),
        ("room", 30, "labourers", 5),
    ];
    insula_of(homes, Some("tavern"))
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

/// The house of a smallholder who rents it.
fn rented_home() -> Lot {
    let dwelling = whole().held(tenant("dwelling-lease", "smallholders"));
    let_out(house().dwelling(dwelling))
}

/// The house of a smallholder who has it with a farm of the first magistrate. No rent is paid for the
/// house, only the share of the harvest that is the rent of the farm.
fn farm_home() -> Lot {
    let dwelling = whole().held(tenant("farm-home-lease", "smallholders"));
    held_by("first-magistrate-household").building(house().dwelling(dwelling))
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
        "north-farms",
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

/// The region: three villages with 150 households between them, an estate, seven farms whose tenants
/// live on them, and the fields the townspeople work. Its gateways are of the kind `road-gate`, which
/// brings migrants from outside the map in proportion to the town's size, besides those who come from
/// its villages. The slaves it buys may come through a gateway of any kind.
///
/// # The estate's slaves
///
/// The first magistrate lets most of the estate's wheat land, vines and olives, beside the town's
/// fields, to 30 smallholders of the town and the 7 of North Farms. Slaves work the rest,
/// since the estate has no households. By the ruleset's labour, in days of eight hours, a year of it
/// takes:
///
/// - 403 days for the wheat, pulses, coarse grain and hay, threshing included;
/// - 155 for a hectare of vines and its wine;
/// - 494 for 9.5 ha of olives, and 54 for the garden;
/// - 398 for the pasture, which carries 120 sheep and goats on half of it and 20 cattle on the
///   other, and their cheese, and 190 for 80 pigs;
/// - 1,000 for the 300 cubic metres of stone the town needs from the quarry;
/// - 293 to grind and bake the slaves' own bread;
/// - 293 for a tenth of the firewood the town and country burn, since it has a tenth of the woods.
///
/// The firewood is about 350 t: 217 t for cooking and heating, 6 t for the bakeries, 116 t for
/// bread baked at home by the country and the town's smallholders, and 13 t for the kiln, the
/// smithy and the carpenter.
///
/// Woods yield firewood by the site, which takes 12 ha and gives up to 98 t a year. North Farms have
/// one, of which their people burn about 9 t with the baking. The four in the town's fields give up
/// to 394 t, more than the town and country burn together.
///
/// The 3,280 days are the work of 13 people at 250 days a year. Taking three in five of the slaves
/// to be grown and fit for work, and the rest children, the old and the sick, the estate has 22.
///
/// # The town's farms
///
/// The town's 59 households of smallholders work 159 ha of wheat land, 33.5 ha of vines and 16.5 ha
/// of olives. Of these, 69, 23.5 and 8.5 ha are the first magistrate's, let to 30 households for a
/// third of the harvest. North Farms have 16, 5.5 and 2 ha, let to 7 households in the same way. That
/// is 2.3 ha of wheat land, 0.8 of vines and 0.3 of olives to each, which takes about 200 days of
/// work a year with the baking. The households of North Farms also own a garden of 0.7 ha, as much to
/// each as in the villages, which leaves 4.3 ha of garden in the town's fields. Of their wood, they
/// rent two fifths from the town and own the rest. They keep no animals.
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
/// - The estate's 15 ha give 4.9 t, or 4.4 t after losses, which its 22 slaves eat. It sends no wheat
///   to its owner, but its wine, oil, pulses, coarse grain, cheese, wool and stone.
/// - The 16 ha of North Farms give 5.2 t, or 4.7 t after losses. Their 28 people eat 5.6 t, so they buy
///   about 1 t.
/// - The town's own 159 ha give 52 t, or 47 t after losses.
///
/// The 123 t that is left covers the 81 t the town's 405 people eat, with 42 t to spare against a poor
/// harvest. The pulses, 425 kg a hectare after seed, are not counted.
///
/// # Its drink and cloth
///
/// The 85 ha of vines give 178,000 litres of wine. At the equivalent of three-quarters of a man to
/// each of 1,050 people, and the 410 mL a day the ruleset has a man want, the town and country drink
/// about 118,000 litres a year, and the rest is sold through the gateways. That is what pays for
/// the iron, leather, salt and salt fish from outside.
///
/// The people of the town, the villages and the estate want about 1,150 kg of cloth a year, from
/// 1,380 kg of wool. Cattle and sheep have equal parts of the 390 ha of pasture. At 6 to a hectare
/// and 1.4 kg of wool from each, the sheep on their 195 ha give 1,640 kg.
///
/// # Its stone
///
/// At one per cent of what they took to build, the upkeep of the town's buildings and works takes
/// about 300 cubic metres of stone a year. The estate's quarry is one site, of a hectare, which
/// yields up to 2 cubic metres a day, so 150 days' work supplies the town.
///
/// The town owns two fifths of the pasture and woods outside the estate, whose leases bring 14,550
/// HS a year. The ruleset gives shares of a town's revenue to the upkeep of its works. For the
/// basilica, the baths, the palaestra, the portico, the market hall, the town hall, the warehouse,
/// the gates and the towers, these come to between two and three fifths of what the work costs to
/// keep up, and for the latrine and the distribution tank to between two thirds and four fifths.
/// So these decay a little every year. The others are kept up in full.
///
/// # Its trades
///
/// The sketch gives a few dozen shops and workshops for every 1,000 people, beside bakeries and
/// bars. The town has 14, or 35 for every 1,000, and three bars, where the sketch gives over ten for
/// every 1,000 people. If every household of the town, and each of the 157 in the country as a
/// smallholder's, buys what its ladder of wants gives in a year, the work at 250 days a year to a
/// worker is:
///
/// - shoes: 781 pairs, or 439 days, for one shoemaker's shop of two workers;
/// - iron tools: 484 kg, or 181 days, for a smith alone;
/// - pots and lamps: 3,905, or 117 days, for a potter alone;
/// - buckets: 260, or 114 days, for a carpenter alone;
/// - cloth: 1,150 kg, or 1,150 days, for four weavers, who each work 288 of them, and 115 days for a
///   fuller alone.
///
/// So these workshops are at or below the least of the sketch's sizes, which suit a larger town.
/// The shoes take 625 kg of leather. That is 63 days' work, too little for a tanner, so the town
/// has no tannery and buys its leather from outside. The upkeep of the town's buildings and works
/// takes about 2,000 days of builders a year, within the 2,500 of the yard's ten, and 670 of
/// labourers who fetch and carry for them.
///
/// The town has no butchery, so nobody in it buys the region's meat animals. By the ruleset, a
/// household takes fresh meat only when it can't have vegetables, dried fruit, cheese, milk, eggs or
/// fish. That leaves the meat bought for the town's games, if a third of the money for them goes on
/// it: 485 HS a year from the town's chest, 1,333 HS from the two duumviri, who must each spend at
/// least 2,000 HS of their own, and up to 1,333 HS more that the chest allows them. The 1,818 to 3,151
/// HS buy 750 to 1,300 kg, or 20 to 35 pigs. A butcher clears about 36 HS on a pig, so that is 730 to
/// 1,260 HS, or between half and nine tenths of a living.
///
/// Three posts are empty at the start of a run, one for a baker and two for clerks, since no head
/// of a household is free to take them.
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
        slaves: 22,
        land: vec![
            ("wheat-arable", 150_000),
            ("coarse-arable", 100_000),
            ("vineyard", 10_000),
            ("olive-grove", 95_000),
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
    let fields = |[wheat, vines, olives]: [u32; 3]| Village {
        id: "town-fields",
        name: "Town Fields",
        // Those who work them live in the town.
        households: 0,
        slaves: 0,
        land: vec![
            ("wheat-arable", 900_000 + u64::from(wheat)),
            ("coarse-arable", 100_000),
            ("vineyard", 100_000 + u64::from(vines)),
            ("olive-grove", 80_000 + u64::from(olives)),
            ("garden", 43_000),
            ("meadow", 100_000),
            ("pasture", 500_000),
            ("woodland", 480_000),
        ],
        gateway: south,
        legs: &["field-road"],
    };
    let crops = ["wheat-arable", "vineyard", "olive-grove"];
    // What the first magistrate lets to those who live on their farms.
    let farm_land = [160_000, 55_000, 20_000];
    let farmland = crops.into_iter().zip(farm_land.map(u64::from));
    let garden = ("garden", 7_000);
    let north_farms = Village {
        id: "north-farms",
        name: "North Farms",
        households: 7,
        slaves: 0,
        land: farmland.chain([garden, ("woodland", 120_000)]).collect(),
        gateway: north,
        legs: &["farm-road"],
    };
    // What the first magistrate lets there, and the fields without it.
    let let_land = [690_000, 235_000, 85_000];
    let (own_fields, fields) = (fields([0; 3]), fields(let_land));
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
        (&villages[0], first, "share-lease"),
        (&villages[1], second, "share-lease"),
        (&villages[2], "merchant-household", "share-lease"),
    ] {
        let tens = village.households / 10;
        let farmers = (4 * tens, 4 * tens);
        holdings.extend(farms(village, farmers, tens * 250_000, landlord, lease));
        holdings.extend(common_land(village, farmers));
    }
    // Of the town's 59 smallholders, 19 own land, 10 are tenants of the second magistrate and 30 of
    // the first.
    let farmers = (19, 10);
    holdings.extend(farms(&own_fields, farmers, 300_000, second, "share-lease"));
    holdings.extend(common_land(&fields, farmers));
    let let_in = |place: &Village<'_>, estates: &str, land: [u32; 3], tenants| {
        let of_kind = |(kind, area)| {
            let estate = format!("{estates}-{kind}");
            let land = (kind, area);
            let leases = land_holding(
                format!("{estate}-leases"),
                place.id,
                land,
                "share-lease",
                Some(&estate),
                LandHolder::Class("smallholders", tenants),
            );
            let landlord = LandHolder::Party(first);
            let own = land_holding(estate, place.id, land, "private-land", None, landlord);
            [own, leases]
        };
        let holdings = crops.into_iter().zip(land).flat_map(of_kind);
        holdings.collect::<Vec<_>>()
    };
    holdings.extend(let_in(&fields, "town-fields-hill-farms", let_land, 30));
    holdings.extend(let_in(&north_farms, "north-farms", farm_land, 7));
    // Nobody there owns fields, so the tenants own the garden and the rest of the wood.
    holdings.push(land_holding(
        "north-farms-garden".into(),
        north_farms.id,
        ("garden", area(&north_farms, "garden")),
        "private-land",
        None,
        LandHolder::Class("smallholders", 7),
    ));
    holdings.extend(common_land(&north_farms, (7, 7)));
    let places = || villages.iter().chain([&estate, &fields, &north_farms]);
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
            road("farm-road", 1500),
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

/// The pasture and woods of a place. The town owns two fifths, which it lets to tenants, and those who
/// own fields own the rest. `farmers` are the numbers of owners and of tenants.
fn common_land(place: &Village<'_>, (owners, tenants): (u32, u32)) -> Vec<Authored<HoldingRecord>> {
    let kinds = ["pasture", "wood-pasture", "woodland"];
    let whole = kinds.map(|kind| (kind, area(place, kind)));
    let public = whole.map(|(kind, area)| (kind, u64::from(area / 5 * 2)));
    let public = Village {
        land: public.to_vec(),
        legs: &[],
        ..*place
    };
    let mut holdings = public_land(&public, tenants);
    for (kind, area) in whole.into_iter().filter(|&(_, area)| area > 0) {
        let own = land_holding(
            format!("{}-{kind}", place.id),
            place.id,
            (kind, area - area / 5 * 2),
            "private-land",
            None,
            LandHolder::Class("smallholders", owners),
        );
        holdings.push(own);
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
