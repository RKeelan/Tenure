//! The family that a household starts with: its head, the head's spouse and their children.
//!
//! A family is drawn as "Families" in `docs/specs/run-state.md` specifies, from the ruleset's life
//! table, ages at marriage and rates of birth. Every draw is keyed by the household, so no family
//! depends on another.

use std::collections::BTreeSet;

use tenure_core::layers::actors::Sex;
use tenure_core::random::{Purpose, Seed, Stream};
use tenure_core::ruleset::population::{FertilityBand, MortalityBand};

use crate::purpose;

/// A chance of one, in the units in which chances are held. A product of two fits in 64 bits.
const ONE: u64 = 1 << 30;

/// The age by which everyone has died.
pub(super) const OLDEST: u32 = 110;

/// The most that the factor on births may be, in thousandths.
pub(super) const MOST_BIRTHS: u32 = 2000;

/// The place of a sex in the arrays that have a value for each.
pub(super) fn place(sex: Sex) -> usize {
    usize::from(sex == Sex::Male)
}

fn other(sex: Sex) -> Sex {
    match sex {
        Sex::Female => Sex::Male,
        Sex::Male => Sex::Female,
    }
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

    /// The chance that a person born in the year that ended `age` years ago is alive. Their
    /// birthday is as likely on any day of that year, so this is the mean of the chances of living
    /// to the age and to the next.
    pub(super) fn living(&self, sex: Sex, age: u32) -> u64 {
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

    /// The age of a child who lives at home with a family, drawn by the life table: one born
    /// while both of the couple lived, and below the age at marriage.
    pub(super) fn child_age(&self, stream: &mut Stream, sex: Sex, family: &Family) -> u32 {
        let most = self.married_age(sex, 0).min(family.years).max(1);
        let least = (family.years - family.together).min(most - 1);
        let lives = |age| self.life.living(sex, age);
        least + weighted(stream, (least..most).map(lives))
    }
}

/// The draws of a household for one purpose, for a member or a year of the marriage.
pub(super) fn draws(seed: Seed, key: u64) -> impl Fn(Purpose, u32) -> Stream {
    // Each member or year has 256 values of its own, since a draw may take more than one.
    move |purpose, member| Stream::at(seed, key, 0, purpose, u64::from(member) << 8)
}

/// One of a couple whom the document names, and who is therefore living.
#[derive(Clone, Copy, Debug)]
pub(super) struct Partner {
    pub(super) sex: Sex,
    /// Their age, where the document gives a year of birth.
    pub(super) age: Option<u32>,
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

/// A child who lives at home if enough births are given to the town's families.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Child {
    pub(super) sex: Sex,
    pub(super) age: u32,
    /// The year of the marriage in which the child was born, from 0.
    pub(super) year: u32,
    /// The least factor on births, in thousandths, at which the child was born.
    pub(super) births: u32,
}

/// Draws a family, of whom the document names `head` and `spouse` if they are given, and a child of
/// each of the ages in `children`, which are `None` where it gives no year of birth.
pub(super) fn family(
    rules: &Rules<'_>,
    draws: impl Fn(Purpose, u32) -> Stream,
    head: Option<Partner>,
    spouse: Option<Partner>,
    children: &[Option<u32>],
) -> Family {
    let named = head.map(|head| head.sex);
    let too_young = head.is_some_and(|head| {
        head.age
            .is_some_and(|age| age < rules.married_age(head.sex, 0))
    });
    let never = || draws(purpose::NEVER_MARRIED, 0).below(1000) < u64::from(rules.never);
    if spouse.is_none() && children.is_empty() && (too_young || never()) {
        let sex = named.unwrap_or_else(|| any_sex(&mut draws(purpose::SINGLE_SEX, 0)));
        let age = head.and_then(|head| head.age);
        let age = age.unwrap_or_else(|| rules.grown_age(&mut draws(purpose::SINGLE_AGE, 0), sex));
        return Family {
            head: (sex, age),
            spouse: None,
            years: 0,
            together: 0,
            wife: None,
            widowed: false,
        };
    }

    let of = |sex| Partner { sex, age: None };
    // A couple of whom the document names neither is headed by the husband while he lives.
    let head_sex = named.or(spouse.map(|spouse| other(spouse.sex)));
    let couple = [
        head.unwrap_or(of(head_sex.unwrap_or(Sex::Male))),
        spouse.unwrap_or(of(other(head_sex.unwrap_or(Sex::Male)))),
    ];
    let living = [head_sex.is_some(), spouse.is_some()];
    let marriage = marriage(rules, &draws, &couple, living, children);
    let years = marriage.years;
    let person = |partner: Partner| {
        let age = partner.age;
        let age = age.unwrap_or_else(|| rules.married_age(partner.sex, years));
        (partner.sex, age)
    };
    let mut wives = couple.iter().filter(|partner| partner.sex == Sex::Female);
    let wife = match (wives.next(), wives.next()) {
        (Some(wife), None) => {
            let age = wife.age.map(|age| age.saturating_sub(years));
            Some(age.unwrap_or_else(|| rules.married_age(Sex::Female, 0)))
        }
        _ => None,
    };
    let (head, spouse) = match marriage.dead {
        None => (couple[0], Some(couple[1])),
        Some((dead, _)) => (couple[1 - dead], None),
    };
    Family {
        head: person(head),
        spouse: spouse.map(person),
        years,
        together: marriage.dead.map_or(years, |(_, year)| year),
        wife,
        widowed: spouse.is_none(),
    }
}

/// How long ago a couple married, and who of them still lives.
struct Marriage {
    /// Completed years since they married.
    years: u32,
    /// The place in the couple of the one who died and the completed years from the marriage until
    /// then, if one has.
    dead: Option<(usize, u32)>,
}

/// Draws a couple's marriage. `living` says who of them must be living now, the second only with
/// the first, and `children` are the ages of their children whom the document names.
///
/// The marriage is a year or more older than the eldest child. An age that the document gives one
/// of the couple settles it, unless that is too late for the child. Otherwise each year is as
/// likely as it is that those who must be living, or if there are none, one of the two at least,
/// have lived from it until now. Both lived until the youngest child was born. This is the one
/// place that says who has survived.
fn marriage(
    rules: &Rules<'_>,
    draws: impl Fn(Purpose, u32) -> Stream,
    couple: &[Partner; 2],
    living: [bool; 2],
    children: &[Option<u32>],
) -> Marriage {
    // Whether one of the couple who lived `from` years after the marriage lived until `until`.
    let lives = |at: usize, from, until: u32| {
        let sex = couple[at].sex;
        rules
            .life
            .lives(sex, rules.married_age(sex, from), until - from)
    };
    let both = |from, until| lives(0, from, until) * lives(1, from, until) / ONE;
    let either = |from, until| lives(0, from, until) + lives(1, from, until) - both(from, until);
    let known = || children.iter().flatten().copied();
    let least = known().max().map_or(0, |eldest| eldest + 1);
    let least = least.max(u32::from(!children.is_empty()));
    let settled = couple.iter().filter_map(|partner| {
        let marriage = rules.married_age(partner.sex, 0);
        Some(partner.age?.saturating_sub(marriage))
    });
    let years = settled.min().map(|years| years.max(least));
    let years = years.unwrap_or_else(|| {
        let chance = |years| match living {
            [true, true] => both(0, years),
            [true, false] => lives(0, 0, years),
            _ => either(0, years),
        };
        let mut stream = draws(purpose::YEARS_MARRIED, 0);
        least + weighted(&mut stream, (least..OLDEST).map(chance))
    });

    let since = known().min().map_or(least, |youngest| years - youngest);
    let mut survival = draws(purpose::SURVIVAL, 0);
    let dead = match living {
        [true, true] => None,
        [true, false] => (survival.below(ONE) >= lives(1, since, years)).then_some(1),
        // Where a life table leaves nobody alive, there is still a head.
        _ => match survival.below(either(since, years).max(1)) {
            drawn if drawn < both(since, years) => None,
            drawn if drawn < lives(0, since, years) => Some(1),
            _ => Some(0),
        },
    };
    let dead = dead.map(|dead| {
        let deaths = |year| lives(dead, since, year) - lives(dead, since, year + 1);
        (
            dead,
            since + weighted(&mut survival, (since..years).map(deaths)),
        )
    });
    Marriage { years, dead }
}

impl Family {
    /// The year of the marriage, from 0, in which a child of the age `age` was born, if it was.
    pub(super) fn born_in(&self, age: u32) -> Option<u32> {
        self.years.checked_sub(age + 1)
    }

    /// The children who may live at home beside those whom the document gives, eldest first.
    /// `taken` are the years of the marriage in which those were born.
    ///
    /// The wife may have a child in each year in which both of the couple lived throughout. Each
    /// child has draws of its own, keyed by the year, which do not depend on the factor on births.
    /// So a greater factor gives every child that a lesser one does.
    pub(super) fn children(
        &self,
        rules: &Rules<'_>,
        draws: impl Fn(Purpose, u32) -> Stream,
        taken: &BTreeSet<u32>,
    ) -> Vec<Child> {
        let child = |year: u32| {
            let mut bands = rules.births.iter().rev();
            let wife = self.wife? + year;
            let band = bands.find(|band| band.age.get() <= wife)?;
            // The child is born if the draw is below the chance in millionths, the band's births
            // times the factor.
            let drawn = draws(purpose::BIRTH, year).below(1_000_000);
            let births = drawn.checked_div(u64::from(band.births.get()))? + 1;
            let births = u32::try_from(births).ok()?;
            if births > MOST_BIRTHS {
                return None;
            }
            let sex = any_sex(&mut draws(purpose::CHILD_SEX, year));
            let age = self.years - year - 1;
            let survival = draws(purpose::CHILD_SURVIVAL, year).below(ONE);
            let has_left = age >= rules.married_age(sex, 0)
                || rules.leaving[place(sex)].is_some_and(|(share, from)| {
                    age >= from && draws(purpose::LEAVING, year).below(1000) < u64::from(share)
                });
            let at_home = survival < rules.life.living(sex, age) && !has_left;
            at_home.then_some(Child {
                sex,
                age,
                year,
                births,
            })
        };
        let years = (0..self.together).filter(|year| !taken.contains(year));
        years.filter_map(child).collect()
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
pub(super) fn weighted(stream: &mut Stream, weights: impl Iterator<Item = u64> + Clone) -> u32 {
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
