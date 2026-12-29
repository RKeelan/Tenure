//! Tests of the demand with which a run starts, against sums worked by hand.

use std::collections::BTreeSet;

use tenure_core::document::Id;
use tenure_core::layers::actors::Sex;
use tenure_core::layers::establishments::Premises;
use tenure_core::table::Handle;
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::establishments::EstablishmentRow;
use crate::fixtures::town_run;
use crate::markets::MarketRow;
use crate::populate::opening::tests::class_at;
use crate::populate::tests::Town;
use crate::population::{PersonRow, Relation, Standing};
use crate::snapshot::features_in_order;
use crate::step::Run;

/// Goods of the fixtures' ruleset.
const WHEAT: Good = Good(0);
const WINE: Good = Good(4);
const BACON: Good = Good(7);
const HERRING: Good = Good(8);
const PLOUGH: Good = Good(10);
const FLOUR: Good = Good(19);

/// Its forms of market. The market place sells grain and victuals, and the shop victuals and wares.
const MARKET_PLACE: u8 = 0;
const SHOP: u8 = 1;

#[test]
fn a_rate_is_rounded_up_once_for_all_the_weeks() {
    let rate = Rate {
        weekly: 13 * MILLIONTHS / 2,
        yearly: 100,
    };
    // Six and a half a week and 100 a year come to 8.42 a week: 16.84, 25.25 and 33.67 in two
    // weeks to four.
    let sought = rate.sought().unwrap();
    assert_eq!(sought.before, [9, 8, 9, 8].map(Quantity));
    assert_eq!(sought.week, Quantity::ZERO);
    let once = Rate {
        yearly: 1,
        ..Rate::default()
    };
    assert_eq!(once.sought().unwrap().before, [1, 0, 0, 0].map(Quantity));
}

#[test]
fn a_rate_that_is_too_much_to_count_is_refused() {
    let most = u128::from(Quantity::MAX.0.unsigned_abs());
    let rate = |weekly, yearly| Rate { weekly, yearly };
    assert_eq!(
        rate(most * MILLIONTHS, 0).sought().unwrap().before,
        [Quantity::MAX; crate::markets::demand::WEEKS]
    );
    for (weekly, yearly) in [(most * MILLIONTHS + 1, 0), (u128::MAX, 0), (0, u128::MAX)] {
        assert_eq!(rate(weekly, yearly).sought(), None);
    }
}

/// The demand with which `run` would start, where the establishments use `inputs`.
fn demand_of(run: &Run, inputs: &[Bought]) -> MarketDemand {
    let owners = Owners {
        population: &run.population,
        actors: &run.actors,
        establishments: &run.establishments,
        jobs: &run.jobs,
        markets: &run.markets,
        rural: &run.rural,
        holdings: &run.holdings,
        first_day: 0,
        settlement_kind: &Id::new("commune").unwrap(),
        authored: Vec::new(),
    };
    opening_demand(&run.place, &run.ruleset, &owners, inputs).unwrap()
}

/// Adds a man by himself, who lives in the first dwelling of the town if he has a home.
fn add_man(run: &mut Run, class: &str, has_home: bool) {
    let standing = Standing::Ordinary {
        class: class_at(&run.ruleset, class),
        grade: None,
    };
    let household = run.population.add_household(standing);
    let man = PersonRow {
        born: -30 * 366,
        sex: Sex::Male,
        relation: Relation::Head,
        statuses: [0; 6],
        occupation: None,
        kept_by: None,
    };
    run.population.add_person(household, man).unwrap();
    if has_home {
        let dwelling = features_in_order(&run.place.dwellings)[0];
        let home = run.population.add_dwelling(dwelling);
        run.population.set_home(household, Some(home)).unwrap();
    }
}

/// The building of the first dwelling, and another.
fn home_and_another(run: &Run) -> [Handle<tenure_core::layers::structures::Structure>; 2] {
    let dwelling = features_in_order(&run.place.dwellings)[0];
    let (_, dwelling) = run.place.dwellings.get(dwelling).unwrap();
    let structures = features_in_order(&run.place.physical.structures);
    let mut others = structures
        .into_iter()
        .filter(|&other| other != dwelling.structure);
    [dwelling.structure, others.next().unwrap()]
}

/// What was sought over the weeks at each market, by its place among them and the good.
fn totals(run: &Run, demand: &MarketDemand) -> Vec<(usize, Good, i64)> {
    let markets: Vec<_> = run.markets.markets().index().iter().collect();
    let rows = demand.iter().map(|(market, good, sought)| {
        let at = markets.iter().position(|(id, _)| **id == market);
        let total = sought.before.iter().map(|week| week.0).sum();
        (at.unwrap(), good, total)
    });
    rows.collect()
}

#[test]
fn a_household_seeks_the_goods_that_it_prefers_and_those_of_its_ladder_at_its_markets() {
    let mut run = town_run();
    let [home, other] = home_and_another(&run);
    for (structure, form) in [(other, SHOP), (home, SHOP), (home, MARKET_PLACE)] {
        run.markets.add(MarketRow { structure, form });
    }
    // Both take 0.8 kg of wheat a day. A notable has 0.3 kg of relish, and one of the great 0.4 kg,
    // of which a kilogram is four herrings: 33.6 and 44.8 in four weeks.
    add_man(&mut run, "notable", true);
    let demand = demand_of(&run, &[]);
    // The notable takes a plough a year, which is less than one in four weeks.
    let own = [(1, HERRING, 34), (1, PLOUGH, 1), (2, WHEAT, 4 * 5600)];
    assert_eq!(totals(&run, &demand), own);

    // Somebody without a home buys at the first market that sells the good. One of the great takes
    // 1,072 litres of wine a year and 20 kg of bacon, of which 82,235.6 and 1534.2 thousandths come
    // to 28 days.
    add_man(&mut run, "great", false);
    let demand = demand_of(&run, &[]);
    let both = [
        (0, WINE, 82_236),
        (0, BACON, 1535),
        (0, HERRING, 45),
        (1, HERRING, 34),
        (1, PLOUGH, 1),
        (2, WHEAT, 8 * 5600),
    ];
    assert_eq!(totals(&run, &demand), both);
}

#[test]
fn establishments_seek_their_inputs_where_they_are() {
    let mut run = town_run();
    let [home, other] = home_and_another(&run);
    for structure in [other, home] {
        run.markets.add(MarketRow {
            structure,
            form: SHOP,
        });
    }
    let bakeries = [home, home, other].map(|structure| {
        let bakery = run.establishments.add(EstablishmentRow {
            feature: None,
            kind: 0,
            premises: Premises::Structure(structure),
            operator: None,
        });
        *run.establishments.establishments().id(bakery).unwrap()
    });
    let bought = |bakery: usize, good, parts| Bought {
        establishment: bakeries[bakery],
        good,
        parts,
    };
    // The first two use half a thousandth of a kilogram a week each. No market sells wheat.
    let inputs = [
        bought(0, FLOUR, BATCH / 2),
        bought(1, FLOUR, BATCH / 2),
        bought(2, FLOUR, 7 * BATCH),
        bought(2, WHEAT, BATCH),
    ];
    let demand = demand_of(&run, &inputs);
    assert_eq!(totals(&run, &demand), [(0, FLOUR, 28), (1, FLOUR, 4)]);
}

#[test]
fn a_reference_town_starts_with_demand_for_its_ovens_and_its_tables() {
    for town in CHECKED_IN {
        let town = Town::new(town);
        let filled = town.fill(1).unwrap();
        let populated = &filled.populated;
        let sought: BTreeSet<_> = populated
            .market_demand
            .iter()
            .map(|(_, good, sought)| {
                assert_eq!(sought.week, Quantity::ZERO);
                assert!(sought.usual(1) > 0);
                good
            })
            .collect();
        let goods = town.ruleset.mechanisms.goods.goods.iter().zip(0..);
        let names = goods.filter(|(_, at)| sought.contains(&Good(*at)));
        let names: Vec<_> = names.map(|(good, _)| good.id.as_str()).collect();
        for good in ["firewood", "salt"] {
            assert!(names.contains(&good), "no {good} among {names:?}");
        }
    }
}
