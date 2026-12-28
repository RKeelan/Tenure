use tenure_core::layers::actors::Sex;
use tenure_core::ruleset::markets::StoreKind;
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::money::MoneyGood;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::society::{MAX_DIMENSIONS, Want, WealthBand};

use super::*;
use crate::accounts::owners;
use crate::establishments::EstablishmentRow;
use crate::fixtures::change;
use crate::populate::Populated;
use crate::populate::tests::{Filled, Town, id};
use crate::population::{PersonRow, Relation};

/// The position of a class among those of the ruleset.
pub(super) fn class_at(ruleset: &Ruleset, name: &str) -> u8 {
    let mut classes = ruleset.mechanisms.society.classes.iter();
    let at = classes.position(|class| class.id.as_str() == name);
    u8::try_from(at.unwrap()).unwrap()
}

pub(super) fn good_at(ruleset: &Ruleset, name: &str) -> Good {
    let mut goods = ruleset.mechanisms.goods.goods.iter();
    let at = goods.position(|good| good.id.as_str() == name);
    Good(u8::try_from(at.unwrap()).unwrap())
}

/// What a man alone starts with, by the names of the goods, in a household of High Medieval
/// France with room for so many kilograms, and its money. The goods are in the order in which
/// they are stored.
fn man_alone(class: &str, kilograms: u32, on_marks: bool) -> (Vec<(String, i64)>, i64) {
    man_growing(None, class, kilograms, on_marks)
}

/// What a man alone starts with, as [`man_alone`] gives it, if he grows a good and has it for so
/// many days.
fn man_growing(
    grown: Option<(&str, u32)>,
    class: &str,
    kilograms: u32,
    on_marks: bool,
) -> (Vec<(String, i64)>, i64) {
    let ruleset = Town::named("high-medieval-france").ruleset;
    let man = PersonRow {
        born: -30 * 366,
        sex: Sex::Male,
        relation: Relation::Head,
        statuses: [0; MAX_DIMENSIONS],
        occupation: None,
        kept_by: None,
    };
    let at = class_at(&ruleset, class);
    let standing = Standing::Ordinary {
        class: at,
        grade: None,
    };
    let rules = NeedRules::read(&ruleset);
    let mut needs = Vec::new();
    rules.of_household(standing, &[0; MAX_DIMENSIONS], [man], 0, &mut needs);
    if on_marks {
        for need in &mut needs {
            need.marks = &[0];
        }
    }
    let supply = Supply::read(&ruleset);
    let class = &supply.classes[usize::from(at)];
    let terms = Terms {
        days: class.days,
        staple: class.staple,
        own_grain: grown.map(|(good, days)| (good_at(&ruleset, good), days)),
        room: milligrams(kilograms),
    };
    let share = supply.share(&needs, terms).unwrap();
    let name = |good: Good| {
        let good = ruleset.mechanisms.goods.goods.iter().nth(good.0.into());
        good.unwrap().id.to_string()
    };
    let goods = share.goods.into_iter();
    let goods = goods.map(|(good, quantity)| (name(good), quantity.0));
    (goods.collect(), share.money.0)
}

fn goods(goods: &[(&str, i64)]) -> Vec<(String, i64)> {
    let goods = goods.iter();
    goods
        .map(|&(good, quantity)| (good.to_owned(), quantity))
        .collect()
}

#[test]
fn what_a_labourer_has_no_room_for_is_held_as_money() {
    // For 28 days: 22.277 kg of rye bread at 90, 33.6 kg of firewood at 8, 0.588 kg of salt at
    // 105, 14 L of wine at 72 and 1.68 kg of meat at 420. Bread and meat do not keep, and water
    // cannot be held.
    let (bread, firewood, salt, wine, meat) = (2005, 269, 62, 1008, 706);
    let stored = goods(&[("firewood", 33_600), ("salt", 588), ("wine", 14_000)]);
    assert_eq!(man_alone("labourers", 100, false), (stored, bread + meat));
    let all = bread + firewood + salt + wine + meat;
    assert_eq!(man_alone("labourers", 0, false), (Vec::new(), all));
    // The last good that fits is stored in part. 0.4 kg of salt costs 42.
    let stored = goods(&[("firewood", 33_600), ("salt", 400)]);
    let money = all - firewood - 42;
    assert_eq!(man_alone("labourers", 34, false), (stored, money));
    // What is needed only on the days of a mark is left out.
    assert_eq!(man_alone("labourers", 100, true), (Vec::new(), 0));
}

#[test]
fn the_grain_that_is_worked_at_home_is_stored_last() {
    let (stored, _) = man_alone("smallholders", 40, false);
    let first = goods(&[("firewood", 33_600), ("salt", 588), ("wine", 5812)]);
    assert_eq!(stored, first);
    let (stored, _) = man_alone("smallholders", 60, false);
    let first = goods(&[
        ("firewood", 33_600),
        ("salt", 588),
        ("wine", 14_000),
        ("rye", 11_812),
    ]);
    assert_eq!(stored, first);
}

#[test]
fn grain_of_ones_own_takes_the_place_of_the_money_for_bread_and_of_no_other() {
    let rye = |(stored, _): &(Vec<(String, i64)>, i64)| stored.last().cloned().unwrap();
    let with = |class, days| man_growing(Some(("rye", days)), class, 1000, false);
    // 0.72 kg a day. The 28 days that he would have in any case are not added to it.
    let own = with("smallholders", 365);
    let bought = man_alone("smallholders", 1000, false);
    assert_eq!(rye(&bought), ("rye".to_owned(), 20_160));
    assert_eq!(rye(&own), ("rye".to_owned(), 262_800));
    // The other goods are the same, and so is the money, which is all for meat.
    let others = |(stored, _): &(Vec<(String, i64)>, i64)| stored[..stored.len() - 1].to_vec();
    assert_eq!(others(&own), others(&bought));
    assert_eq!(own.1, bought.1);
    assert!(own.1 > 0);
    // A farmer has money for 91 days, and so for 63 of rye at 76 unless he grows it.
    let (own, bought) = (
        with("substantial-peasants", 365),
        man_alone("substantial-peasants", 1000, false),
    );
    assert_eq!(others(&own), others(&bought));
    assert_eq!(bought.1 - own.1, 4980 - 1532);

    // A harvest that is nearer than 28 days takes nothing away.
    let near = with("substantial-peasants", 7);
    assert_eq!(near, bought);
    // Where the room is short, the other goods come first and the rest of the 28 days is money.
    let short = |grown| man_growing(grown, "smallholders", 60, false);
    assert_eq!(short(Some(("rye", 365))), short(None));
    // Grain that is not what he eats is not kept.
    let other = man_growing(Some(("wheat", 365)), "smallholders", 1000, false);
    assert_eq!(other, man_alone("smallholders", 1000, false));
}

#[test]
fn the_rich_have_goods_for_a_month_and_money_for_a_year_and_the_idle_both_for_a_week() {
    let firewood = |class| {
        let (goods, money) = man_alone(class, 1000, false);
        let (_, quantity) = goods.iter().find(|(good, _)| good == "firewood").unwrap();
        (*quantity, money)
    };
    // The money of a notable is for 364 days of 0.7956 kg of wheat bread at 111 and 0.105 kg of
    // meat at 420, and for 336 of 1.2 kg of firewood at 8, 0.021 kg of salt at 105 and 0.85 L of
    // wine at 72.
    let money = 32_145 + 16_052 + (3494 - 269) + (803 - 62) + (22_277 - 1714);
    assert_eq!(firewood("notables"), (33_600, money));
    // That of the idle is for 7 days of 0.7956 kg of rye bread at 90 and 0.035 kg of meat.
    assert_eq!(firewood("destitute"), (8400, 501 + 103));
}

#[test]
fn the_days_follow_the_place_of_the_band_among_any_number_of_bands() {
    let mut town = Town::named("high-medieval-france");
    let society = &mut town.ruleset.mechanisms.society;
    let mut class = society.classes.get("artisans").unwrap().clone();
    let mut idle = society.classes.get("destitute").unwrap().clone();
    let expected: [&[u32]; 5] = [&[], &[91], &[28, 364], &[28, 91, 364], &[28, 91, 91, 364]];
    for expected in expected {
        let bands: Vec<_> = (0..expected.len())
            .map(|band| id(&format!("band-{band}")))
            .collect();
        let declared = bands.iter().cloned().map(|id| WealthBand { id }).collect();
        society.wealth_bands = Declarations::new(declared).unwrap();
        for (band, &expected) in bands.iter().zip(expected) {
            class.wealth_band = Some(band.clone());
            assert_eq!(days(society, &class), expected);
            idle.wealth_band = Some(band.clone());
            assert_eq!(days(society, &idle), 7);
        }
        class.wealth_band = None;
        assert_eq!(days(society, &class), 91);
    }
}

/// The money of each household, and the worth of its goods at their reference prices.
fn worth(town: &Town, filled: &Filled) -> Vec<(i64, i64)> {
    let supply = Supply::read(&town.ruleset);
    let accounts = &filled.populated.accounts;
    let households = filled.populated.population.households();
    let households = households.index().iter().map(|(&id, _)| {
        let holder = accounts.holders().handle(&Owner::Household(id)).unwrap();
        let goods = accounts.stocks(holder).map(|(good, quantity)| {
            let rule = supply.goods[usize::from(good.0)].as_ref().unwrap();
            rule.price.cost(quantity).0
        });
        let money = accounts.money(Account::Holder(holder)).unwrap();
        (money.0, goods.sum())
    });
    households.collect()
}

#[test]
fn a_household_is_worth_the_same_whatever_room_it_has() {
    for name in ["high-medieval-france", "imperial-rome"] {
        let with_stores = |alter: &dyn Fn(&mut Declarations<StoreKind>)| {
            let mut town = Town::named(name);
            // Nobody grows grain, of which a household has as much as it has room for.
            town.ruleset.mechanisms.production.crops = Declarations::default();
            alter(&mut town.ruleset.mechanisms.markets.stores);
            worth(&town, &town.fill(1).unwrap())
        };
        let with_room = |capacity| {
            with_stores(&|stores| change(stores, |store| store.capacity = Number::new(capacity)))
        };
        let as_given = with_stores(&|_| {});
        let [ample, little] = [1_000_000, 50].map(with_room);
        let none = with_stores(&|stores| *stores = Declarations::default());

        let in_goods = |worth: &[(i64, i64)]| worth.iter().map(|(_, goods)| goods).sum::<i64>();
        assert_eq!(in_goods(&none), 0);
        assert!(in_goods(&little) < in_goods(&as_given));
        assert!(in_goods(&as_given) <= in_goods(&ample));
        for (at, &(money, goods)) in ample.iter().enumerate() {
            // No two needs are filled first by the same good, so each good is rounded once.
            for (other_money, other_goods) in [as_given[at], little[at], none[at]] {
                assert_eq!(other_money + other_goods, money + goods, "{name}, {at}");
            }
        }
    }
}

#[test]
fn a_household_alone_in_a_building_uses_its_stores_unless_another_works_there() {
    let town = Town::named("high-medieval-france");
    let Filled { layers, populated } = town.fill(1).unwrap();
    let population = &populated.population;
    let resident = |home: &str| {
        let households = population.households().table();
        let mut living = households.iter().filter_map(|household| {
            let row = households.get(household)?;
            let feature = population.dwellings().table().get(row.home?)?.feature;
            let id = layers.dwellings.id(feature)?;
            (id.as_str() == home).then_some((household, row))
        });
        living.next().unwrap()
    };
    let room = |establishments: &Establishments, home: &str| {
        let parts = Owners {
            population,
            actors: &populated.actors,
            establishments,
            jobs: &populated.jobs,
            markets: &populated.markets,
            rural: &populated.rural,
            holdings: &populated.holdings,
            first_day: populated.first_day,
            settlement_kind: town.start(&layers, 1).settlement_kind,
            authored: Vec::new(),
        };
        let rooms = Rooms::read(&layers, &town.ruleset, &parts);
        let (household, mut row) = resident(home);
        let dwelling = milligrams(250);
        let room = rooms.of_household(population, household, &row, dwelling);
        row.home = None;
        let homeless = rooms.of_household(population, household, &row, dwelling);
        assert_eq!(homeless, 0);
        room / milligrams(1)
    };
    // A great house has a granary.
    let great_house = "market-east-6-building-dwelling-1";
    let establishments = &populated.establishments;
    assert_eq!(room(establishments, great_house), 250 + 22_000);

    // Somebody else's workshop there takes the granary, and the household's own does not.
    let structure = layers.physical.structures.handle("market-east-6-building");
    let (own, _) = resident(great_house);
    for (operator, expected) in [(Some(Holder::Household(own)), 22_250), (None, 250)] {
        let mut establishments = Establishments::default();
        establishments.add(EstablishmentRow {
            feature: None,
            kind: 0,
            premises: Premises::Structure(structure.unwrap()),
            operator,
        });
        assert_eq!(room(&establishments, great_house), expected);
    }

    // Neighbours in one building have only the stores of their dwellings.
    let mut dwellings: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (id, dwelling) in layers.dwellings.index().iter() {
        let (_, row) = layers.dwellings.get(dwelling).unwrap();
        dwellings.entry(row.structure).or_default().push(id);
    }
    let shared = dwellings.values().find(|homes| homes.len() > 1).unwrap();
    assert_eq!(room(establishments, shared[0].as_str()), 250);
}

#[test]
fn an_institutional_household_has_money_for_a_month_of_rations_and_no_goods() {
    // The priory's 8 men eat 800 g of rye bread a day, at 90 a kilogram. The slaves of the Roman
    // town have oil besides their bread, which would keep if they had a store.
    let expected = [
        ("high-medieval-france", Some(16_128)),
        ("imperial-rome", None),
    ];
    for (name, expected) in expected {
        let town = Town::named(name);
        let filled = town.fill(1).unwrap();
        let households = filled.populated.population.households();
        let standings = households
            .index()
            .iter()
            .map(|(_, household)| households.table().get(household).unwrap().standing);
        let worth = worth(&town, &filled);
        let institutions = standings.zip(worth);
        let institutions = institutions
            .filter(|(standing, _)| matches!(standing, Standing::Institution { .. }))
            .map(|(_, worth)| worth);
        let institutions: Vec<_> = institutions.collect();
        assert!(!institutions.is_empty());
        assert!(
            institutions
                .iter()
                .all(|&(money, goods)| money > 0 && goods == 0)
        );
        if let Some(expected) = expected {
            assert!(institutions.contains(&(expected, 0)), "{institutions:?}");
        }
    }
}

/// The names of a fund and its actor, its money and its goods.
type FundHolds = (String, i64, Vec<(Good, i64)>);

/// What each fund that has any money or goods holds.
fn funds(town: &Town, filled: &Filled) -> Vec<FundHolds> {
    let actors = &filled.populated.actors;
    let accounts = &filled.populated.accounts;
    let mut funds = Vec::new();
    for (&id, fund) in actors.funds().index().iter() {
        let row = actors.funds().table().get(fund).unwrap();
        let actor = actors.actors().table().get(row.actor).unwrap();
        let mut kinds = town.ruleset.mechanisms.actors.actors.iter();
        let kind = kinds.nth(actor.kind.into()).unwrap();
        let fund = kind.funds.iter().nth(row.position.into()).unwrap();
        let actor = filled.layers.actors.actors.id(actor.feature).unwrap();
        let holder = accounts.holders().handle(&Owner::Fund(id)).unwrap();
        let money = accounts.money(Account::Holder(holder)).unwrap().0;
        let stocks = accounts.stocks(holder);
        let stocks: Vec<_> = stocks.map(|(good, held)| (good, held.0)).collect();
        if money != 0 || !stocks.is_empty() {
            funds.push((format!("{actor}/{}", fund.id), money, stocks));
        }
    }
    funds
}

#[test]
fn a_fund_has_a_year_of_its_charges_and_its_reserve_of_goods() {
    // 48,000 a year for each of 8 people. The other funds have only shares of their receipts.
    let town = Town::named("high-medieval-france");
    let wheat = good_at(&town.ruleset, "wheat");
    let priory = (
        "priory/priory-chest".to_owned(),
        384_000,
        vec![(wheat, 4_000_000)],
    );
    assert_eq!(funds(&town, &town.fill(1).unwrap()), [priory]);

    // 121,000 a year for the hall, and 160,000 for each of 4 slaves. The chest's reserve of money,
    // the tribute and the grain bought in a shortage are left out.
    let town = Town::named("imperial-rome");
    let hall = ("augustales/cult-chest".to_owned(), 121_000, Vec::new());
    let chest = ("municipality/town-chest".to_owned(), 640_000, Vec::new());
    assert_eq!(funds(&town, &town.fill(1).unwrap()), [hall, chest]);
}

#[test]
fn a_charge_for_a_distribution_on_an_occasion_is_not_one_of_every_year() {
    let mut ruleset = Town::named("imperial-rome").ruleset;
    let year = |ruleset: &Ruleset| {
        let emperor = ruleset.mechanisms.actors.actors.get("emperor").unwrap();
        let mut funds = emperor.funds.iter();
        let fiscus = funds.find(|fund| fund.id.as_str() == "fiscus").unwrap();
        year_of_charges(ruleset, fiscus, |_| 0).unwrap().0
    };
    let without = year(&ruleset);
    assert!(without > 0);

    // The handouts are 128,000 for each of 200,000 people.
    change(&mut ruleset.mechanisms.levies.distributions, |given| {
        if given.id.as_str() == "congiarium" {
            assert!(matches!(given.open, Some(Opening::Occasion { .. })));
            given.open = None;
        }
    });
    assert_eq!(year(&ruleset) - without, 25_600_000_000);
}

#[test]
fn issue_has_enough_of_the_money_good_to_be_worth_all_the_money() {
    let mut town = Town::named("high-medieval-france");
    let without = town.fill(1).unwrap().populated.accounts;
    let stone = good_at(&town.ruleset, "building-stone");
    town.ruleset.mechanisms.money.money_good = Some(MoneyGood {
        good: id("building-stone"),
        par: Number::new(Money(7)),
    });
    let Populated {
        population,
        actors,
        rural,
        establishments,
        accounts,
        ..
    } = town.fill(1).unwrap().populated;
    let owners = owners(&population, &actors, &rural, &establishments);
    assert_eq!(accounts.check(owners), Ok(()));
    let money = accounts.money(Account::Issue).unwrap();
    assert_eq!(without.money(Account::Issue), Some(money));
    let stock = accounts.stock(Account::Issue, stone).unwrap().0;
    assert!(stock * 7 >= -money.0 && (stock - 1) * 7 < -money.0);
    let made = accounts.stock(Account::Production, stone);
    assert_eq!(made, Some(Quantity(-stock)));
    assert_eq!(without.stock(Account::Issue, stone), Some(Quantity::ZERO));
}

#[test]
fn more_than_a_run_can_count_is_refused() {
    let refusal = |what, name: &str, alter: &dyn Fn(&mut Ruleset)| {
        let mut town = Town::named("high-medieval-france");
        alter(&mut town.ruleset);
        let error = town.fill(1).err().unwrap();
        let named = error.to_string();
        assert!(
            named.ends_with(&format!("at the {what} `{name}`")),
            "{named}"
        );
        assert_eq!(error, PopulateError::TooMuch { what, id: id(name) });
    };
    // The needs of one household.
    refusal("class", "labourers", &|ruleset| {
        change(&mut ruleset.mechanisms.society.classes, |class| {
            if class.id.as_str() != "labourers" {
                return;
            }
            let ladder = class.ladder.as_mut().unwrap();
            change(&mut ladder.rungs, |rung| {
                if let Want::Need { quantity, .. } = &mut rung.want {
                    *quantity = Number::new(Quantity::MAX);
                }
            });
        });
    });
    // The teams of the farmers together.
    refusal("class", "substantial-peasants", &|ruleset| {
        change(&mut ruleset.mechanisms.production.crops, |crop| {
            change(&mut crop.tasks, |task| {
                for capital in &mut task.capital {
                    capital.quantity = Number::new(Quantity::MAX);
                }
            });
        });
    });
    // The reserves of the two lordships together.
    refusal("fund", "lordship-chest", &|ruleset| {
        change(&mut ruleset.mechanisms.actors.actors, |kind| {
            if kind.id.as_str() == "lordship" {
                change(&mut kind.funds, |fund| {
                    let target = Reserve::Stock {
                        good: id("barley"),
                        quantity: Number::new(Quantity::MAX),
                    };
                    fund.surplus = vec![SurplusStep::Reserve { target }];
                });
            }
        });
    });
    // The charges of one fund.
    refusal("fund", "priory-chest", &|ruleset| {
        change(&mut ruleset.mechanisms.actors.actors, |kind| {
            change(&mut kind.funds, |fund| {
                change(&mut fund.charges, |charge| {
                    if let ChargeAmount::Head { money } = &mut charge.amount {
                        *money = Number::new(Money::MAX);
                    }
                });
            });
        });
    });
    // The inputs of one establishment.
    refusal("kind of establishment", "bakery", &|ruleset| {
        change(&mut ruleset.mechanisms.production.recipes, |recipe| {
            if recipe.id.as_str() == "bake-rye" {
                recipe.inputs[0].quantity = Number::new(Quantity::MAX);
            }
        });
    });
}
