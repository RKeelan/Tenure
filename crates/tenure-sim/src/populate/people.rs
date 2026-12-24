//! The people that a run's households start with: the family of each ordinary household.

use tenure_core::layers::actors::Sex;
use tenure_core::random::{Seed, text_key};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::population::HouseholdFormation;
use tenure_core::ruleset::society::{Class, MAX_DIMENSIONS, Sex as RulesetSex, SocietySection};

use super::families::{self, Child, Family, LifeTable, Rules, draws};
use super::{Options, Planned, PopulateError, Start};
use crate::population::{PersonRow, Relation};
use crate::purpose;

/// The people of the planned households.
pub(super) struct People {
    /// The people of each planned household. An institutional one has none.
    households: Vec<Option<Household>>,
    /// The default status in each dimension, which everyone has.
    statuses: [u8; MAX_DIMENSIONS],
    seed: Seed,
}

/// The people of an ordinary household.
#[derive(Debug, PartialEq, Eq)]
struct Household {
    /// The key of its draws.
    key: u64,
    family: Family,
    children: Vec<Child>,
}

/// Draws the people of the planned households, each of whose class is settled.
pub(super) fn people(start: Start<'_>, planned: &[Planned<'_>]) -> Result<People, PopulateError> {
    let mechanisms = &start.ruleset.mechanisms;
    let rates = &mechanisms.population.vital_rates;
    if rates.household_formation != HouseholdFormation::NewHousehold {
        return Err(PopulateError::JoinsParents);
    }
    let mut kinds = rates.mortality_factors.settlement_kinds.iter();
    let kind = kinds.find(|kind| kind.settlement_kind == *start.settlement_kind);
    let factor = kind.map_or(1000, |kind| kind.factor.get());
    let life = LifeTable::new(&rates.mortality, factor);
    let society = &mechanisms.society;
    let rules = society.classes.iter();
    let rules: Vec<_> = rules
        .map(|class| rules_of(start.ruleset, class, &life))
        .collect();

    let draw = |planned: &Planned<'_>| {
        let Options::Classes(options) = &planned.options else {
            return None;
        };
        let rules = &rules[usize::from(options[0])];
        let key = text_key(planned.key.as_str());
        let family = families::family(rules, draws(start.seed, key));
        let children = family.children(rules, draws(start.seed, key));
        Some(Household {
            key,
            family,
            children,
        })
    };
    Ok(People {
        households: planned.iter().map(draw).collect(),
        statuses: default_statuses(society)?,
        seed: start.seed,
    })
}

impl People {
    /// The number of households that a widow or widower heads.
    pub(super) fn widowed(&self) -> usize {
        let households = self.households.iter().flatten();
        households
            .filter(|household| household.family.widowed)
            .count()
    }

    /// The people of the planned household at the index `at`, the head first.
    pub(super) fn rows(&self, at: usize) -> Vec<PersonRow> {
        let Some(household) = &self.households[at] else {
            return Vec::new();
        };
        let row = |place, relation, (sex, age): (Sex, u32)| {
            let mut birthday = draws(self.seed, household.key)(purpose::BIRTHDAY, place);
            PersonRow {
                born: -days(age) - 1 - i32::try_from(birthday.below(365)).expect("it is below 365"),
                sex,
                relation,
                statuses: self.statuses,
            }
        };
        let family = &household.family;
        let mut rows = vec![row(0, Relation::Head, family.head)];
        rows.extend(family.spouse.map(|spouse| row(1, Relation::Spouse, spouse)));
        let children = household.children.iter();
        rows.extend(children.map(|child| {
            let person = (child.sex, child.age);
            row(2 + child.year, Relation::Child, person)
        }));
        rows
    }
}

/// The days in `years` years of 365 and a quarter days.
fn days(years: u32) -> i32 {
    i32::try_from(years * 1461 / 4).expect("nobody is older than the life table goes")
}

/// What the ruleset says of the families of a class. The city is in none of the ruleset's weather
/// regions, so the ages at marriage given for one do not apply.
fn rules_of<'a>(ruleset: &'a Ruleset, class: &Class, life: &'a LifeTable) -> Rules<'a> {
    let rates = &ruleset.mechanisms.population.vital_rates;
    let marriage = &rates.marriage;
    let mut ages = marriage.ages.iter();
    let own = ages.find(|row| row.region.is_none() && row.class.as_ref() == Some(&class.id));
    let ages = own.map_or(&marriage.age, |row| &row.age);
    let never = marriage.never.iter().find(|row| row.class == class.id);
    let budget = ruleset.mechanisms.work.labour_budget.as_ref();
    let leaving = budget.map_or(&[][..], |budget| &budget.leaving_home);
    let leaving = [RulesetSex::Female, RulesetSex::Male].map(|sex| {
        let mut rows = leaving.iter();
        let row =
            rows.find(|row| row.class == class.id && row.sex.is_none_or(|leaving| leaving == sex))?;
        Some((row.share.get(), row.age.get()))
    });
    Rules {
        life,
        marriage: [ages.female.get(), ages.male.get()],
        // No household has heirs yet, so either share is as likely to be that of its head.
        never: never.map_or(0, |row| u32::midpoint(row.heir.get(), row.other.get())),
        births: &rates.fertility.bands,
        leaving,
    }
}

/// The default status in each dimension.
fn default_statuses(society: &SocietySection) -> Result<[u8; MAX_DIMENSIONS], PopulateError> {
    let mut held = [0; MAX_DIMENSIONS];
    for (held, dimension) in held.iter_mut().zip(&society.dimensions) {
        let statuses = society.statuses.iter();
        let mut statuses = statuses.filter(|status| status.dimension == dimension.id);
        let at = statuses.position(|declared| declared.id == dimension.default);
        let at = at.ok_or_else(|| PopulateError::Undeclared {
            what: "status of its dimension",
            id: dimension.default.clone(),
        })?;
        *held = u8::try_from(at).map_err(|_| PopulateError::TooMany {
            what: "statuses in a dimension",
        })?;
    }
    Ok(held)
}

#[cfg(test)]
mod tests;
