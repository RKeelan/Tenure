//! What the establishments are asked to make on a day, as "What an establishment makes" in
//! `docs/specs/economy.md` specifies.

use std::collections::BTreeSet;
use std::ops::Range;

use tenure_core::fixed::Quantity;
use tenure_core::table::Handle;

use super::capital::DAYS_IN_WEEK;
use super::plan::{Hire, Plan, stored_good};
use super::{maker_kind, settlement_kind};
use crate::accounts::Good;
use crate::establishments::Establishment;
use crate::markets::demand::Sought;
use crate::markets::level::Levels;
use crate::markets::{MarketFinder, MarketId};
use crate::step::{Rows, Run};

/// The market at which each establishment sells each of the goods that recipes of its kind are
/// worked for.
///
/// It follows from the rest of the run, and is kept only to save finding it again every day. It
/// depends on where the buildings, the lots and the jurisdictions of the actors are, which nothing
/// changes in a run.
pub(crate) struct Selling {
    /// How many establishments and markets had been added to the run when it was made.
    added: [u64; 2],
    /// The markets, in the order of their identifiers.
    markets: Vec<MarketId>,
    /// Where the goods of the establishment in each slot are among `goods`.
    of_slots: Vec<Range<usize>>,
    /// Each good, with its market as a position among `markets`. A good that no market sells is
    /// left out.
    goods: Vec<(Good, usize)>,
    /// Whether some market of the city sells each good, in the ruleset's order.
    is_sold: Vec<bool>,
}

impl Selling {
    /// Takes it out of a run, which is given it back once it has been used. It is read again if the run
    /// has none that is still its own.
    pub(super) fn of_run(run: &mut Run) -> Self {
        let kept = run.selling.take().filter(|selling| selling.is_of(run));
        kept.unwrap_or_else(|| Self::read(run))
    }

    pub(super) fn read(run: &Run) -> Self {
        let table = run.markets.markets().index().iter();
        let markets: Vec<_> = table.map(|(&id, _)| id).collect();
        let finder = MarketFinder::new(&run.ruleset, &run.place, &run.actors, &run.markets);
        let mechanisms = &run.ruleset.mechanisms;
        let made: Vec<_> = mechanisms
            .work
            .establishments
            .iter()
            .map(|kind| {
                let recipes = mechanisms.production.recipes.iter();
                let recipes = recipes.filter(|recipe| maker_kind(recipe) == Some(&kind.id));
                let products = recipes.filter_map(|recipe| recipe.outputs.first());
                let goods = products.filter_map(|product| stored_good(&run.ruleset, &product.good));
                goods.map(|good| good.0).collect::<BTreeSet<_>>()
            })
            .collect();
        let columns = run.establishments.establishments().table().columns();
        let mut of_slots = vec![0..0; columns.kind.len()];
        let mut goods = Vec::new();
        for establishment in run.establishments.establishments().table().iter() {
            let slot = establishment.slot();
            let start = goods.len();
            if let Some(site) = finder.site(columns.premises[slot]) {
                let made = made[usize::from(columns.kind[slot])].iter();
                goods.extend(made.filter_map(|&good| {
                    let market = finder.sells_at(site, Good(good))?;
                    let market = markets.binary_search(&market);
                    Some((Good(good), market.expect("it is one of the markets")))
                }));
            }
            of_slots[slot] = start..goods.len();
        }
        let sold = mechanisms.goods.goods.iter().zip(0..);
        let is_sold = sold.map(|(_, good)| finder.first_with(Good(good)).is_some());
        Self {
            added: added(run),
            markets,
            of_slots,
            goods,
            is_sold: is_sold.collect(),
        }
    }

    /// Whether it is still that of `run`.
    fn is_of(&self, run: &Run) -> bool {
        self.added == added(run)
    }

    /// Whether some market of the city sells a good.
    pub(super) fn is_sold(&self, good: Good) -> bool {
        self.is_sold[usize::from(good.0)]
    }

    /// The market at which an establishment sells a good, as a position among the markets.
    fn market(&self, establishment: Handle<Establishment>, good: Good) -> Option<usize> {
        let goods = &self.goods[self.of_slots[establishment.slot()].clone()];
        let sold = goods.iter().find(|(sold, _)| *sold == good);
        sold.map(|&(_, market)| market)
    }
}

/// How many establishments and markets have been added to a run.
fn added(run: &Run) -> [u64; 2] {
    let [(_, establishments)] = run.establishments.identifiers_given();
    let [(_, markets)] = run.markets.identifiers_given();
    [establishments, markets]
}

/// How much of each good an establishment is asked for by others: its share of what its market asks of
/// all who make the good.
pub(super) struct Asked<'a> {
    selling: &'a Selling,
    /// The number of goods of the ruleset.
    goods: usize,
    /// The share of each maker of a good for a market, by market and then good.
    shares: Vec<Quantity>,
}

impl<'a> Asked<'a> {
    /// Shares the level of each good at each market among those who make it by the `plan` of
    /// `day`. Each is asked to have its share in its store.
    pub(super) fn read(
        run: &Run,
        selling: &'a Selling,
        plan: &Plan<'_>,
        day: u32,
        rows: &mut Rows,
    ) -> Self {
        let kind = settlement_kind(&run.ruleset, run.settlement_kind);
        let levels = Levels::read(&run.ruleset, kind, run.first_day + i64::from(day));
        Self::share_out(run, selling, plan, rows, |form, good, sought| {
            levels.level(form, good, sought)
        })
    }

    /// Shares the usual demand of a week for each good at each market among those who make it by the
    /// `plan` of a day.
    pub(super) fn of_week(
        run: &Run,
        selling: &'a Selling,
        plan: &Plan<'_>,
        rows: &mut Rows,
    ) -> Self {
        Self::share_out(run, selling, plan, rows, |_, _, sought| {
            sought.usual(DAYS_IN_WEEK)
        })
    }

    /// Shares what a market asks for of each good among those who make it by the `plan` of a day.
    /// `amount` gives it, by the form of the market, the good and what was sought of it.
    fn share_out(
        run: &Run,
        selling: &'a Selling,
        plan: &Plan<'_>,
        rows: &mut Rows,
        amount: impl Fn(u8, Good, &Sought) -> u128,
    ) -> Self {
        let goods = run.ruleset.mechanisms.goods.goods.len();
        let makers = makers(run, selling, plan, goods, rows);
        let markets = run.markets.markets();
        rows.add(selling.markets.len() + run.market_demand.iter().len());
        let mut shares = vec![Quantity::ZERO; makers.len()];
        for (id, good, sought) in run.market_demand.iter() {
            let market = selling.markets.binary_search(&id);
            let market = market.expect("what is sought is sought at a market of the run");
            let at = market * goods + usize::from(good.0);
            if makers[at] > 0 {
                let row = markets
                    .handle(&id)
                    .and_then(|market| markets.table().get(market));
                let row = row.expect("the list has the markets of the run");
                let share = amount(row.form, good, sought);
                let share = share.div_ceil(u128::from(makers[at]));
                shares[at] = i64::try_from(share).map_or(Quantity::MAX, Quantity);
            }
        }
        Self {
            selling,
            goods,
            shares,
        }
    }

    /// How much of a good an establishment is asked for by others. It is nothing if no market sells
    /// the good.
    pub(super) fn of(&self, establishment: Handle<Establishment>, good: Good) -> Quantity {
        let market = self.selling.market(establishment, good);
        market.map_or(Quantity::ZERO, |market| {
            self.shares[market * self.goods + usize::from(good.0)]
        })
    }
}

/// The number of establishments that make each good for each market, by market and then good. They
/// are those that somebody runs and that have somebody in each occupation that a recipe for the
/// good takes, apart from people on a retainer.
fn makers(
    run: &Run,
    selling: &Selling,
    plan: &Plan<'_>,
    goods: usize,
    rows: &mut Rows,
) -> Vec<u32> {
    let mut makers = vec![0; selling.markets.len() * goods];
    let establishments = run.establishments.establishments().table();
    let columns = establishments.columns();
    rows.add(establishments.len());
    let mut has_hands = Vec::new();
    let mut made: Vec<Good> = Vec::new();
    for establishment in establishments.iter() {
        let slot = establishment.slot();
        let kind = &plan.kinds[usize::from(columns.kind[slot])];
        if columns.operator[slot].is_none() || kind.recipes.is_empty() {
            continue;
        }
        has_hands.clear();
        has_hands.resize(kind.occupations.len(), false);
        for job in run.jobs.at(establishment) {
            rows.add(1);
            let hire = job.term.and_then(|term| plan.hires[term.get()]);
            if hire != Some(Hire::Retained) {
                has_hands[kind.posts[usize::from(job.post)]] = true;
            }
        }
        made.clear();
        for recipe in &kind.recipes {
            let mut labour = recipe.labour.iter();
            // An establishment has one share, however many of its recipes make the good.
            let good = recipe.product.0;
            if labour.all(|&(occupation, _)| has_hands[occupation]) && !made.contains(&good) {
                made.push(good);
                if let Some(market) = selling.market(establishment, good) {
                    makers[market * goods + usize::from(good.0)] += 1;
                }
            }
        }
    }
    makers
}

#[cfg(test)]
pub(super) mod tests;
