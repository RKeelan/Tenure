//! Filling the needs of several days from one store, of those who eat alike or of several such
//! groups who share it.
//!
//! "How a store is shared" in `docs/specs/population.md` specifies the rules. Nothing here is drawn
//! at random, and nothing moves between accounts: the store is a copy of what one holds.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use tenure_core::document::Id;
use tenure_core::fixed::Quantity;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::production::Venue;
use tenure_core::ruleset::society::MAX_DIMENSIONS;

use super::{Amount, DailyNeed, Filler, good_position, quantity_for};
use crate::claims::{Want, share};
use crate::hours::falls_on;
use crate::switches::is_in_force;

/// Quantities of goods, by the position of each among the ruleset's. One that is not there is
/// nothing.
pub(crate) type Goods = BTreeMap<u8, i64>;

/// Days on which the same marks fall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AlikeDays {
    /// The number of days.
    pub(crate) days: u32,
    /// The marks that fall on them, as positions among the calendar's.
    marks: BTreeSet<usize>,
}

impl AlikeDays {
    /// The `days` days from the date `first`, in days from 1 January 1970 in the modern calendar,
    /// by which of `marks` fall on them in a settlement of a kind. Without a kind it is in the
    /// country, where a mark of some kinds of settlement does not fall.
    pub(crate) fn read(
        ruleset: &Ruleset,
        settlement_kind: Option<&Id>,
        marks: &BTreeSet<usize>,
        first: i64,
        days: u32,
    ) -> Vec<Self> {
        let declared = ruleset.mechanisms.time.calendar.marks.iter().enumerate();
        let marks = declared.filter(|(position, _)| marks.contains(position));
        let marks: Vec<_> = marks.collect();
        let mut alike: BTreeMap<_, u32> = BTreeMap::new();
        for day in 0..days {
            let date = first + i64::from(day);
            let falls = |id: &Id| falls_on(ruleset, settlement_kind, id, date) == Some(true);
            let on = marks.iter().filter(|(_, mark)| falls(&mark.id));
            let on: BTreeSet<_> = on.map(|&(position, _)| position).collect();
            *alike.entry(on).or_default() += 1;
        }
        let alike = alike.into_iter();
        alike.map(|(marks, days)| Self { days, marks }).collect()
    }

    /// Whether a mark falls on them.
    pub(crate) fn has(&self, mark: usize) -> bool {
        self.marks.contains(&mark)
    }
}

/// Some who eat alike, on days that are alike to them.
pub(crate) struct Claimant<'a> {
    /// What they need in a day, in the order in which they meet it.
    pub(crate) needs: &'a [DailyNeed<'a>],
    /// The statuses that decide what is forbidden to them.
    pub(crate) head: [u8; MAX_DIMENSIONS],
    /// The days that they eat for.
    pub(crate) days: &'a AlikeDays,
}

/// What a ruleset says of how a store fills needs.
pub(crate) struct Stores {
    /// Whether each good is a flow good, which no store has.
    flows: Vec<bool>,
    baking: Vec<Baking>,
}

/// A good that households make at home, as part of eating, from a staple that they work there.
struct Baking {
    /// The good that is made.
    makes: u8,
    /// The staple.
    from: u8,
    /// The quantity of the staple that is made into `output` of the good.
    input: u128,
    output: u128,
}

/// A good of the store that can fill what is left of a need.
#[derive(Clone, Copy)]
struct Source {
    good: u8,
    /// The quantity of it that fills one unit of the need.
    per_unit: Quantity,
}

/// How far a store met a need of a claimant, for all of the days that they eat for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Met {
    /// What was taken from the store for it.
    pub(crate) used: Goods,
    /// How much of the need was not filled. It is nothing if the claimant does not have the need on
    /// those days, or if a flow good meets it.
    pub(crate) left: Amount,
}

/// What was taken from a store for all the needs of all the claimants.
pub(crate) fn all_used(met: &[Vec<Met>]) -> Goods {
    let mut all = Goods::new();
    for (good, used) in met.iter().flatten().flat_map(|met| &met.used) {
        *all.entry(*good).or_default() += used;
    }
    all
}

/// A claimant who is meeting a need.
struct Asking<'a> {
    met: &'a mut Met,
    /// The goods that may still fill the need, the preferred one first.
    sources: VecDeque<Source>,
}

impl Stores {
    /// Reads the rules of a ruleset.
    pub(crate) fn read(ruleset: &Ruleset) -> Self {
        let goods = ruleset.mechanisms.goods.goods.iter();
        Self {
            flows: goods.map(|good| good.is_flow()).collect(),
            baking: Baking::read_all(ruleset),
        }
    }

    /// Takes from `store` what fills the needs of `claimants`, as far as it goes, and returns how
    /// far it met each of the needs of each of them, in the order of both.
    ///
    /// The first need of each is met before the second of any, and so on. Where a good is too
    /// little for those who ask for it at once, they get it in proportion to what each asks for.
    ///
    /// So much of the store as `kept` says, such as seed, is kept back until the rest has filled
    /// what it can of every need. It then fills what is left of them, in the same way.
    pub(crate) fn fill(
        &self,
        store: &mut Goods,
        kept: &Goods,
        claimants: &[Claimant<'_>],
    ) -> Vec<Vec<Met>> {
        let met = claimants.iter().map(|claimant| {
            let needs = claimant.needs.iter();
            let met = needs.map(|need| Met {
                used: Goods::new(),
                left: self.wanted(claimant, need),
            });
            met.collect()
        });
        let mut met: Vec<Vec<Met>> = met.collect();
        let mut last = Goods::new();
        for (&good, &kept) in kept {
            if let Some(held) = store.get_mut(&good) {
                let part = kept.min(*held).max(0);
                *held -= part;
                last.insert(good, part);
            }
        }
        self.fill_from(store, claimants, &mut met);
        if !last.is_empty() {
            for (good, part) in last {
                *store.entry(good).or_default() += part;
            }
            self.fill_from(store, claimants, &mut met);
        }
        met
    }

    /// Takes from `store` what fills what is left of the needs of `claimants`, as far as it goes.
    fn fill_from(&self, store: &mut Goods, claimants: &[Claimant<'_>], met: &mut [Vec<Met>]) {
        store.retain(|_, held| *held > 0);
        let ranks = claimants.iter().map(|claimant| claimant.needs.len());
        for rank in 0..ranks.max().unwrap_or(0) {
            let asking = claimants.iter().zip(met.iter_mut());
            let asking = asking.filter_map(|(claimant, met)| {
                let met = met.get_mut(rank).filter(|met| met.left > Amount(0))?;
                let sources = self.sources(claimant, &claimant.needs[rank]);
                Some(Asking { met, sources })
            });
            let mut asking: Vec<_> = asking.collect();
            loop {
                let mut askers: BTreeMap<u8, Vec<usize>> = BTreeMap::new();
                for (at, asking) in asking.iter_mut().enumerate() {
                    if let Some(good) = asking.next_good(store) {
                        askers.entry(good).or_default().push(at);
                    }
                }
                if askers.is_empty() {
                    break;
                }
                for (good, askers) in askers {
                    settle(store, good, &askers, &mut asking);
                }
            }
        }
    }

    /// How much a claimant needs of one of their needs. It is nothing if they do not have the need
    /// on those days, or it is met by a flow good.
    fn wanted(&self, claimant: &Claimant<'_>, need: &DailyNeed<'_>) -> Amount {
        let applies = need.applies(|mark| claimant.days.has(mark));
        if !applies || need.goods.first().is_none_or(|filler| self.is_flow(filler)) {
            return Amount(0);
        }
        need.amount.for_days(claimant.days.days)
    }

    /// The goods of a store that may fill a need of a claimant, the preferred one first.
    fn sources(&self, claimant: &Claimant<'_>, need: &DailyNeed<'_>) -> VecDeque<Source> {
        let is_on = |mark| claimant.days.has(mark);
        let goods = need.goods.iter();
        let goods = goods.filter(|filler| !self.is_flow(filler));
        let goods = goods.filter(|filler| filler.is_allowed(&claimant.head, is_on));
        goods.flat_map(|filler| self.standing_for(filler)).collect()
    }

    fn is_flow(&self, filler: &Filler) -> bool {
        self.flows[usize::from(filler.good)]
    }

    /// The goods of a store that can stand for one that fills a need: the good itself, and then the
    /// staples that it is made from at home.
    fn standing_for(&self, filler: &Filler) -> impl Iterator<Item = Source> {
        let itself = Source {
            good: filler.good,
            per_unit: filler.per_unit,
        };
        let baking = self.baking.iter();
        let baking = baking.filter(move |baking| baking.makes == itself.good);
        let baked = baking.map(move |baking| Source {
            good: baking.from,
            per_unit: baking.staple_for(itself.per_unit),
        });
        std::iter::once(itself).chain(baked)
    }
}

impl Asking<'_> {
    /// The good that is asked for next: the first that the store has some of. Those before it are
    /// passed over. It is `None` if the need is met, or the store has nothing more for it.
    fn next_good(&mut self, store: &Goods) -> Option<u8> {
        if self.met.left == Amount(0) {
            return None;
        }
        while let Some(source) = self.sources.front() {
            if store.contains_key(&source.good) {
                return Some(source.good);
            }
            self.sources.pop_front();
        }
        None
    }
}

/// Divides a good of the store among those who ask for it, given as positions in `asking`, and
/// takes it from there. Each has then had what there is of it for them.
fn settle(store: &mut Goods, good: u8, askers: &[usize], asking: &mut [Asking<'_>]) {
    let held = store[&good];
    // So much that together they never ask for more than can be counted.
    let most = i64::MAX / i64::try_from(askers.len()).unwrap_or(i64::MAX);
    let sources = askers.iter().map(|&at| {
        let source = asking[at].sources.pop_front();
        source.expect("whoever asks for a good has it among their sources")
    });
    let sources: Vec<_> = sources.collect();
    let wants = askers.iter().zip(&sources).map(|(&at, source)| Want {
        id: at as u64,
        sought: quantity_for(source.per_unit, asking[at].met.left)
            .0
            .min(most),
    });
    let wants: Vec<_> = wants.collect();
    // Who has the odd thousandth is not recorded anywhere, so it is not drawn.
    let shares = share(held, &wants, 0);
    for ((&at, source), (want, share)) in askers.iter().zip(&sources).zip(wants.iter().zip(&shares))
    {
        let Met { used, left } = &mut *asking[at].met;
        if *share > 0 {
            *used.entry(good).or_default() += share;
        }
        *left = if *share == want.sought {
            Amount(0)
        } else {
            let filled = u128::from(share.unsigned_abs()) * 1_000_000;
            let filled = filled / u128::from(source.per_unit.0.unsigned_abs());
            Amount(left.0 - u64::try_from(filled).map_or(left.0, |filled| filled.min(left.0)))
        };
    }
    let taken: i64 = shares.iter().sum();
    if taken == held {
        store.remove(&good);
    } else {
        store.insert(good, held - taken);
    }
}

impl Baking {
    /// The recipes of a household in force, in no season, that use a good which fills the staple
    /// of some class.
    fn read_all(ruleset: &Ruleset) -> Vec<Self> {
        let mechanisms = &ruleset.mechanisms;
        let classes = mechanisms.society.classes.iter();
        let staples = classes.filter_map(|class| class.staple.as_ref());
        let needs = staples.filter_map(|staple| mechanisms.goods.needs.get(staple.need.as_str()));
        let members = needs.flat_map(|need| &need.members);
        let staples: BTreeSet<_> = members.map(|member| &member.good).collect();
        let recipes = mechanisms.production.recipes.iter().filter(|recipe| {
            let at_home = matches!(recipe.venue, Venue::Household {});
            at_home && recipe.season.is_none() && is_in_force(ruleset, recipe.when.as_ref())
        });
        let baking = recipes.flat_map(|recipe| {
            let mut inputs = recipe.inputs.iter();
            let input = inputs.find(|input| staples.contains(&input.good));
            input.into_iter().flat_map(|input| {
                recipe.outputs.iter().map(|output| Self {
                    makes: good_position(ruleset, &output.good),
                    from: good_position(ruleset, &input.good),
                    input: input.quantity.get().0.unsigned_abs().into(),
                    output: output.quantity.get().0.unsigned_abs().into(),
                })
            })
        });
        baking.collect()
    }

    /// The quantity of the staple that makes `quantity` of the good.
    fn staple_for(&self, quantity: Quantity) -> Quantity {
        let staple = u128::from(quantity.0.unsigned_abs()) * self.input;
        let staple = staple.div_ceil(self.output);
        Quantity(i64::try_from(staple).unwrap_or(i64::MAX))
    }
}

#[cfg(test)]
mod tests;
