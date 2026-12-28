//! The shares of a harvest that dues take at the field.
//!
//! "Dues" in `docs/specs/ruleset.md` specifies the rules.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::levies::{DueAmount, HarvestShare, Levy, LevyBase, LevyDue};
use tenure_core::ruleset::obligation::Denomination;
use tenure_core::ruleset::production::Crop;

use crate::switches::is_in_force;

/// The parts in which the share of a harvest is counted.
pub(super) const SHARE_PARTS: u128 = 1_000_000_000;

/// The dues that take a share of a harvest, each after all those that are taken before it.
///
/// A ruleset may come from anybody, and have a chain of dues as long as itself, so the chains are
/// followed in loops and not by recursion.
pub(super) struct FieldDues<'a> {
    dues: Vec<FieldDue<'a>>,
}

struct FieldDue<'a> {
    levy: &'a Levy,
    due: &'a LevyDue,
    shares: &'a [HarvestShare],
    /// Whether it is charged, by the switches.
    charged: bool,
    /// The positions of the dues that it names as taken before it.
    after: Vec<usize>,
}

impl<'a> FieldDues<'a> {
    pub(super) fn read(ruleset: &'a Ruleset) -> Self {
        let levies = ruleset.mechanisms.levies.levies.iter();
        let dues = levies.filter_map(|levy| match &levy.base {
            LevyBase::Due(due) => match &due.amount {
                DueAmount::Harvest { shares, after } => Some((levy, &**due, &shares[..], after)),
                _ => None,
            },
            _ => None,
        });
        let dues: Vec<_> = dues.collect();
        let named = dues.iter().enumerate();
        let named: BTreeMap<_, _> = named.map(|(at, (levy, ..))| (&levy.id, at)).collect();
        let after = dues.iter().map(|(_, _, _, after)| {
            let after = after.iter().filter_map(|before| named.get(before).copied());
            after.collect()
        });
        let after: Vec<Vec<usize>> = after.collect();
        let order = in_order(&after);
        let mut place = vec![0; dues.len()];
        for (at, &due) in order.iter().enumerate() {
            place[due] = at;
        }
        let dues = order.iter().map(|&at| {
            let (levy, due, shares, _) = dues[at];
            FieldDue {
                levy,
                due,
                shares,
                charged: is_in_force(ruleset, levy.when.as_ref()),
                after: after[at].iter().map(|&before| place[before]).collect(),
            }
        });
        Self {
            dues: dues.collect(),
        }
    }

    /// The share of what a crop yields of a good that the dues of a tenure take, in
    /// [`SHARE_PARTS`].
    pub(super) fn taken(&self, crop: &Crop, good: &Id, tenure: &Id) -> u128 {
        let mut taken = vec![0; self.dues.len()];
        for (at, due) in self.dues.iter().enumerate() {
            if let Some(share) = due.share(crop, good, tenure) {
                let before = self.before(at).map(|before| taken[before]).sum();
                taken[at] = SHARE_PARTS.saturating_sub(before) * share / 1000;
            }
        }
        taken.iter().sum::<u128>().min(SHARE_PARTS)
    }

    /// The positions of all the dues that are taken before one, those that it does not name but
    /// that are taken before one that it does included.
    fn before(&self, at: usize) -> impl Iterator<Item = usize> {
        let mut seen = vec![false; at];
        let mut waiting = self.dues[at].after.clone();
        while let Some(before) = waiting.pop() {
            if !seen[before] {
                seen[before] = true;
                waiting.extend(&self.dues[before].after);
            }
        }
        let seen = seen.into_iter().enumerate();
        seen.filter_map(|(before, seen)| seen.then_some(before))
    }
}

impl FieldDue<'_> {
    /// The share that it takes, in thousandths, of what a crop yields of a good on a holding of a
    /// tenure. It is `None` if it takes none, as where its terms are in another good.
    fn share(&self, crop: &Crop, good: &Id, tenure: &Id) -> Option<u128> {
        if !self.charged || self.due.tenure.as_ref() != Some(tenure) {
            return None;
        }
        let terms = self.due.land_terms.iter();
        let mut terms = terms.filter(|terms| terms.land == crop.land_kind);
        let terms = terms.next().map_or(&self.levy.terms, |own| &own.terms);
        let in_good = matches!(&terms.denomination, Denomination::Good { good: of } if of == good);
        let mut shares = self.shares.iter();
        let share = shares.find(|share| share.crop.as_ref() == Some(&crop.id));
        share
            .filter(|_| in_good)
            .map(|share| share.share.get().into())
    }
}

/// The positions of `after`, each after all those in its own list. Loading refuses dues that are
/// taken after one another in a loop, so all of them are there.
fn in_order(after: &[Vec<usize>]) -> Vec<usize> {
    let mut followers = vec![Vec::new(); after.len()];
    for (at, before) in after.iter().enumerate() {
        for &before in before {
            followers[before].push(at);
        }
    }
    let mut waits_for: Vec<_> = after.iter().map(Vec::len).collect();
    let mut order: Vec<_> = (0..after.len()).filter(|&at| waits_for[at] == 0).collect();
    let mut next = 0;
    while let Some(&at) = order.get(next) {
        next += 1;
        for &follower in &followers[at] {
            waits_for[follower] -= 1;
            if waits_for[follower] == 0 {
                order.push(follower);
            }
        }
    }
    assert_eq!(
        order.len(),
        after.len(),
        "no dues are taken after one another in a loop"
    );
    order
}
