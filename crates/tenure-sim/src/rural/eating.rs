//! What the people and the animals of the rural units eat, for 28 days at a time.
//!
//! "Eating in a rural unit" in `docs/specs/population.md` specifies the rules.

use std::collections::BTreeMap;

use tenure_core::fixed::Quantity;
use tenure_core::table::Handle;

use super::crops::{Seeds, areas, worked_by_city};
use super::needs::{Diets, Masters, feed};
use super::produce::Conversion;
use super::{RuralUnit, RuralUnitId, RuralUnits};
use crate::accounts::{Account, AccountError, Amount, Category, Good, Owner};
use crate::herds::feeding::Fodder;
use crate::holdings::Holdings;
use crate::needs::filling::{AlikeDays, Goods, Stores};
use crate::population::Household;
use crate::span::Span;
use crate::step::{Rows, Run};

/// What the monthly work of the rural units reads of the holdings of their land. It follows from
/// the rest of the run.
#[derive(Debug, Default)]
pub(crate) struct Tillage {
    masters: Masters,
    /// The square metres of each kind of land that the people of each unit work, by the position
    /// of the kind among the ruleset's.
    fields: BTreeMap<Handle<RuralUnit>, BTreeMap<u8, u64>>,
    /// The same for each household of the city that works land.
    own_fields: BTreeMap<Handle<Household>, BTreeMap<u8, u64>>,
}

impl Tillage {
    /// Reads it from the units of a run and its holdings.
    pub(crate) fn read(rural: &RuralUnits, holdings: &Holdings) -> Self {
        let units = rural.worked_by_units(holdings).into_iter();
        let fields = units.map(|(unit, land)| (unit, areas(&land)));
        Self {
            masters: Masters::read(rural, holdings),
            fields: fields.collect(),
            own_fields: worked_by_city(rural, holdings),
        }
    }

    /// The square metres of each kind of land that a household of the city works, or `None` if it
    /// works none.
    pub(crate) fn of_household(&self, household: Handle<Household>) -> Option<&BTreeMap<u8, u64>> {
        self.own_fields.get(&household)
    }
}

/// The days for which a unit eats on `day`, if it does: those until its next monthly work. Every
/// unit eats on day 0.
fn days_eaten(unit: RuralUnitId, day: u32) -> Option<u32> {
    let month = Span::Month.days();
    if Span::Month.is_due(unit, day) {
        return Some(month);
    }
    let turn = u32::try_from(unit.get() % u64::from(month)).expect("it is less than a month");
    (day == 0).then_some(turn)
}

/// Takes from the store of each rural unit whose monthly work is due what its people and then its
/// animals eat until the next, as far as the store goes.
pub(crate) fn eat(run: &mut Run, day: u32, rows: &mut Rows) {
    let units = run.rural.units();
    rows.add(units.len());
    let due = units.index().iter();
    let due = due.filter_map(|(&id, unit)| Some((id, unit, days_eaten(id, day)?)));
    let due: Vec<_> = due.collect();
    if due.is_empty() {
        return;
    }
    let date = run.first_day + i64::from(day);
    let Run {
        ruleset,
        need_rules,
        rural,
        population,
        herds,
        tillage,
        accounts,
        ..
    } = run;
    let stores = Stores::read(ruleset);
    let diets = Diets::read(ruleset, need_rules);
    let fodder = Fodder::read(ruleset);
    let seeds = Seeds::read(ruleset, date);
    let conversions = Conversion::read_all(ruleset);
    let marks = [need_rules.marks(), fodder.marks()];
    // The days of the people and those of the animals, by the number of days.
    let mut alike = BTreeMap::new();
    for (id, unit, days) in due {
        let [of_people, of_animals] = alike.entry(days).or_insert_with(|| {
            let marks = marks.each_ref();
            marks.map(|marks| AlikeDays::read(ruleset, None, marks, date, days))
        });
        let holder = accounts.holders().handle(&Owner::RuralUnit(id));
        let holder = holder.expect("every rural unit has an account");
        let stocks = accounts.stocks(holder);
        let held: Goods = stocks.map(|(good, held)| (good.0, held.0)).collect();
        let people = rural.people_of(unit);
        let people = people.map(|people| 1 + rural.bands_of(&people).count());
        rows.add(rural.households_of(unit).count() + people.sum::<usize>());
        rows.add(held.len() + herds.number_in(id));

        let fields = tillage.fields.get(&unit);
        let seed = |store: &Goods| {
            fields.map_or_else(Goods::new, |fields| seeds.kept(fields, &conversions, store))
        };
        let mut store = held.clone();
        let kept = seed(&store);
        let eaters = diets.of_unit(rural, population, &tillage.masters, unit);
        feed(need_rules, &stores, &eaters, of_people, &mut store, &kept);
        // The people may have eaten some of it.
        let kept = seed(&store);
        for (good, kept) in &kept {
            store.entry(*good).and_modify(|held| *held -= kept);
        }
        fodder.feed(&stores, herds, id, of_animals, &mut store);
        for (good, kept) in kept {
            *store.entry(good).or_default() += kept;
        }

        for (good, held) in held {
            let used = held - store.get(&good).copied().unwrap_or(0);
            let amount = Amount::Goods(Good(good), Quantity(used));
            let (from, to) = (Account::Holder(holder), Account::Consumption);
            let eaten = accounts.transfer(from, to, amount, Category::Consumption);
            // What the totals of the period have no room for stays in the store.
            assert!(
                matches!(eaten, Ok(()) | Err(AccountError::Overflow)),
                "{eaten:?}"
            );
        }
    }
}

#[cfg(test)]
mod tests;
