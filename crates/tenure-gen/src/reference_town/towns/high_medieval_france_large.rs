//! The large reference town of High Medieval France: a market town of the Paris basin around 1200, of the
//! size that the ruleset's sketch in `docs/rulesets/high-medieval-france.md` gives its reference town.

use tenure_core::layers::actors::{ActorRecord, HouseholdRecord};
use tenure_core::layers::districts::DistrictRecord;
use tenure_core::layers::position::Side;

use super::high_medieval_france::{
    actors_lot, artisan, at, cesspit, cottage, families, farmhouse, field_holdings, garden,
    great_house, hall, let_out, lodger, lodging_house, lords_monopoly, notable, owned_by, persons,
    priests_house, rooming_house, small_house, small_house_let, street, town_fields, trade,
    village_holdings, village_land, wide_yard_well,
};
use super::{Village, actor, institution, public_well, road, shop, tenant, whole};
use crate::reference_town::{
    Authored, Bridge, Building, Centreline, Establishment, Gate, GatePlace, Gateway, GatewayPlace,
    In, Junction, Lot, Mark, Operator, Place, Plots, Quarter, QuarterBlock, Region, SlopedGrid,
    SlopedParts, Spot, Stop, Street, StreetEnd, Strip, Town, Wall, Water, WaterSite, Way,
};

/// The width of the lot of a house, a small house or a cottage, in decimetres. The sketch has plots of 6 to
/// 10 m in a market town, and a lot can be made a fifth narrower to fit its row, which leaves this one 6 m.
const HOUSE_LOT: u32 = 75;

/// The width of the lot of a house with a cottage in the yard behind it, in decimetres.
const YARD_LOT: u32 = 76;

/// The width of the lot of a small house or a cottage on a road outside a gate, in decimetres.
const ROADSIDE_LOT: u32 = 60;

/// The depth of the lots in the deep blocks south of Great Street, in decimetres.
const DEEP: u32 = 300;

/// The depth of the lots in the blocks of the new quarter, in decimetres.
const NEW_DEEP: u32 = 380;

/// The depth of the lots in the small blocks of the old town, in decimetres. The blocks between two lanes
/// have room for two rows of them.
const OLD_DEEP: u32 = 160;

/// The width of a farmhouse's lot, in decimetres.
const FARM_LOT: u32 = 150;

/// The width of a great house's lot, in decimetres.
const GREAT_LOT: u32 = 200;

/// The width of a lodging house's lot, in decimetres.
const LODGING_LOT: u32 = 100;

/// The width of a house with a building in the yard behind it, in decimetres. It leaves an alley beside
/// it on the narrowest of its lots.
const HOUSE_BY_ALLEY: u32 = 40;

/// The depth of the lots along the roads outside the gates, in decimetres.
const ROADSIDE: u32 = 300;

/// The large reference town of High Medieval France.
///
/// It is a generic town made from the sketch. Where the sketch has no figure, the one here is a guess, and
/// is called one.
///
/// # People
///
/// It has 700 dwellings, each of one household, seven times as many as the small town
/// [`high_medieval_france`](super::high_medieval_france()), and in the same shares, which are the
/// sketch's: 21 of the great, 84 of notables, 35 of substantial peasants, 245 of artisans, 105 of
/// smallholders, 175 of labourers and 35 of the destitute. At 4 people to an urban household, with 12 in
/// the priory, 24 in the hospital, 12 in the leper house and 21 in the garrison, that is about 2,870
/// people. About 2,690 of them live inside the wall, or 111 a hectare on its 24 ha, where the sketch has
/// 100 to 200.
///
/// The 42 homes outside the wall are 8 farmhouses, 24 cottages, 7 small houses, and the houses of two
/// tanners and a fuller. The sketch puts peasants at the edges of a town and the destitute outside its
/// walls. How many of the homes are there is a guess.
///
/// The members of the priory, the hospital and the garrison are as many as the ruleset has places for. The
/// leper house has 12, which is a guess. The ruleset has no kind of institution for it, so it is a second
/// hospital, and takes in and discharges the sick as a hospital does.
///
/// # Homes
///
/// Of the 609 buildings, 284 are houses, or 46.6%, and 159 are small houses, or 26.1%. The ruleset expects
/// 45 to 60% and 25 to 40%, so the margins are 1.6 and 1.1 points. Validation allows two standard deviations
/// more at each end, about 4 points for a town of this size. The sketch puts the labourers in
/// rooms, the smallholders in cottages, the substantial peasants in farmhouses and the great in houses of
/// their own.
///
/// Of the artisans, 147 live in houses, 104 of them with a shop or workshop below, and 98 in small houses,
/// of which 36 are let. 45 of them let a room to a labourer. Another 106 labourers have a room each in 53
/// houses let in rooms. There are 42 cottages in the yards behind houses, let to 20 smallholders, 18
/// labourers and 4 of the destitute. Of the smallholders, 61 have a small house, and 24 a cottage at a
/// street. How the people of each class are divided between the kinds of dwelling is a guess.
///
/// # Trades
///
/// It has 125 establishments. For each 1,000 people the sketch has 2 to 3 bakers, 2 butchers, 1 to 2
/// smiths, 3 to 5 shoemakers, 2 to 4 taverns and 3 to 6 building craftsmen. The town has 8, 6, 4, 12 and 9
/// of the first five, and 4 roofers and 4 plasterers. Its carpenters and masons are among the 43 artisans
/// who live in houses with no establishment, since the ruleset has no kind for theirs. The numbers of the
/// other trades are guesses. The mill, the three common ovens and the press are the lord's monopolies.
///
/// # Plan
///
/// The oldest part of the town is between Great Street and its northern wall, where bent lanes divide small
/// blocks round the parish church and the castle. Great Street bends from the West Gate to the market
/// place, where it widens from 10 to 15 m, with the open place beside it. The sketch has a market street of
/// 8 to 15 m. Market Row goes round the place on the north, behind the market hall. The streets
/// south of Great Street are straighter. East of the market place is a new quarter on a regular grid, in
/// which East Street goes on from Great Street to the East Gate. North Street and South Street lead to
/// the other two gates. Every street round the outside of the town is close behind its wall.
///
/// The river is outside the wall, to the south. The south road crosses it by a bridge, with the leper house
/// beyond. Water Lane leaves the road at the near end of the bridge, and leads along the bank past the
/// tanneries and the fulling workshop to the mill. The plan is a guess.
///
/// The plots of houses and small houses are 6 to 10 m wide, as in the sketch, but for a brewery's of 5.8 m.
/// The streets have more frontage than the homes need, and the rest is gardens.
///
/// # Lordship
///
/// The town has both a castle and a prévôté, where the sketch gives it one or the other. The castle is the
/// lord's, and the prévôté has the Crown's officer.
///
/// The town has five districts: the ground inside the wall, which is where the commune has its charter, and
/// four suburbs outside it. The sketch has most suburbs outside the charter, so they are in the jurisdiction
/// of the Crown, the lord and the parish only. Of the 42 homes there, 26 are in the west suburb, 10 in the
/// north and 6 on Water Lane. The south suburb, beyond the bridge, has only the leper house. Where each
/// suburb ends is a guess.
///
/// # Food
///
/// The sum of the grain its region can send it is in the documentation of the function `region`.
///
/// # Upkeep
///
/// At the ruleset's wages and prices, in livres of 24,000 units a year:
///
/// - The commune needs about 47 livres: 39.5 for the 1,890 m of wall, 5.3 for the 28 towers, 1 for the four
///   gates, and the rest for the market hall, the market place, the town hall and the ten public wells. Its
///   charges cover that out of a revenue of 163 livres, of which the ruleset gives the wall 69%, or 113. The
///   excise on what the town drinks brings about 36, if half of that is wine and half ale, and a taille of 4
///   sous from each of the 637 households inside the wall that are not great brings 127. The sketch has
///   125 to 310 livres for a town of 2,000 to 5,000 people. That the taille has the same rate as in the small
///   town is a guess.
/// - The Crown needs 0.13 livres for the prévôté. The rest of its domain pays for that without the tolls at
///   the gates. The bridge is kept from its own toll. In the sketch the lord or the town holds a market
///   town's bridge, but the ruleset gives the toll of every bridge to the Crown, so here the provost
///   collects it. The bridge's 19 m need about 0.4 livres a year. A cart pays 200 units, so 50 carts pay for
///   that. The 380 households of the villages south of the river can send about 125 t of winter corn a year
///   over it, which is about 190 carts, or 1.6 livres. That all of it comes by cart is a guess.
/// - The lordship needs about 1.3 livres, for the castle, the mill, the ovens, the press and the granary.
///   The champart on the wheat of its 14 villages and the town's fields is worth about 390 livres. The
///   garrison costs 126 of them, at 6 a head, and the lord's household takes three tenths.
/// - The parish needs about 0.4 livres, for the church, the cemetery, the tithe barn and the priest's
///   house. The tithe of the town's fields is worth about 123 livres.
/// - The priory needs about 0.6 livres for its house, for which the ruleset sets aside a twentieth of its
///   receipts, and 24 for its 12 members, and gives a tenth of its receipts as alms in bread. That is 29
///   livres in all. The rent of 80 ha brings 22.8 livres and the alms of the great 10.5.
/// - The chapter needs about 0.3 livres for the hospital and the leper house and 54 for their 36 members.
///   The rent of 120 ha brings 34.2 livres and the alms of the notables 21. That the priory and the chapter
///   have so much land is a guess. It is the least that pays for their members in whole demesnes.
#[must_use]
pub fn high_medieval_france_large() -> Town {
    let new = new_streets();
    let mut town = Town {
        mark: Mark::Canon,
        district: Some("town".into()),
        districts: suburbs(),
        ways: old_streets(),
        junctions: junctions(),
        plots: vec![
            castle_close(),
            market_block(),
            church_close(),
            priory_close(),
        ],
        quarters: vec![
            high_street(),
            old_lanes(),
            south_side(),
            new_quarter(new.blocks),
            corners(),
        ],
        strips: roadside(),
        wall: Some(wall()),
        water: water(),
        actors: actors(),
        households: households(),
        persons: persons(),
        region: region(),
        ..Town::default()
    };
    town.ways.extend(new.ways);
    town.junctions.extend(new.junctions);
    town
}

/// The places where the streets that are not of the new quarter meet.
fn junctions() -> Vec<Junction> {
    [
        // Along Great Street and round the market place.
        ("west-corner", at(270, 2250)),
        ("castle-corner", at(1250, 2430)),
        ("oven-corner", at(1960, 2590)),
        ("well-corner", at(2230, 2650)),
        ("market-west-corner", at(2500, 2690)),
        ("market-south-corner", at(3180, 2640)),
        ("market-east-corner", at(3620, 2540)),
        ("old-corner", at(2515, 3230)),
        ("church-corner", at(2590, 3620)),
        ("market-north-corner", at(3490, 3230)),
        // Along the lanes of the old town.
        ("old-street-start", at(280, 2960)),
        ("castle-street-x-old-street", at(1190, 2960)),
        ("castle-street-x-narrow-lane", at(1230, 3370)),
        ("castle-street-x-church-lane", at(1160, 3790)),
        ("castle-street-end", at(1160, 4260)),
        ("oven-lane-x-old-street", at(1900, 3140)),
        ("oven-lane-x-narrow-lane", at(1950, 3520)),
        ("oven-lane-x-church-lane", at(1880, 3950)),
        ("oven-lane-end", at(1900, 4490)),
        ("cloister-corner", at(2600, 4060)),
        ("cloister-lane-end", at(2580, 4560)),
        ("north-street-x-church-lane", at(3440, 3830)),
        ("north-corner", at(3460, 4380)),
        // Along the streets to the south.
        ("low-street-start", at(310, 1700)),
        ("mill-street-x-low-street", at(1300, 1760)),
        ("well-street-x-low-street", at(2345, 1855)),
        ("low-street-end", at(3240, 1890)),
        ("new-corner", at(3250, 1690)),
        ("meadow-street-start", at(560, 965)),
        ("mill-street-x-meadow-street", at(1340, 1090)),
        ("well-street-x-meadow-street", at(2360, 1125)),
        ("meadow-street-end", at(3270, 1160)),
        ("mill-street-end", at(1390, 400)),
        ("well-street-end", at(2370, 365)),
        ("south-corner", at(3290, 680)),
        ("bridge-end", at(3290, 60)),
        ("east-road-end", at(7900, 2821)),
    ]
    .map(|(id, at)| Junction::new(id, Place::Point(at)))
    .into()
}

/// The streets of the old town, those south of Great Street and the lane to the mill.
fn old_streets() -> Vec<Way> {
    let on = |x, y| Stop::from(at(x, y));
    let small = |id, name, width, stops: &[Stop]| street(id, name, width, "street", stops);
    let great = [
        on(-1400, 2050),
        "west-corner".into(),
        "castle-corner".into(),
        "oven-corner".into(),
        "well-corner".into(),
        "market-west-corner".into(),
    ];
    let beside_market = ["market-south-corner", "market-east-corner"];
    let market = [
        "market-west-corner",
        "old-corner",
        "church-corner",
        "market-north-corner",
        "market-east-corner",
    ];
    let north = [
        "market-north-corner".into(),
        "north-street-x-church-lane".into(),
        "north-corner".into(),
        on(3540, 5200),
        on(3520, 6400),
    ];
    let south = [
        "market-south-corner".into(),
        "low-street-end".into(),
        "new-corner".into(),
        "meadow-street-end".into(),
        "south-corner".into(),
        "bridge-end".into(),
        on(3290, -200),
    ];
    let beyond_river = [at(3240, -1300), at(3300, -2500)];
    let north_west = [
        "west-corner".into(),
        "old-street-start".into(),
        on(480, 3720),
        "castle-street-end".into(),
        "oven-lane-end".into(),
        "cloister-lane-end".into(),
        "north-corner".into(),
    ];
    let south_west = [
        "south-corner".into(),
        "well-street-end".into(),
        "mill-street-end".into(),
        on(760, 740),
        "meadow-street-start".into(),
        on(400, 1180),
        "low-street-start".into(),
        "west-corner".into(),
    ];
    let south_east = [
        "cross-street-x-south-row".into(),
        on(6500, 1230),
        "east-row-x-long-street".into(),
    ];
    let north_east = [
        "east-row-x-garden-street".into(),
        on(6290, 4160),
        "cross-street-x-north-row".into(),
    ];
    let lane = [
        "bridge-end".into(),
        on(2700, -20),
        on(2000, -60),
        on(1400, -60),
    ];
    let between = |id, name, width, corners: &[&str]| {
        let stops: Vec<Stop> = corners.iter().map(|&corner| corner.into()).collect();
        small(id, name, width, &stops)
    };
    vec![
        street("great-street", "Great Street", 100, "main", &great)
            .curve(beside_market, 150, "road")
            .work("paving"),
        between("market-row", "Market Row", 50, &market),
        small("north-street", "North Street", 60, &north),
        small("south-street", "South Street", 60, &south)
            .straight(at(3285, -780), 60, "road")
            .curve(beyond_river, 60, "road")
            .bridge(Bridge::new("river", "bridge")),
        small("north-west-row", "North West Row", 50, &north_west),
        small("south-west-row", "South West Row", 50, &south_west),
        small("south-east-row", "South East Row", 50, &south_east),
        small("north-east-row", "North East Row", 50, &north_east),
        small("water-lane", "Water Lane", 40, &lane),
        between(
            "castle-street",
            "Castle Street",
            50,
            &[
                "castle-corner",
                "castle-street-x-old-street",
                "castle-street-x-narrow-lane",
                "castle-street-x-church-lane",
                "castle-street-end",
            ],
        ),
        between(
            "oven-lane",
            "Oven Lane",
            40,
            &[
                "oven-corner",
                "oven-lane-x-old-street",
                "oven-lane-x-narrow-lane",
                "oven-lane-x-church-lane",
                "oven-lane-end",
            ],
        ),
        between(
            "cloister-lane",
            "Cloister Lane",
            40,
            &["church-corner", "cloister-corner", "cloister-lane-end"],
        ),
        between(
            "old-street",
            "Old Street",
            50,
            &[
                "old-street-start",
                "castle-street-x-old-street",
                "oven-lane-x-old-street",
                "old-corner",
            ],
        ),
        between(
            "narrow-lane",
            "Narrow Lane",
            40,
            &[
                "castle-street-x-narrow-lane",
                "oven-lane-x-narrow-lane",
                "church-corner",
            ],
        ),
        between(
            "church-lane",
            "Church Lane",
            40,
            &[
                "castle-street-x-church-lane",
                "oven-lane-x-church-lane",
                "cloister-corner",
                "north-street-x-church-lane",
            ],
        ),
        between(
            "mill-street",
            "Mill Street",
            50,
            &[
                "castle-corner",
                "mill-street-x-low-street",
                "mill-street-x-meadow-street",
                "mill-street-end",
            ],
        ),
        between(
            "well-street",
            "Well Street",
            50,
            &[
                "well-corner",
                "well-street-x-low-street",
                "well-street-x-meadow-street",
                "well-street-end",
            ],
        ),
        between(
            "low-street",
            "Low Street",
            50,
            &[
                "low-street-start",
                "mill-street-x-low-street",
                "well-street-x-low-street",
                "low-street-end",
            ],
        ),
        between(
            "meadow-street",
            "Meadow Street",
            50,
            &[
                "meadow-street-start",
                "mill-street-x-meadow-street",
                "well-street-x-meadow-street",
                "meadow-street-end",
            ],
        ),
    ]
}

/// The regular streets of the new quarter, at a slope of 12 to 1. Its corners by the wall are cut off.
fn new_streets() -> SlopedParts {
    let street =
        |id: &str, name: &str, at| Street::new(id, at, 50, "road").rank("street").name(name);
    let east = Street::new("east-street", 1650, 100, "road")
        .rank("main")
        .name("East Street")
        .work("paving");
    let parts = SlopedGrid::new(at(4187, 856), (12, 1))
        .north([
            street("new-street", "New Street", 0),
            street("middle-street", "Middle Street", 850),
            street("cross-street", "Cross Street", 1700),
            street("east-row", "East Row", 2550),
        ])
        .east([
            street("south-row", "South Row", 0),
            street("long-street", "Long Street", 800),
            east,
            street("garden-street", "Garden Street", 2500),
            street("north-row", "North Row", 3400),
        ])
        .within(vec![
            at(3700, 700),
            at(6050, 850),
            at(6900, 1700),
            at(6700, 3750),
            at(5750, 4550),
            at(3700, 4400),
        ])
        .meets("south-row", StreetEnd::Start, "south-corner")
        .meets("long-street", StreetEnd::Start, "new-corner")
        .meets("east-street", StreetEnd::Start, "market-east-corner")
        .meets("east-street", StreetEnd::End, "east-road-end")
        .meets("garden-street", StreetEnd::Start, "market-north-corner")
        .meets("north-row", StreetEnd::Start, "north-corner")
        .lay();
    parts.expect("the streets of the new quarter are inside its outline")
}

/// The commune's wall, about 5 m behind the streets round the outside of the town, with a gate on each of
/// the four roads.
fn wall() -> Wall {
    let line = Centreline::new(at(5047, 826)).curve([
        at(5895, 893),
        at(6585, 1170),
        at(6768, 1850),
        at(6696, 2712),
        at(6625, 3590),
        at(6365, 4235),
        at(5600, 4485),
        at(4748, 4412),
        at(3920, 4343),
        at(3490, 4480),
        at(2590, 4660),
        at(1880, 4590),
        at(1110, 4350),
        at(390, 3770),
        at(180, 2975),
        at(168, 2260),
        at(210, 1690),
        at(335, 1085),
        at(690, 665),
        at(1370, 300),
        at(2330, 260),
        at(3300, 580),
        at(4200, 755),
        at(5047, 826),
    ]);
    let gate =
        |street: &str, name: &str| Gate::new(street, GatePlace::Crossing(1), "gate").name(name);
    Wall::along("town-wall", "town-wall", line, 20)
        .name("The Town Wall")
        .towers("tower", 700)
        .gate(gate("great-street", "West Gate"))
        .gate(gate("east-street", "East Gate"))
        .gate(gate("north-street", "North Gate"))
        .gate(gate("south-street", "Bridge Gate"))
}

/// The river, and the ten public wells, one for about 290 people. The sketch has one for 200 to 400.
fn water() -> Vec<Water<WaterSite>> {
    let river = Centreline::new(at(-1400, -640)).curve([
        at(200, -470),
        at(1000, -360),
        at(1560, -260),
        at(2400, -390),
        at(3290, -480),
        at(4600, -560),
        at(6000, -500),
        at(8100, -640),
    ]);
    let river = WaterSite::Along {
        centreline: river,
        width: 180,
    };
    let mut water = vec![
        Water::new("river", river).id("river").name("The River"),
        public_well(
            "public-well",
            "market-well",
            "great-street",
            4300,
            Side::Left,
        )
        .name("Market Well"),
    ];
    let wells = [
        ("west-well", "great-street", 2300),
        ("castle-well", "castle-street", 1130),
        ("church-well", "church-lane", 985),
        ("low-well", "low-street", 1500),
        ("meadow-well", "meadow-street", 1450),
        ("long-well", "long-street", 1900),
        ("east-well", "east-street", 1700),
        ("garden-well", "garden-street", 1900),
        ("north-well", "north-street", 850),
    ];
    let wells = wells
        .map(|(id, street, offset)| public_well("public-well", id, street, offset, Side::Centre));
    water.extend(wells);
    water
}

/// The castle by the north-western wall, with the lord's great house and granary beside it. The rest of
/// its close is open.
fn castle_close() -> Plots {
    let castle = Building::new("castle", 1200)
        .along(80)
        .width(300)
        .back(60)
        .depth(250);
    let granary = Building::new("granary", 600).depth(110).name("The Granary");
    Plots::listed("castle-close", at(700, 3500))
        .lot_at(
            actors_lot("lordship")
                .building(castle.name("The Castle"))
                .width(520)
                .depth(440),
            at(1000, 3560),
        )
        .lot_at(
            great_house()
                .held(owned_by("lord-household"))
                .width(GREAT_LOT)
                .depth(400),
            at(1000, 3130),
        )
        .lot_at(
            actors_lot("lordship")
                .building(granary)
                .width(140)
                .depth(300),
            at(1090, 3960),
        )
        .open(actors_lot("lordship"))
}

/// The market place, open to Great Street along its south side, with its hall at the back on Market Row.
fn market_block() -> Plots {
    let hall = Building::new("market-hall", 450).depth(130);
    let place = actors_lot("lordship").name("Market Place");
    Plots::listed("market", at(2900, 3000))
        .lot_at(
            actors_lot("lordship")
                .building(hall.name("Market Hall"))
                .width(250)
                .depth(150),
            at(2990, 3470),
        )
        .open(place.ground("market-place"))
}

/// The parish church in its cemetery, across Market Row from the market place, with the priest's house and
/// the tithe barn.
fn church_close() -> Plots {
    let church = Building::new("parish-church", 1200)
        .along(20)
        .width(300)
        .depth(170);
    let barn = Building::new("barn", 500).depth(110).name("Tithe Barn");
    Plots::listed("church-close", at(3000, 3650))
        .lot_at(
            actors_lot("parish")
                .building(church.name("Parish Church"))
                .width(340)
                .depth(220),
            at(2960, 3700),
        )
        .lot_at(priests_house().width(HOUSE_LOT).depth(140), at(2720, 3980))
        .lot_at(
            actors_lot("parish").building(barn).width(180).depth(150),
            at(3260, 3800),
        )
        .open(actors_lot("parish").name("Cemetery").ground("cemetery"))
}

/// The priory by the North Gate, with the hospital beside it.
fn priory_close() -> Plots {
    let alms = Establishment::new("alms-house", Operator::party("priory"));
    let priory = Building::new("religious-house", 900).depth(130);
    let hospital = Building::new("hospital", 550).depth(110);
    let priory = priory.name("The Cloister").establishment(alms);
    Plots::listed("priory-close", at(3000, 4200))
        .lot_at(
            cesspit(wide_yard_well(actors_lot("priory"), 130, 130))
                .building(priory)
                .width(330)
                .depth(350),
            at(3340, 4120),
        )
        .lot_at(
            cesspit(wide_yard_well(actors_lot("chapter"), 95, 110))
                .building(hospital.name("The Hospital"))
                .width(240)
                .depth(250),
            at(2820, 4440),
        )
        .open(actors_lot("priory").name("Priory Garden"))
}

/// `quarter` with artisans' houses with a shop or workshop. Each of `trades` is a kind of establishment, how
/// many there are of it, and how many of those houses have a room let to a labourer.
fn workshops(quarter: Quarter, trades: &[(&str, usize, usize)]) -> Quarter {
    trades
        .iter()
        .fold(quarter, |quarter, &(kind, all, let_in)| {
            let lodging = trade(lodger(artisan()), kind).width(HOUSE_LOT);
            let own = trade(artisan(), kind).width(HOUSE_LOT);
            quarter
                .lots(kind, let_in, lodging)
                .lots(kind, all - let_in, own)
        })
}

/// `quarter` with merchants' and professionals' houses along Great Street or anywhere, as `place` says. Each
/// of `trades` is a kind of establishment and how many there are of it.
fn merchants(quarter: Quarter, trades: &[(&str, usize)], place: &In) -> Quarter {
    trades.iter().fold(quarter, |quarter, &(kind, count)| {
        let lot = trade(notable(), kind).width(HOUSE_LOT);
        quarter.lots_in(kind, count, lot, place.clone())
    })
}

/// An oven of the lord's, which the town must bake in.
fn oven() -> Lot {
    let building = Building::new("bakehouse", 300).depth(80);
    lords_monopoly("The Common Oven", &["bakehouse"], building).width(100)
}

/// `lot`, which has a house, with a cottage in the yard behind it let to a household of the class `class`.
fn with_cottage(mut lot: Lot, class: &str) -> Lot {
    if let Some(house) = lot.buildings.first_mut() {
        house.width = Some(HOUSE_BY_ALLEY);
    }
    let home = whole().held(tenant("house-lease", class));
    let cottage = Building::new("cottage", 280)
        .along(12)
        .width(36)
        .back(120)
        .depth(60);
    lot.buildings.push(cottage.dwelling(home));
    lot.width(YARD_LOT).depth(DEEP)
}

/// A house let to two labourers, a room each, on a lot that also has a cottage let to one of the class
/// `class`.
fn rooms_and_cottage(class: &str) -> Lot {
    with_cottage(rooming_house(), class)
}

/// A farmhouse with a barn at the back of its yard.
fn farm_with_barn() -> Lot {
    let mut lot = farmhouse();
    if let Some(house) = lot.buildings.first_mut() {
        house.width = Some(100);
    }
    let barn = Building::new("barn", 500).width(90).back(130).depth(90);
    lot.buildings.push(barn);
    lot
}

/// A cottage let to a household of the class `class`.
fn cottage_let(class: &str) -> Lot {
    let home = whole().held(tenant("house-lease", class));
    let_out(Building::new("cottage", 280).depth(60).dwelling(home))
}

/// The blocks along Great Street and beside the market place, where the merchants, the town hall and the
/// prévôté are.
fn high_street() -> Quarter {
    let on_street = In::Street("great-street".into());
    let mayor = shop(notable(), "drapery", Operator::party("mayor-household"));
    let provost = notable().held(owned_by("provost-household"));
    let quarter = Quarter::new("high-street")
        .block("gate", at(740, 2650))
        .block("castle", at(1570, 2770))
        .block("oven", at(2220, 2900))
        .block("market", at(3785, 2900))
        .block("north", at(3700, 3800))
        .lots_in(
            "town-hall",
            1,
            hall("commune", "Town Hall").width(130),
            In::Place(at(3650, 3000)),
        )
        .lots_in(
            "prevote",
            1,
            hall("crown", "The Prévôté").width(120),
            In::Place(at(3800, 2600)),
        )
        .lots_in(
            "drapery",
            1,
            mayor.held(owned_by("mayor-household")).width(HOUSE_LOT),
            on_street.clone(),
        )
        .lots("notable", 1, provost.width(HOUSE_LOT));
    let quarter = merchants(
        quarter,
        &[
            ("grain-shop", 2),
            ("drapery", 2),
            ("mercery", 3),
            ("spice-shop", 2),
            ("goldsmith-shop", 1),
        ],
        &on_street,
    );
    let quarter = workshops(
        quarter,
        &[
            ("bakery", 2, 1),
            ("butchery", 3, 1),
            ("shoemaker-shop", 3, 1),
            ("tavern", 4, 4),
            ("cookshop", 3, 1),
            ("pastry-shop", 2, 1),
            ("barber-shop", 2, 1),
            ("saddler-shop", 2, 0),
            ("scribe-office", 2, 0),
            ("furrier-shop", 1, 1),
            ("glover-shop", 1, 0),
            ("cutler-shop", 1, 1),
        ],
    );
    quarter
        .lots_in("notable", 14, notable().width(HOUSE_LOT), on_street)
        .lots("great-house", 3, great_house().width(GREAT_LOT))
        .lots("rooms", 8, rooming_house().width(HOUSE_LOT))
        .lots("small-house", 8, small_house("artisans").width(HOUSE_LOT))
        .lots("lodging-house", 2, lodging_house().width(LODGING_LOT))
        .lots("garden", 2, garden().width(HOUSE_LOT))
        .filler("garden", garden().width(LODGING_LOT))
        .open(garden())
}

/// The small blocks of the old town between the castle and the church, of artisans and labourers. They are
/// too shallow for a well far enough from a cesspit, so those who live there use the public wells.
fn old_lanes() -> Quarter {
    let quarter = Quarter::new("old-town")
        .block("castle-1", at(1570, 3240))
        .block("castle-2", at(1555, 3660))
        .block("castle-3", at(1525, 4120))
        .block("church-1", at(2240, 3360))
        .block("church-2", at(2255, 3790))
        .block("church-3", at(2240, 4265))
        .lots("oven", 1, oven());
    let quarter = workshops(
        quarter,
        &[
            ("bakery", 2, 1),
            ("shoemaker-shop", 4, 2),
            ("tavern", 2, 2),
            ("tailor-shop", 4, 2),
            ("used-clothing-shop", 3, 1),
            ("weaving-shop", 5, 3),
            ("chandlery", 2, 1),
            ("currier-shop", 1, 0),
            ("locksmith-shop", 2, 1),
            ("barber-shop", 2, 1),
            ("cooperage", 1, 0),
            ("pastry-shop", 1, 1),
            ("cookshop", 1, 0),
        ],
    );
    let mut quarter = quarter
        .lots("house", 8, artisan().width(HOUSE_LOT))
        .lots("rooms", 14, rooming_house().width(HOUSE_LOT))
        .lots("small-house", 12, small_house("artisans").width(HOUSE_LOT))
        .lots("small-house", 10, small_house_let().width(HOUSE_LOT))
        .lots(
            "small-house",
            10,
            small_house("smallholders").width(HOUSE_LOT),
        )
        .filler("garden", garden().width(HOUSE_LOT))
        .open(garden());
    for lots in &mut quarter.lots {
        lots.lot.depth = Some(OLD_DEEP);
    }
    quarter
}

/// The deep blocks south of Great Street, with cottages behind some houses. Two of the gardens are given a
/// place, in ground behind the rows of a block that is too deep or too wide for the plot of a house. With
/// the seed given here, no well is close to a cesspit.
fn south_side() -> Quarter {
    let low_street = || In::Street("low-street".into());
    let by_wall = || In::Street("south-west-row".into());
    let press = Building::new("press-house", 450).depth(100);
    let press = lords_monopoly("The Press", &["banal-press"], press);
    // The lot at the west end of Low Street is shorter than the others, so its cottage is nearer the house.
    let mut by_the_wall = with_cottage(artisan(), "smallholders");
    if let Some(cottage) = by_the_wall.buildings.last_mut() {
        cottage.back = 110;
    }
    let quarter = Quarter::new("south-side")
        .seed(6)
        .block("west-1", at(770, 2060))
        .block("west-2", at(840, 1420))
        .block("middle-1", at(1760, 2160))
        .block("middle-2", at(1800, 1460))
        .block("middle-3", at(1840, 740))
        .block("east-1", at(2720, 2250))
        .block("east-2", at(2770, 1510))
        .block("east-3", at(2800, 820))
        .block("new-1", at(3650, 2150))
        .block("new-2", at(3700, 1200))
        .lots("oven", 1, oven())
        .lots("press", 1, press.width(160));
    let quarter = merchants(quarter, &[("grain-shop", 1)], &In::Any);
    let quarter = workshops(
        quarter,
        &[
            ("bakery", 2, 1),
            ("butchery", 2, 1),
            ("smithy", 3, 1),
            ("shoemaker-shop", 3, 1),
            ("tavern", 2, 2),
            ("roofing-yard", 3, 0),
            ("plastering-yard", 3, 0),
            ("tailor-shop", 1, 1),
            ("weaving-shop", 2, 2),
            ("cooperage", 2, 1),
            ("farriery", 2, 1),
            ("bathhouse", 1, 0),
            ("dyehouse", 1, 0),
            ("brewery", 1, 1),
        ],
    );
    quarter
        .lots("notable", 28, notable().width(HOUSE_LOT).depth(DEEP))
        .lots_in(
            "great-house",
            5,
            great_house().width(GREAT_LOT),
            In::Street("great-street".into()),
        )
        .lots_in(
            "great-house",
            4,
            great_house().width(GREAT_LOT),
            low_street(),
        )
        .lots_in("house", 1, by_the_wall, In::Place(at(375, 1760)))
        .lots_in(
            "house",
            11,
            with_cottage(artisan(), "smallholders"),
            low_street(),
        )
        .lots_in(
            "house",
            10,
            with_cottage(artisan(), "labourers"),
            low_street(),
        )
        .lots_in("rooms", 3, rooms_and_cottage("labourers"), low_street())
        .lots_in("rooms", 2, rooms_and_cottage("destitute"), low_street())
        .lots("rooms", 12, rooming_house().width(HOUSE_LOT).depth(DEEP))
        .lots(
            "small-house",
            20,
            small_house("artisans").width(HOUSE_LOT).depth(DEEP),
        )
        .lots(
            "small-house",
            13,
            small_house_let().width(HOUSE_LOT).depth(DEEP),
        )
        .lots(
            "small-house",
            24,
            small_house("smallholders").width(HOUSE_LOT).depth(DEEP),
        )
        .lots_in("farm", 2, farmhouse().width(FARM_LOT), by_wall())
        .lots_in("farm", 4, farm_with_barn().width(FARM_LOT), by_wall())
        .lots("cottage", 8, cottage().width(HOUSE_LOT).depth(DEEP))
        .lots("lodging-house", 2, lodging_house().width(LODGING_LOT))
        .lots("garden", 20, garden().width(HOUSE_LOT))
        .lots_in(
            "garden",
            1,
            garden().width(HOUSE_LOT),
            In::Place(at(2345, 2212)),
        )
        .lots_in(
            "garden",
            1,
            garden().width(HOUSE_LOT),
            In::Place(at(2320, 740)),
        )
        .filler("garden", garden().width(LODGING_LOT))
        .open(garden())
}

/// The new quarter, whose blocks are `blocks`, on either side of East Street.
fn new_quarter(blocks: Vec<QuarterBlock>) -> Quarter {
    let quarter = Quarter::new("new-quarter")
        .blocks(blocks)
        .lots("oven", 1, oven());
    let quarter = merchants(
        quarter,
        &[("grain-shop", 1), ("physician-practice", 1)],
        &In::Street("east-street".into()),
    );
    let quarter = workshops(
        quarter,
        &[
            ("bakery", 2, 1),
            ("butchery", 1, 1),
            ("smithy", 1, 0),
            ("shoemaker-shop", 2, 1),
            ("tavern", 1, 1),
            ("roofing-yard", 1, 0),
            ("plastering-yard", 1, 0),
            ("tailor-shop", 1, 0),
            ("used-clothing-shop", 1, 0),
            ("weaving-shop", 1, 1),
            ("farriery", 1, 0),
            ("barber-shop", 1, 0),
            ("brewery", 3, 1),
        ],
    );
    quarter
        .lots("notable", 26, notable().width(HOUSE_LOT).depth(NEW_DEEP))
        .lots("great-house", 8, great_house().width(GREAT_LOT))
        .lots("house", 8, with_cottage(artisan(), "smallholders"))
        .lots("house", 5, with_cottage(artisan(), "labourers"))
        .lots("rooms", 2, rooms_and_cottage("destitute"))
        .lots(
            "rooms",
            12,
            rooming_house().width(HOUSE_LOT).depth(NEW_DEEP),
        )
        .lots(
            "small-house",
            18,
            small_house("artisans").width(HOUSE_LOT).depth(NEW_DEEP),
        )
        .lots(
            "small-house",
            13,
            small_house_let().width(HOUSE_LOT).depth(NEW_DEEP),
        )
        .lots(
            "small-house",
            24,
            small_house("smallholders").width(HOUSE_LOT).depth(NEW_DEEP),
        )
        .lots_in(
            "farm",
            8,
            farmhouse().width(FARM_LOT),
            In::Street("garden-street".into()),
        )
        .lots_in(
            "farm",
            6,
            farm_with_barn().width(FARM_LOT),
            In::Street("south-row".into()),
        )
        .lots("lodging-house", 1, lodging_house().width(LODGING_LOT))
        .filler("garden", garden().width(LODGING_LOT))
        .open(garden())
}

/// The blocks with sharp corners by the wall, which are gardens with a few farms and cottages.
fn corners() -> Quarter {
    let by_wall = || In::Street("south-west-row".into());
    Quarter::new("wall-corner")
        .block("south-east", at(6150, 1500))
        .block("north-east", at(5950, 3800))
        .block("south-west", at(1000, 800))
        .lots_in("farm", 5, farmhouse().width(FARM_LOT), by_wall())
        .lots_in("farm", 2, farm_with_barn().width(FARM_LOT), by_wall())
        .lots("cottage", 4, cottage().width(HOUSE_LOT))
        .filler("garden", garden().width(LODGING_LOT))
        .open(garden())
}

/// `lot`, which is `depth` decimetres deep and on a strip, with its cesspit near its back.
fn pit_at_back(lot: Lot, depth: u32) -> Lot {
    let pit = Spot {
        along: 10,
        back: depth - 15,
    };
    let points = Vec::new();
    Lot { points, ..lot }.point("cesspit", pit)
}

/// `count` lots like `lot` along a road outside a gate, each `width` decimetres wide.
fn along_road(count: usize, lot: Lot, width: u32) -> impl Iterator<Item = Lot> {
    std::iter::repeat_n(pit_at_back(lot, ROADSIDE).width(width), count)
}

/// What is outside the wall: farms, small houses and cottages along the roads, the mill and the tanneries
/// between Water Lane and the river, and the leper house beyond the bridge.
fn roadside() -> Vec<Strip> {
    let (left, right) = (Side::Left, Side::Right);
    let west = along_road(4, farmhouse(), FARM_LOT)
        .chain(along_road(6, cottage(), ROADSIDE_LOT))
        .chain(along_road(4, small_house("artisans"), ROADSIDE_LOT));
    let poor = along_road(3, cottage(), ROADSIDE_LOT)
        .chain(along_road(6, cottage_let("labourers"), ROADSIDE_LOT))
        .chain(along_road(3, cottage_let("destitute"), ROADSIDE_LOT));
    let north = along_road(3, cottage(), ROADSIDE_LOT).chain(along_road(4, farmhouse(), FARM_LOT));
    let mill = Building::new("mill", 550).depth(80);
    let yard = |kind| pit_at_back(trade(artisan(), kind), 190).width(90);
    let lepers = Building::new("hospital", 550)
        .width(200)
        .depth(110)
        .name("The Leper House");
    let lepers = wide_yard_well(actors_lot("chapter"), 95, 110).building(lepers);
    vec![
        Strip::new(
            "west-road-north",
            "great-street",
            left,
            (260, 1460),
            ROADSIDE,
        )
        .lots(west.collect()),
        Strip::new(
            "west-road-south",
            "great-street",
            right,
            (740, 1460),
            ROADSIDE,
        )
        .lots(poor.collect()),
        Strip::new(
            "north-road-west",
            "north-street",
            left,
            (1420, 2200),
            ROADSIDE,
        )
        .lots(north.collect()),
        Strip::new(
            "north-road-east",
            "north-street",
            right,
            (1420, 1600),
            ROADSIDE,
        )
        .lots(along_road(3, small_house("smallholders"), ROADSIDE_LOT).collect()),
        Strip::new(
            "water-lane-north",
            "water-lane",
            right,
            (400, 580),
            ROADSIDE,
        )
        .lots(along_road(3, cottage_let("destitute"), ROADSIDE_LOT).collect()),
        Strip::new("tan-yards", "water-lane", left, (720, 990), 190)
            .lots(["tannery", "tannery", "fullery"].map(yard).into()),
        Strip::new("mill-yard", "water-lane", left, (1650, 1800), 85).lots(vec![lords_monopoly(
            "The Mill",
            &["banal-mill", "mill"],
            mill,
        )]),
        Strip::new("leper-house", "south-street", left, (3900, 4200), ROADSIDE)
            .lots(vec![pit_at_back(lepers, ROADSIDE)]),
    ]
}

/// The suburbs, each round the lots along a road and the road between them. None reaches the wall.
fn suburbs() -> Vec<Authored<DistrictRecord>> {
    let west = vec![
        at(-1155, 2015),
        at(-680, 2070),
        at(-650, 1770),
        at(110, 1860),
        at(10, 2580),
        at(-1200, 2440),
    ];
    let north = vec![
        at(3140, 4665),
        at(3460, 4620),
        at(3825, 4590),
        at(3850, 4800),
        at(3575, 4835),
        at(3595, 5440),
        at(3195, 5440),
    ];
    // Its south side runs along the bank of the river as far east as x = 2310, then draws away from it, and
    // from x = 2620 follows the lane.
    let water_lane = vec![
        at(1385, -170),
        at(1660, -170),
        at(1800, -185),
        at(2000, -215),
        at(2310, -275),
        at(2610, -255),
        at(2620, -60),
        at(2910, -30),
        at(2865, 335),
        at(2665, 315),
        at(2698, 20),
        at(2000, -20),
        at(1385, -20),
    ];
    let south = vec![
        at(3205, -1570),
        at(3590, -1570),
        at(3585, -1262),
        at(3205, -1235),
    ];
    let suburbs = [
        ("west-suburb", west),
        ("north-suburb", north),
        ("water-lane-suburb", water_lane),
        ("south-suburb", south),
    ];
    let suburbs =
        suburbs.map(|(id, ring)| Authored::new(id, DistrictRecord { within: None, ring }));
    suburbs.into()
}

/// The corporate actors. The Crown and the chapter of the diocese, which keeps the hospital and the leper
/// house, are seated outside the map. The Crown's jurisdiction is the whole region and the gates of the
/// town. The lord of the town also holds 14 of the villages, and two other lords the rest. Each village is a
/// parish. The ground outside the wall is not the commune's.
fn actors() -> Vec<Authored<ActorRecord>> {
    let sites = sites();
    let suburbs = suburbs();
    let mut town = vec!["town"];
    town.extend(suburbs.iter().map(|suburb| suburb.id.as_str()));
    town.push("town-fields");
    let with_villages = |lord: Option<&str>| -> Vec<&str> {
        let held = sites
            .iter()
            .filter(|site| lord.is_none_or(|lord| site.lord == lord));
        held.map(|site| site.id.as_str()).collect()
    };
    let everywhere = [town.clone(), with_villages(None), GATEWAYS.into()].concat();
    let lordship = [town.clone(), with_villages(Some("lordship"))].concat();
    let crown = Some("crown");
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
            &lordship,
        ),
        actor(
            ("vale-lordship", "lordship", "The Lordship of the Vale"),
            crown,
            false,
            &with_villages(Some("vale-lordship")),
        ),
        actor(
            ("hill-lordship", "lordship", "The Lordship of the Hill"),
            crown,
            false,
            &with_villages(Some("hill-lordship")),
        ),
        commune,
        actor(("parish", "parish", "The Parish"), None, false, &town),
        actor(("priory", "priory", "The Priory"), None, false, &["town"]),
        actor(
            ("chapter", "chapter", "The Cathedral Chapter"),
            None,
            true,
            &[],
        ),
    ];
    actors.extend(sites.iter().map(|site| {
        let (id, name) = (
            format!("{}-parish", site.id),
            format!("The Parish of {}", site.name),
        );
        actor((&id, "parish", &name), None, false, &[&site.id])
    }));
    actors
}

/// The authored households: the exceptional ones, and the four institutions.
fn households() -> Vec<Authored<HouseholdRecord>> {
    let mut households = families();
    households.extend([
        institution("priory-household", "priory-household", "priory", 12),
        institution("hospital-household", "hospital-household", "chapter", 24),
        institution("leper-household", "hospital-household", "chapter", 12),
        institution("garrison-household", "castle-garrison", "lordship", 21),
    ]);
    households
}

/// The gateways, one on each road.
const GATEWAYS: [&str; 4] = [
    "great-street-start-gateway",
    "north-street-end-gateway",
    "east-street-end-gateway",
    "south-street-end-gateway",
];

/// The villages of one lord along one road.
struct Estate {
    lord: &'static str,
    /// The tenure of the peasants' land.
    tenure: &'static str,
    /// The road from the gateway that the lanes to the villages leave.
    road: &'static str,
    gateway: &'static str,
    /// The name of each village, its households, and how long its lane is, in metres.
    villages: &'static [(&'static str, u32, u32)],
}

/// The villages of the region.
static ESTATES: [Estate; 5] = [
    Estate {
        lord: "lordship",
        tenure: "customary-tenure",
        road: "west-road",
        gateway: GATEWAYS[0],
        villages: &[
            ("West", 40, 300),
            ("Wood", 60, 1500),
            ("Ash", 40, 2100),
            ("Heath", 60, 2800),
            ("Quarry", 40, 3300),
            ("Ford", 60, 3600),
            ("Thorn", 40, 4100),
            ("Spring", 60, 4700),
            ("Broom", 40, 5200),
        ],
    },
    Estate {
        lord: "lordship",
        tenure: "customary-tenure",
        road: "south-road",
        gateway: GATEWAYS[3],
        villages: &[
            ("South", 60, 400),
            ("Reed", 40, 1600),
            ("Mead", 40, 2500),
            ("Willow", 60, 3200),
            ("Bank", 40, 3900),
        ],
    },
    Estate {
        lord: "vale-lordship",
        tenure: "censive",
        road: "south-road",
        gateway: GATEWAYS[3],
        villages: &[
            ("Vine", 40, 4400),
            ("Vale", 60, 4900),
            ("Orchard", 40, 5300),
        ],
    },
    Estate {
        lord: "vale-lordship",
        tenure: "censive",
        road: "east-road",
        gateway: GATEWAYS[2],
        villages: &[
            ("East", 60, 300),
            ("Field", 40, 1400),
            ("Elm", 40, 2000),
            ("Lime", 40, 2700),
            ("Barn", 60, 3200),
            ("Fallow", 40, 3700),
            ("Brook", 60, 4200),
            ("Moss", 40, 4800),
            ("Hollow", 60, 5400),
        ],
    },
    Estate {
        lord: "hill-lordship",
        tenure: "customary-tenure",
        road: "north-road",
        gateway: GATEWAYS[1],
        villages: &[
            ("North", 60, 500),
            ("Hill", 40, 1300),
            ("Stone", 40, 2200),
            ("Oak", 40, 2600),
            ("Beech", 60, 3100),
            ("Ridge", 40, 3800),
            ("Cross", 40, 4300),
            ("Lark", 60, 4600),
            ("Clay", 40, 5100),
        ],
    },
];

/// A village of the region.
struct Site {
    id: String,
    name: String,
    households: u32,
    lord: &'static str,
    tenure: &'static str,
    /// The religious house that was given its lord's demesne in alms, if one was.
    alms: Option<&'static str>,
    gateway: &'static str,
    /// The route legs from it to its gateway: its lane, and the road.
    legs: [String; 2],
    /// The length of its lane, in metres.
    lane: u32,
}

/// The villages of the [`ESTATES`].
fn sites() -> Vec<Site> {
    let of = |estate: &'static Estate| {
        estate
            .villages
            .iter()
            .map(move |&(name, households, lane)| {
                let id = name.to_lowercase();
                let alms = match name {
                    "Hill" | "Oak" => Some("priory"),
                    "Vine" | "Elm" | "Lime" => Some("chapter"),
                    _ => None,
                };
                Site {
                    name: format!("{name} Village"),
                    households,
                    lord: estate.lord,
                    tenure: estate.tenure,
                    alms,
                    gateway: estate.gateway,
                    legs: [format!("{id}-village-lane"), estate.road.into()],
                    lane,
                    id: format!("{id}-village"),
                }
            })
    };
    ESTATES.iter().flat_map(of).collect()
}

/// The region: 35 villages of 1,680 households, and the fields the townspeople work.
///
/// A village has the land for each household that the small town's villages have, and the town's fields are
/// seven times the small town's, so that each sum is seven times the one that the documentation of the small
/// town's region works out. The villages and the fields cover about 162 km², and the furthest village is
/// about 7.5 km from its gateway. The number of villages is a guess at what the town needs, and their
/// names, sizes and distances are guesses too.
///
/// # The town's bread
///
/// The villages have about 553 t of winter corn left for the town after they have eaten and what is stored
/// has lost a tenth, and the town's own fields 147 t. The 700 t covers the 630 t that the town's 700
/// households need at 900 kg each, and the 18 t of the 69 people in its institutions.
///
/// # Its drink
///
/// The barley brews about 600,000 litres of ale and the vines give 1,040,000 litres of wine. The town
/// drinks about 560,000 litres and the villages 1,120,000, or 1,680,000 together. The sum is 40,000 litres
/// short, or 2%, which is less than the rounding of the figures it comes from.
fn region() -> Region {
    let sites = sites();
    let legs: Vec<[&str; 2]> = sites
        .iter()
        .map(|site| [site.legs[0].as_str(), site.legs[1].as_str()])
        .collect();
    let mut holdings = field_holdings(7);
    let mut places: Vec<Village<'_>> = Vec::with_capacity(sites.len() + 1);
    for (site, legs) in sites.iter().zip(&legs) {
        let village = Village {
            id: &site.id,
            name: &site.name,
            households: site.households,
            slaves: 0,
            land: village_land(site.households),
            gateway: site.gateway,
            legs,
        };
        holdings.extend(village_holdings(
            &village,
            site.tenure,
            site.lord,
            site.alms,
        ));
        places.push(village);
    }
    places.push(town_fields(7, GATEWAYS[2]));
    let mut route_legs = vec![
        road("west-road", 1900),
        road("south-road", 1800),
        road("east-road", 2100),
        road("north-road", 2000),
        road("field-road", 700),
    ];
    route_legs.extend(sites.iter().map(|site| road(&site.legs[0], site.lane)));
    let gateway = |street: &str, place| Gateway::new(street, place, "road-gate");
    Region {
        rural_units: places.iter().map(Village::unit).collect(),
        gateways: vec![
            gateway("great-street", GatewayPlace::Start),
            gateway("north-street", GatewayPlace::End),
            gateway("east-street", GatewayPlace::End),
            gateway("south-street", GatewayPlace::End),
        ],
        route_legs,
        routes: places.iter().map(Village::route).collect(),
        holdings,
        ..Region::default()
    }
}
