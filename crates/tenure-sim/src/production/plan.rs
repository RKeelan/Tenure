//! What the establishments go by on a day: the recipes that they work, the terms on which their
//! people are hired and how long it is worked. It is read from the ruleset once a day.

use std::collections::BTreeSet;

use tenure_core::document::Id;
use tenure_core::fixed::{Money, Price, Quantity};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::obligation::Denomination;
use tenure_core::ruleset::production;
use tenure_core::ruleset::work::{EstablishmentKind, Keep, Period, TermOfHire};
use tenure_core::ruleset::working_time::Latitude;

use super::maker_kind;
use crate::accounts::{Asset, Good};
use crate::hours::{WorkingDay, falls_on};
use crate::switches::is_in_force;

/// What the establishments go by on a day.
pub struct Plan<'a> {
    /// The kinds of establishment, in the ruleset's order.
    pub kinds: Vec<KindOfDay<'a>>,
    /// The terms on which people are hired, in the order of their positions in a run, in which
    /// those of the bonds come first. A bond is not a term of hire.
    pub hires: Vec<Option<Hire>>,
    /// What a day or a batch earns on each of those terms, by the same positions. It is `None` for a
    /// bond, and for a term whose pay is not entered in the ledger.
    pub pays: Vec<Option<Pay>>,
    /// How long it is worked, and the stoppages.
    pub working_day: WorkingDay<'a>,
}

impl<'a> Plan<'a> {
    /// Reads the plan of the day with the date `date`, in days from 1 January 1970 in the modern
    /// calendar, for a settlement of the kind `settlement_kind` at a `latitude`. `prices` has the
    /// price of each of the ruleset's goods, by their positions.
    ///
    /// A mark whose days are not worked out is taken not to fall.
    /// [`populate`](crate::populate::populate) refuses to start a run with one.
    ///
    /// # Panics
    ///
    /// If `prices` has fewer goods than the ruleset.
    #[must_use]
    pub fn read(
        ruleset: &'a Ruleset,
        settlement_kind: Option<&Id>,
        latitude: Option<Latitude>,
        date: i64,
        prices: &[Price],
    ) -> Self {
        Self {
            kinds: kinds_of_day(ruleset, settlement_kind, date, prices),
            hires: hires(ruleset, settlement_kind, date, prices),
            pays: pays(ruleset, settlement_kind, date),
            working_day: WorkingDay::read(ruleset, settlement_kind, latitude, date),
        }
    }
}

/// A kind of establishment on a day.
pub struct KindOfDay<'a> {
    pub id: &'a Id,
    /// The occupations of its posts, each once.
    pub occupations: Vec<&'a Id>,
    /// The occupation of each post, as a position among them.
    pub posts: Vec<usize>,
    /// The recipes that it works that day, from the first inputs to the last goods.
    pub recipes: Vec<Recipe>,
}

/// A recipe that a kind of establishment works for itself. The flow goods are left out.
pub struct Recipe {
    /// Its position among the ruleset's.
    pub number: u16,
    /// The first of its outputs, which it is worked for, and how much of it a batch makes.
    pub product: (Good, i64),
    /// What a batch uses.
    pub inputs: Vec<(Good, i64)>,
    /// What a batch makes.
    pub outputs: Vec<(Good, i64)>,
    /// The minutes that a batch takes of each occupation, by the position of the occupation among
    /// those of the kind.
    pub labour: Vec<(usize, u32)>,
    /// What the outputs of a batch are worth, less its inputs.
    pub gain: i128,
}

/// How a person who is hired comes to work, and for how much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hire {
    /// For a term, on every day of it.
    Term,
    /// Only on a summons, which the making of goods is not.
    Retained,
    /// When called, for so much a day.
    Day(i64),
    /// When called, for so much a batch.
    Piece(i64),
}

/// What somebody who is hired earns by a day or a batch, in what they are paid in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pay {
    pub asset: Asset,
    /// Base units of money, or the good's [`Quantity`].
    pub amount: i64,
}

/// Reads the kinds of establishment, with the recipes that each works on a date.
fn kinds_of_day<'a>(
    ruleset: &'a Ruleset,
    settlement_kind: Option<&Id>,
    date: i64,
    prices: &[Price],
) -> Vec<KindOfDay<'a>> {
    let recipes = ruleset.mechanisms.production.recipes.iter();
    let recipes = recipes.zip(0..).filter(|(recipe, _)| {
        let falls = |mark| falls_on(ruleset, settlement_kind, mark, date) == Some(true);
        is_in_force(ruleset, recipe.when.as_ref()) && recipe.season.as_ref().is_none_or(falls)
    });
    let recipes: Vec<_> = recipes
        .filter_map(|(recipe, number)| Some((maker_kind(recipe)?, number, recipe)))
        .collect();
    let kinds = ruleset.mechanisms.work.establishments.iter();
    let kinds = kinds.map(|kind: &EstablishmentKind| {
        let mut occupations: Vec<&Id> = Vec::new();
        let posts = kind.posts.iter().map(|post| {
            let known = occupations
                .iter()
                .position(|&known| *known == post.occupation);
            known.unwrap_or_else(|| {
                occupations.push(&post.occupation);
                occupations.len() - 1
            })
        });
        let posts = posts.collect();
        let recipes = recipes.iter().filter(|(maker, ..)| **maker == kind.id);
        let recipes = recipes.filter_map(|&(_, number, recipe)| {
            Recipe::read(ruleset, number, recipe, &occupations, prices)
        });
        KindOfDay {
            id: &kind.id,
            recipes: in_order(recipes.collect()),
            occupations,
            posts,
        }
    });
    kinds.collect()
}

impl Recipe {
    /// The most batches that can be begun with the goods that there are, or `None` if it uses none.
    /// `stock` has how much there is of the good at a position.
    #[must_use]
    pub fn most(&self, stock: impl Fn(usize) -> i128) -> Option<i128> {
        let inputs = self.inputs.iter();
        let batches = inputs
            .map(|&(good, quantity)| stock(usize::from(good.0)).max(0) / i128::from(quantity));
        batches.min()
    }

    /// Reads a recipe, or gives `None` if its product is not kept in a store.
    fn read(
        ruleset: &Ruleset,
        number: u16,
        recipe: &production::Recipe,
        occupations: &[&Id],
        prices: &[Price],
    ) -> Option<Self> {
        let kept = |amounts: &[production::Amount]| -> Vec<(Good, i64)> {
            let goods = amounts.iter().filter_map(|amount| {
                let good = stored_good(ruleset, &amount.good)?;
                Some((good, amount.quantity.get().0))
            });
            goods.collect()
        };
        let (inputs, outputs) = (kept(&recipe.inputs), kept(&recipe.outputs));
        let product = stored_good(ruleset, &recipe.outputs.first()?.good)?;
        let product = *outputs.iter().find(|&&(good, _)| good == product)?;
        let labour = recipe.labour.iter().filter_map(|labour| {
            let occupation = labour.occupation.as_ref()?;
            let occupation = occupations.iter().position(|&known| known == occupation);
            let occupation = occupation.expect("loading a ruleset checks that a post has it");
            Some((occupation, labour.minutes.get()))
        });
        let worth = |goods: &[(Good, i64)]| -> i128 {
            let sums = goods
                .iter()
                .map(|&(good, quantity)| i128::from(worth(prices, good, quantity).0));
            sums.sum()
        };
        Some(Self {
            number,
            product,
            gain: worth(&outputs) - worth(&inputs),
            inputs,
            outputs,
            labour: labour.collect(),
        })
    }
}

/// The position of a good that is kept in stores, or `None` for a flow good.
pub(super) fn stored_good(ruleset: &Ruleset, good: &Id) -> Option<Good> {
    let mut goods = ruleset.mechanisms.goods.goods.iter().zip(0..);
    let good = goods.find(|(declared, _)| declared.id == *good);
    let (good, at) = good.expect("loading a ruleset resolves its references");
    good.flow.is_none().then_some(Good(at))
}

/// What so much of a good is worth.
fn worth(prices: &[Price], good: Good, quantity: i64) -> Money {
    let price = prices[usize::from(good.0)];
    price.checked_cost(Quantity(quantity)).unwrap_or(Money::MAX)
}

/// Puts a kind's recipes in the order in which they are worked: each after those that make one of
/// its inputs, and otherwise as the ruleset has them. If some make their inputs from one another in
/// a circle, the first of them in the ruleset goes first, after whatever else makes an input for
/// them.
fn in_order(recipes: Vec<Recipe>) -> Vec<Recipe> {
    // The other recipes that make an input of each.
    let makers = recipes.iter().map(|user| {
        let makers = recipes.iter().enumerate().filter(|(_, maker)| {
            let product = maker.product.0;
            maker.number != user.number && user.inputs.iter().any(|&(good, _)| good == product)
        });
        makers.map(|(at, _)| at).collect()
    });
    let makers: Vec<Vec<usize>> = makers.collect();
    let mut left: BTreeSet<usize> = (0..recipes.len()).collect();
    let mut recipes: Vec<_> = recipes.into_iter().map(Some).collect();
    let mut ordered = Vec::with_capacity(recipes.len());
    while !left.is_empty() {
        // The first that waits for none but those that wait for it too.
        let next = left.iter().copied().find(|&at| {
            let mut before = waits_for(at, &makers, &left).into_iter();
            before.all(|maker| waits_for(maker, &makers, &left).contains(&at))
        });
        let next = next.expect("some recipe waits for no other, or a circle of them does");
        left.remove(&next);
        ordered.extend(recipes[next].take());
    }
    ordered
}

/// Those of the recipes `left` that go before a recipe: the `makers` of its inputs, the makers of
/// theirs, and so on. It is one of them itself if it is on a circle.
fn waits_for(recipe: usize, makers: &[Vec<usize>], left: &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    let mut next = vec![recipe];
    while let Some(user) = next.pop() {
        for maker in &makers[user] {
            if left.contains(maker) && found.insert(*maker) {
                next.push(*maker);
            }
        }
    }
    found
}

/// How much a term of hire pays, by its first rate for the kind of settlement that is for no season
/// or for one that `falls`. It is `None` if the term has no pay or no such rate.
pub(super) fn rate_of(
    term: &TermOfHire,
    settlement_kind: Option<&Id>,
    falls: impl Fn(&Id) -> bool,
) -> Option<i64> {
    let mut rates = term.pay.as_ref()?.rates.iter();
    let rate = rates.find(|rate| {
        let kinds = &rate.settlement_kinds;
        rate.season.as_ref().is_none_or(&falls)
            && (kinds.is_empty() || settlement_kind.is_some_and(|kind| kinds.contains(kind)))
    });
    Some(rate?.amount.get())
}

/// Reads the terms on which people are hired on a date.
fn hires(
    ruleset: &Ruleset,
    settlement_kind: Option<&Id>,
    date: i64,
    prices: &[Price],
) -> Vec<Option<Hire>> {
    let falls = |mark: &Id| falls_on(ruleset, settlement_kind, mark, date) == Some(true);
    let hire = |term: &TermOfHire| {
        let pay = || {
            let pay = term.pay.as_ref()?;
            let amount = rate_of(term, settlement_kind, falls)?;
            match &pay.terms.denomination {
                Denomination::Money {} => Some(amount),
                Denomination::Good { good } => {
                    Some(worth(prices, stored_good(ruleset, good)?, amount).0)
                }
                // What these are worth is not worked out, so they are taken as nothing.
                Denomination::ReckoningUnit { .. } | Denomination::Labour { .. } => None,
            }
        };
        match term.period {
            Period::Term { .. } => Hire::Term,
            Period::Retained { .. } => Hire::Retained,
            Period::Day {} => Hire::Day(pay().unwrap_or(0)),
            Period::Piece {} => Hire::Piece(pay().unwrap_or(0)),
        }
    };
    let mechanisms = &ruleset.mechanisms;
    let bonds = mechanisms.society.bonds.iter().map(|_| None);
    let terms = mechanisms.work.terms_of_hire.iter();
    bonds.chain(terms.map(|term| Some(hire(term)))).collect()
}

/// Reads what a day or a batch earns on each term of hire on a date.
fn pays(ruleset: &Ruleset, settlement_kind: Option<&Id>, date: i64) -> Vec<Option<Pay>> {
    let falls = |mark: &Id| falls_on(ruleset, settlement_kind, mark, date) == Some(true);
    let pay = |term: &TermOfHire| {
        // Nobody knows which household of their own the pay of a resident would go to.
        if term.keep == Some(Keep::Resident) {
            return None;
        }
        let asset = match &term.pay.as_ref()?.terms.denomination {
            Denomination::Money {} => Asset::Money,
            Denomination::Good { good } => Asset::Good(stored_good(ruleset, good)?),
            Denomination::ReckoningUnit { .. } | Denomination::Labour { .. } => return None,
        };
        let amount = rate_of(term, settlement_kind, falls)?;
        Some(Pay { asset, amount })
    };
    let mechanisms = &ruleset.mechanisms;
    let bonds = mechanisms.society.bonds.iter().map(|_| None);
    bonds
        .chain(mechanisms.work.terms_of_hire.iter().map(pay))
        .collect()
}

#[cfg(test)]
pub(super) mod tests;
