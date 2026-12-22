//! What a quantity of each good is worth as a staple: the most rations it can become.
//!
//! The members of the staple are worth the rations they are. Any other good is worth what a
//! recipe makes of it, as though its other inputs were free where nature gives them. So valued,
//! no recipe makes more rations than went into it, and the food a city can have is at most the
//! worth of what is harvested and bought.

use std::collections::{BTreeMap, BTreeSet};

use super::RATION;
use crate::document::Id;
use crate::ruleset::Ruleset;
use crate::ruleset::goods::Need;
use crate::ruleset::production::{Amount, ProductionSection, Take, Venue};
use crate::ruleset::society::{Ladder, Want};

/// The rations, in billionths, that one thousandth of a good's unit, or one item of it, can
/// become. A good not among them can become none.
pub(super) type Worths<'r> = BTreeMap<&'r Id, u128>;

/// The worth of the members of the need that `pick` accepts first on each ladder of wants, among
/// the rungs that apply every day. `None` if some ladder has no such rung, since a household that
/// spends by it needs none of the goods, or if every good that fills the need is forbidden on some
/// day, when it may go without.
///
/// Where classes differ, a good is worth what it is to the class that needs least of it.
pub(super) fn of_need<'r>(
    ruleset: &'r Ruleset,
    pick: impl Fn(&Need) -> bool,
) -> Option<Worths<'r>> {
    let mut worths = Worths::new();
    let ladders: Vec<&Ladder> = ruleset.mechanisms.society.ladders().collect();
    if ladders.is_empty() {
        return None;
    }
    for ladder in ladders {
        let (need, quantity) = ladder
            .rungs
            .iter()
            .filter(|rung| rung.marks.is_empty())
            .find_map(|rung| match &rung.want {
                Want::Need { need, quantity, .. } => {
                    let need = ruleset.mechanisms.goods.needs.get(need.as_str())?;
                    pick(need).then(|| (need, positive(quantity.get().0)))
                }
                _ => None,
            })?;
        if need.members.iter().all(|m| !m.forbidden.is_empty()) {
            return None;
        }
        for member in &need.members {
            // A ration is `quantity` thousandths of a unit of the need, each unit of which takes
            // the member's own quantity of the good.
            let ration = quantity.saturating_mul(positive(member.quantity.get().0));
            let worth = (RATION * 1000).div_ceil(ration);
            let entry = worths.entry(&member.good).or_default();
            *entry = worth.max(*entry);
        }
    }
    Some(worths)
}

/// The worth of every good as the staple: the first need of each ladder of wants. `None` if the
/// ruleset sets no limit on it: some class has no such need, a good that is not harvested can
/// become the staple, as the catch of a fishery can, or recipes make more of a good out of itself.
pub(super) fn of_staple(ruleset: &Ruleset) -> Option<Worths<'_>> {
    let mut worths = of_need(ruleset, |_| true)?;
    let free = free(ruleset);
    let recipes = &ruleset.mechanisms.production.recipes;
    // Each round carries worth back through one more recipe. No chain needs more rounds than there
    // are recipes, so worth that still rises after them does so without end.
    let mut rounds = 0..=recipes.len();
    loop {
        rounds.next()?;
        let mut changed = false;
        for recipe in recipes {
            let made = total(&worths, &recipe.outputs)?;
            if made == 0 {
                continue;
            }
            for input in recipe.inputs.iter().filter(|i| !free.contains(&i.good)) {
                let worth = made.div_ceil(positive(input.quantity.get().0));
                let entry = worths.entry(&input.good).or_default();
                if *entry < worth {
                    *entry = worth;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let bounded = worths.keys().all(|good| !free.contains(*good));
    bounded.then_some(worths)
}

/// The worth of `amounts` together, or `None` for one too large to hold.
pub(super) fn total(worths: &Worths<'_>, amounts: &[Amount]) -> Option<u128> {
    amounts.iter().try_fold(0_u128, |sum, amount| {
        let worth = worths.get(&amount.good).copied().unwrap_or(0);
        sum.checked_add(worth.checked_mul(positive(amount.quantity.get().0))?)
    })
}

/// A quantity or a number as an amount, at least 1, which the ruleset's checks require of it.
pub(super) fn positive(n: i64) -> u128 {
    u128::try_from(n).unwrap_or(1).max(1)
}

/// The goods that can be had without a harvest: flow goods, the output of herds, of sites of
/// extraction and of common rights, and whatever is made of these alone. How much of them there
/// is, the document does not bound.
fn free(ruleset: &Ruleset) -> BTreeSet<&Id> {
    let ProductionSection {
        recipes,
        herds,
        common_rights,
        ..
    } = &ruleset.mechanisms.production;
    let flows = ruleset.mechanisms.goods.goods.iter();
    let mut free: BTreeSet<&Id> = flows.filter(|good| good.is_flow()).map(|g| &g.id).collect();
    free.extend(herds.iter().flat_map(|herd| &herd.outputs).map(|o| &o.good));
    free.extend(common_rights.iter().filter_map(|right| match &right.takes {
        Take::Good { good, .. } => Some(good),
        Take::Grazing { .. } => None,
    }));
    loop {
        let before = free.len();
        for recipe in recipes {
            if matches!(recipe.venue, Venue::Site { .. })
                || recipe.inputs.iter().all(|input| free.contains(&input.good))
            {
                free.extend(recipe.outputs.iter().map(|output| &output.good));
            }
        }
        if free.len() == before {
            return free;
        }
    }
}
