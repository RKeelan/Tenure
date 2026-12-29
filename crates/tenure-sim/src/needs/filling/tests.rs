//! Tests of filling needs from a store, against figures worked by hand from the two rulesets.

use std::path::Path;

use super::*;
use crate::fixtures::change;
use crate::needs::{Diet, NeedRules, position};

const FRANCE: &str = "high-medieval-france";
const ROME: &str = "imperial-rome";

/// What ten men consume, in thousandths of what one does.
const TEN_MEN: u64 = 10_000;

/// A ruleset, with what is read from it.
struct Rules {
    ruleset: Ruleset,
    needs: NeedRules,
    stores: Stores,
}

impl Rules {
    fn read(name: &str) -> Self {
        let rulesets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rulesets");
        let ruleset = Ruleset::read_dir(&rulesets.join(name)).unwrap();
        Self {
            needs: NeedRules::read(&ruleset),
            stores: Stores::read(&ruleset),
            ruleset,
        }
    }

    fn goods(&self, goods: &[(&str, i64)]) -> Goods {
        let goods = goods.iter().map(|&(name, quantity)| {
            let id = Id::new(name).unwrap();
            (good_position(&self.ruleset, &id), quantity)
        });
        goods.collect()
    }

    /// What people of a class who consume `equivalents` need in a day.
    fn needs_of(&self, class: &str, equivalents: u64) -> Vec<DailyNeed<'_>> {
        let classes = &self.ruleset.mechanisms.society.classes;
        let class = position(classes, &Id::new(class).unwrap());
        let diet = Diet {
            class: u8::try_from(class).unwrap(),
            grade: None,
            head: [0; MAX_DIMENSIONS],
        };
        let mut needs = Vec::new();
        self.needs.of_diet(&diet, equivalents, &mut needs);
        needs
    }

    /// What is taken from `store` for those with these needs in all of `days`, and what is left.
    fn fill(&self, needs: &[Vec<DailyNeed<'_>>], days: &[AlikeDays], store: Goods) -> [Goods; 2] {
        self.fill_keeping(&Goods::new(), needs, days, store)
    }

    /// What is [taken](Self::fill) if so much of the store is `kept` until nothing else fills a
    /// need.
    fn fill_keeping(
        &self,
        kept: &Goods,
        needs: &[Vec<DailyNeed<'_>>],
        days: &[AlikeDays],
        store: Goods,
    ) -> [Goods; 2] {
        let mut store = store;
        let claimants = needs.iter().flat_map(|needs| {
            days.iter().map(|days| Claimant {
                needs,
                head: [0; MAX_DIMENSIONS],
                days,
            })
        });
        let claimants: Vec<_> = claimants.collect();
        let used = all_used(&self.stores.fill(&mut store, kept, &claimants));
        [used, store]
    }
}

/// Four weeks on which no mark falls.
fn month() -> [AlikeDays; 1] {
    [AlikeDays {
        days: 28,
        marks: BTreeSet::new(),
    }]
}

#[test]
fn a_need_is_filled_from_the_goods_in_order_until_it_is_met() {
    let france = Rules::read(FRANCE);
    let needs = [france.needs_of("smallholders", TEN_MEN)];
    // They eat the equal of 7.2 kg of grain a day, and burn 12 kg of wood.
    let store = [("rye", 500_000), ("wheat", 500_000), ("firewood", 100_000)];
    let [used, left] = france.fill(&needs, &month(), france.goods(&store));
    let expected = [("rye", 201_600), ("firewood", 100_000)];
    assert_eq!(used, france.goods(&expected));
    let expected = [("rye", 500_000 - 201_600), ("wheat", 500_000)];
    assert_eq!(left, france.goods(&expected));

    // What there is of grain and bread is 159 kg, or less than they need.
    let store = [("rye", 100_000), ("wheat", 50_000), ("wheat-bread", 10_000)];
    let store = france.goods(&store);
    let [used, left] = france.fill(&needs, &month(), store.clone());
    assert_eq!(used, store);
    assert!(left.is_empty());
}

#[test]
fn bread_counts_as_held_if_there_is_grain_to_bake_it_from() {
    let france = Rules::read(FRANCE);
    let needs = [france.needs_of("labourers", TEN_MEN)];
    // The bread fills 10 kg of the 201.6 kg that they need.
    let store = [("rye-bread", 11_050), ("rye", 500_000), ("wheat", 500_000)];
    let [used, _] = france.fill(&needs, &month(), france.goods(&store));
    let expected = [("rye-bread", 11_050), ("rye", 191_600)];
    assert_eq!(used, france.goods(&expected));

    // The Roman smallholder bakes at home, and the labourers of a village do as well.
    let rome = Rules::read(ROME);
    let needs = [rome.needs_of("labourers", TEN_MEN)];
    let [used, _] = rome.fill(&needs, &month(), rome.goods(&[("wheat", 500_000)]));
    assert_eq!(used, rome.goods(&[("wheat", 182_000)]));
}

#[test]
fn those_who_ask_for_a_short_good_have_it_in_proportion() {
    let france = Rules::read(FRANCE);
    let needs = [
        france.needs_of("smallholders", TEN_MEN),
        france.needs_of("labourers", 3 * TEN_MEN),
    ];
    // The labourers would bake their rye. Each group makes up what it lacks with wheat.
    let store = france.goods(&[("rye", 400_000), ("wheat", 1_000_000)]);
    let [used, _] = france.fill(&needs, &month(), store);
    let expected = france.goods(&[("rye", 400_000), ("wheat", 806_400 - 400_000)]);
    assert_eq!(used, expected);
}

#[test]
fn an_earlier_need_of_anybody_is_met_before_a_later_one() {
    let rome = Rules::read(ROME);
    let needs = [
        rome.needs_of("smallholders", TEN_MEN),
        rome.needs_of("destitute", TEN_MEN),
    ];
    // Salt fish is a relish for both, of 30.24 and 32.2 kg. The smallholders also need 1.96 kg of
    // it for itself.
    for (held, used_up) in [(20_000, 20_000), (63_000, 63_000), (70_000, 64_400)] {
        let store = rome.goods(&[("salt-fish", held)]);
        let [used, _] = rome.fill(&needs, &month(), store);
        assert_eq!(used, rome.goods(&[("salt-fish", used_up)]));
    }
    // With other relish for all, only that need takes salt fish.
    let store = rome.goods(&[("cheese", 100_000), ("salt-fish", 70_000)]);
    let [used, _] = rome.fill(&needs, &month(), store);
    let expected = rome.goods(&[("cheese", 62_440), ("salt-fish", 1960)]);
    assert_eq!(used, expected);
}

#[test]
fn days_differ_by_the_marks_that_fall_on_them() {
    let france = Rules::read(FRANCE);
    // The four weeks from 5 January 1970 have four Fridays and no other day without meat.
    let days = AlikeDays::read(&france.ruleset, None, &france.needs.marks(), 4, 28);
    let numbers: Vec<_> = days.iter().map(|alike| alike.days).collect();
    assert_eq!(numbers, [24, 4]);
    let marks = &france.ruleset.mechanisms.time.calendar.marks;
    let friday = position(marks, &Id::new("friday").unwrap());
    let on_friday: Vec<_> = days.iter().map(|alike| alike.has(friday)).collect();
    assert_eq!(on_friday, [false, true]);

    // They have 650 g of relish a day. Pulses fill as much as meat with 45% of its mass.
    let needs = [france.needs_of("smallholders", TEN_MEN)];
    let store = france.goods(&[("meat", 100_000), ("pulses", 100_000)]);
    let [used, _] = france.fill(&needs, &days, store);
    let expected = france.goods(&[("meat", 15_600), ("pulses", 1170)]);
    assert_eq!(used, expected);
}

#[test]
fn a_mark_of_a_kind_of_settlement_falls_only_there() {
    let mut france = Rules::read(FRANCE);
    let [town, village] = ["town", "village"].map(|kind| Id::new(kind).unwrap());
    change(&mut france.ruleset.mechanisms.time.calendar.marks, |mark| {
        if mark.id.as_str() == "friday" {
            mark.settlement_kinds = vec![town.clone()];
        }
    });
    let marks = france.needs.marks();
    let numbers = |kind| {
        let days = AlikeDays::read(&france.ruleset, kind, &marks, 4, 28);
        days.iter().map(|alike| alike.days).collect::<Vec<_>>()
    };
    assert_eq!(numbers(Some(&town)), [24, 4]);
    assert_eq!(numbers(Some(&village)), [28]);
    assert_eq!(numbers(None), [28]);
}

#[test]
fn each_need_says_what_was_used_for_it_and_what_is_left_of_it() {
    let france = Rules::read(FRANCE);
    let all = france.needs_of("smallholders", TEN_MEN);
    let feast = DailyNeed {
        marks: &[7],
        ..all[0]
    };
    // They need the equal of 201.6 kg of grain, and as much again. The third need is of a day that
    // does not come.
    let needs = [all[0], all[0], feast];
    let [days] = month();
    let claimant = Claimant {
        needs: &needs,
        head: [0; MAX_DIMENSIONS],
        days: &days,
    };
    let mut store = france.goods(&[("rye", 300_000)]);
    let met = france.stores.fill(&mut store, &Goods::new(), &[claimant]);
    let of = |used, left| Met {
        used: france.goods(&[("rye", used)]),
        left: Amount(left),
    };
    let expected = [of(201_600, 0), of(98_400, 103_200_000), Met::default()];
    assert_eq!(met, [expected]);
    assert!(store.is_empty());
}

#[test]
fn what_is_kept_back_fills_a_need_that_nothing_else_does() {
    let france = Rules::read(FRANCE);
    let needs = [france.needs_of("smallholders", TEN_MEN)];
    let seed = france.goods(&[("rye", 290_000)]);
    // They need 201.6 kg of grain, and rye is what they prefer.
    let used = |goods: &[(&str, i64)]| {
        let [used, _] = france.fill_keeping(&seed, &needs, &month(), france.goods(goods));
        used
    };
    assert_eq!(
        used(&[("rye", 300_000), ("wheat", 500_000)]),
        france.goods(&[("rye", 10_000), ("wheat", 191_600)])
    );
    assert_eq!(
        used(&[("rye", 300_000), ("wheat", 40_000)]),
        france.goods(&[("rye", 161_600), ("wheat", 40_000)])
    );
    // There is less than would be kept.
    let rye = [("rye", 5000)];
    assert_eq!(used(&rye), france.goods(&rye));
}

#[test]
fn what_is_kept_back_waits_for_every_need() {
    let france = Rules::read(FRANCE);
    let grain = france.needs_of("smallholders", TEN_MEN)[0];
    let [days] = month();
    let claimant = Claimant {
        needs: &[grain, grain],
        head: [0; MAX_DIMENSIONS],
        days: &days,
    };
    let mut store = france.goods(&[("rye", 300_000), ("wheat", 300_000)]);
    let seed = france.goods(&[("rye", 290_000)]);
    let met = france.stores.fill(&mut store, &seed, &[claimant]);
    let of = |rye, wheat| Met {
        used: france.goods(&[("rye", rye), ("wheat", wheat)]),
        left: Amount(0),
    };
    // The first need leaves 108.4 kg of the wheat for the second.
    assert_eq!(met, [[of(10_000, 191_600), of(93_200, 108_400)]]);
    assert_eq!(store, france.goods(&[("rye", 300_000 - 103_200)]));
}

#[test]
fn a_need_of_some_days_is_only_asked_for_on_them() {
    let france = Rules::read(FRANCE);
    let all = france.needs_of("smallholders", TEN_MEN);
    let marked = DailyNeed {
        marks: &[7],
        ..all[0]
    };
    let feast = AlikeDays {
        days: 2,
        marks: BTreeSet::from([7]),
    };
    let [ordinary] = month();
    let store = france.goods(&[("rye", 100_000)]);
    let [used, _] = france.fill(&[vec![marked]], &[ordinary, feast], store);
    assert_eq!(used, france.goods(&[("rye", 14_400)]));
}

#[test]
fn a_store_without_anything_gives_nothing() {
    let france = Rules::read(FRANCE);
    let needs = [france.needs_of("smallholders", TEN_MEN)];
    let [used, left] = france.fill(&needs, &month(), france.goods(&[("rye", 0)]));
    assert!(used.is_empty() && left.is_empty());
    let [used, _] = france.fill(&[], &month(), france.goods(&[("rye", 5)]));
    assert!(used.is_empty());
}

#[test]
fn needs_too_large_to_count_take_no_more_than_there_is() {
    let france = Rules::read(FRANCE);
    let needs = [
        france.needs_of("smallholders", u64::MAX),
        france.needs_of("substantial-peasants", u64::MAX),
    ];
    let store = france.goods(&[("rye", i64::MAX), ("firewood", 7)]);
    let [used, left] = france.fill(&needs, &month(), store);
    let firewood = france.goods(&[("firewood", 7)]);
    assert!(firewood.iter().all(|(good, held)| used[good] == *held));
    for (good, held) in france.goods(&[("rye", i64::MAX)]) {
        let left = left.get(&good).copied().unwrap_or(0);
        assert_eq!(used[&good] + left, held);
    }
}
