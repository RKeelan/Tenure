use tenure_core::layers::holdings::{Holder as GivenHolder, HoldingObject};
use tenure_core::ruleset::mechanisms::Declared;
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::digest::Digest;
use crate::holdings::Holdings;
use crate::populate::holdings::tests::name;
use crate::populate::tests::{Filled, Town, class_of, id};

/// A holding of land with names in place of positions and handles.
#[derive(Debug)]
struct Named {
    unit: String,
    land: String,
    tenure: String,
    /// A household's home, an actor, or a class with a `*` before it.
    holder: Option<String>,
    row: LandHoldingRow,
}

/// What is at a position in the ruleset's list.
fn at<T: Declared>(declared: &Declarations<T>, position: u8) -> String {
    let mut declared = declared.iter();
    declared.nth(position.into()).unwrap().id().to_string()
}

/// The holdings of land in a filled town, in the order of the units and then of the rows.
fn land(town: &Town, filled: &Filled) -> Vec<Named> {
    let mechanisms = &town.ruleset.mechanisms;
    let kinds = &mechanisms.production.land_use.as_ref().unwrap().kinds;
    let rural = &filled.populated.rural;
    let mut named = Vec::new();
    for (_, unit) in rural.units().index().iter() {
        let feature = rural.units().table().get(unit).unwrap().feature;
        let units = &filled.layers.region.rural_units;
        for (_, row) in rural.holdings_of(unit) {
            named.push(Named {
                unit: units.id(feature).unwrap().to_string(),
                land: at(kinds, row.kind),
                tenure: at(&mechanisms.holdings.tenures, row.tenure),
                holder: row.holder.map(|holder| match holder {
                    LandHolder::One(holder) => name(filled, holder),
                    LandHolder::Class(class) => {
                        format!("*{}", at(&mechanisms.society.classes, class))
                    }
                }),
                row,
            });
        }
    }
    named
}

/// The holders, numbers and areas of the holdings on a kind of land and a tenure in the town's own
/// fields.
fn in_fields(town: &Town, land_kind: &str, tenure: &str) -> Vec<(Option<String>, u32, u32)> {
    let holdings = land(town, &town.fill(1).unwrap()).into_iter();
    let holdings = holdings.filter(|holding| {
        (&*holding.unit, &*holding.land, &*holding.tenure) == ("town-fields", land_kind, tenure)
    });
    holdings
        .map(|holding| (holding.holder, holding.row.number, holding.row.area))
        .collect()
}

#[test]
fn every_area_of_the_document_is_held_as_it_says() {
    for checked_in in CHECKED_IN {
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let region = &filled.layers.region.rural_units;
        let rural = &filled.populated.rural;
        assert_eq!(rural.units().table().len(), region.index().iter().count());
        let kinds = &town.ruleset.mechanisms.production.land_use;
        let kinds = &kinds.as_ref().unwrap().kinds;
        for (_, unit) in rural.units().index().iter() {
            let feature = rural.units().table().get(unit).unwrap().feature;
            let land = rural
                .land_of(unit)
                .map(|land| (at(kinds, land.kind), land.area));
            let (_, given) = region.get(feature).unwrap();
            let given = given.land.iter();
            let given = given.map(|land| (land.kind.to_string(), land.area));
            assert_eq!(land.collect::<Vec<_>>(), given.collect::<Vec<_>>());
        }

        // The numbers and areas for each unit, kind of land and tenure, and whether nobody holds them,
        // since nothing says who holds the land that a landlord lets.
        let mut wanted: BTreeMap<_, (u32, u32)> = BTreeMap::new();
        let features = &filled.layers.holdings;
        for (_, feature) in features.index().iter() {
            let (_, row) = features.get(feature).unwrap();
            if let HoldingObject::RuralUnit(unit, Some(land)) = row.object {
                let unit = region.id(unit).unwrap().to_string();
                let is_let = matches!(&row.holder, GivenHolder::Open(open)
                    if open.owner_kind.as_str() == "private-landlord");
                let sums = (unit, land.kind.to_string(), row.tenure.to_string(), is_let);
                let sums = wanted.entry(sums).or_default();
                *sums = (sums.0 + land.number.get(), sums.1 + land.area);
            }
        }
        let mut found: BTreeMap<_, (u32, u32)> = BTreeMap::new();
        for holding in land(&town, &filled) {
            // Only the fields around the town have holders who live in it, or are actors.
            let holder = holding.holder;
            let by_class = holder
                .as_ref()
                .is_some_and(|holder| holder.starts_with('*'));
            assert!(!by_class || holding.unit != "town-fields", "{holder:?}");
            let sums = (holding.unit, holding.land, holding.tenure, holder.is_none());
            let sums = found.entry(sums).or_default();
            *sums = (sums.0 + holding.row.number, sums.1 + holding.row.area);
        }
        assert_eq!(found, wanted, "{}", checked_in.name);
    }
}

#[test]
fn every_peasant_household_of_a_reference_town_has_fields() {
    for checked_in in CHECKED_IN {
        let expected: &[(&str, usize)] = match checked_in.name {
            "high-medieval-france" => &[("smallholders", 15), ("substantial-peasants", 5)],
            "high-medieval-france-large" => &[("smallholders", 105), ("substantial-peasants", 35)],
            "imperial-rome" => &[("smallholders", 59)],
            "imperial-rome-large" => &[("smallholders", 580)],
            name => panic!("nothing says how many households of `{name}` have fields"),
        };
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let kinds = &town.ruleset.mechanisms.production.land_use;
        let kinds = &kinds.as_ref().unwrap().kinds;
        let mut arable: BTreeMap<_, u32> = BTreeMap::new();
        for (_, row) in filled.populated.rural.worked() {
            if let Some(LandHolder::One(holder @ Holder::Household(_))) = row.holder
                && at(kinds, row.kind).ends_with("arable")
                && row.area > 0
            {
                *arable.entry(name(&filled, holder)).or_default() += row.area;
            }
        }
        let standings = filled.standings();
        let mut classes: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (home, area) in arable {
            let class = class_of(&town, standings[home.as_str()]).id.to_string();
            classes.entry(class).or_default().push(area);
        }
        let numbers = classes
            .iter()
            .map(|(class, areas)| (class.as_str(), areas.len()));
        assert_eq!(numbers.collect::<Vec<_>>(), expected, "{}", checked_in.name);
        for (class, areas) in &classes {
            let (least, most) = (areas.iter().min().unwrap(), areas.iter().max().unwrap());
            // A farmer has enough for a team of oxen, and nobody has much less than another.
            let least_wanted = if class == "smallholders" {
                20_000
            } else {
                100_000
            };
            assert!(*least >= least_wanted, "{class}: {least}");
            assert!(*most <= least * 3 / 2, "{class}: {least} to {most}");
        }
    }
}

#[test]
fn land_is_held_of_other_land_and_worked_by_whom_it_is_let_to() {
    let town = Town::named("high-medieval-france");
    let filled = town.fill(1).unwrap();
    let rural = &filled.populated.rural;
    let (_, unit) = rural.units().index().iter().next().unwrap();
    let rows: Vec<_> = rural.holdings_of(unit).collect();
    let named = land(&town, &filled);
    let find = |tenure: &str| {
        let position = named.iter().position(|holding| holding.tenure == tenure);
        position.unwrap()
    };
    // The chapter lets all of its demesne to farmers. The peasants hold of the manor.
    let (demesne, farms) = (find("allod"), find("farm-lease"));
    assert_eq!(named[demesne].holder.as_deref(), Some("chapter"));
    assert_eq!(
        named[farms].holder.as_deref(),
        Some("*substantial-peasants")
    );
    assert_eq!(
        rows[farms].1.superior,
        Some(LandSuperior::Land(rows[demesne].0))
    );
    let peasants = rows[find("customary-tenure")].1.superior;
    let Some(LandSuperior::Holding(manor)) = peasants else {
        panic!("the peasants hold of {peasants:?}");
    };
    let manor = filled.populated.holdings.holdings().table().get(manor);
    let feature = manor.unwrap().feature.unwrap();
    let feature = filled.layers.holdings.id(feature).unwrap();
    assert_eq!(feature.as_str(), "east-village-manor");

    let worked: Vec<_> = rural.worked().map(|(_, holding)| holding).collect();
    assert_eq!((rows[demesne].1.area, worked[demesne].area), (400_000, 0));
    assert_eq!(worked[farms], rows[farms].1);
}

#[test]
fn a_share_of_the_harvest_is_due_from_the_fields_that_are_let_alone() {
    let town = Town::named("imperial-rome");
    let filled = town.fill(1).unwrap();
    let rural = &filled.populated.rural;
    let units = rural.units().index().iter();
    let ids = units.flat_map(|(_, unit)| rural.holdings_of(unit).map(|(id, _)| id));
    let ids: Vec<_> = ids.collect();
    let named = land(&town, &filled);
    let mut let_by: BTreeMap<_, u32> = BTreeMap::new();
    for holding in &named {
        if holding.unit != "town-fields" || holding.tenure != "share-lease" {
            continue;
        }
        let Some(LandSuperior::Land(superior)) = holding.row.superior else {
            panic!("{holding:?} is let by nobody");
        };
        let superior = &named[ids.iter().position(|&id| id == superior).unwrap()];
        assert_eq!(
            (&superior.land, &*superior.tenure),
            (&holding.land, "private-land")
        );
        let lease = (superior.holder.as_deref().unwrap(), &*holding.land);
        *let_by.entry(lease).or_default() += holding.row.area;
    }
    let expected = [
        (
            ("south-middle-3-building-dwelling-1", "olive-grove"),
            85_000,
        ),
        (("south-middle-3-building-dwelling-1", "vineyard"), 235_000),
        (
            ("south-middle-3-building-dwelling-1", "wheat-arable"),
            690_000,
        ),
        (
            ("forum-west-3-building-dwelling-1", "wheat-arable"),
            300_000,
        ),
    ];
    assert_eq!(let_by, BTreeMap::from(expected));
}

/// A town with `new` for `old` in its holdings.
fn with(town: &str, old: &str, new: &str) -> Town {
    let mut town = Town::named(town);
    town.replace("holdings", old, new);
    town
}

/// Holdings of the town's own fields in Rome, but for their object.
const TENANCIES: &str = r#""area":300000,"number":10,"tenure":"share-lease","held_of":"town-fields-estate","owner_kind":"owner-occupied","class":"smallholders""#;

/// The same for a rent in money, which nobody else in those fields pays.
const CASH_TENANCIES: &str = r#""area":300000,"number":10,"tenure":"cash-lease","held_of":"town-fields-estate","owner_kind":"owner-occupied","class":"smallholders""#;

#[test]
fn households_have_several_holdings_where_there_are_too_few_of_them() {
    let more = CASH_TENANCIES.replace(r#""number":10"#, r#""number":75"#);
    let town = with("imperial-rome", TENANCIES, &more);
    let tenants = in_fields(&town, "wheat-arable", "cash-lease");
    // The 16 holdings beyond one for each of the 59 households go to those with the least land.
    assert_eq!(tenants.len(), 59);
    for (at, (_, number, area)) in tenants.iter().enumerate() {
        let number_wanted = if at < 16 { 2 } else { 1 };
        assert_eq!((*number, *area), (number_wanted, 4_000 * number_wanted));
    }
}

#[test]
fn households_with_the_least_land_in_all_come_first_where_none_has_land_of_the_kind() {
    let town = Town::named("high-medieval-france");
    let holders = |land_kind: &str| {
        let holdings = in_fields(&town, land_kind, "censive").into_iter();
        holdings.map(|(holder, ..)| holder).collect::<BTreeSet<_>>()
    };
    // Of the 15 smallholders, the 5 without barley are among the 10 with vines.
    let (barley, vines) = (holders("barley-arable"), holders("vineyard"));
    assert_eq!((barley.len(), vines.len()), (10, 10));
    assert_eq!(barley.union(&vines).count(), 15);
}

#[test]
fn the_family_of_the_lord_does_not_hold_of_the_lord() {
    let vines = |number, class: &str| {
        format!(
            r#""area":50000,"number":{number},"tenure":"censive","held_of":"town-fields-manor","owner_kind":"owner-occupied","class":"{class}""#
        )
    };
    // The area doesn't divide by three, and none of it is lost.
    let new = vines(3, "great").replace("50000", "50002");
    let town = with("high-medieval-france", &vines(10, "smallholders"), &new);
    let great = |home: &str| Some(format!("{home}-building-dwelling-1"));
    let vines = in_fields(&town, "vineyard", "censive");
    let expected = [
        (great("market-east-6"), 2, 33_334),
        (great("market-east-7"), 1, 16_668),
    ];
    assert_eq!(vines, expected);
}

#[test]
fn nobody_holds_land_that_is_let_or_whose_class_has_no_households_or_is_not_given() {
    let nobody = |old: &str, new: &str| {
        let town = with(
            "imperial-rome",
            TENANCIES,
            &CASH_TENANCIES.replace(old, new),
        );
        let tenants = in_fields(&town, "wheat-arable", "cash-lease");
        assert_eq!(tenants, [(None, 10, 300_000)]);
    };
    nobody(r#","class":"smallholders""#, "");
    nobody("owner-occupied", "private-landlord");

    // The estate is open, and all of it is let to these tenants.
    let estate = r#""land":"wheat-arable","area":300000,"tenure":"private-land","holder":"second-magistrate-household""#;
    let open = estate.replace(
        r#""holder":"second-magistrate-household""#,
        r#""owner_kind":"owner-occupied","class":"smallholders""#,
    );
    let mut town = with("imperial-rome", estate, &open);
    town.replace("holdings", TENANCIES, CASH_TENANCIES);
    let owners = in_fields(&town, "wheat-arable", "private-land");
    assert_eq!(owners[0], (None, 1, 300_000));
    let tenants = in_fields(&town, "wheat-arable", "cash-lease");
    assert!(tenants.iter().all(|(holder, ..)| holder.is_some()));

    // Nobody in the town is of this class.
    let mut town = Town::named("imperial-rome");
    town.replace(
        "holdings",
        r#""owner_kind":"owner-occupied","class":"destitute""#,
        r#""owner_kind":"owner-occupied","class":"labourers""#,
    );
    town.replace(
        "holdings",
        TENANCIES,
        &CASH_TENANCIES.replace("smallholders", "destitute"),
    );
    let tenants = in_fields(&town, "wheat-arable", "cash-lease");
    assert_eq!(tenants, [(None, 10, 300_000)]);
}

#[test]
fn people_of_a_status_hold_the_open_land_where_they_live() {
    let fields = r#"{"id":"town-fields","status":"canon","households":0,"#;
    let people = |standing: &str| format!(r#"{fields}"people":[{{{standing},"number":9}}],"#);
    let tenants = |standing: &str| {
        let mut town = Town::named("imperial-rome");
        town.replace("rural-units", fields, &people(standing));
        town.replace("holdings", TENANCIES, CASH_TENANCIES);
        in_fields(&town, "wheat-arable", "cash-lease")
    };
    let class = Some("*smallholders".to_owned());
    assert_eq!(tenants(r#""status":"peregrine""#), [(class, 10, 300_000)]);
    assert_eq!(tenants(r#""bond":"slavery""#).len(), 10);
}

#[test]
fn nobody_holds_the_land_of_a_village_that_is_let_or_whose_class_is_not_given() {
    let open = r#""owner_kind":"owner-occupied","class":"smallholders""#;
    let tenancies = |open: &str| {
        format!(
            r#""area":1000000,"number":16,"tenure":"share-lease","held_of":"east-village-estate",{open}"#
        )
    };
    for (new, holder) in [
        (open, Some("*smallholders".to_owned())),
        (r#""owner_kind":"owner-occupied""#, None),
        (
            r#""owner_kind":"private-landlord","class":"smallholders""#,
            None,
        ),
    ] {
        let town = with("imperial-rome", &tenancies(open), &tenancies(new));
        let holdings = land(&town, &town.fill(1).unwrap());
        let mut leases = holdings
            .into_iter()
            .filter(|holding| holding.tenure == "share-lease");
        let first = leases.next().unwrap();
        assert_eq!((&*first.unit, first.holder), ("east-village", holder));
        assert_eq!((first.row.number, first.row.area), (16, 1_000_000));
    }
}

#[test]
fn a_kind_of_land_that_the_ruleset_does_not_declare_is_refused() {
    for (layer, old) in [
        ("rural-units", r#""kind":"quarry""#),
        ("holdings", r#""land":"olive-grove""#),
    ] {
        let mut town = Town::named("imperial-rome");
        let (field, _) = old.split_once(':').unwrap();
        town.replace(layer, old, &format!(r#"{field}:"camp""#));
        let error = PopulateError::Undeclared {
            what: "kind of land",
            id: id("camp"),
        };
        assert_eq!(town.fill(1).err(), Some(error));
    }
}

#[test]
fn every_value_of_a_holding_of_land_counts_in_the_digest() {
    let filled = Town::named("high-medieval-france").fill(1).unwrap();
    let Filled { layers, populated } = &filled;
    let (population, actors) = (&populated.population, &populated.actors);
    let features = &layers.region.rural_units;
    let units: Vec<_> = features.index().iter().map(|(_, unit)| unit).collect();
    let household = population.households().table().iter().next().unwrap();
    let actor = actors.actors().table().iter().next().unwrap();
    let holding = populated.holdings.holdings().table().iter().next().unwrap();
    let digest = |rural: &RuralUnits, holdings: &Holdings| {
        let mut digest = Digest::default();
        rural.add_to_digest(features, population, actors, holdings, &mut digest);
        digest
    };
    let base = LandHoldingRow {
        kind: 0,
        tenure: 0,
        superior: None,
        holder: None,
        number: 1,
        area: 1,
    };
    // A unit with some land and two holdings, of which the second is as given.
    let total = |feature, land: (u8, u64), row: LandHoldingRow, of_the_first: bool| {
        let mut rural = RuralUnits::default();
        let (kind, area) = land;
        let unit = rural.add(feature, vec![LandRow { kind, area }]);
        let ids = rural.add_holdings(unit, vec![base.clone(), row]);
        if of_the_first {
            rural.set_superior(unit, 1, LandSuperior::Land(ids[0]));
        }
        digest(&rural, &populated.holdings).total()
    };
    let holders = [
        LandHolder::One(Holder::Household(household)),
        LandHolder::One(Holder::Actor(actor)),
        LandHolder::Class(0),
        LandHolder::Class(1),
    ];
    let holders = holders.map(|holder| LandHoldingRow {
        holder: Some(holder),
        ..base
    });
    let rows = [
        base.clone(),
        LandHoldingRow { kind: 1, ..base },
        LandHoldingRow { tenure: 1, ..base },
        LandHoldingRow { number: 2, ..base },
        LandHoldingRow { area: 2, ..base },
        LandHoldingRow {
            superior: Some(LandSuperior::Holding(holding)),
            ..base
        },
    ];
    let rows = rows.into_iter().chain(holders);
    let mut totals: Vec<_> = rows
        .map(|row| total(units[0], (0, 1), row, false))
        .collect();
    totals.push(total(units[0], (0, 1), base.clone(), true));
    totals.push(total(units[1], (0, 1), base.clone(), false));
    totals.push(total(units[0], (1, 1), base.clone(), false));
    totals.push(total(units[0], (0, 2), base.clone(), false));
    for (at, one) in totals.iter().enumerate() {
        assert!(!totals[..at].contains(one), "{at}");
    }
    let empty = digest(&RuralUnits::default(), &Holdings::default());
    assert_eq!(empty, Digest::default());
}

#[test]
fn the_people_of_the_rural_units_have_no_more_rows_than_a_snapshot_takes() {
    assert_eq!(check_band_rows(33_554_432), Ok(()));
    let error = check_band_rows(33_554_433).unwrap_err();
    assert_eq!(error, PopulateError::TooManyBandRows);
}
