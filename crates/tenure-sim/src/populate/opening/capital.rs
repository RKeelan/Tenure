//! The working capital that the establishments start with.
//!
//! "Establishments", under "Accounts" in `docs/specs/run-state.md`, specifies the rules. What the
//! town's households need in a week is followed back through the recipes. That gives what each
//! establishment makes in the week, and so its inputs and the wages of those it hires.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::fixed::{Money, Quantity};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::obligation::Denomination;
use tenure_core::ruleset::production;
use tenure_core::ruleset::work::{EstablishmentKind, Period};

use super::demand::{Rate, too_much_of};
use super::{Owners, Share, Supply, give_share};
use crate::accounts::{Account, Accounts, Good, Owner};
use crate::establishments::EstablishmentId;
use crate::hours::usual_minutes;
use crate::needs::NeedRules;
use crate::populate::PopulateError;
use crate::population::Position;
use crate::production::maker_kind;
use crate::switches::is_in_force;

/// The days of a week. All of them are worked.
pub(super) const DAYS_IN_WEEK: u32 = 7;

/// The parts of a batch in which the work of a week is counted until it comes to whole batches.
/// Every amount that is not whole is rounded up.
pub(super) const BATCH: u128 = 1_000_000;

/// What an establishment uses in a week of a good that it does not make.
pub(super) struct Bought {
    pub(super) establishment: EstablishmentId,
    pub(super) good: Good,
    /// The quantity, in [parts](BATCH) of a thousandth of a unit or of an item.
    pub(super) parts: u128,
}

/// Opens the accounts of the establishments, in the order of their identifiers, each with its
/// working capital. Gives the inputs of a week from which it is worked out.
pub(super) fn open_establishments(
    ruleset: &Ruleset,
    owners: &Owners<'_>,
    accounts: &mut Accounts,
) -> Result<Vec<Bought>, PopulateError> {
    let supply = Supply::read(ruleset);
    let mut recipes = recipes(ruleset, &supply);
    let order = order(supply.goods.len(), &mut recipes);
    let mut makers = makers(ruleset, owners, &recipes);
    let mut made = vec![false; supply.goods.len()];
    for work in makers.iter().flat_map(|maker| &maker.work) {
        made[recipes[work.recipe].product] = true;
    }
    let needed = needed(ruleset, owners, &supply, |good| made[usize::from(good)])?;
    let minutes = minutes_in_week(ruleset);
    share_out(&recipes, &order, &needed, minutes, &mut makers)?;
    let mut inputs = Vec::new();
    for maker in &makers {
        let opened = accounts.open(Owner::Establishment(maker.id));
        let account = opened.expect("no two establishments have the same identifier");
        let capital = maker.capital(&recipes, &supply);
        let given = capital.and_then(|share| give_share(accounts, Account::Holder(account), share));
        given.ok_or_else(|| maker.too_much())?;
        let bought = maker.bought(&recipes);
        inputs.extend(bought.ok_or_else(|| maker.too_much())?);
    }
    Ok(inputs)
}

/// A recipe that an establishment works for itself all year. Goods are positions among the
/// ruleset's.
struct Recipe<'a> {
    /// The kind of establishment that works it.
    kind: &'a Id,
    /// The first of its outputs, which it is worked for. The others are by-products.
    product: usize,
    /// How much of the product a batch makes.
    output: u128,
    /// What a batch uses, but for the flow goods.
    inputs: Vec<Input>,
    /// The minutes of work that a batch takes of each occupation.
    labour: Vec<(&'a Id, u128)>,
}

/// A good that a recipe uses.
struct Input {
    good: usize,
    quantity: u128,
    /// Whether what is used of it has to be made, by its makers or by the establishment itself. It
    /// does not if that would close a circle, in which a good is made in the end from itself.
    followed: bool,
}

/// The recipes that count, in the ruleset's order.
fn recipes<'a>(ruleset: &'a Ruleset, supply: &Supply) -> Vec<Recipe<'a>> {
    let mechanisms = &ruleset.mechanisms;
    let good = |id: &Id| {
        let mut goods = mechanisms.goods.goods.iter();
        let good = goods.position(|good| good.id == *id);
        good.expect("loading a ruleset resolves its references")
    };
    let quantity = |amount: &production::Amount| u128::from(amount.quantity.get().0.unsigned_abs());
    let recipes = mechanisms.production.recipes.iter();
    let recipes = recipes.filter_map(|recipe| {
        let kind = maker_kind(recipe)?;
        if recipe.season.is_some() || !is_in_force(ruleset, recipe.when.as_ref()) {
            return None;
        }
        let product = recipe.outputs.first()?;
        let inputs = recipe.inputs.iter().map(|input| Input {
            good: good(&input.good),
            quantity: quantity(input),
            followed: true,
        });
        let labour = recipe.labour.iter();
        Some(Recipe {
            kind,
            product: good(&product.good),
            output: quantity(product),
            inputs: inputs
                .filter(|input| supply.goods[input.good].is_some())
                .collect(),
            labour: labour
                .filter_map(|labour| Some((labour.occupation.as_ref()?, labour.minutes.get())))
                .map(|(occupation, minutes)| (occupation, minutes.into()))
                .collect(),
        })
    });
    recipes.collect()
}

/// The goods, each before all those that it is made from.
///
/// The recipes are followed from each good in turn, depth first and in the ruleset's order. An
/// input that leads back to a good on the way to it closes a circle, and is
/// [not followed](Input::followed). Which one that is depends on nothing but the ruleset.
///
/// The way is a list and not a recursion, since it may be as long as the ruleset.
fn order(goods: usize, recipes: &mut [Recipe<'_>]) -> Vec<usize> {
    // What each good is made from, as a recipe and the position of one of its inputs.
    let mut made_from = vec![Vec::new(); goods];
    for (at, recipe) in recipes.iter().enumerate() {
        let inputs = (0..recipe.inputs.len()).map(|input| (at, input));
        made_from[recipe.product].extend(inputs);
    }
    let mut visits = vec![Visit::New; goods];
    let mut order = Vec::with_capacity(goods);
    for good in 0..goods {
        if visits[good] != Visit::New {
            continue;
        }
        visits[good] = Visit::Begun;
        // The goods on the way, each with the number of its inputs that have been looked at.
        let mut way = vec![(good, 0)];
        while let Some((good, looked_at)) = way.last_mut() {
            let Some(&(recipe, input)) = made_from[*good].get(*looked_at) else {
                visits[*good] = Visit::Done;
                order.push(*good);
                way.pop();
                continue;
            };
            *looked_at += 1;
            let input = &mut recipes[recipe].inputs[input];
            match visits[input.good] {
                Visit::New => {
                    visits[input.good] = Visit::Begun;
                    way.push((input.good, 0));
                }
                Visit::Begun => input.followed = false,
                Visit::Done => {}
            }
        }
    }
    // Each good was added after what it is made from.
    order.reverse();
    order
}

/// How far a good has been followed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Visit {
    New,
    /// What it is made from is being followed.
    Begun,
    Done,
}

/// An establishment, with those who work there and what it makes.
struct Maker<'a> {
    id: EstablishmentId,
    kind: &'a EstablishmentKind,
    /// The number of people who work there, by the occupations of their posts.
    hands: BTreeMap<&'a Id, u32>,
    /// The wage of each of them who is hired for money, with the occupation.
    wages: Vec<(&'a Id, Wage)>,
    /// The recipes that it can work.
    work: Vec<Work>,
    /// How much of its share it makes, by every recipe.
    scale: Scale,
}

/// An establishment's work by a recipe in a week.
struct Work {
    /// The recipe, as a position among those that count.
    recipe: usize,
    /// The batches that would make all of its share of what is needed, in
    /// [parts of a batch](BATCH).
    share: u128,
}

/// The part of its share that an establishment has time to make: the time that there is, over the
/// time that the share would take, or 1 if there is enough.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scale {
    time: u128,
    wanted: u128,
}

impl Scale {
    const FULL: Self = Self { time: 1, wanted: 1 };

    /// This part of so many parts of a batch, rounded up, or `None` if it is too much to count.
    fn of(self, parts: u128) -> Option<u128> {
        Some(parts.checked_mul(self.time)?.div_ceil(self.wanted))
    }
}

/// What a term of hire pays, in base units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wage {
    /// For each day.
    Day(u128),
    /// For each batch.
    Batch(u128),
}

/// The establishments, in the order of their identifiers, with nothing to make yet. One that
/// nobody runs has no hands and no recipes.
fn makers<'a>(ruleset: &'a Ruleset, owners: &Owners<'_>, recipes: &[Recipe<'_>]) -> Vec<Maker<'a>> {
    let kinds = &ruleset.mechanisms.work.establishments;
    let establishments = owners.establishments.establishments();
    let makers = establishments.index().iter().map(|(&id, establishment)| {
        let row = establishments.table().get(establishment);
        let row = row.expect("the index has the establishments that there are");
        let kind = kinds.iter().nth(usize::from(row.kind));
        let mut maker = Maker {
            id,
            kind: kind.expect("a position is that of a kind"),
            hands: BTreeMap::new(),
            wages: Vec::new(),
            work: Vec::new(),
            scale: Scale::FULL,
        };
        if row.operator.is_none() {
            return maker;
        }
        for job in owners.jobs.at(establishment) {
            let occupation = &maker.kind.posts[usize::from(job.post)].occupation;
            *maker.hands.entry(occupation).or_default() += 1;
            let wage = job
                .term
                .and_then(|term| wage(ruleset, owners.settlement_kind, term));
            maker.wages.extend(wage.map(|wage| (occupation, wage)));
        }
        let able = (0..).zip(recipes).filter(|(_, recipe)| {
            let mut labour = recipe.labour.iter();
            *recipe.kind == maker.kind.id
                && labour.all(|(occupation, _)| maker.hands.contains_key(occupation))
        });
        maker.work = able.map(|(recipe, _)| Work { recipe, share: 0 }).collect();
        maker
    });
    makers.collect()
}

/// What a term of hire pays, by its first rate for the kind of settlement that is for no season,
/// or `None` if it pays no money. `term` is a position among the ruleset's bonds and then its terms
/// of hire.
fn wage(ruleset: &Ruleset, settlement_kind: &Id, term: Position) -> Option<Wage> {
    let mechanisms = &ruleset.mechanisms;
    let term = term.get().checked_sub(mechanisms.society.bonds.len())?;
    let term = mechanisms.work.terms_of_hire.iter().nth(term)?;
    let pay = term.pay.as_ref()?;
    if pay.terms.denomination != (Denomination::Money {}) {
        return None;
    }
    let rate = pay.rates.iter().find(|rate| {
        let kinds = &rate.settlement_kinds;
        rate.season.is_none() && (kinds.is_empty() || kinds.contains(settlement_kind))
    });
    let amount = rate?.amount.get().unsigned_abs().into();
    Some(match term.period {
        Period::Piece {} => Wage::Batch(amount),
        Period::Day {} | Period::Term { .. } | Period::Retained { .. } => Wage::Day(amount),
    })
}

/// Settles what each establishment makes in a week, where the households need `needed` of each good
/// and a person works so many `minutes`.
///
/// What is needed is shared out in rounds. In each, an establishment asks others for the inputs of
/// what it had time to make in the last, and its scale is then worked out afresh. The rounds end
/// when no scale changes. Customers settle before those who supply them, so that takes a few. There
/// are no more rounds than goods, since establishments that supply each other might need many.
fn share_out(
    recipes: &[Recipe<'_>],
    order: &[usize],
    needed: &[u128],
    minutes: u128,
    makers: &mut [Maker<'_>],
) -> Result<(), PopulateError> {
    let mut makers_of = vec![Vec::new(); needed.len()];
    for (at, maker) in makers.iter().enumerate() {
        for work in &maker.work {
            let makers = &mut makers_of[recipes[work.recipe].product];
            if makers.last() != Some(&at) {
                makers.push(at);
            }
        }
    }
    for _ in order {
        share_once(recipes, order, needed, &makers_of, makers)?;
        let mut changed = false;
        for maker in &mut *makers {
            let scale = maker.scale_for(recipes, minutes);
            let scale = scale.ok_or_else(|| maker.too_much())?;
            changed |= scale != maker.scale;
            maker.scale = scale;
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

/// Shares out what is needed of each good among its makers, and then among the recipes for it of
/// each, in equal parts. `order` has each good before what it is made from, so all that is needed
/// of a good is known when it is shared out.
fn share_once(
    recipes: &[Recipe<'_>],
    order: &[usize],
    needed: &[u128],
    makers_of: &[Vec<usize>],
    makers: &mut [Maker<'_>],
) -> Result<(), PopulateError> {
    let mut needed = needed.to_vec();
    for &good in order {
        let makers_of = &makers_of[good];
        for &at in makers_of {
            let maker = &mut makers[at];
            let shared = maker.take_share(good, makers_of.len() as u128, recipes, &mut needed);
            shared.ok_or_else(|| maker.too_much())?;
        }
    }
    Ok(())
}

/// How much of each good the town's households need in a week from its establishments, rounded up
/// once for all of them. For each need it is the first of the goods, in the household's order, that
/// one of them makes. A good that a ladder gives by the year counts too, if one of them makes it.
fn needed(
    ruleset: &Ruleset,
    owners: &Owners<'_>,
    supply: &Supply,
    is_made: impl Fn(u8) -> bool,
) -> Result<Vec<u128>, PopulateError> {
    let rules = NeedRules::read(ruleset);
    let population = owners.population;
    let mut needed = vec![Rate::default(); supply.goods.len()];
    let mut needs = Vec::new();
    for (_, household) in population.households().index().iter() {
        let Some(row) = supply.needs_of(&rules, population, household, &mut needs) else {
            continue;
        };
        for need in supply.bought(&needs, row.standing) {
            if let Some(filler) = need.goods.iter().find(|filler| is_made(filler.good)) {
                let added = needed[usize::from(filler.good)].add_need(filler, need.amount);
                added.ok_or_else(|| too_much_of(ruleset, Good(filler.good)))?;
            }
        }
        for &(good, quantity) in rules.yearly_goods(row.standing) {
            if is_made(good) {
                needed[usize::from(good)].add_yearly(quantity);
            }
        }
    }
    let needed = (0..=u8::MAX).zip(needed).map(|(good, rate)| {
        let quantity = rate.in_weeks(1);
        quantity.ok_or_else(|| too_much_of(ruleset, Good(good)))
    });
    needed.collect()
}

/// The minutes that one person works in a week.
fn minutes_in_week(ruleset: &Ruleset) -> u128 {
    u128::from(u32::from(usual_minutes(ruleset)) * DAYS_IN_WEEK)
}

impl Maker<'_> {
    /// Whether it can make a good.
    fn makes(&self, good: usize, recipes: &[Recipe<'_>]) -> bool {
        let mut work = self.work.iter();
        work.any(|work| recipes[work.recipe].product == good)
    }

    /// Takes on a share of what is needed of a good, one of as many as it has `makers`, with all
    /// that it uses of the good itself. Adds the inputs of what it has time for to what is needed,
    /// but for those that it makes. Returns `None` if there would be too much to count.
    fn take_share(
        &mut self,
        good: usize,
        makers: u128,
        recipes: &[Recipe<'_>],
        needed: &mut [u128],
    ) -> Option<()> {
        // What uses the good comes before it in the order, so those shares are of this round. They
        // are whole shares, as this one is, since one scale is for both.
        let mut own = 0_u128;
        for work in &self.work {
            let inputs = recipes[work.recipe].inputs.iter();
            for input in inputs.filter(|input| input.followed && input.good == good) {
                own = own.checked_add(work.share.checked_mul(input.quantity)?.div_ceil(BATCH))?;
            }
        }
        let wanted = needed[good].checked_add(own.checked_mul(makers)?)?;
        let wanted = wanted.checked_mul(BATCH)?;
        let own = self.work.iter();
        let own = own.filter(|work| recipes[work.recipe].product == good);
        let shares = makers * own.count() as u128;
        for work in &mut self.work {
            let recipe = &recipes[work.recipe];
            if recipe.product == good {
                work.share = wanted.div_ceil(shares * recipe.output);
            }
        }
        for work in &self.work {
            let recipe = &recipes[work.recipe];
            if recipe.product != good {
                continue;
            }
            let parts = self.scale.of(work.share)?;
            for input in recipe.inputs.iter().filter(|input| input.followed) {
                if !self.makes(input.good, recipes) {
                    let used = parts.checked_mul(input.quantity)?.div_ceil(BATCH);
                    let needed = &mut needed[input.good];
                    *needed = needed.checked_add(used)?;
                }
            }
        }
        Some(())
    }

    /// How much of its shares it has time to make in a week of so many `minutes`: the least that
    /// those of any occupation have. Returns `None` if there would be too much to count.
    fn scale_for(&self, recipes: &[Recipe<'_>], minutes: u128) -> Option<Scale> {
        let mut scale = Scale::FULL;
        for (&occupation, &hands) in &self.hands {
            let time = u128::from(hands) * minutes * BATCH;
            let mut wanted = 0_u128;
            for work in &self.work {
                for &(of, minutes) in &recipes[work.recipe].labour {
                    if of == occupation {
                        wanted = wanted.checked_add(work.share.checked_mul(minutes)?)?;
                    }
                }
            }
            if time.checked_mul(scale.wanted)? < scale.time.checked_mul(wanted)? {
                scale = Scale { time, wanted };
            }
        }
        Some(scale)
    }

    /// What it uses in a week of each good that it does not make, for the work that it has time for,
    /// or `None` if that would be too much to count.
    fn bought(&self, recipes: &[Recipe<'_>]) -> Option<Vec<Bought>> {
        let mut inputs: BTreeMap<usize, u128> = BTreeMap::new();
        for work in &self.work {
            let batches = self.scale.of(work.share)?;
            for input in &recipes[work.recipe].inputs {
                if !self.makes(input.good, recipes) {
                    let sum = inputs.entry(input.good).or_default();
                    *sum = sum.checked_add(batches.checked_mul(input.quantity)?)?;
                }
            }
        }
        let inputs = inputs.into_iter().map(|(good, parts)| Bought {
            establishment: self.id,
            good: Good(u8::try_from(good).expect("a ruleset has at most 100 goods")),
            parts,
        });
        Some(inputs.collect())
    }

    /// Its working capital, or `None` if that would be too much to count: the inputs of a week, and
    /// the money for those of the other weeks and for the wages of all of them. It makes whole
    /// batches, rounded up, though they may take a little more time than there is.
    fn capital(&self, recipes: &[Recipe<'_>], supply: &Supply) -> Option<Share> {
        let work = self.work.iter().map(|work| {
            let parts = self.scale.of(work.share)?;
            Some((&recipes[work.recipe], parts.div_ceil(BATCH)))
        });
        let work: Vec<_> = work.collect::<Option<_>>()?;
        let weeks = u128::from(self.kind.working_capital.get());
        let mut inputs: BTreeMap<usize, u128> = BTreeMap::new();
        for (recipe, batches) in &work {
            for input in &recipe.inputs {
                if input.followed && self.makes(input.good, recipes) {
                    continue;
                }
                let sum = inputs.entry(input.good).or_default();
                *sum = sum.checked_add(batches.checked_mul(input.quantity)?)?;
            }
        }
        let mut share = Share::default();
        let mut money = 0_u128;
        for (good, quantity) in inputs {
            if quantity == 0 {
                continue;
            }
            let quantity = Quantity(i64::try_from(quantity).ok()?);
            let rule = supply.goods[good].as_ref();
            let rule = rule.expect("the inputs leave out the flow goods");
            let cost = rule.price.checked_cost(quantity)?.0.unsigned_abs();
            money = money.checked_add(u128::from(cost).checked_mul(weeks - 1)?)?;
            let good = u8::try_from(good).expect("a ruleset has at most 100 goods");
            share.goods.push((Good(good), quantity));
        }
        for (occupation, wage) in &self.wages {
            let weekly = match wage {
                Wage::Day(wage) => wage * u128::from(DAYS_IN_WEEK),
                Wage::Batch(wage) => {
                    let work = work.iter().filter(|(recipe, _)| {
                        let mut labour = recipe.labour.iter();
                        labour.any(|(of, _)| of == occupation)
                    });
                    let batches: u128 = work.map(|(_, batches)| batches).sum();
                    let hands = u128::from(self.hands[occupation]);
                    batches.checked_mul(*wage)?.div_ceil(hands)
                }
            };
            money = money.checked_add(weekly.checked_mul(weeks)?)?;
        }
        share.money = Money(i64::try_from(money).ok()?);
        Some(share)
    }

    /// The error for an establishment of its kind.
    fn too_much(&self) -> PopulateError {
        PopulateError::TooMuch {
            what: "kind of establishment",
            id: self.kind.id.clone(),
        }
    }
}

#[cfg(test)]
mod tests;
