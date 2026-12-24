//! Who gets what when several rows of a run want more of a thing than there is, specified in
//! `docs/specs/claims.md`.
//!
//! A system gathers all the claims, settles them here, and then applies the result:
//!
//! - [`share`] divides a quantity in proportion to what each claimant sought, such as the stock of
//!   a short market among its buyers;
//! - [`assign`] gives out places that cannot be divided, such as homes and posts, each to the
//!   claimants who stand best for it.
//!
//! Neither result depends on the order in which the claims are given. What is left to chance is
//! left to random numbers that the caller supplies, keyed as the specification says.

use std::collections::BinaryHeap;
use std::mem;

/// A claim on a share of a quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    /// The claimant's identifier.
    pub id: u64,
    /// How much it seeks, in whole units of whatever is short.
    pub sought: i64,
}

/// Divides `amount` among `wants` in proportion to what each seeks, and returns the shares in the
/// order of `wants`. If there is enough for all, each gets what it seeks.
///
/// Otherwise the shares sum to exactly `amount`. Each is the exact share rounded down or up to a
/// whole unit, and so is never more than was sought. `start` is a random number that decides who
/// has a share rounded up, and over many of them each claimant's shares average its exact share.
///
/// The claimants are taken by identifier, and what is left of each one's exact share after
/// rounding down is carried to the next. The first is given a random remainder to begin with.
///
/// # Panics
///
/// If `amount` or what a claimant seeks is negative, two claims have the same identifier, or the
/// sum of what is sought does not fit in an `i64`.
#[must_use]
pub fn share(amount: i64, wants: &[Want], start: u64) -> Vec<i64> {
    assert!(amount >= 0, "the amount to share is negative");
    let order = by_identifier(wants, |want| want.id);
    let mut total = 0_i64;
    for want in wants {
        assert!(want.sought >= 0, "a claimant seeks a negative amount");
        total = total
            .checked_add(want.sought)
            .expect("the sum of what is sought fits in 64 bits");
    }
    if amount >= total {
        return wants.iter().map(|want| want.sought).collect();
    }
    // From here `total` is above zero. Each product is of two numbers below 2⁶⁴, so it fits.
    let [amount, total] = [amount, total].map(|value| u128::from(value.cast_unsigned()));
    let mut remainder = (u128::from(start) * total) >> 64;
    let mut shares = vec![0; wants.len()];
    for index in order {
        let exact = amount * u128::from(wants[index].sought.cast_unsigned()) + remainder;
        // At most what was sought, since `amount` is below `total` and so is the remainder.
        shares[index] = (exact / total) as i64;
        remainder = exact % total;
    }
    shares
}

/// One who seeks a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claimant {
    /// The claimant's identifier, which decides between equal lots.
    pub id: u64,
    /// The claimant's lot, a random number. Between claims of equal rank, the lowest lot is best.
    pub lot: u64,
}

/// A place that a claimant would take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    /// The place, as its position in the list of openings.
    pub place: u32,
    /// How the claimant ranks for this place, 0 being the best.
    pub rank: u32,
}

/// A claim that a place holds. The least is the best.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Held {
    rank: u32,
    lot: u64,
    id: u64,
    claimant: usize,
}

/// Gives places to claimants, and returns the place each one gets, in the order of `claimants`.
///
/// `openings` is how many claimants each place takes. `choice(claimant, n)` is the claimant's
/// `n`th choice, both counted from 0, or `None` if it has no more. It must give the same answer
/// each time, and every claimant's choices must come to an end, or this may never return.
///
/// Each claimant asks for its first choice. A place with more claims than openings keeps the best,
/// by rank, then lot, then identifier. Whoever it refuses or puts out asks for their next choice.
/// So nobody is refused a place that goes to a worse claim than their own, or that stays open. A
/// place that is not among a claimant's choices may stay open while the claimant gets none.
///
/// # Panics
///
/// If two claimants have the same identifier, or a choice is of a place that does not exist.
#[must_use]
pub fn assign(
    openings: &[u32],
    claimants: &[Claimant],
    choice: impl Fn(usize, usize) -> Option<Choice>,
) -> Vec<Option<u32>> {
    // This is only for the check that they differ. The result is the same in any order.
    let _ = by_identifier(claimants, |claimant| claimant.id);
    // The claims that each place holds, with the worst on top.
    let mut held: Vec<BinaryHeap<Held>> = vec![BinaryHeap::new(); openings.len()];
    // How many choices each claimant has asked for.
    let mut asked = vec![0; claimants.len()];
    for first in 0..claimants.len() {
        let mut asking = first;
        while let Some(Choice { place, rank }) = choice(asking, asked[asking]) {
            asked[asking] += 1;
            let place = place as usize;
            let Claimant { id, lot } = claimants[asking];
            let claim = Held {
                rank,
                lot,
                id,
                claimant: asking,
            };
            let holders = &mut held[place];
            if holders.len() < openings[place] as usize {
                holders.push(claim);
                break;
            }
            // A place without openings holds nobody and refuses everyone.
            if let Some(mut worst) = holders.peek_mut()
                && claim < *worst
            {
                asking = mem::replace(&mut *worst, claim).claimant;
            }
        }
    }
    let mut places = vec![None; claimants.len()];
    for (place, holders) in held.iter().enumerate() {
        for claim in holders {
            places[claim.claimant] = Some(place as u32);
        }
    }
    places
}

/// The positions of `rows` in the order of their identifiers.
///
/// # Panics
///
/// If two have the same identifier.
fn by_identifier<T>(rows: &[T], id: impl Fn(&T) -> u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_unstable_by_key(|&index| id(&rows[index]));
    assert!(
        order
            .windows(2)
            .all(|pair| id(&rows[pair[0]]) != id(&rows[pair[1]])),
        "a claimant is given twice"
    );
    order
}

#[cfg(test)]
mod tests;
