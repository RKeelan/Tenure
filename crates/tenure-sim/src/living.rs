//! What the households of the city keep for their needs, and what they and the funds can spare, as
//! "What can be spared" and "When a debt is paid" in `docs/specs/economy.md` specify.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use tenure_core::document::Id;
use tenure_core::fixed::{Money, Price, Quantity};
use tenure_core::ruleset::society::MAX_DIMENSIONS;
use tenure_core::ruleset::work::Residence;
use tenure_core::table::Handle;

use crate::accounts::{Account, Asset, Good, Owner};
use crate::actors::FundId;
use crate::debts::Party;
use crate::hours::has_mark;
use crate::markets::level::{A_YEAR, next_opening};
use crate::markets::{MarketFinder, MarketId};
use crate::needs::DailyNeed;
use crate::needs::filling::{AlikeDays, Claimant, Goods, Stores};
use crate::population::{Household, HouseholdId, Standing};
use crate::production::{reference_prices, settlement_kind};
use crate::rural::crops::Seeds;
use crate::rural::produce::Conversion;
use crate::span::Span;
use crate::step::Run;

/// What the cost of living of the households is worked out from on a day.
pub struct Living<'a> {
    run: &'a Run,
    day: u32,
    /// The price of each good.
    prices: Vec<Price>,
    finder: MarketFinder<'a>,
    stores: Stores,
    seeds: Seeds,
    conversions: Vec<Conversion>,
    /// The marks on which some class has a need or may not fill one with some good.
    marks: BTreeSet<usize>,
    /// The days of each span that has been asked for, by its first day and the day after its last.
    alike: BTreeMap<(u32, u32), Vec<AlikeDays>>,
    /// The mark on whose days each form of market opens, in the ruleset's order. One that opens
    /// every day has none, and nor has one whose mark the settlement does not have.
    days_of_forms: Vec<Option<&'a Id>>,
    /// The first day from a day on which the markets of a mark open, once it has been looked for.
    openings: BTreeMap<(&'a Id, u32), Option<u32>>,
}

/// What a household has to meet out of its store and its money.
struct Needs<'a> {
    /// What it needs in a day, in the order in which it meets it.
    daily: Vec<DailyNeed<'a>>,
    /// Whether it keeps money only for its protected needs, and not for all of them.
    only_protected: bool,
    /// The statuses of its head.
    head: [u8; MAX_DIMENSIONS],
}

impl Needs<'_> {
    /// Whether the household keeps money for one of its needs.
    fn keeps_money_for(&self, need: &DailyNeed<'_>) -> bool {
        need.is_protected || !self.only_protected
    }
}

impl<'a> Living<'a> {
    /// Reads what the cost of living on `day` is worked out from.
    #[must_use]
    pub fn read(run: &'a Run, day: u32) -> Self {
        let ruleset = &*run.ruleset;
        let kind = settlement_kind(ruleset, run.settlement_kind);
        let forms = ruleset.mechanisms.markets.forms.iter();
        let days_of_forms = forms.map(|form| {
            let mark = form.days.as_ref();
            mark.filter(|mark| has_mark(ruleset, kind, mark))
        });
        Self {
            run,
            day,
            prices: reference_prices(ruleset),
            finder: MarketFinder::new(ruleset, &run.place, &run.actors, &run.markets),
            stores: Stores::read(ruleset),
            seeds: Seeds::read(ruleset, run.first_day + i64::from(day)),
            conversions: Conversion::read_all(ruleset),
            marks: run.need_rules.marks(),
            alike: BTreeMap::new(),
            days_of_forms: days_of_forms.collect(),
            openings: BTreeMap::new(),
        }
    }

    /// The money that a household keeps for its protected needs when it pays its debts at the end of
    /// the day: what they cost, beside its store, from the next day until it buys for the second
    /// time. It is nothing if its ladder protects none, or if it has ended.
    ///
    /// `given` is what it pays in goods at the end of the same day, which is no longer in its store.
    ///
    /// It is the most that there can be of money if it is too much to count.
    #[must_use]
    pub(crate) fn kept_from_creditors(&mut self, id: HouseholdId, given: &Goods) -> Money {
        let Some((household, standing)) = self.find(id) else {
            return Money::ZERO;
        };
        if !self.run.need_rules.protects(standing) {
            return Money::ZERO;
        }
        let needs = self.needs(id, household, standing);
        let marks = self.marks_of_markets(household, &needs);
        let ends = marks.into_iter().map(|mark| self.second_visit(id, mark));
        let end = ends.max().unwrap_or(0);
        self.cost(household, &needs, given, self.day + 1..end)
    }

    /// The money that a household can spare: what it has, less what it owes and less what the needs
    /// that it keeps money for cost, beside its store, for 28 days from the day itself. Those are
    /// its protected needs, or all of its needs if its ladder protects none. What it owes in goods
    /// is not counted as in its store. It is nothing if that comes to less, or if the household has
    /// ended.
    #[must_use]
    pub fn spare_of_household(&mut self, id: HouseholdId) -> Money {
        let Some((household, standing)) = self.find(id) else {
            return Money::ZERO;
        };
        let free = self.beyond_debts(Owner::Household(id));
        if free == Money::ZERO {
            return Money::ZERO;
        }
        let needs = self.needs(id, household, standing);
        let owed = self.goods_owed(Owner::Household(id));
        let days = self.day..self.day + Span::Month.days();
        let cost = self.cost(household, &needs, &owed, days);
        Money((free.0 - cost.0).max(0))
    }

    /// The money that a fund can spare: what it has beyond what it owes.
    #[must_use]
    pub fn spare_of_fund(&self, fund: FundId) -> Money {
        self.beyond_debts(Owner::Fund(fund))
    }

    /// The money of a holder beyond all the money that it owes, whether it is due or not. It is
    /// nothing if it owes more.
    ///
    /// # Panics
    ///
    /// If the holder has no account.
    fn beyond_debts(&self, owner: Owner) -> Money {
        let accounts = &self.run.accounts;
        let account = accounts.holders().handle(&owner);
        let account = account.expect("every household and fund has an account");
        let money = accounts.money(Account::Holder(account));
        let money = money.expect("the account is open");
        let debts = self.run.debts.of(Party::Holder(owner)).iter();
        let debts = debts.filter(|debt| debt.key.asset == Asset::Money);
        let owed: i128 = debts.map(|debt| i128::from(debt.amount)).sum();
        let left = (i128::from(money.0) - owed).max(0);
        Money(i64::try_from(left).expect("it is no more than the money"))
    }

    /// All that a holder owes in goods, whether it is due or not.
    fn goods_owed(&self, owner: Owner) -> Goods {
        let mut owed = Goods::new();
        for debt in self.run.debts.of(Party::Holder(owner)) {
            if let Asset::Good(good) = debt.key.asset {
                let sum = owed.entry(good.0).or_default();
                *sum = debt.amount.saturating_add(*sum);
            }
        }
        owed
    }

    /// A household and its standing, or `None` if it has ended.
    fn find(&self, id: HouseholdId) -> Option<(Handle<Household>, Standing)> {
        let households = self.run.population.households();
        let household = households.handle(&id)?;
        Some((household, households.table().get(household)?.standing))
    }

    /// What a household needs each day. It keeps money for its needs up to the rung to which its
    /// ladder protects consumption, or for all of them if it protects none. One without people needs
    /// nothing, and nor does an institutional household whose members eat at home.
    ///
    /// Its people are of the ages that they had at its last monthly work, or on day 0 if it has
    /// done none.
    fn needs(
        &self,
        id: HouseholdId,
        household: Handle<Household>,
        standing: Standing,
    ) -> Needs<'a> {
        let run = self.run;
        let rules = &run.need_rules;
        let mut needs = Needs {
            daily: Vec::new(),
            only_protected: rules.protects(standing),
            head: [0; MAX_DIMENSIONS],
        };
        if let Standing::Institution { kind } = standing {
            let kinds = &run.ruleset.mechanisms.work.institutional_households;
            let kind = kinds.iter().nth(kind.into());
            let kind = kind.expect("a position is that of a kind");
            if kind.residence == Residence::Part {
                return needs;
            }
        }
        let mut people = run.population.members(household).map(|(_, person)| person);
        let Some(head) = people.next() else {
            return needs;
        };
        needs.head = head.statuses;
        let people = std::iter::once(head).chain(people);
        let day = Span::Month.latest_day(id, self.day);
        rules.of_household(standing, &needs.head, people, day, &mut needs.daily);
        needs
    }

    /// The marks on whose days the markets open at which a household buys for the needs that it
    /// keeps money for. One that is open every day has `None`. If there is no such market, the
    /// household is taken to have one that is open every day.
    ///
    /// A need counts only for the good that it prefers of those that some market in the city sells.
    /// The market of a good that takes its place on days on which it is forbidden is left out,
    /// though it may open on other days.
    fn marks_of_markets(
        &self,
        household: Handle<Household>,
        needs: &Needs<'_>,
    ) -> BTreeSet<Option<&'a Id>> {
        let site = self.finder.home(&self.run.population, household);
        let markets = self.run.markets.markets();
        let kept = needs.daily.iter();
        let kept = kept.filter(|need| needs.keeps_money_for(need));
        let marks = kept.filter_map(|need| {
            let mut goods = need.goods.iter();
            let market: MarketId = goods.find_map(|filler| {
                let good = Good(filler.good);
                site.map_or_else(
                    || self.finder.first_with(good),
                    |site| self.finder.buys_at(site, good),
                )
            })?;
            let market = markets.handle(&market)?;
            let form = markets.table().get(market)?.form;
            Some(self.days_of_forms[usize::from(form)])
        });
        let mut marks: BTreeSet<_> = marks.collect();
        if marks.is_empty() {
            marks.insert(None);
        }
        marks
    }

    /// The day of a household's second visit, from the next day on, to a market that opens on the
    /// days of a mark, or that is open every day. It goes to the latter on the days of its weekly
    /// work.
    ///
    /// If no opening is found for the first visit or for the second, it is the day after the last on
    /// which one was looked for.
    fn second_visit(&mut self, id: HouseholdId, mark: Option<&'a Id>) -> u32 {
        let Some(mark) = mark else {
            return Span::Week.last_day(id, self.day) + 1 + Span::Week.days();
        };
        let from = self.day + 1;
        let Some(next) = self.opening(mark, from) else {
            return from + A_YEAR;
        };
        let from = next + 1;
        self.opening(mark, from).unwrap_or(from + A_YEAR)
    }

    /// The first day from `from` on which the markets that open on the days of a mark do so, or
    /// `None` if there is none among the [`A_YEAR`] days from there.
    fn opening(&mut self, mark: &'a Id, from: u32) -> Option<u32> {
        let run = self.run;
        *self.openings.entry((mark, from)).or_insert_with(|| {
            let kind = settlement_kind(&run.ruleset, run.settlement_kind);
            let date = run.first_day + i64::from(from);
            let opening = next_opening(&run.ruleset, kind, mark, date)?;
            u32::try_from(opening - run.first_day).ok()
        })
    }

    /// What the needs that a household keeps money for cost for some days, beside what its store
    /// fills of them. The store fills all of its needs in their order, so what a need for which it
    /// keeps no money takes is not there for those after it. Neither what it has `given` nor the seed
    /// of its next sowing is counted as in the store. What is left of a need is paid for as the good
    /// that it prefers of those that some market in the city sells and that are not forbidden to it
    /// on the day. If there is none, that costs nothing.
    fn cost(
        &mut self,
        household: Handle<Household>,
        needs: &Needs<'_>,
        given: &Goods,
        days: Range<u32>,
    ) -> Money {
        if needs.daily.is_empty() || days.is_empty() {
            return Money::ZERO;
        }
        let run = self.run;
        let key = (days.start, days.end);
        self.alike.entry(key).or_insert_with(|| {
            let kind = settlement_kind(&run.ruleset, run.settlement_kind);
            let first = run.first_day + i64::from(days.start);
            AlikeDays::read(
                &run.ruleset,
                kind,
                &self.marks,
                first,
                days.end - days.start,
            )
        });
        let claimants = self.alike[&key].iter().map(|days| Claimant {
            needs: &needs.daily,
            head: needs.head,
            days,
        });
        let claimants: Vec<_> = claimants.collect();
        let mut store = self.store(household, given);
        let met = self.stores.fill(&mut store, &Goods::new(), &claimants);
        // In millionths of a thousandth of a unit or of an item.
        let mut lacking: BTreeMap<u8, u128> = BTreeMap::new();
        for (claimant, met) in claimants.iter().zip(met) {
            for (need, met) in needs.daily.iter().zip(met) {
                if !needs.keeps_money_for(need) {
                    continue;
                }
                let is_on = |mark| claimant.days.has(mark);
                let mut goods = need.goods.iter().filter(|filler| {
                    let market = self.finder.first_with(Good(filler.good));
                    market.is_some() && filler.is_allowed(&needs.head, is_on)
                });
                if let Some(filler) = goods.next() {
                    let lacking = lacking.entry(filler.good).or_default();
                    *lacking = lacking.saturating_add(filler.millionths_to_fill(met.left));
                }
            }
        }
        let costs = lacking.into_iter().map(|(good, quantity)| {
            let quantity = i64::try_from(quantity.div_ceil(1_000_000)).ok()?;
            let cost = self.prices[usize::from(good)].checked_cost(Quantity(quantity))?;
            Some(cost.0)
        });
        let sum = costs.fold(0_i64, |sum, cost| {
            sum.saturating_add(cost.unwrap_or(i64::MAX))
        });
        Money(sum)
    }

    /// What a household has in its store once it has `given` some of it, but for the seed of the next
    /// sowing of the land that it works.
    fn store(&self, household: Handle<Household>, given: &Goods) -> Goods {
        let run = self.run;
        let id = run.population.households().id(household);
        let id = id.expect("the household has not ended");
        let account = run.accounts.holders().handle(&Owner::Household(*id));
        let account = account.expect("every household has an account");
        let stocks = run.accounts.stocks(account);
        let left = stocks.map(|(good, held)| {
            let given = given.get(&good.0).copied().unwrap_or(0);
            (good.0, (held.0 - given).max(0))
        });
        let mut store: Goods = left.collect();
        if let Some(land) = run.tillage.of_household(household) {
            for (good, kept) in self.seeds.kept(land, &self.conversions, &store) {
                store.entry(good).and_modify(|held| *held -= kept);
            }
        }
        store
    }
}

#[cfg(test)]
mod tests;
