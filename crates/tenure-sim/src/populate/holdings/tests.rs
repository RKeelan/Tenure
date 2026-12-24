use tenure_core::layers::holdings::Holder as Given;
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::digest::Digest;
use crate::populate::tests::{Filled, Town, class_of, id};

/// The holdings of a filled town, in the order of their identifiers.
fn rows(filled: &Filled) -> Vec<HoldingRow> {
    let holdings = filled.populated.holdings.holdings();
    let rows = holdings.index().iter();
    rows.map(|(_, holding)| holdings.table().get(holding).unwrap())
        .collect()
}

/// The name in the document of a household's home or of an actor.
pub(super) fn name(filled: &Filled, holder: Holder) -> String {
    match holder {
        Holder::Actor(actor) => {
            let actor = filled.populated.actors.actors().table().get(actor);
            let feature = actor.unwrap().feature;
            filled.layers.actors.actors.id(feature).unwrap().to_string()
        }
        Holder::Household(household) => {
            let population = &filled.populated.population;
            let household = population.households().table().get(household).unwrap();
            let home = population.dwellings().table().get(household.home.unwrap());
            let feature = home.unwrap().feature;
            filled.layers.dwellings.id(feature).unwrap().to_string()
        }
    }
}

/// The holder of each holding that the document gives, by its identifier there.
fn holders(filled: &Filled) -> BTreeMap<String, Option<String>> {
    let given = rows(filled).into_iter().filter_map(|row| {
        let feature = filled.layers.holdings.id(row.feature?).unwrap();
        let holder = row.holder.map(|holder| name(filled, holder));
        Some((feature.to_string(), holder))
    });
    given.collect()
}

/// The holdings that a run makes beyond those of the document: the name of the holder, and the
/// identifiers of the tenure and of the superior's holding in the document.
fn leases(town: &Town, filled: &Filled) -> Vec<(String, String, String)> {
    let table = filled.populated.holdings.holdings().table();
    let made = rows(filled).into_iter().filter(|row| row.feature.is_none());
    made.map(|row| {
        let holder = row.holder.unwrap();
        let Holder::Household(household) = holder else {
            panic!("an actor holds a lease");
        };
        let households = filled.populated.population.households().table();
        let home = households.get(household).unwrap().home.unwrap();
        assert_eq!(row.object, Object::Dwelling(home));
        let superior = table.get(row.superior.unwrap()).unwrap().feature.unwrap();
        let superior = filled.layers.holdings.id(superior).unwrap().to_string();
        (name(filled, holder), tenure(town, &row), superior)
    })
    .collect()
}

fn tenure(town: &Town, row: &HoldingRow) -> String {
    let tenures = &town.ruleset.mechanisms.holdings.tenures;
    let tenure = tenures.iter().nth(usize::from(row.tenure)).unwrap();
    tenure.id.to_string()
}

/// The lots that landlords let in a town, each with the home of its landlord.
fn let_lots(filled: &Filled) -> Vec<(String, String)> {
    let features = &filled.layers.holdings;
    let holders = holders(filled);
    let let_lots = features.index().iter().filter_map(|(id, feature)| {
        let (_, row) = features.get(feature).unwrap();
        let Given::Open(open) = row.holder else {
            return None;
        };
        let holder = holders.get(id.as_str())?.clone();
        (open.owner_kind.as_str() == "private-landlord").then(|| (id.to_string(), holder.unwrap()))
    });
    let_lots.collect()
}

#[test]
fn each_holding_of_a_reference_town_is_that_of_the_document_with_a_holder() {
    for checked_in in CHECKED_IN {
        let counts = match checked_in.name {
            "high-medieval-france" => [98, 35, 6],
            "high-medieval-france-large" => [732, 267, 36],
            "imperial-rome" => [86, 60, 1],
            "imperial-rome-large" => [1_376, 1_199, 20],
            name => panic!("nothing says how many holdings `{name}` has"),
        };
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let features = &filled.layers.holdings;
        let table = filled.populated.holdings.holdings().table();
        let population = &filled.populated.population;
        let mut found = [0; 3];
        let mut homes = BTreeSet::new();
        for row in rows(&filled) {
            let (_, given) = features.get(row.feature.unwrap()).unwrap();
            assert_eq!(tenure(&town, &row), given.tenure.as_str());
            let superior = row.superior.map(|superior| table.get(superior).unwrap());
            assert_eq!(superior.and_then(|row| row.feature), given.held_of);
            let holder = row.holder;
            // Nobody holds an open rural unit, since the households of the country are not made yet.
            let is_open = matches!(given.holder, Given::Open(_));
            let is_unit = matches!(given.object, HoldingObject::RuralUnit(_, None));
            assert_eq!(holder.is_none(), is_open && is_unit);
            match &given.holder {
                Given::Party(Party::Actor(actor)) => {
                    let actor = filled.layers.actors.actors.id(*actor).unwrap();
                    assert_eq!(name(&filled, holder.unwrap()), actor.as_str());
                }
                _ => assert!(!matches!(holder, Some(Holder::Actor(_)))),
            }
            match row.object {
                Object::Parcel(parcel) => {
                    assert_eq!(given.object, HoldingObject::Parcel(parcel));
                    found[0] += 1;
                }
                Object::Dwelling(dwelling) => {
                    let row = population.dwellings().table().get(dwelling).unwrap();
                    assert_eq!(given.object, HoldingObject::Dwelling(row.feature));
                    // Everyone who rents a dwelling lives in it.
                    assert_eq!(row.household.map(Holder::Household), holder);
                    homes.insert(dwelling);
                    found[1] += 1;
                }
                Object::RuralUnit(unit) => {
                    assert_eq!(given.object, HoldingObject::RuralUnit(unit, None));
                    found[2] += 1;
                }
            }
        }
        assert_eq!(found, counts, "{}", checked_in.name);
        let is_large_rome = checked_in.name == "imperial-rome-large";
        let unheld = rows(&filled)
            .iter()
            .filter(|row| row.holder.is_none())
            .count();
        assert_eq!(unheld, if is_large_rome { 19 } else { 0 });

        // Every other household holds the lot that it lives on.
        let structures = &filled.layers.physical.structures;
        let lots: BTreeSet<_> = rows(&filled)
            .into_iter()
            .filter_map(|row| match (row.object, row.holder) {
                (Object::Parcel(lot), Some(Holder::Household(household))) => Some((household, lot)),
                _ => None,
            })
            .collect();
        for dwelling in population.dwellings().table().iter() {
            let row = population.dwellings().table().get(dwelling).unwrap();
            let (_, feature) = filled.layers.dwellings.get(row.feature).unwrap();
            let (_, structure) = structures.get(feature.structure).unwrap();
            let lot = (row.household.unwrap(), structure.parcel);
            assert_ne!(homes.contains(&dwelling), lots.contains(&lot));
        }
    }
}

#[test]
fn an_authored_household_holds_what_the_document_says() {
    let holders = holders(&Town::named("imperial-rome").fill(1).unwrap());
    let merchant = holders["forum-west-10-holding"].clone();
    assert!(merchant.is_some());
    assert_eq!(holders["south-west-6-holding"], merchant);
    let estate = &holders["hill-estate-holding"];
    assert_eq!(*estate, holders["south-middle-3-holding"]);
}

#[test]
fn landlords_are_households_of_the_richest_band_who_live_elsewhere() {
    for checked_in in CHECKED_IN {
        let expected = match checked_in.name {
            "high-medieval-france" => (1, 1),
            "high-medieval-france-large" => (1, 2),
            "imperial-rome" | "imperial-rome-large" => (2, 3),
            name => panic!("nothing says how many lots a landlord of `{name}` has"),
        };
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let standings = filled.standings();
        let mut lots = BTreeMap::new();
        for (holding, landlord) in let_lots(&filled) {
            let class = class_of(&town, standings[landlord.as_str()]);
            assert_eq!(class.wealth_band, Some(id("rich")));
            let lot = holding.strip_suffix("-holding").unwrap();
            assert!(!landlord.starts_with(&format!("{lot}-building")));
            *lots.entry(landlord).or_insert(0) += 1;
        }
        // Nobody has another lot before everyone has as many.
        let numbers = (*lots.values().min().unwrap(), *lots.values().max().unwrap());
        assert_eq!(numbers, expected, "{}", checked_in.name);
        let landlords = |seed| let_lots(&town.fill(seed).unwrap());
        assert_eq!(landlords(1), landlords(1));
        assert_ne!(landlords(1), landlords(2));
    }
}

#[test]
fn a_landlord_is_of_the_class_that_the_document_gives_and_may_hold_on_the_tenure() {
    let mut town = Town::named("high-medieval-france");
    let lot = |lot: &str, tenure: &str, class: &str| {
        format!(
            r#""parcel":"{lot}","tenure":"{tenure}","held_of":"town-fields-manor","owner_kind":"private-landlord"{class}}}"#
        )
    };
    let mut change = |name: &str, tenure: &str, class: &str| {
        town.replace(
            "holdings",
            &lot(name, "censive", ""),
            &lot(name, tenure, class),
        );
    };
    change("market-east-8", "fief", "");
    change("market-east-9", "censive", r#","class":"artisans""#);
    let filled = town.fill(1).unwrap();
    let holders = holders(&filled);
    let standings = filled.standings();
    let class = |holding: &str| {
        let holder = holders[holding].as_deref().unwrap();
        class_of(&town, standings[holder]).id.clone()
    };
    // A fief is open only to nobles, who are all of the class of the great.
    assert_eq!(class("market-east-8-holding"), id("great"));
    assert_eq!(class("market-east-9-holding"), id("artisans"));
}

#[test]
fn a_landlord_has_one_count_of_lots_with_a_class_and_without() {
    let mut town = Town::named("high-medieval-france");
    for lot in ["market-east-9", "market-west-1", "market-west-9"] {
        let_by(&mut town, lot, "notables");
    }
    // There are as many rich households as lots, or more.
    let let_lots = let_lots(&town.fill(1).unwrap());
    let landlords: BTreeSet<_> = let_lots.iter().map(|(_, landlord)| landlord).collect();
    assert_eq!(landlords.len(), let_lots.len());
}

/// Leaves two households of the great: the lord's, and one that lives on the lot `market-east-8`
/// but holds its home of the manor, and not of whoever holds the lot.
fn with_two_of_the_great(town: &mut Town) {
    town.replace("holdings", r#""class":"great""#, r#""class":"notables""#);
    let home = |tenure: &str, superior: &str, class: &str| {
        format!(
            r#""dwelling":"market-east-8-building-dwelling-1","tenure":"{tenure}","held_of":"{superior}","owner_kind":"owner-occupied","class":"{class}""#
        )
    };
    let given = home("house-lease", "market-east-8-holding", "labourers");
    let of_manor = home("burgage", "town-fields-manor", "great");
    town.replace("holdings", &given, &of_manor);
}

/// Gives a class to the landlord of a lot that is held of the lordship.
fn let_by(town: &mut Town, lot: &str, class: &str) {
    let lot = format!(
        r#""parcel":"{lot}","tenure":"censive","held_of":"town-fields-manor","owner_kind":"private-landlord""#
    );
    town.replace("holdings", &lot, &format!(r#"{lot},"class":"{class}""#));
}

#[test]
fn a_lot_has_no_landlord_among_those_who_live_there_and_the_family_of_its_lord() {
    let mut town = with_another_home("high-medieval-france", "market-east-8-building", "room");
    with_two_of_the_great(&mut town);
    let_by(&mut town, "market-east-8", "great");
    let_by(&mut town, "market-east-9", "great");
    let filled = town.fill(1).unwrap();
    let holders = holders(&filled);
    // One of the great lives on the first lot, and the lordship holds above the lord's household.
    assert_eq!(holders["market-east-8-holding"], None);
    let great = "market-east-8-building-dwelling-1";
    assert_eq!(holders["market-east-9-holding"].as_deref(), Some(great));
    // Nobody lets the home that has no holding.
    assert!(leases(&town, &filled).is_empty());
}

#[test]
fn nobody_holds_of_themselves() {
    let mut town = Town::named("high-medieval-france");
    let add = |town: &mut Town, before: &str, added: &str| {
        let before = format!(r#"{{"id":"{before}""#);
        town.replace("holdings", &before, &format!("{added}\n{before}"));
    };
    // Two of the great may hold these three, each of which is held of the next.
    let_by(&mut town, "market-west-10", "great");
    let lease = |id: &str, superior: &str| {
        format!(
            r#"{{"id":"{id}","status":"canon","parcel":"market-west-10","tenure":"burgage","held_of":"{superior}","owner_kind":"private-landlord","class":"great"}}"#
        )
    };
    let leases = [
        lease("market-west-10-head-lease", "market-west-10-holding"),
        lease("market-west-10-head-sublease", "market-west-10-head-lease"),
    ];
    add(&mut town, "market-west-10-holding", &leases.join("\n"));
    // The household that lives on this lot holds it of someone else.
    let lease = r#"{"id":"north-east-2-head-lease","status":"canon","parcel":"north-east-2","tenure":"burgage","held_of":"north-east-2-holding","owner_kind":"owner-occupied","class":"substantial-peasants"}"#;
    add(&mut town, "north-east-2-holding", lease);

    let holders = holders(&town.fill(1).unwrap());
    let chain = ["head-lease", "head-sublease", "holding"];
    let chain = chain.map(|holding| holders[&format!("market-west-10-{holding}")].clone());
    assert!(chain[0].is_some() && chain[1].is_some());
    assert_ne!(chain[0], chain[1]);
    assert_eq!(chain[2], None);
    let holder = |holding: &str| holders[holding].as_deref();
    let resident = "north-east-2-building-dwelling-1";
    assert_eq!(holder("north-east-2-head-lease"), Some(resident));
    let neighbour = "north-east-1-building-dwelling-1";
    assert_eq!(holder("north-east-2-holding"), Some(neighbour));
}

#[test]
fn without_bands_of_wealth_the_landlords_hold_the_lots_they_live_on_or_are_anyone() {
    let mut town = Town::named("high-medieval-france");
    let society = &mut town.ruleset.mechanisms.society;
    let mut classes: Vec<_> = society.classes.iter().cloned().collect();
    for class in &mut classes {
        class.wealth_band = None;
    }
    society.classes = Declarations::new(classes).unwrap();
    let filled = town.fill(1).unwrap();
    let holders_of = holders(&filled);
    for (_, landlord) in let_lots(&filled) {
        let lot = landlord.split_once("-building").unwrap().0;
        let holder = holders_of[&format!("{lot}-holding")].as_ref();
        assert_eq!(holder, Some(&landlord));
    }

    // Now nobody holds the lot that they live on, but by letting it to others.
    let owned = r#""owner_kind":"owner-occupied""#;
    town.replace("holdings", owned, r#""owner_kind":"private-landlord""#);
    for household in ["lord", "mayor", "provost"] {
        let holder = format!(r#""holder":"{household}-household""#);
        town.replace("holdings", &holder, r#""holder":"lordship""#);
    }
    let holders = holders(&town.fill(1).unwrap());
    assert!(holders["market-east-8-holding"].is_some());
}

#[test]
fn a_garden_or_barn_is_held_by_the_nearest_household_that_holds_its_own_lot_and_has_none() {
    let check = |town: &str, expected: &[(&str, &str)]| {
        let holders = holders(&Town::named(town).fill(1).unwrap());
        for (lot, nearest) in expected {
            let holder = holders[&format!("{lot}-holding")].as_deref();
            let expected = format!("{nearest}-building-dwelling-1");
            assert_eq!(holder, Some(expected.as_str()), "{lot}");
        }
    };
    // The barn is a substantial peasant's, and the house by the first garden a smallholder's.
    let expected = [
        ("north-east-3", "north-east-2"),
        ("north-east-5", "north-east-4"),
        ("north-east-6", "north-east-1"),
        ("north-east-7", "market-east-7"),
    ];
    check("high-medieval-france", &expected);
    let expected = [
        ("north-east-4", "north-east-3"),
        ("north-east-5", "north-east-2"),
        ("north-east-6", "north-middle-5"),
        ("north-east-7", "north-middle-4"),
        ("north-east-8", "baths-block-4"),
        ("north-middle-6", "north-middle-1"),
        ("north-middle-7", "north-middle-3"),
        ("north-middle-8", "north-middle-2"),
        ("north-west-8", "north-west-7"),
        ("north-west-9", "north-west-5"),
    ];
    check("imperial-rome", &expected);
}

#[test]
fn a_garden_is_a_tenants_only_if_nobody_with_a_lot_of_their_own_may_have_it() {
    let mut town = Town::named("high-medieval-france");
    let mut give = |lot: &str, class: &str| {
        let lot = format!(
            r#""parcel":"{lot}","tenure":"censive","held_of":"town-fields-manor","owner_kind":"owner-occupied""#
        );
        let given = format!(r#"{lot},"class":"{class}"}}"#);
        town.replace("holdings", &format!("{lot}}}"), &given);
    };
    // The labourers all rent.
    give("north-east-5", "labourers");
    give("north-east-6", "labourers");
    let holders = holders(&town.fill(1).unwrap());
    let holder = |holding: &str| holders[holding].as_deref();
    let nearest = |n| format!("market-east-9-building-dwelling-{n}");
    assert_eq!(holder("north-east-5-holding"), Some(nearest(1).as_str()));
    assert_eq!(holder("north-east-6-holding"), Some(nearest(2).as_str()));
}

#[test]
fn a_household_with_a_holding_of_its_home_as_well_still_holds_its_lot() {
    let mut town = Town::named("high-medieval-france");
    let home = r#"{"id":"market-west-4-building-dwelling-1-holding","status":"canon","dwelling":"market-west-4-building-dwelling-1","tenure":"house-lease","held_of":"market-west-4-holding","holder":"provost-household"}"#;
    let lot = r#"{"id":"market-west-4-holding""#;
    town.replace("holdings", lot, &format!("{home}\n{lot}"));
    let garden = r#""parcel":"market-west-5","tenure":"allod","#;
    let open = format!(r#"{garden}"owner_kind":"owner-occupied","class":"notables""#);
    town.replace("holdings", &format!(r#"{garden}"holder":"crown""#), &open);
    let holders = holders(&town.fill(1).unwrap());
    let provost = "market-west-4-building-dwelling-1";
    assert_eq!(holders["market-west-5-holding"].as_deref(), Some(provost));
}

/// Adds a dwelling, with no holding of its own, to a building that a landlord lets in parts.
fn with_another_home(town: &str, building: &str, share: &str) -> Town {
    let mut town = Town::named(town);
    let second = format!(r#"{{"id":"{building}-dwelling-2""#);
    let added = format!(
        r#"{{"id":"{building}-dwelling-10","status":"canon","structure":"{building}","share":"{share}","floor_area":30}}"#
    );
    town.replace("dwellings", &second, &format!("{added}\n{second}"));
    town
}

#[test]
fn a_dwelling_with_no_holding_is_leased_of_whoever_holds_its_lot() {
    for (town, lot, share, tenure) in [
        // A burgage comes first in the ruleset, and is no lease.
        (
            "high-medieval-france",
            "market-west-10",
            "room",
            "house-lease",
        ),
        ("imperial-rome", "baths-block-1", "room", "dwelling-lease"),
        ("imperial-rome", "south-east-7", "bed", "lodging"),
    ] {
        let building = format!("{lot}-building");
        let more = with_another_home(town, &building, share);
        let filled = more.fill(1).unwrap();
        let lease = (
            format!("{building}-dwelling-10"),
            tenure.to_owned(),
            format!("{lot}-holding"),
        );
        assert_eq!(leases(&more, &filled), [lease]);

        // A household that is neither rich nor holds its lot leaves the other holders as they were.
        let before = Town::named(town).fill(1).unwrap();
        assert_eq!(holders(&filled), holders(&before));
    }
}

#[test]
fn a_lease_is_of_the_actor_that_holds_a_home_before_a_landlord_who_does() {
    let mut town = with_another_home("high-medieval-france", "market-west-10-building", "room");
    let landlord = r#"{"id":"market-west-10-holding""#;
    let actor = r#"{"id":"market-west-10-freehold","status":"canon","parcel":"market-west-10","tenure":"allod","holder":"lordship"}"#;
    town.replace("holdings", landlord, &format!("{actor}\n{landlord}"));
    let filled = town.fill(1).unwrap();
    let lease = [
        "market-west-10-building-dwelling-10",
        "house-lease",
        "market-west-10-freehold",
    ];
    let lease: (String, String, String) = lease.map(str::to_owned).into();
    assert_eq!(leases(&town, &filled), [lease]);
}

#[test]
fn the_family_of_an_actor_lives_in_its_house_without_a_lease() {
    let mut town = Town::named("high-medieval-france");
    let house = "market-east-1-building-dwelling-1";
    let lord = r#""holder":"lord-household""#;
    town.replace("holdings", lord, r#""holder":"lordship""#);
    let filled = town.fill(1).unwrap();
    let holder = holders(&filled)["market-east-1-holding"].clone();
    assert_eq!(holder.as_deref(), Some("lordship"));
    assert!(filled.standings()[house].is_some());
    assert!(leases(&town, &filled).is_empty());

    // Anyone else has it of the lordship by a lease.
    town.replace("households", r#""family_of":"lordship","#, "");
    let filled = town.fill(1).unwrap();
    let lease = [house, "house-lease", "market-east-1-holding"].map(str::to_owned);
    let lease: (String, String, String) = lease.into();
    assert_eq!(leases(&town, &filled), [lease]);
}

#[test]
fn a_rural_unit_that_the_document_leaves_open_has_no_holder() {
    let mut town = Town::named("imperial-rome");
    let whole = r#""rural_unit":"hill-estate","tenure":"private-land","#;
    let holder = r#""holder":"first-magistrate-household""#;
    let open = r#""owner_kind":"private-landlord""#;
    town.replace(
        "holdings",
        &format!("{whole}{holder}"),
        &format!("{whole}{open}"),
    );
    let holders = holders(&town.fill(1).unwrap());
    assert_eq!(holders["hill-estate-holding"], None);
}

#[test]
fn a_holding_with_a_tenure_an_owner_or_a_class_that_the_ruleset_does_not_declare_is_refused() {
    let undeclared = |what, old: &str, new: &str| {
        let mut town = Town::named("high-medieval-france");
        town.replace("holdings", old, new);
        let id = id("camp");
        let error = PopulateError::Undeclared { what, id };
        assert_eq!(town.fill(1).err(), Some(error));
    };
    undeclared("tenure", r#""tenure":"allod""#, r#""tenure":"camp""#);
    let landlord = r#""owner_kind":"private-landlord""#;
    undeclared("kind of owner", landlord, r#""owner_kind":"camp""#);
    // An area of land is no holding of the run, and what it says is checked all the same.
    let vines = |tenure: &str, owner: &str, class: &str| {
        format!(
            r#""land":"vineyard","area":180000,"number":36,"tenure":"{tenure}","held_of":"wood-village-manor","owner_kind":"{owner}","class":"{class}""#
        )
    };
    let (tenure, owner, class) = ("customary-tenure", "owner-occupied", "smallholders");
    let given = vines(tenure, owner, class);
    undeclared("tenure", &given, &vines("camp", owner, class));
    undeclared("kind of owner", &given, &vines(tenure, "camp", class));
    undeclared("class", &given, &vines(tenure, owner, "camp"));
}

#[test]
fn every_value_of_a_holding_counts_in_the_digest() {
    let filled = Town::named("high-medieval-france").fill(1).unwrap();
    let Filled { layers, populated } = &filled;
    let (population, actors) = (&populated.population, &populated.actors);
    let given: Vec<_> = rows(&filled);
    let objects = |wanted: fn(Object) -> bool| {
        let objects = given.iter().map(|row| row.object);
        let mut objects = objects.filter(|&object| wanted(object));
        [(); 2].map(|()| objects.next().unwrap())
    };
    let [lot, other_lot] = objects(|object| matches!(object, Object::Parcel(_)));
    let dwellings = objects(|object| matches!(object, Object::Dwelling(_)));
    let units = objects(|object| matches!(object, Object::RuralUnit(_)));
    let mut households = population.households().table().iter();
    let mut all_actors = actors.actors().table().iter();
    let base = HoldingRow {
        feature: None,
        object: lot,
        tenure: 0,
        superior: None,
        holder: None,
    };
    // Two holdings, of which the second is as given and may be held of the first.
    let total = |row: HoldingRow, held: bool| {
        let mut holdings = Holdings::default();
        let first = holdings.add(base.clone());
        let second = holdings.add(row);
        if held {
            holdings.set_superior(second, first);
        }
        let mut digest = Digest::default();
        holdings.add_to_digest(layers, population, actors, &mut digest);
        digest.total()
    };
    let features = [given[0].feature, given[1].feature];
    let features = features.map(|feature| HoldingRow { feature, ..base });
    let tenures = [1, 2].map(|tenure| HoldingRow { tenure, ..base });
    let objects = [&[other_lot][..], &dwellings, &units].concat();
    let objects = objects.into_iter();
    let objects = objects.map(|object| HoldingRow { object, ..base });
    let holders = [
        Holder::Household(households.next().unwrap()),
        Holder::Household(households.next().unwrap()),
        Holder::Actor(all_actors.next().unwrap()),
        Holder::Actor(all_actors.next().unwrap()),
    ];
    let holders = holders.map(|holder| HoldingRow {
        holder: Some(holder),
        ..base
    });
    let rows = [base.clone()].into_iter().chain(features).chain(tenures);
    let rows = rows.chain(objects).chain(holders);
    let mut totals: Vec<_> = rows.map(|row| total(row, false)).collect();
    totals.push(total(base.clone(), true));
    for (at, one) in totals.iter().enumerate() {
        assert!(!totals[..at].contains(one), "{at}");
    }
    let mut empty = Digest::default();
    Holdings::default().add_to_digest(layers, population, actors, &mut empty);
    assert_eq!(empty, Digest::default());
}
