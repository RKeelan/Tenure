use std::collections::BTreeSet;

use tenure_core::layers::actors::Sex;
use tenure_core::ruleset::levies::{DueAmount, LevyBase};
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::production::{Course, SecondCrop};

use super::*;
use crate::fixtures::change;
use crate::populate::tests::{Filled, Town, id};
use crate::rural::AgeBands;

/// The money and the goods, by name, that a rural unit starts with.
fn held(town: &Town, filled: &Filled, unit: &str) -> (i64, Vec<(String, i64)>) {
    let Filled { layers, populated } = filled;
    let units = populated.rural.units();
    let mut rows = units.index().iter();
    let (&owner, _) = rows
        .find(|&(_, handle)| {
            let feature = units.table().get(handle).unwrap().feature;
            layers.region.rural_units.id(feature).unwrap().as_str() == unit
        })
        .unwrap();
    let accounts = &populated.accounts;
    let holder = accounts.holders().handle(&Owner::RuralUnit(owner)).unwrap();
    let goods = &town.ruleset.mechanisms.goods.goods;
    let stocks = accounts.stocks(holder);
    let stocks = stocks.map(|(good, held)| {
        let good = goods.iter().nth(good.0.into()).unwrap();
        (good.id.to_string(), held.0)
    });
    let mut stocks: Vec<_> = stocks.collect();
    stocks.sort();
    let money = accounts.money(Account::Holder(holder)).unwrap();
    (money.0, stocks)
}

fn goods(goods: &[(&str, i64)]) -> Vec<(String, i64)> {
    let goods = goods.iter();
    goods.map(|&(good, held)| (good.to_owned(), held)).collect()
}

/// How much there is of one of the goods that [`held`] lists.
fn of(goods: &[(String, i64)], name: &str) -> i64 {
    let mut goods = goods.iter().filter(|(good, _)| good == name);
    goods.next().map_or(0, |&(_, held)| held)
}

/// What the people of a rural unit consume, in thousandths of what a man does.
fn men_fed(town: &Town, filled: &Filled, unit: &str) -> i64 {
    let Filled { layers, populated } = filled;
    let rural = &populated.rural;
    let mut units = rural.units().index().iter().map(|(_, unit)| unit);
    let unit = units.find(|&handle| {
        let feature = rural.units().table().get(handle).unwrap().feature;
        layers.region.rural_units.id(feature).unwrap().as_str() == unit
    });
    let rules = NeedRules::read(&town.ruleset);
    let bands = AgeBands::read(&town.ruleset);
    let people = rural.people_of(unit.unwrap());
    let people = people.flat_map(|people| rural.bands_of(&people).collect::<Vec<_>>());
    let each = people
        .zip(bands.starts().iter().cycle())
        .map(|(band, &age)| {
            u64::from(band.female) * rules.equivalent(Sex::Female, age)
                + u64::from(band.male) * rules.equivalent(Sex::Male, age)
        });
    i64::try_from(each.sum::<u64>()).unwrap()
}

/// Checks that a quantity is what people who consume as much as so many thousandths of a man use
/// in 28 days, where a man uses `daily` thousandths a day. Each class rounds its part up for each
/// kind of day.
#[track_caller]
fn assert_is_a_month_of(quantity: i64, daily: i64, men: i64) {
    let least = (daily * men * 28).div_euclid(1000);
    assert!(
        (least..=least + 30).contains(&quantity),
        "{quantity} is not about {least}"
    );
}

#[test]
fn a_rural_unit_starts_with_a_month_of_what_it_makes_and_gathers() {
    let town = Town::named("high-medieval-france");
    let filled = town.fill(1).unwrap();
    let men = men_fed(&town, &filled, "west-village");
    let (_, village) = held(&town, &filled, "west-village");
    // Every class there needs as much grain and firewood as any other, and all of them eat rye
    // before wheat.
    assert_is_a_month_of(of(&village, "rye"), 720, men);
    assert_eq!(of(&village, "wheat"), 0);
    assert!(of(&village, "wheat-sheaves") > 0);
    assert_is_a_month_of(of(&village, "firewood"), 1200, men);
    // Milk is the relish that they would have at first, of 60 to 85 g a day.
    let milk = of(&village, "milk-butter-eggs") * 1000 / (men * 28);
    assert!((60..=85).contains(&milk), "{milk}");
    // They use neither, so what the herds would have yielded of them is not there.
    assert_eq!(["wool", "cow"].map(|good| of(&village, good)), [0, 0]);
}

#[test]
fn a_rural_unit_starts_with_its_seed_still_in_the_sheaf() {
    let mut town = Town::named("high-medieval-france");
    // The rye yields no more than its seed.
    change(&mut town.ruleset.mechanisms.production.crops, |crop| {
        if crop.id.as_str() == "rye" {
            crop.outputs[0].quantity = Number::new(Quantity(200_000));
        }
    });
    let filled = town.fill(1).unwrap();
    let men = men_fed(&town, &filled, "west-village");
    let (_, village) = held(&town, &filled, "west-village");
    assert_eq!(of(&village, "rye"), 0);
    assert!(of(&village, "rye-sheaves") > 0);
    assert_is_a_month_of(of(&village, "wheat"), 720, men);
}

#[test]
fn a_harvest_gives_the_first_month_no_more_than_it_yields() {
    let mut town = Town::named("imperial-rome");
    let small = Quantity(500);
    change(&mut town.ruleset.mechanisms.production.crops, |crop| {
        // They have too few pulses as well, so that they eat even the seed of the wheat.
        if ["wheat", "pulses"].contains(&crop.id.as_str()) {
            crop.outputs[0].quantity = Number::new(small);
        }
    });
    let (_, village) = held(&town, &town.fill(1).unwrap(), "east-village");
    // Of 180 hectares half are under wheat. The tenants of 100 of them keep 667 thousandths.
    assert_eq!(of(&village, "wheat"), 40 * 500 + 50 * 500 * 667 / 1000);
    assert_eq!(of(&village, "wheat-sheaves"), 0);
}

#[test]
fn a_rural_unit_has_what_is_left_of_its_harvests() {
    let town = Town::named("imperial-rome");
    let filled = town.fill(1).unwrap();
    // The landlord of 150 of the village's 270 hectares of wheat land has had a third of the wheat
    // and the pulses. There are 113 days to the end of the vintage and 233 to that of the olive
    // harvest. The must has been made into wine. They have threshed wheat and cut wood for a month,
    // and need no milk, as the vegetables are enough.
    let (money, village) = held(&town, &filled, "south-village");
    assert_eq!(money, 0);
    let [wheat, firewood] = ["wheat", "firewood"].map(|good| of(&village, good));
    let expected = goods(&[
        ("coarse-grain-sheaves", 20_700_000),
        ("firewood", firewood),
        ("fodder", 37_800_000),
        ("olive-oil", 2_221_479),
        ("pulses", 57_213_000),
        ("vegetables-and-fruit", 10_402_191),
        ("wheat", wheat),
        ("wheat-sheaves", 85_819_500 - wheat),
        ("wine", 11_702_465),
    ]);
    assert_eq!(village, expected);
    let men = men_fed(&town, &filled, "south-village");
    assert_is_a_month_of(wheat, 650, men);
    assert_is_a_month_of(firewood, 750, men);

    // Slaves work all of the estate, and everything on it is theirs to keep in store.
    let (money, estate) = held(&town, &filled, "hill-estate");
    assert_eq!(money, 0);
    let wheat = of(&estate, "wheat");
    assert_eq!(of(&estate, "wheat-sheaves"), 5_850_000 - wheat);
    assert_is_a_month_of(wheat, 650, men_fed(&town, &filled, "hill-estate"));

    // The town's own households work the fields around it.
    let fields = held(&town, &filled, "town-fields");
    assert_eq!(fields, (0, Vec::new()));
}

#[test]
fn land_that_a_household_of_the_city_works_itself_yields_nothing_to_the_unit() {
    let let_out = r#""land":"wheat-arable","area":1000000,"number":16,"tenure":"share-lease""#;
    let mut town = Town::named("imperial-rome");
    // Some of the wheat is threshed already.
    let sheaves = |town: &Town| {
        let (_, goods) = held(town, &town.fill(1).unwrap(), "east-village");
        of(&goods, "wheat-sheaves") + of(&goods, "wheat")
    };
    // The unit has all that its own 80 hectares yield, and two thirds of what those that it rents do.
    let left = |rented: i64| 80 * 390_000 + rented * 390_000 * 667 / 1000;
    assert_eq!(sheaves(&town), left(100));
    town.replace("holdings", let_out, &let_out.replace("1000000", "600000"));
    assert_eq!(sheaves(&town), left(60));
}

#[test]
fn a_unit_with_more_than_a_run_can_count_is_refused() {
    let mut town = Town::named("imperial-rome");
    change(&mut town.ruleset.mechanisms.production.crops, |crop| {
        for output in &mut crop.outputs {
            output.quantity = Number::new(Quantity(i64::MAX));
        }
    });
    let error = town.fill(1).err().unwrap();
    let what = "rural unit";
    let id = id("east-village");
    assert_eq!(error, PopulateError::TooMuch { what, id });
}

#[test]
fn a_harvest_that_a_unit_brings_in_on_a_date_not_worked_out_is_refused() {
    let mut town = Town::named("imperial-rome");
    let solstice = serde_json::json!({"kind": "anchor", "anchor": "summer-solstice"});
    change(&mut town.ruleset.mechanisms.production.crops, |crop| {
        if crop.id.as_str() == "olives" {
            crop.harvest = serde_json::from_value(solstice.clone()).unwrap();
        }
    });
    let error = town.fill(1).err().unwrap();
    assert_eq!(error, PopulateError::Undated { crop: id("olives") });
}

/// The share of the wheat harvest, or of another good that it yields, that is taken on the lease of a
/// sharecropper.
fn taken_of_wheat(ruleset: &Ruleset, good: &str) -> u128 {
    let wheat = ruleset.mechanisms.production.crops.get("wheat").unwrap();
    FieldDues::read(ruleset).taken(wheat, &id(good), &id("sharecropping-lease"))
}

/// Lays a due of the ruleset on the lease of a sharecropper, after `after`.
fn lay(ruleset: &mut Ruleset, name: &str, before: &[&str]) {
    change(&mut ruleset.mechanisms.levies.levies, |levy| {
        if levy.id.as_str() == name
            && let LevyBase::Due(due) = &mut levy.base
            && let DueAmount::Harvest { after, .. } = &mut due.amount
        {
            *after = before.iter().map(|before| id(before)).collect();
            due.tenure = Some(id("sharecropping-lease"));
        }
    });
}

#[test]
fn a_share_is_of_what_all_the_shares_before_it_leave() {
    let mut ruleset = Town::named("high-medieval-france").ruleset;
    // The tithe and the champart are on single holdings, and not on the tenure.
    assert_eq!(taken_of_wheat(&ruleset, "wheat-sheaves"), 500_000_000);
    lay(&mut ruleset, "wheat-tithe", &[]);
    assert_eq!(
        taken_of_wheat(&ruleset, "wheat-sheaves"),
        83_000_000 + 458_500_000
    );
    // The rent names only the champart, which is taken after the tithe.
    lay(&mut ruleset, "wheat-champart", &["wheat-tithe"]);
    lay(&mut ruleset, "wheat-share-rent", &["wheat-champart"]);
    assert_eq!(
        taken_of_wheat(&ruleset, "wheat-sheaves"),
        83_000_000 + 114_625_000 + 401_187_500
    );
}

#[test]
fn dues_that_each_follow_all_the_others_are_worked_out_once_each() {
    let mut ruleset = Town::named("high-medieval-france").ruleset;
    let mut levies: Vec<_> = ruleset.mechanisms.levies.levies.iter().cloned().collect();
    let rent = levies
        .iter()
        .position(|levy| levy.id.as_str() == "wheat-share-rent");
    let rent = levies.remove(rent.unwrap());
    let names: Vec<_> = (0..200).map(|at| id(&format!("part-{at}"))).collect();
    for (at, name) in names.iter().enumerate() {
        let mut part = rent.clone();
        part.id = name.clone();
        if let LevyBase::Due(due) = &mut part.base
            && let DueAmount::Harvest { shares, after } = &mut due.amount
        {
            shares[0].share = Number::new(10);
            *after = names[..at].to_vec();
        }
        levies.push(part);
    }
    ruleset.mechanisms.levies.levies = Declarations::new(levies).unwrap();
    // 0.99 to the power of 200 is 0.13398, and each share is rounded down.
    let taken = taken_of_wheat(&ruleset, "wheat-sheaves");
    assert_eq!(taken / 10_000, 86_602);
}

#[test]
fn a_share_is_only_of_the_good_that_its_terms_are_in() {
    let mut ruleset = Town::named("high-medieval-france").ruleset;
    change(&mut ruleset.mechanisms.production.crops, |crop| {
        if crop.id.as_str() == "wheat" {
            let mut second = crop.outputs[0].clone();
            second.good = id("wool");
            crop.outputs.push(second);
        }
    });
    assert_eq!(taken_of_wheat(&ruleset, "wheat-sheaves"), 500_000_000);
    assert_eq!(taken_of_wheat(&ruleset, "wool"), 0);
    let wheat = ruleset.mechanisms.production.crops.get("wheat").unwrap();
    let harvest = Harvest::read(&ruleset, wheat, &FieldDues::read(&ruleset), 0).unwrap();
    let mut tenures = ruleset.mechanisms.holdings.tenures.iter();
    let lease = tenures.position(|tenure| tenure.id.as_str() == "sharecropping-lease");
    let kept = harvest
        .outputs
        .iter()
        .map(|output| output.kept[lease.unwrap()]);
    assert_eq!(kept.collect::<Vec<_>>(), [500_000_000, SHARE_PARTS]);
}

#[test]
fn a_harvest_has_just_come_in_if_it_ended_on_the_day_before() {
    let mut ruleset = Town::named("high-medieval-france").ruleset;
    let sunday = serde_json::json!({
        "kind": "offset",
        "from": {"kind": "date", "reckoning": "julian", "month": 8, "day": 1},
        "moved": {"cycle": "week", "day": "sunday", "direction": "on-or-after"},
    });
    change(&mut ruleset.mechanisms.production.crops, |crop| {
        crop.harvest = serde_json::from_value(sunday.clone()).unwrap();
    });
    let wheat = ruleset.mechanisms.production.crops.get("wheat").unwrap();
    let dues = FieldDues::read(&ruleset);
    let read = |day| Harvest::read(&ruleset, wheat, &dues, day).unwrap();
    // The Sundays are 52 or 53 weeks apart.
    let mut years = BTreeSet::new();
    let mut end = harvested(&ruleset, wheat, 0).unwrap();
    for _ in 0..12 {
        let first = read(end + 1);
        assert!(first.has_just_come_in());
        let second = read(end + 2);
        assert!(!second.has_just_come_in());
        assert_eq!((second.days, second.year), (first.year - 1, first.year));
        years.insert(first.year);
        end = harvested(&ruleset, wheat, end + 1).unwrap();
    }
    assert_eq!(years, BTreeSet::from([364, 371]));
}

/// The square metres of a kind of land that the people of a unit work.
fn worked(town: &Town, unit: &str, kind: &str) -> u64 {
    let Filled { layers, populated } = town.fill(1).unwrap();
    let land_use = town
        .ruleset
        .mechanisms
        .production
        .land_use
        .as_ref()
        .unwrap();
    let kind = land_use.kinds.iter().position(|of| of.id.as_str() == kind);
    let units = populated
        .rural
        .worked_by_units(&populated.holdings)
        .into_iter();
    let mut units = units.filter(|(of, _)| {
        let feature = populated.rural.units().table().get(*of).unwrap().feature;
        layers.region.rural_units.id(feature).unwrap().as_str() == unit
    });
    let (_, land) = units.next().unwrap();
    let land = land.iter().filter(|land| Some(land.kind.into()) == kind);
    land.map(|land| land.area).sum()
}

/// The holding of the whole of the Roman town's estate.
const WHOLE: &str = r#"{"id":"hill-estate-holding","status":"canon","rural_unit":"hill-estate","tenure":"private-land","holder":"first-magistrate-household"}"#;

/// The square metres of land that the households of the city work in all the rural units.
fn worked_by_city(town: &Town) -> u64 {
    let populated = town.fill(1).unwrap().populated;
    let worked = populated.rural.worked_by_city(&populated.holdings);
    worked.map(|(_, holding)| u64::from(holding.area)).sum()
}

/// Adds a holding of land to the Roman town, before one that it has.
fn add_holding(town: &mut Town, holding: &str) {
    let first = r#"{"id":"east-village-coarse-arable""#;
    let with = format!("{holding}\n{first}");
    town.replace("holdings", first, &with);
}

#[test]
fn a_tenant_of_the_city_works_their_own_land_on_an_estate_that_is_held_whole() {
    let mut town = Town::named("imperial-rome");
    assert_eq!(worked(&town, "hill-estate", "wheat-arable"), 150_000);
    add_holding(
        &mut town,
        r#"{"id":"east-village-a-farm","status":"canon","rural_unit":"hill-estate","land":"wheat-arable","area":100000,"tenure":"private-land","holder":"merchant-household"}"#,
    );
    assert_eq!(worked(&town, "hill-estate", "wheat-arable"), 50_000);
    let of_city = worked_by_city(&town);

    // Without a holding of the whole, those who hold the land are the masters of its people, who
    // work all of it.
    town.replace("holdings", &format!("{WHOLE}\n"), "");
    assert_eq!(worked(&town, "hill-estate", "wheat-arable"), 150_000);
    assert_eq!(of_city - worked_by_city(&town), 100_000);
}

#[test]
fn land_let_from_another_kind_counts_once_under_its_own() {
    let mut town = Town::named("imperial-rome");
    let kinds = ["wheat-arable", "woodland"];
    let before = kinds.map(|kind| worked(&town, "hill-estate", kind));
    add_holding(
        &mut town,
        r#"{"id":"east-village-a-farm","status":"canon","rural_unit":"hill-estate","land":"wheat-arable","area":100000,"tenure":"private-land","holder":"municipality"}"#,
    );
    // It is of a kind that is not that of the farm, and more than the farm has.
    add_holding(
        &mut town,
        r#"{"id":"east-village-a-wood","status":"canon","rural_unit":"hill-estate","land":"woodland","area":150000,"tenure":"public-land-lease","held_of":"east-village-a-farm","holder":"municipality"}"#,
    );
    assert_eq!(kinds.map(|kind| worked(&town, "hill-estate", kind)), before);
}

#[test]
fn a_crop_has_its_share_of_its_kind_of_land() {
    let mut ruleset = Town::named("high-medieval-france").ruleset;
    let share = |ruleset: &Ruleset, crop: &str| {
        let crop = ruleset.mechanisms.production.crops.get(crop).unwrap();
        share_of_land(ruleset, crop)
    };
    assert_eq!(share(&ruleset, "barley"), 1_000_000);
    assert_eq!(share(&ruleset, "peas-and-beans"), 333_000);
    let land_use = ruleset.mechanisms.production.land_use.as_mut().unwrap();
    change(&mut land_use.kinds, |kind| {
        if let Some(Course::Crop { second_crop, .. }) = kind.courses.first_mut()
            && kind.id.as_str() == "maslin-arable"
        {
            *second_crop = Some(SecondCrop {
                crop: id("peas-and-beans"),
                share: Number::new(500),
            });
        }
    });
    assert_eq!(share(&ruleset, "rye"), 334_000);
    assert_eq!(share(&ruleset, "peas-and-beans"), 333_000 + 167_000);
}
