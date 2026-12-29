//! Who eats alike in a rural unit.
//!
//! "Who eats in a rural unit" in `docs/specs/population.md` specifies the rules. The households of a
//! unit eat by the ladders of their classes, and its people under a bond by those of their masters.
//! It all follows from the rest of the run, and is worked out when a unit eats.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::layers::actors::Sex;
use tenure_core::layers::region;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::society::MAX_DIMENSIONS;
use tenure_core::table::Handle;

use super::{AgeBands, LandHolder, RuralUnit, RuralUnits};
use crate::holdings::{Holder, Holdings, Object};
use crate::needs::filling::{AlikeDays, Claimant, Goods, Stores, all_used};
use crate::needs::{Diet, NeedRules, default_statuses};
use crate::population::{Population, Standing};

/// The masters of the people under a bond in each rural unit that has some, with the weight of
/// each. They follow from the holdings.
#[derive(Debug, Default)]
pub struct Masters(BTreeMap<Handle<RuralUnit>, Vec<(Option<LandHolder>, u64)>>);

impl Masters {
    /// The masters in every unit. If a unit is held whole, its holder is the only one. Otherwise
    /// those who hold its land are, each with the area that they work or have worked for them.
    #[must_use]
    pub fn read(rural: &RuralUnits, holdings: &Holdings) -> Self {
        let whole = holders_of_whole(holdings);
        let mut land: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (unit, holding) in rural.worked() {
            if holding.area > 0 {
                let of_unit = land.entry(unit).or_default();
                of_unit.push((holding.holder, u64::from(holding.area)));
            }
        }
        let units = rural.units().index().iter().map(|(_, unit)| unit);
        let units = units.filter(|&unit| rural.has_bonded(unit));
        let masters = units.map(|unit| {
            let row = rural.units().table().get(unit);
            let feature = row.expect("the unit is one of the run's").feature;
            let masters = match whole.get(&feature) {
                Some(&holder) => vec![(holder.map(LandHolder::One), 1)],
                None => land.remove(&unit).unwrap_or_default(),
            };
            (unit, masters)
        });
        Self(masters.collect())
    }

    /// Those of one unit.
    fn of(&self, unit: Handle<RuralUnit>) -> &[(Option<LandHolder>, u64)] {
        self.0.get(&unit).map_or(&[], Vec::as_slice)
    }
}

/// Who holds each rural unit that is held whole. Of several holdings of it, that is the holder of
/// the one that no other is held of, and of the first of those if there are several.
fn holders_of_whole(holdings: &Holdings) -> BTreeMap<Handle<region::RuralUnit>, Option<Holder>> {
    let table = holdings.holdings().table();
    let rows = holdings.holdings().index().iter();
    let rows = rows.filter_map(|(_, holding)| {
        let row = table.get(holding)?;
        match row.object {
            Object::RuralUnit(unit) => Some((holding, unit, row)),
            Object::Parcel(_) | Object::Dwelling(_) => None,
        }
    });
    let rows: Vec<_> = rows.collect();
    let superiors: BTreeSet<_> = rows.iter().filter_map(|(.., row)| row.superior).collect();
    let mut holders = BTreeMap::new();
    for (holding, unit, row) in rows {
        if !superiors.contains(&holding) {
            holders.entry(unit).or_insert(row.holder);
        }
    }
    holders
}

/// People of a rural unit who eat alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Eaters {
    /// How they eat.
    pub diet: Diet,
    /// What they all consume, in thousandths of what a man does.
    pub equivalents: u64,
}

/// What a ruleset says of how the people of the rural units eat.
pub struct Diets {
    /// What a woman or girl and a man or boy of each of the [`AgeBands`] consume, in thousandths
    /// of what a man does.
    shares: Vec<[u64; 2]>,
    /// The default status in each dimension.
    defaults: [u8; MAX_DIMENSIONS],
    /// The class last in precedence.
    last: u8,
}

impl Diets {
    /// Reads the diets of `ruleset`, whose needs are `rules`.
    #[must_use]
    pub fn read(ruleset: &Ruleset, rules: &NeedRules) -> Self {
        let bands = AgeBands::read(ruleset);
        let ages = bands.starts().iter();
        let classes = ruleset.mechanisms.society.classes.len();
        Self {
            // A band begins at each age at which the scale changes.
            shares: ages
                .map(|&age| [Sex::Female, Sex::Male].map(|sex| rules.equivalent(sex, age)))
                .collect(),
            defaults: default_statuses(ruleset),
            last: u8::try_from(classes.saturating_sub(1)).expect("a run has room for the classes"),
        }
    }

    /// The people of a rural unit, by how they eat, with those who consume nothing left out.
    /// `masters` are those of the run.
    ///
    /// The people of the households are divided among the classes in proportion to the number of
    /// households of each, and the people under a bond among their masters by weight. The parts sum
    /// to exactly what they all consume.
    #[must_use]
    pub fn of_unit(
        &self,
        rural: &RuralUnits,
        population: &Population,
        masters: &Masters,
        unit: Handle<RuralUnit>,
    ) -> Vec<Eaters> {
        let [mut free, mut bonded] = [0_u64; 2];
        for people in rural.people_of(unit) {
            let equivalents = if people.bond.is_some() {
                &mut bonded
            } else {
                &mut free
            };
            for (band, shares) in rural.bands_of(&people).zip(&self.shares) {
                for (number, share) in [band.female, band.male].into_iter().zip(shares) {
                    let consumed = u64::from(number).saturating_mul(*share);
                    *equivalents = equivalents.saturating_add(consumed);
                }
            }
        }
        let classes = rural.households_of(unit);
        let classes = classes.map(|row| (self.of_class(row.class), u64::from(row.number)));
        let masters = masters.of(unit).iter();
        let masters = masters.map(|&(master, weight)| (self.of_master(master, population), weight));
        let mut parts = BTreeMap::new();
        self.divide(free, classes.collect(), &mut parts);
        self.divide(bonded, masters.collect(), &mut parts);
        let parts = parts.into_iter();
        let eaters = parts.map(|(diet, equivalents)| Eaters { diet, equivalents });
        eaters.filter(|eaters| eaters.equivalents > 0).collect()
    }

    /// Adds `equivalents` to `parts`, divided among diets in proportion to their weights. If
    /// nothing has any weight, all of it goes to the class last in precedence.
    fn divide(
        &self,
        equivalents: u64,
        mut weights: Vec<(Diet, u64)>,
        parts: &mut BTreeMap<Diet, u64>,
    ) {
        let sum = |weights: &[(Diet, u64)]| -> u128 {
            weights.iter().map(|&(_, weight)| u128::from(weight)).sum()
        };
        if sum(&weights) == 0 {
            weights = vec![(self.of_class(self.last), 1)];
        }
        let all = sum(&weights);
        let (mut before, mut given) = (0, 0);
        for (diet, weight) in weights {
            before += u128::from(weight);
            let up_to = u128::from(equivalents) * before / all;
            let up_to = u64::try_from(up_to).expect("a part is no more than the whole");
            *parts.entry(diet).or_default() += up_to - given;
            given = up_to;
        }
    }

    /// The diet of a household of a class that has no grade and the default statuses.
    fn of_class(&self, class: u8) -> Diet {
        Diet {
            class,
            grade: None,
            head: self.defaults,
        }
    }

    /// The diet of the people under a bond of a master: that of the master's household, or the
    /// needs of the class last in precedence if the master is not an ordinary household.
    fn of_master(&self, master: Option<LandHolder>, population: &Population) -> Diet {
        let household = match master {
            Some(LandHolder::Class(class)) => return self.of_class(class),
            Some(LandHolder::One(Holder::Household(household))) => household,
            Some(LandHolder::One(Holder::Actor(_))) | None => return self.of_class(self.last),
        };
        let row = population.households().table().get(household);
        let head = population.members(household).next();
        match row.map(|row| row.standing).zip(head) {
            Some((Standing::Ordinary { class, grade }, (_, head))) => Diet {
                class,
                grade,
                head: head.statuses,
            },
            _ => self.of_class(self.last),
        }
    }
}

/// Takes from the store of a unit what its people eat and burn on some days, as far as it goes, and
/// returns what it took. They leave the `seed` in it until nothing else fills a need.
pub(crate) fn feed(
    rules: &NeedRules,
    stores: &Stores,
    eaters: &[Eaters],
    days: &[AlikeDays],
    store: &mut Goods,
    seed: &Goods,
) -> Goods {
    let needs = eaters.iter().map(|eaters| {
        let mut needs = Vec::new();
        rules.of_diet(&eaters.diet, eaters.equivalents, &mut needs);
        (eaters.diet.head, needs)
    });
    let needs: Vec<_> = needs.collect();
    let claimants = needs.iter().flat_map(|(head, needs)| {
        days.iter().map(|days| Claimant {
            needs,
            head: *head,
            days,
        })
    });
    let claimants: Vec<_> = claimants.collect();
    all_used(&stores.fill(store, seed, &claimants))
}

#[cfg(test)]
mod tests;
