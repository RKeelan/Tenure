//! How many people each household of a town has.
//!
//! "Sizes of households" in `docs/specs/run-state.md` specifies the rules: who is left out of a
//! household that has no room for all, who goes short when a town may not have as many people of a
//! status as its households would keep, and the factor on births that brings the town to its mean
//! size of household. Nobody is drawn here. The steps are in the order of this file.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use super::families::MOST_BIRTHS;
use super::{Fit, MeanSize};

/// The least that the factor on births may be, in thousandths.
const LEAST_BIRTHS: u32 = 500;

/// The people whom an ordinary household would have with room for all.
#[derive(Default)]
pub(super) struct Makeup {
    /// The number who are there whatever the factor on births is, but for dependants who are drawn.
    pub(super) members: u64,
    /// Whether they include a spouse who is drawn.
    pub(super) drawn_spouse: bool,
    /// The least factor on births at which each child is born, eldest first.
    pub(super) children: Vec<u32>,
    /// The dependants of each kind that it keeps.
    pub(super) wants: Vec<Want>,
    /// The number of people that the document gives it.
    pub(super) size: Option<u64>,
    /// The most people that its home holds, if there is a limit.
    pub(super) home: Option<u64>,
}

/// How many dependants of a kind a household keeps beyond those whom the document gives.
#[derive(Clone, Copy, Debug)]
pub(super) struct Want {
    /// The kind, as an index into the town's kinds.
    pub(super) kind: usize,
    pub(super) number: u64,
    /// How many more it may keep, if there is a limit.
    pub(super) more: Option<u64>,
}

/// Who of the people of a [`Makeup`] are there.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Present {
    /// Whether the spouse is, if one is drawn.
    pub(super) spouse: bool,
    /// The children, as indices into those of the makeup.
    pub(super) children: Vec<usize>,
    /// The number of dependants of each kind that the household keeps, in the makeup's order.
    pub(super) dependants: Vec<u64>,
}

impl Makeup {
    /// Who is there at a factor on births: everyone, unless they are more than the household's size
    /// or than its home holds, or fewer than its size.
    fn present(&self, births: u32) -> Present {
        let born = |&(_, &least): &(usize, &u32)| least <= births;
        let children = self.children.iter().enumerate().filter(born);
        let mut present = Present {
            spouse: true,
            children: children.map(|(at, _)| at).collect(),
            dependants: self.wants.iter().map(|want| want.number).collect(),
        };
        let Some(limit) = self.size.or(self.home) else {
            return present;
        };
        // The document gives a size to a household whose spouse it does not name.
        present.spouse = !(self.drawn_spouse && self.size.is_some() && self.members > limit);
        let mut room = limit.saturating_sub(self.settled(&present));
        // Dependants are left out first, those that the class lists last before the others, and
        // then the eldest children.
        let kept = present.children.len().min(as_index(room));
        let eldest = present.children.len() - kept;
        present.children.drain(..eldest);
        room -= kept as u64;
        for number in &mut present.dependants {
            *number = room.min(*number);
            room -= *number;
        }
        if self.size.is_none() || room == 0 {
            return present;
        }

        // A household short of its size has the children whom the least greater factors would give
        // it, and then more dependants.
        let mut unborn: Vec<_> = self.children.iter().zip(0..).collect();
        unborn.retain(|(least, _)| **least > births);
        unborn.sort_unstable();
        unborn.truncate(as_index(room));
        room -= unborn.len() as u64;
        present.children.extend(unborn.iter().map(|(_, at)| *at));
        present.children.sort_unstable();
        for (number, want) in present.dependants.iter_mut().zip(&self.wants) {
            let more = want.more.map_or(room, |more| room.min(more));
            *number += more;
            room -= more;
        }
        present
    }

    /// The number of those present who are not drawn children or dependants.
    fn settled(&self, present: &Present) -> u64 {
        self.members - u64::from(!present.spouse)
    }

    /// The number of those present.
    pub(super) fn count(&self, present: &Present) -> u64 {
        let family = self.settled(present) + present.children.len() as u64;
        family + present.dependants.iter().sum::<u64>()
    }

    /// Adds to `fit` how well those present at a factor on births fit the household's size and its
    /// home.
    fn add_to(&self, fit: &mut Fit, present: &Present, births: u32) {
        let born = self.children.iter().filter(|least| **least <= births);
        let wants = self.wants.iter().zip(&present.dependants);
        let left_out = !present.spouse
            || present.children.len() < born.count()
            || wants.clone().any(|(want, number)| *number < want.number);
        fit.cut += usize::from(left_out);
        let limit = self.size.or(self.home);
        let over = limit.is_some_and(|limit| self.settled(present) > limit);
        fit.overfull += usize::from(over);
        let short = self.size.is_some_and(|size| self.count(present) < size);
        fit.short += usize::from(short);
        let crowded = self
            .size
            .is_some_and(|size| self.home.is_some_and(|home| size > home));
        fit.crowded += usize::from(crowded);
    }
}

/// A number of people as a number of rows, which it is no more than.
fn as_index(number: u64) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}

/// A limit to how many of a town's people hold a status that is held under a bond.
#[derive(Clone, Debug)]
pub(super) struct Share {
    /// The least and the most of the share added together, in thousandths, and so twice the
    /// midpoint.
    pub(super) range: u64,
    /// The number who hold the status before any dependants are drawn.
    pub(super) held: u64,
}

/// The households of a town, before anyone is left out.
pub(super) struct Headcount {
    pub(super) households: Vec<Makeup>,
    /// The share that limits each kind of dependant, as an index into the shares, if one does. The
    /// kinds are in the order of their classes.
    pub(super) kinds: Vec<Option<usize>>,
    pub(super) shares: Vec<Share>,
    /// The number of people in institutional households.
    pub(super) others: u64,
}

/// How many people a town has at a factor on births.
struct Count {
    /// The people of the ordinary households whose size the document does not give.
    people: u64,
    /// The most dependants that those households may have under each share.
    most: Vec<u64>,
}

/// The people of a town.
pub(super) struct Settled {
    pub(super) size: MeanSize,
    pub(super) fit: Fit,
    /// Who is there of each ordinary household.
    pub(super) present: Vec<Present>,
}

impl Headcount {
    /// The number of people of the ordinary households at the ruleset's births, if no share limits
    /// their dependants.
    pub(super) fn unlimited(&self) -> u64 {
        let households = self.households.iter();
        let count = |household: &Makeup| household.count(&household.present(1000));
        households.map(count).sum()
    }

    /// The number of households that the mean size is of.
    fn counted(&self) -> u64 {
        let households = self.households.iter();
        households.filter(|own| own.size.is_none()).count() as u64
    }

    /// Counts the people at a factor on births, which are no fewer at a greater factor. The
    /// households whose size the document gives keep their dependants, and the others have what the
    /// shares leave.
    fn count(&self, births: u32) -> Count {
        let mut others = self.others;
        let mut people = 0;
        let mut wanted = vec![0; self.shares.len()];
        let mut held: Vec<_> = self.shares.iter().map(|share| share.held).collect();
        for household in &self.households {
            let present = household.present(births);
            let mut count = household.count(&present);
            let counts = if household.size.is_some() {
                &mut held
            } else {
                &mut wanted
            };
            for (want, number) in household.wants.iter().zip(&present.dependants) {
                if let Some(share) = self.kinds[want.kind] {
                    counts[share] += number;
                    if household.size.is_none() {
                        count -= number;
                    }
                }
            }
            if household.size.is_some() {
                others += count;
            } else {
                people += count;
            }
        }
        let mut dependants: u64 = wanted.iter().sum();
        loop {
            // Fewer dependants make fewer people, of whom the share is less.
            let residents = others + people + dependants;
            let shares = self.shares.iter().zip(&held);
            let most = shares.map(|(share, held)| {
                let most = residents.saturating_mul(share.range) / 2000;
                most.saturating_sub(*held)
            });
            let most: Vec<_> = most.collect();
            let kept = wanted.iter().zip(&most);
            let kept = kept.map(|(wanted, most)| wanted.min(most)).sum();
            if kept == dependants {
                let people = people + kept;
                return Count { people, most };
            }
            dependants = kept;
        }
    }

    /// The factor on births that brings the mean size within the range `wanted`, in people. It is
    /// 1000 thousandths if the mean is within the range already, and otherwise the nearest that
    /// brings it to the range, or if none does, the last that a run allows.
    fn births(&self, wanted: Option<(u32, u32)>) -> u32 {
        let Some((least, most)) = wanted else {
            return 1000;
        };
        let counted = self.counted();
        let enough = |births| self.count(births).people >= counted * u64::from(least);
        let too_many = |births| self.count(births).people > counted * u64::from(most);
        // The first factor from `from` to `to` at which something holds that holds at every greater
        // one, or `to` if there is none.
        let first = |mut from: u32, mut to: u32, holds: &dyn Fn(u32) -> bool| {
            while from < to {
                let middle = u32::midpoint(from, to);
                if holds(middle) {
                    to = middle;
                } else {
                    from = middle + 1;
                }
            }
            to
        };
        if !enough(1000) {
            first(1000, MOST_BIRTHS, &enough)
        } else if too_many(1000) {
            LEAST_BIRTHS.max(first(LEAST_BIRTHS, 1000, &too_many) - 1)
        } else {
            1000
        }
    }

    /// Settles who is there. `turn` is the turn of a household, by its index, for a kind of
    /// dependant.
    pub(super) fn settle(
        &self,
        wanted: Option<(u32, u32)>,
        turn: impl Fn(usize, usize) -> u64,
    ) -> Settled {
        let births = self.births(wanted);
        let count = self.count(births);
        let mut fit = Fit::default();
        let mut present = Vec::new();
        for household in &self.households {
            let here = household.present(births);
            household.add_to(&mut fit, &here, births);
            present.push(here);
        }
        for (share, &most) in count.most.iter().enumerate() {
            let mut claims = Vec::new();
            let mut places = Vec::new();
            for (at, household) in self.households.iter().enumerate() {
                for (nth, want) in household.wants.iter().enumerate() {
                    if household.size.is_none() && self.kinds[want.kind] == Some(share) {
                        claims.push(Claim {
                            kind: want.kind,
                            number: present[at].dependants[nth],
                            turn: turn(at, want.kind),
                        });
                        places.push((at, nth));
                    }
                }
            }
            for ((at, nth), number) in places.into_iter().zip(share_out(most, &claims)) {
                present[at].dependants[nth] = number;
            }
        }
        let counted = self.counted();
        let mean = (1000 * count.people + counted / 2).checked_div(counted);
        let size = MeanSize {
            births,
            mean: mean.unwrap_or(0),
            wanted,
        };
        Settled { size, fit, present }
    }
}

/// How many dependants of a kind a household would have under a share.
struct Claim {
    kind: usize,
    number: u64,
    turn: u64,
}

/// Shares out `most` dependants among households, and gives the number that each has. This is the
/// one place that says who goes short. Every kind, and so every class, has the same part of what it
/// claims, to within one, and so has every household of the kind. The odd ones go to the kinds
/// whose part comes nearest to another, and within a kind by turn.
fn share_out(most: u64, claims: &[Claim]) -> Vec<u64> {
    let mut of_kinds: BTreeMap<usize, u64> = BTreeMap::new();
    for claim in claims {
        *of_kinds.entry(claim.kind).or_default() += claim.number;
    }
    let numbers: Vec<_> = of_kinds.values().copied().collect();
    let parts = apportion(most, &numbers, |at| at as u64);
    let mut shared = vec![0; claims.len()];
    for (&kind, part) in of_kinds.keys().zip(parts) {
        let of_kind = claims.iter().enumerate();
        let of_kind: Vec<_> = of_kind.filter(|(_, claim)| claim.kind == kind).collect();
        let numbers: Vec<_> = of_kind.iter().map(|(_, claim)| claim.number).collect();
        let parts = apportion(part, &numbers, |at| of_kind[at].1.turn);
        for ((at, _), part) in of_kind.iter().zip(parts) {
            shared[*at] = part;
        }
    }
    shared
}

/// Divides `most` in proportion to `numbers`, none having more than its number. The odd ones go to
/// those with the greatest part of one left over, and of several with as much, by `turn`.
pub(super) fn apportion(most: u64, numbers: &[u64], turn: impl Fn(usize) -> u64) -> Vec<u64> {
    let total: u64 = numbers.iter().sum();
    if total <= most {
        return numbers.to_vec();
    }
    let whole = |number: &u64| number * most / total;
    let mut parts: Vec<_> = numbers.iter().map(whole).collect();
    let odd = most - parts.iter().sum::<u64>();
    let mut order: Vec<_> = (0..numbers.len()).collect();
    order.sort_by_key(|&at| (Reverse(numbers[at] * most % total), turn(at), at));
    for at in order.into_iter().take(as_index(odd)) {
        parts[at] += 1;
    }
    parts
}

#[cfg(test)]
mod tests;
