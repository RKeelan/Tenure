use serde_json::json;
use tenure_core::ruleset::calendar::{Anchor, DateExpr, days_from_modern};
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::switch::SwitchCondition;

use super::*;
use crate::accounts::Owner;
use crate::fixtures::change;
use crate::holdings::Holder;
use crate::populate::opening::tests::good_at;
use crate::populate::tests::{Filled, Town, class_of, id};
use crate::population::{Population, Standing};
use crate::rural::{LandHolder, LandSuperior};

fn france() -> Ruleset {
    Town::named("high-medieval-france").ruleset
}

/// Checks that a run in the year 100 starts on this modern date.
fn starts(ruleset: &Ruleset, year: i64, month: u32, day: u32) {
    let expected = days_from_modern(year, month, day);
    assert_eq!(first_day(ruleset, 100), Ok(expected));
}

#[test]
fn a_run_starts_the_day_after_the_main_grain_harvest() {
    let mut ruleset = france();
    starts(&ruleset, 100, 9, 8);
    let rome = Town::named("imperial-rome");
    starts(&rome.ruleset, 100, 7, 11);
    let filled = rome.fill(1).unwrap().populated;
    assert_eq!(filled.first_day, days_from_modern(100, 7, 11));

    // A harvest that ends with the year has the run start in the next.
    let december = json!({"kind": "date", "month": 12, "day": 31});
    let december: DateExpr = serde_json::from_value(december).unwrap();
    change(&mut ruleset.mechanisms.production.crops, |crop| {
        crop.harvest = december.clone();
    });
    starts(&ruleset, 101, 1, 1);

    // With no grain grown there is no harvest.
    ruleset.mechanisms.production.crops = Declarations::default();
    starts(&ruleset, 100, 1, 1);
}

#[test]
fn a_date_that_is_not_worked_out_is_refused() {
    let refusal = |alter: &dyn Fn(&mut Ruleset)| {
        let mut town = Town::named("high-medieval-france");
        alter(&mut town.ruleset);
        let error = town.fill(1).err().unwrap();
        (error.to_string(), error)
    };
    let (text, error) = refusal(&|ruleset| {
        change(&mut ruleset.mechanisms.production.crops, |crop| {
            let anchor = Anchor::SummerSolstice;
            crop.harvest = DateExpr::Anchor { anchor };
        });
    });
    assert_eq!(error, PopulateError::Undated { crop: id("rye") });
    assert!(text.contains("harvest of `rye`"), "{text}");

    let (text, error) = refusal(&|ruleset| {
        let day = json!({"month": "thaw", "day": 1});
        let year = json!({
            "kind": "world",
            "months": [{"id": "thaw", "days": 300}],
            "spring_equinox": day,
            "summer_solstice": day,
            "autumn_equinox": day,
            "winter_solstice": day,
        });
        ruleset.mechanisms.time.calendar.year = serde_json::from_value(year).unwrap();
    });
    assert_eq!(error, PopulateError::NotModernYear);
    assert!(text.contains("modern calendar"), "{text}");
}

#[test]
fn a_harvest_too_far_away_to_count_the_days_is_refused() {
    // Days 0 and 4,200,000,000 move on to days 0 and 4,400,000,000, and nothing moves between them.
    let mut ruleset = france();
    let first = json!({"year": 1970, "month": 1, "day": 1});
    let cycles = json!([
        {"id": "inner", "length": 4_200_000_000_u32, "epoch": first},
        {"id": "outer", "length": 2_200_000_000_u32, "epoch": first},
    ]);
    ruleset.mechanisms.time.calendar.cycles = serde_json::from_value(cycles).unwrap();
    let moved = |from, cycle| {
        let moved = json!({"cycle": cycle, "day": 1, "direction": "on-or-after"});
        json!({"kind": "offset", "from": from, "moved": moved})
    };
    let date = json!({"kind": "date", "month": 7, "day": 1});
    let harvest = moved(moved(date, "inner"), "outer");
    let harvest: DateExpr = serde_json::from_value(harvest).unwrap();
    change(&mut ruleset.mechanisms.production.crops, |crop| {
        crop.harvest = harvest.clone();
    });
    let read = |first_day| {
        Farms::read(
            &ruleset,
            &RuralUnits::default(),
            &Holdings::default(),
            first_day,
        )
        .err()
    };
    assert_eq!(read(200_000_000), None);
    let error = read(1).unwrap();
    assert!(matches!(error, PopulateError::FarHarvest { .. }), "{error}");
    assert!(error.to_string().contains("more days away"), "{error}");
}

#[test]
fn the_main_harvest_is_of_the_staple_that_most_classes_work_at_home() {
    let main = |ruleset: &Ruleset| main_crop(ruleset).map(|crop| crop.id.to_string());
    let mut ruleset = france();
    assert_eq!(main(&ruleset).as_deref(), Some("rye"));
    // Wheat comes first in the ruleset, but has to be the staple of as many classes.
    let set = |ruleset: &mut Ruleset, name: &str, good: &str| {
        change(&mut ruleset.mechanisms.society.classes, |class| {
            if class.id.as_str() == name {
                class.staple.as_mut().unwrap().good = id(good);
            }
        });
    };
    set(&mut ruleset, "smallholders", "wheat");
    assert_eq!(main(&ruleset).as_deref(), Some("wheat"));
    set(&mut ruleset, "smallholders", "barley");
    set(&mut ruleset, "substantial-peasants", "barley");
    assert_eq!(main(&ruleset).as_deref(), Some("barley"));

    // Barley that is grown only in a dearth is not grown at the start.
    change(&mut ruleset.mechanisms.production.crops, |crop| {
        crop.when = Some(SwitchCondition {
            switch: id("grain-dearth"),
            values: vec![id("declared")],
        });
    });
    assert_eq!(main(&ruleset), None);
}

/// A household, and farms in which it works these square metres of each kind of land.
fn working(ruleset: &Ruleset, land: &[(&str, u64)]) -> (Handle<Household>, Farms) {
    let class = Standing::Ordinary {
        class: 0,
        grade: None,
    };
    let household = Population::default().add_household(class);
    let kinds = &ruleset.mechanisms.production.land_use.as_ref().unwrap();
    let kind = |name| kinds.kinds.iter().position(|kind| kind.id.as_str() == name);
    let land = land.iter();
    let land = land.map(|&(name, area)| (u8::try_from(kind(name).unwrap()).unwrap(), area));
    let day = first_day(ruleset, 100).unwrap();
    let mut farms =
        Farms::read(ruleset, &RuralUnits::default(), &Holdings::default(), day).unwrap();
    farms.worked.insert(household, land.collect());
    (household, farms)
}

#[test]
fn grain_lasts_until_the_next_harvest_is_in() {
    let days = |ruleset: &Ruleset, year, class: &str, land: &str| {
        let (household, mut farms) = working(ruleset, &[(land, 1)]);
        let worked = std::mem::take(&mut farms.worked);
        let day = first_day(ruleset, year).unwrap();
        let farms = Farms {
            worked,
            ..Farms::read(ruleset, &RuralUnits::default(), &Holdings::default(), day).unwrap()
        };
        let mut classes = ruleset.mechanisms.society.classes.iter();
        let class = classes.position(|one| one.id.as_str() == class).unwrap();
        farms.own_grain(u8::try_from(class).unwrap(), household)
    };
    let ruleset = france();
    let rye = good_at(&ruleset, "rye");
    let days_in = |year| days(&ruleset, year, "smallholders", "maslin-arable");
    assert_eq!(days_in(100), Some((rye, 365)));
    // The harvest after that of 103 comes after 29 February 104.
    assert_eq!(days_in(103), Some((rye, 366)));
    // Rye is not grown on wheat land, and artisans buy their bread.
    assert_eq!(days(&ruleset, 100, "smallholders", "wheat-arable"), None);
    assert_eq!(days(&ruleset, 100, "artisans", "maslin-arable"), None);
}

/// The names of the goods in the teams of a household that works this land, and how many of each.
fn teams_on(ruleset: &Ruleset, land: &[(&str, u64)]) -> Vec<(String, i64)> {
    let (household, farms) = working(ruleset, land);
    let teams = farms.teams_of(household).unwrap().into_iter();
    let name = |good: Good| {
        let good = ruleset.mechanisms.goods.goods.iter().nth(good.0.into());
        good.unwrap().id.to_string()
    };
    let teams = teams.map(|(good, quantity)| (name(good), quantity.0));
    let mut teams: Vec<_> = teams.collect();
    teams.sort();
    teams
}

fn oxen_and_ploughs(oxen: i64, ploughs: i64) -> Vec<(String, i64)> {
    vec![("ox".to_owned(), oxen), ("plough".to_owned(), ploughs)]
}

#[test]
fn a_household_has_a_team_for_each_full_ten_hectares_of_arable() {
    let mut ruleset = france();
    let wheat = |area| [("wheat-arable", area)];
    assert_eq!(teams_on(&ruleset, &wheat(99_999)), []);
    assert_eq!(teams_on(&ruleset, &wheat(100_000)), oxen_and_ploughs(2, 1));
    assert_eq!(teams_on(&ruleset, &wheat(199_999)), oxen_and_ploughs(2, 1));
    assert_eq!(teams_on(&ruleset, &wheat(250_000)), oxen_and_ploughs(4, 2));
    // The arable of every kind counts together, and other land does not.
    let mixed = [("wheat-arable", 60_000), ("maslin-arable", 40_000)];
    assert_eq!(teams_on(&ruleset, &mixed), oxen_and_ploughs(2, 1));
    let other = [("wheat-arable", 60_000), ("meadow", 1_000_000)];
    assert_eq!(teams_on(&ruleset, &other), []);

    // A second task that takes five oxen to 20 hectares shares its oxen with the first.
    change(&mut ruleset.mechanisms.production.crops, |crop| {
        change(&mut crop.tasks, |task| {
            if let Some(mut oxen) = task.capital.first().cloned() {
                oxen.quantity = Number::new(Quantity(5));
                oxen.hectares = Number::new(20);
                task.capital.push(oxen);
            }
        });
    });
    assert_eq!(teams_on(&ruleset, &wheat(100_000)), oxen_and_ploughs(2, 1));
    assert_eq!(teams_on(&ruleset, &wheat(200_000)), oxen_and_ploughs(5, 2));
}

#[test]
fn teams_that_are_too_much_to_count_are_none() {
    let ruleset = france();
    let (household, mut farms) = working(&ruleset, &[("wheat-arable", 200_000)]);
    assert!(farms.teams_of(household).is_some());
    farms.teams[0].quantity = i64::MAX;
    assert_eq!(farms.teams_of(household), None);
}

#[test]
fn a_household_has_the_seed_of_what_is_sown_before_the_next_harvest() {
    let ruleset = Town::named("imperial-rome").ruleset;
    let (household, farms) = working(&ruleset, &[("wheat-arable", 20_000), ("vineyard", 10_000)]);
    let [wheat, pulses] = ["wheat", "pulses"].map(|name| good_at(&ruleset, name));
    // Each is on half of the land.
    let seed = vec![(wheat, Quantity(130_000)), (pulses, Quantity(95_000))];
    assert_eq!(farms.seed_of(household), Some(seed));

    // In January the crops are in the ground.
    let january = first_day(&ruleset, 100).unwrap() + 200;
    let fields = &farms.worked[&household];
    assert_eq!(Seeds::read(&ruleset, january).on(fields), Some(Vec::new()));
}

#[test]
fn land_that_is_let_is_worked_by_the_tenant() {
    let town = Town::named("imperial-rome");
    let populated = town.fill(1).unwrap().populated;
    let farms = Farms::read(
        &town.ruleset,
        &populated.rural,
        &populated.holdings,
        populated.first_day,
    )
    .unwrap();
    // The estate in the fields around the town is all let.
    let units = populated.rural.units().index().iter();
    let holdings = units.flat_map(|(_, unit)| populated.rural.holdings_of(unit));
    let holdings: Vec<_> = holdings.collect();
    let let_out: BTreeSet<_> = holdings
        .iter()
        .filter_map(|(_, holding)| match holding.superior? {
            LandSuperior::Land(superior) => Some(superior),
            LandSuperior::Holding(_) => None,
        })
        .collect();
    let mut landlords = 0;
    for (id, holding) in holdings {
        if let Some(LandHolder::One(Holder::Household(household))) = holding.holder
            && let_out.contains(&id)
        {
            assert_eq!(farms.worked[&household][&holding.kind], 0);
            landlords += 1;
        }
    }
    assert!(landlords > 0);
}

#[test]
fn the_farmers_of_the_reference_towns_have_grain_and_teams() {
    // The households that grow their own staple, those of them that have some, and the oxen and
    // ploughs of the substantial peasants. The other goods of three large Roman households leave no
    // room for grain.
    let expected = [
        ("high-medieval-france", "rye", (20, 20), Some((10, 5))),
        ("imperial-rome", "wheat", (66, 63), None),
    ];
    for (name, grain, growers, team) in expected {
        let town = Town::named(name);
        let filled = town.fill(1).unwrap();
        let Filled { populated, .. } = &filled;
        let accounts = &populated.accounts;
        let farms = Farms::read(
            &town.ruleset,
            &populated.rural,
            &populated.holdings,
            populated.first_day,
        )
        .unwrap();
        let grain = good_at(&town.ruleset, grain);
        let households = populated.population.households();
        let (mut growing, mut stocked) = (0, 0);
        let mut held = [0, 0];
        for (&id, household) in households.index().iter() {
            let standing = households.table().get(household).unwrap().standing;
            let holder = accounts.holders().handle(&Owner::Household(id)).unwrap();
            let stock = |good| {
                let stocks = accounts.stocks(holder);
                let mut stocks = stocks.filter(|&(one, _)| one == good);
                stocks.next().map_or(0, |(_, quantity)| quantity.0)
            };
            if let Standing::Ordinary { class, .. } = standing
                && farms.own_grain(class, household).is_some()
            {
                growing += 1;
                let seed = farms.seed_of(household).unwrap().into_iter();
                let seed: i64 = seed
                    .filter(|&(good, _)| good == grain)
                    .map(|(_, seed)| seed.0)
                    .sum();
                stocked += usize::from(stock(grain) > seed);
            }
            if team.is_some() {
                let team = ["ox", "plough"].map(|good| stock(good_at(&town.ruleset, good)));
                if team != [0, 0] {
                    let class = class_of(&town, Some(standing));
                    assert_eq!(class.id.as_str(), "substantial-peasants");
                    assert_eq!(team, [2, 1]);
                }
                held = [held[0] + team[0], held[1] + team[1]];
            }
        }
        assert_eq!((growing, stocked), growers, "{name}");
        assert_eq!(held, team.map_or([0, 0], |(oxen, ploughs)| [oxen, ploughs]));
    }
}
