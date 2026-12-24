//! The family that a household starts with: its head, the head's spouse and their children.
//!
//! A family is drawn as "Families" in `docs/specs/run-state.md` specifies, from the ruleset's life
//! table, ages at marriage and rates of birth. Every draw is keyed by the household, so no family
//! depends on another.

use tenure_core::layers::actors::Sex;
use tenure_core::random::{Purpose, Seed, Stream};
use tenure_core::ruleset::population::{FertilityBand, MortalityBand};

use crate::purpose;

/// A chance of one, in the units in which chances are held. A product of two fits in 64 bits.
const ONE: u64 = 1 << 30;

/// The age by which everyone has died.
pub(super) const OLDEST: u32 = 110;

/// The place of a sex in the arrays that have a value for each.
fn place(sex: Sex) -> usize {
    usize::from(sex == Sex::Male)
}

/// The chance of living from birth to each age, by sex.
pub(super) struct LifeTable {
    alive: [Vec<u64>; 2],
}

impl LifeTable {
    /// The table for bands of mortality, with every rate multiplied by `factor` thousandths and
    /// none more than one.
    pub(super) fn new(bands: &[MortalityBand], factor: u32) -> Self {
        let alive = [Sex::Female, Sex::Male].map(|sex| {
            let mut living = ONE;
            let mut alive = vec![living];
            for age in 0..OLDEST - 1 {
                let band = bands.iter().rev().find(|band| band.age.get() <= age);
                let deaths = band.map_or(0, |band| match sex {
                    Sex::Female => band.deaths.female.get(),
                    Sex::Male => band.deaths.male.get(),
                });
                let deaths = u64::from(deaths) * u64::from(factor);
                living = living * (1_000_000 - deaths.min(1_000_000)) / 1_000_000;
                alive.push(living);
            }
            alive
        });
        Self { alive }
    }

    /// The chance that a person of a sex and age `from` is alive `years` later.
    fn lives(&self, sex: Sex, from: u32, years: u32) -> u64 {
        if years == 0 {
            return ONE;
        }
        let alive = &self.alive[place(sex)];
        let at = |age: u32| alive.get(age as usize).copied().unwrap_or(0);
        (at(from + years) * ONE).checked_div(at(from)).unwrap_or(0)
    }

    /// The chance that a child born in the year that ended `age` years ago is alive. Its birthday
    /// is as likely on any day of that year, so this is the mean of the chances of living to the
    /// age and to the next.
    fn child_lives(&self, sex: Sex, age: u32) -> u64 {
        u64::midpoint(self.lives(sex, 0, age), self.lives(sex, 0, age + 1))
    }
}

/// What the ruleset says of the families of a class.
pub(super) struct Rules<'a> {
    pub(super) life: &'a LifeTable,
    /// The age at first marriage of women and of men.
    pub(super) marriage: [u32; 2],
    /// The share who never marry, in thousandths.
    pub(super) never: u32,
    /// The chance that a wife has a child in a year, by her age.
    pub(super) births: &'a [FertilityBand],
    /// For women and for men, the share of the young who leave home for service, in thousandths,
    /// and the age at which they do.
    pub(super) leaving: [Option<(u32, u32)>; 2],
}

impl Rules<'_> {
    /// The age of a person who has been of an age to marry for `years`.
    pub(super) fn married_age(&self, sex: Sex, years: u32) -> u32 {
        (self.marriage[place(sex)] + years).min(OLDEST - 1)
    }

    /// The age of a grown person, drawn by the life table from the age at marriage on.
    pub(super) fn grown_age(&self, stream: &mut Stream, sex: Sex) -> u32 {
        let lives = |years| self.life.lives(sex, self.married_age(sex, 0), years);
        self.married_age(sex, weighted(stream, (0..OLDEST).map(lives)))
    }
}

/// The draws of a household for one purpose, for a member or a year of the marriage.
pub(super) fn draws(seed: Seed, key: u64) -> impl Fn(Purpose, u32) -> Stream {
    // Each member or year has 256 values of its own, since a draw may take more than one.
    move |purpose, member| Stream::at(seed, key, 0, purpose, u64::from(member) << 8)
}

/// A family, with each person's sex and age in completed years.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Family {
    pub(super) head: (Sex, u32),
    pub(super) spouse: Option<(Sex, u32)>,
    /// The completed years since the head married, or 0 if they have not.
    pub(super) years: u32,
    /// The completed years from the marriage until the first of the couple died, or until now.
    pub(super) together: u32,
    /// The wife's age when they married, for a couple who may have children.
    wife: Option<u32>,
    /// Whether the head's spouse has died.
    pub(super) widowed: bool,
}

/// A child who lives at home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Child {
    pub(super) sex: Sex,
    pub(super) age: u32,
    /// The year of the marriage in which the child was born, from 0.
    pub(super) year: u32,
}

/// Draws a family.
pub(super) fn family(rules: &Rules<'_>, draws: impl Fn(Purpose, u32) -> Stream) -> Family {
    if draws(purpose::NEVER_MARRIED, 0).below(1000) < u64::from(rules.never) {
        let sex = any_sex(&mut draws(purpose::SINGLE_SEX, 0));
        let age = rules.grown_age(&mut draws(purpose::SINGLE_AGE, 0), sex);
        return Family {
            head: (sex, age),
            spouse: None,
            years: 0,
            together: 0,
            wife: None,
            widowed: false,
        };
    }

    let marriage = marriage(rules, &draws);
    let years = marriage.years;
    let person = |sex| (sex, rules.married_age(sex, years));
    let (head, spouse) = match marriage.dead {
        // The husband is the head while he lives.
        None => (COUPLE[0], Some(COUPLE[1])),
        Some((dead, _)) => (COUPLE[1 - dead], None),
    };
    Family {
        head: person(head),
        spouse: spouse.map(person),
        years,
        together: marriage.dead.map_or(years, |(_, year)| year),
        wife: Some(rules.married_age(Sex::Female, 0)),
        widowed: spouse.is_none(),
    }
}

/// The husband and the wife, as [`Marriage`] numbers them.
const COUPLE: [Sex; 2] = [Sex::Male, Sex::Female];

/// How long ago a couple married, and who of them still lives.
struct Marriage {
    /// Completed years since they married.
    years: u32,
    /// The place in the couple of the one who died and the completed years from the marriage until
    /// then, if one has.
    dead: Option<(usize, u32)>,
}

/// Draws a couple's marriage. Each number of years since is as likely as it is that one of the two
/// at least has lived through them. This is the one place that says who has survived.
fn marriage(rules: &Rules<'_>, draws: impl Fn(Purpose, u32) -> Stream) -> Marriage {
    // Whether one of the couple lived until `until` years after the marriage.
    let lives = |at: usize, until: u32| {
        let sex = COUPLE[at];
        rules.life.lives(sex, rules.married_age(sex, 0), until)
    };
    let both = |until| lives(0, until) * lives(1, until) / ONE;
    let either = |until| lives(0, until) + lives(1, until) - both(until);
    let mut stream = draws(purpose::YEARS_MARRIED, 0);
    let years = weighted(&mut stream, (0..OLDEST).map(either));

    let mut survival = draws(purpose::SURVIVAL, 0);
    // Where a life table leaves nobody alive, there is still a head.
    let dead = match survival.below(either(years).max(1)) {
        drawn if drawn < both(years) => None,
        drawn if drawn < lives(0, years) => Some(1),
        _ => Some(0),
    };
    let dead = dead.map(|dead| {
        let deaths = |year| lives(dead, year) - lives(dead, year + 1);
        (dead, weighted(&mut survival, (0..years).map(deaths)))
    });
    Marriage { years, dead }
}

impl Family {
    /// The children who live at home, eldest first.
    ///
    /// The wife may have a child in each year in which both of the couple lived throughout. Each
    /// child has draws of its own, keyed by the year.
    pub(super) fn children(
        &self,
        rules: &Rules<'_>,
        draws: impl Fn(Purpose, u32) -> Stream,
    ) -> Vec<Child> {
        let child = |year: u32| {
            let mut bands = rules.births.iter().rev();
            let wife = self.wife? + year;
            let band = bands.find(|band| band.age.get() <= wife)?;
            if draws(purpose::BIRTH, year).below(1_000_000) >= 1000 * u64::from(band.births.get()) {
                return None;
            }
            let sex = any_sex(&mut draws(purpose::CHILD_SEX, year));
            let age = self.years - year - 1;
            let survival = draws(purpose::CHILD_SURVIVAL, year).below(ONE);
            let has_left = age >= rules.married_age(sex, 0)
                || rules.leaving[place(sex)].is_some_and(|(share, from)| {
                    age >= from && draws(purpose::LEAVING, year).below(1000) < u64::from(share)
                });
            let at_home = survival < rules.life.child_lives(sex, age) && !has_left;
            at_home.then_some(Child { sex, age, year })
        };
        (0..self.together).filter_map(child).collect()
    }
}

/// Either sex, with even odds.
fn any_sex(stream: &mut Stream) -> Sex {
    match stream.below(2) {
        0 => Sex::Female,
        _ => Sex::Male,
    }
}

/// An index drawn with the chances `weights`, or 0 if they are all 0.
fn weighted(stream: &mut Stream, weights: impl Iterator<Item = u64> + Clone) -> u32 {
    let total: u64 = weights.clone().sum();
    if total == 0 {
        return 0;
    }
    let mut drawn = stream.below(total);
    for (index, weight) in (0..).zip(weights) {
        if drawn < weight {
            return index;
        }
        drawn -= weight;
    }
    unreachable!("the draw is below the total")
}

#[cfg(test)]
mod tests;
