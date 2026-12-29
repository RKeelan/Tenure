//! The working capital of the establishments, as "The surplus of an establishment" in
//! `docs/specs/economy.md` specifies.
//!
//! What a week costs is added up by `Week`, both here and for what the establishments
//! [start with](crate::populate::populate).

use std::collections::BTreeMap;
use std::sync::Arc;

use tenure_core::document::Id;
use tenure_core::fixed::{Money, Price, Quantity};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::obligation::Denomination;
use tenure_core::ruleset::work::{Keep, Period, TermOfHire};
use tenure_core::table::Handle;

use super::asked::{Asked, Selling};
use super::plan::{Hire, Plan, Recipe, rate_of};
use super::{WHOLE_BATCH, plan_of, reference_prices, settlement_kind};
use crate::accounts::{Account, Asset, Good, Owner};
use crate::debts::{Cause, Party};
use crate::establishments::{Establishment, EstablishmentId};
use crate::hours::falls_on;
use crate::population::Position;
use crate::span::Span;
use crate::step::{Rows, Run};

/// The days of a week. All of them are worked.
pub(crate) const DAYS_IN_WEEK: u32 = Span::Week.days();

/// The parts of a batch in which the work of a week is counted until it comes to whole batches.
/// Every amount that is not whole is rounded up.
pub(crate) const BATCH: u128 = WHOLE_BATCH as u128;

/// The part of its share that an establishment has time to make: the time that there is, over the
/// time that the share would take, or 1 if there is enough.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scale {
    time: u128,
    wanted: u128,
}

impl Scale {
    pub(crate) const FULL: Self = Self { time: 1, wanted: 1 };

    /// The less of this part and that for which there is `time`, if the whole share would take the
    /// time `wanted`. It is `None` if that is too much to count.
    pub(crate) fn within(self, time: u128, wanted: u128) -> Option<Self> {
        let is_less = time.checked_mul(self.wanted)? < self.time.checked_mul(wanted)?;
        Some(if is_less { Self { time, wanted } } else { self })
    }

    /// This part of so many parts of a batch, rounded up, or `None` if it is too much to count.
    pub(crate) fn of(self, parts: u128) -> Option<u128> {
        Some(parts.checked_mul(self.time)?.div_ceil(self.wanted))
    }
}

/// What a term of hire pays, in base units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wage {
    /// For each day.
    Day(u128),
    /// For each batch.
    Batch(u128),
}

impl Wage {
    /// What a term pays by its first rate for the kind of settlement that is for no season or for
    /// one that `falls`, or `None` if it pays no money. Those who live with their employer are not
    /// paid.
    pub(crate) fn read(
        term: &TermOfHire,
        settlement_kind: Option<&Id>,
        falls: impl Fn(&Id) -> bool,
    ) -> Option<Self> {
        let is_money = term.pay.as_ref()?.terms.denomination == (Denomination::Money {});
        if !is_money || term.keep == Some(Keep::Resident) {
            return None;
        }
        let amount = rate_of(term, settlement_kind, falls)?;
        let amount = amount.unsigned_abs().into();
        Some(match term.period {
            Period::Piece {} => Self::Batch(amount),
            Period::Day {} | Period::Term { .. } | Period::Retained { .. } => Self::Day(amount),
        })
    }
}

/// What an establishment uses and pays in a week.
///
/// What is added to it gives `None` if the sum would be too much to count.
#[derive(Debug, Default)]
pub(crate) struct Week {
    /// How much it uses of each good.
    inputs: BTreeMap<Good, u128>,
    /// The wages, in base units.
    wages: u128,
}

impl Week {
    /// Adds what some batches use of a good, each of them `quantity`.
    pub(crate) fn add_input(&mut self, good: Good, quantity: u128, batches: u128) -> Option<()> {
        let sum = self.inputs.entry(good).or_default();
        *sum = sum.checked_add(batches.checked_mul(quantity)?)?;
        Some(())
    }

    /// Adds the wage of one of the `hands` of an occupation, for all the days of the week or for an
    /// equal part of the `batches` that take the occupation.
    pub(crate) fn add_wage(&mut self, wage: Wage, batches: u128, hands: u32) -> Option<()> {
        let wage = match wage {
            Wage::Day(wage) => wage * u128::from(DAYS_IN_WEEK),
            Wage::Batch(wage) => batches.checked_mul(wage)?.div_ceil(hands.into()),
        };
        self.wages = self.wages.checked_add(wage)?;
        Some(())
    }

    /// The goods that it uses, in their order, with how much of each.
    pub(crate) fn inputs(&self) -> impl Iterator<Item = (Good, u128)> {
        self.inputs
            .iter()
            .map(|(&good, &quantity)| (good, quantity))
    }

    /// The money that so many weeks take at the `price` of each good, beside what is `stored` of
    /// it, or `None` if that is too much to count.
    ///
    /// What is not in store costs so many whole weeks, each rounded as the first is, and a part of
    /// one.
    pub(crate) fn money(
        &self,
        weeks: u32,
        price: impl Fn(Good) -> Price,
        stored: impl Fn(Good) -> u128,
    ) -> Option<u128> {
        let weeks = u128::from(weeks);
        let mut money = self.wages.checked_mul(weeks)?;
        for (good, week) in self.inputs().filter(|&(_, week)| week > 0) {
            let lacking = week.checked_mul(weeks)?.saturating_sub(stored(good));
            let cost = |quantity| {
                let quantity = Quantity(i64::try_from(quantity).ok()?);
                let cost = price(good).checked_cost(quantity)?;
                Some(u128::from(cost.0.unsigned_abs()))
            };
            let whole = cost(week)?.checked_mul(lacking / week)?;
            money = money
                .checked_add(whole)?
                .checked_add(cost(lacking % week)?)?;
        }
        Some(money)
    }
}

/// The money that each establishment whose weekly work is on `day` has beyond its working capital
/// and the wages that it owes, in the order of their identifiers. It is negative for one that has
/// too little. Those that nobody runs are left out.
///
/// An amount that is too large to count is taken as the most that there can be of money.
pub fn surpluses(run: &mut Run, day: u32, rows: &mut Rows) -> Vec<(EstablishmentId, Money)> {
    let ruleset = Arc::clone(&run.ruleset);
    let prices = reference_prices(&ruleset);
    let plan = plan_of(run, &ruleset, day, &prices);
    let selling = Selling::of_run(run);
    let costs = Costs {
        run,
        wages: wages(run, &ruleset, day),
        asked: Asked::of_week(run, &selling, &plan, rows),
        selling: &selling,
        plan: &plan,
        prices: &prices,
    };
    let establishments = run.establishments.establishments();
    let columns = establishments.table().columns();
    let rows_of = establishments.index().iter();
    let due = rows_of.filter(|&(&id, establishment)| {
        Span::Week.is_due(id, day) && columns.operator[establishment.slot()].is_some()
    });
    let surpluses = due.map(|(&id, establishment)| {
        rows.add(1 + run.jobs.group(establishment).len());
        (id, costs.surplus(id, establishment))
    });
    let surpluses = surpluses.collect();
    run.selling = Some(selling);
    surpluses
}

/// The money that a day of each term of hire of the ruleset, or a batch, costs on `day`, in the
/// order of their positions in a run. Those of the bonds come first and cost none.
fn wages(run: &Run, ruleset: &Ruleset, day: u32) -> Vec<Option<Wage>> {
    let kind = settlement_kind(ruleset, run.settlement_kind);
    let date = run.first_day + i64::from(day);
    let falls = |mark: &Id| falls_on(ruleset, kind, mark, date) == Some(true);
    let mechanisms = &ruleset.mechanisms;
    let bonds = mechanisms.society.bonds.iter().map(|_| None);
    let terms = mechanisms.work.terms_of_hire.iter();
    let terms = terms.map(|term| Wage::read(term, kind, falls));
    bonds.chain(terms).collect()
}

/// What the working capital of every establishment is worked out from on a day.
struct Costs<'a> {
    run: &'a Run,
    plan: &'a Plan<'a>,
    /// What a day or a batch costs by each term of hire, by their positions.
    wages: Vec<Option<Wage>>,
    /// The share that each maker has of the usual demand of a week.
    asked: Asked<'a>,
    selling: &'a Selling,
    /// The price of each good.
    prices: &'a [Price],
}

/// The people of an occupation at an establishment, but for those on a retainer.
#[derive(Clone, Copy, Debug, Default)]
struct Hands {
    count: u32,
    /// The minutes a day that they can work.
    minutes: u32,
}

impl Costs<'_> {
    /// What an establishment has beyond its working capital and the wages that it owes.
    fn surplus(&self, id: EstablishmentId, establishment: Handle<Establishment>) -> Money {
        let run = self.run;
        let owner = Owner::Establishment(id);
        let account = run.accounts.holders().handle(&owner);
        let account = Account::Holder(account.expect("every establishment has an account"));
        let money = run.accounts.money(account).expect("the account is open");
        let owed = run.debts.of(Party::Holder(owner)).iter();
        let wages = owed.filter(|debt| debt.key.cause == Cause::Wage);
        let wages = wages.filter(|debt| debt.key.asset == Asset::Money);
        let wages: i128 = wages.map(|debt| i128::from(debt.amount)).sum();

        let slot = establishment.slot();
        let columns = run.establishments.establishments().table().columns();
        let kinds = &run.ruleset.mechanisms.work.establishments;
        let kind = kinds.iter().nth(columns.kind[slot].into());
        let weeks = &kind.expect("a position is that of a kind").working_capital;
        let stored = |good| {
            let stock = run.accounts.stock(account, good);
            u128::from(stock.expect("the account is open").0.unsigned_abs())
        };
        let price = |good: Good| self.prices[usize::from(good.0)];
        let week = self.week(establishment);
        let capital = week.and_then(|week| week.money(weeks.get(), price, stored));
        let capital = capital.and_then(|money| i64::try_from(money).ok());
        let capital = i128::from(capital.unwrap_or(i64::MAX));
        let surplus = i128::from(money.0) - wages - capital;
        Money(i64::try_from(surplus).unwrap_or(-i64::MAX))
    }

    /// What an establishment uses and pays in a week in which it makes its share of the usual
    /// demand, or as much of it as its hands have time for. An input that no market sells is left
    /// out. It is `None` if there is too much to count.
    fn week(&self, establishment: Handle<Establishment>) -> Option<Week> {
        let establishments = self.run.establishments.establishments().table();
        let kind = establishments.columns().kind[establishment.slot()];
        let kind = &self.plan.kinds[usize::from(kind)];
        let mut hands = vec![Hands::default(); kind.occupations.len()];
        let mut wages = Vec::new();
        for job in self.run.jobs.at(establishment) {
            let occupation = kind.posts[usize::from(job.post)];
            let term = job.term.map(Position::get);
            if term.and_then(|term| self.plan.hires[term]) != Some(Hire::Retained) {
                hands[occupation].count += 1;
                hands[occupation].minutes += u32::from(job.minutes);
            }
            let wage = term.and_then(|term| self.wages[term]);
            wages.extend(wage.map(|wage| (occupation, wage)));
        }
        let able = kind.recipes.iter().filter(|recipe| {
            let mut labour = recipe.labour.iter();
            labour.all(|&(occupation, _)| hands[occupation].count > 0)
        });
        let able: Vec<_> = able.collect();
        let work = batches(&able, &hands, |good| self.asked.of(establishment, good))?;

        let mut week = Week::default();
        for (recipe, &batches) in able.iter().zip(&work) {
            for &(good, quantity) in &recipe.inputs {
                if self.selling.is_sold(good) && !makes(&able, good) {
                    week.add_input(good, quantity.unsigned_abs().into(), batches)?;
                }
            }
        }
        for (occupation, wage) in wages {
            let work = able.iter().zip(&work).filter(|(recipe, _)| {
                let mut labour = recipe.labour.iter();
                labour.any(|&(of, _)| of == occupation)
            });
            let batches = work.map(|(_, &batches)| batches);
            let batches = batches.reduce(u128::saturating_add).unwrap_or(0);
            week.add_wage(wage, batches, hands[occupation].count)?;
        }
        Some(week)
    }
}

/// Whether one of the recipes is for a good.
fn makes(recipes: &[&Recipe], good: Good) -> bool {
    recipes.iter().any(|recipe| recipe.product.0 == good)
}

/// The batches of each of the `recipes` that make in a week what an establishment is `asked` for of
/// each good and what its own recipes use, or as much of that as its `hands` have time for. They
/// are whole, and it is `None` if there is too much to count.
///
/// The recipes are in the order of [`KindOfDay`](super::plan::KindOfDay), so each comes after those
/// that make its inputs. If some make their inputs from one another in a circle, what the first of
/// them uses of the others is left out.
fn batches(
    recipes: &[&Recipe],
    hands: &[Hands],
    asked: impl Fn(Good) -> Quantity,
) -> Option<Vec<u128>> {
    // The shares, in parts of a batch, from the last recipe to the first.
    let mut shares = Vec::with_capacity(recipes.len());
    let mut used: BTreeMap<Good, u128> = BTreeMap::new();
    for recipe in recipes.iter().rev() {
        let (good, output) = recipe.product;
        let makers = recipes.iter().filter(|other| other.product.0 == good);
        let makers = makers.count() as u128;
        let own = used.get(&good).copied().unwrap_or(0);
        let wanted = own.checked_add(asked(good).0.unsigned_abs().into())?;
        let output = makers * u128::from(output.unsigned_abs());
        let share = wanted.checked_mul(BATCH)?.div_ceil(output);
        for &(input, quantity) in &recipe.inputs {
            let uses = share.checked_mul(quantity.unsigned_abs().into())?;
            let used = used.entry(input).or_default();
            *used = used.checked_add(uses.div_ceil(BATCH))?;
        }
        shares.push(share);
    }
    shares.reverse();

    let mut scale = Scale::FULL;
    for (occupation, hands) in hands.iter().enumerate() {
        let time = u128::from(hands.minutes) * u128::from(DAYS_IN_WEEK) * BATCH;
        let mut wanted = 0_u128;
        for (recipe, share) in recipes.iter().zip(&shares) {
            for &(_, minutes) in recipe.labour.iter().filter(|&&(of, _)| of == occupation) {
                wanted = wanted.checked_add(share.checked_mul(minutes.into())?)?;
            }
        }
        scale = scale.within(time, wanted)?;
    }
    let batches = shares.into_iter();
    let batches = batches.map(|share| Some(scale.of(share)?.div_ceil(BATCH)));
    batches.collect()
}

#[cfg(test)]
mod tests;
