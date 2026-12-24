//! The people that a run's households start with: those whom the document gives, and the family of
//! each ordinary household, with births that bring the households to the ruleset's mean size.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::document::Id;
use tenure_core::layers::actors::{
    Household as AuthoredHousehold, PersonStatus, Relation as AuthoredRelation, Sex,
};
use tenure_core::query::relation_to_head;
use tenure_core::random::{Seed, text_key};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::population::HouseholdFormation;
use tenure_core::ruleset::society::{Class, MAX_DIMENSIONS, Sex as RulesetSex, SocietySection};
use tenure_core::table::Handle;

use super::families::{self, Child, LifeTable, MOST_BIRTHS, OLDEST, Partner, Rules, draws};
use super::{Classes, MeanSize, Options, Planned, PopulateError, Start, prior};
use crate::population::{PersonRow, Relation};
use crate::purpose;

/// The least that the factor on births may be, in thousandths.
const LEAST_BIRTHS: u32 = 500;

/// The people of the planned households.
pub(super) struct People {
    /// The people of each planned household. An institutional one has none.
    households: Vec<Option<Household>>,
    /// The mean size of the households, and the factor on births that gives it.
    pub(super) size: MeanSize,
    /// The statuses of a person of whom the document says nothing.
    statuses: [u8; MAX_DIMENSIONS],
    seed: Seed,
}

/// The people of an ordinary household.
#[derive(Debug, PartialEq, Eq)]
struct Household {
    /// The key of its draws.
    key: u64,
    /// The head, and everyone else but the drawn children.
    members: Vec<Member>,
    children: Vec<Child>,
    widowed: bool,
}

/// A person of a household.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Member {
    relation: Relation,
    sex: Sex,
    age: u32,
    /// For a person whom the document gives, the key of their draws and their statuses.
    named: Option<(u64, [u8; MAX_DIMENSIONS])>,
}

/// A person whom the document gives.
struct Named<'a> {
    relation: Relation,
    sex: Sex,
    /// Their age, if the document gives a year of birth.
    age: Option<u32>,
    key: u64,
    statuses: [u8; MAX_DIMENSIONS],
    /// The status they hold that is held under a bond, if any.
    bond: Option<&'a Id>,
}

/// Draws the people of the planned households, each of whose class is settled.
pub(super) fn people(
    start: Start<'_>,
    classes: &Classes<'_>,
    planned: &[Planned<'_>],
) -> Result<People, PopulateError> {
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

    let mut named = named(start, society)?;
    let authored = &start.layers.actors.households;
    let mut households = Vec::new();
    let mut size = Size::default();
    for planned in planned {
        let Options::Classes(options) = &planned.options else {
            households.push(None);
            continue;
        };
        let class = options[0];
        let given = planned
            .authored
            .and_then(|household| named.remove(&household));
        let given = given.unwrap_or_default();
        let key = text_key(planned.key.as_str());
        let household = Household::draw(start.seed, key, &rules[usize::from(class)], &given);
        let authored = planned
            .authored
            .and_then(|household| authored.get(household));
        // A household whose size the document gives says nothing of the usual size.
        if authored.is_none_or(|(_, row)| row.size.is_none()) {
            size.add(society, classes.at(class), &given, &household);
        }
        households.push(Some(household));
    }
    Ok(People {
        households,
        size: size.mean(start),
        statuses: statuses(society, &[])?,
        seed: start.seed,
    })
}

impl People {
    /// The number of households that a widow or widower heads.
    pub(super) fn widowed(&self) -> usize {
        let households = self.households.iter().flatten();
        households.filter(|household| household.widowed).count()
    }

    /// The people of the planned household at the index `at`, the head first.
    pub(super) fn rows(&self, at: usize) -> Vec<PersonRow> {
        let Some(household) = &self.households[at] else {
            return Vec::new();
        };
        let row = |(key, place), relation, sex, age: u32, statuses| {
            let mut birthday = draws(self.seed, key)(purpose::BIRTHDAY, place);
            PersonRow {
                born: -days(age) - 1 - i32::try_from(birthday.below(365)).expect("it is below 365"),
                sex,
                relation,
                statuses,
            }
        };
        let mut rows = Vec::new();
        for member in &household.members {
            let (key, statuses) = match member.named {
                Some((key, statuses)) => ((key, 0), statuses),
                None => {
                    let place = u32::from(member.relation == Relation::Spouse);
                    ((household.key, place), self.statuses)
                }
            };
            rows.push(row(key, member.relation, member.sex, member.age, statuses));
        }
        for child in &household.children {
            if child.births <= self.size.births {
                let key = (household.key, 2 + child.year);
                rows.push(row(
                    key,
                    Relation::Child,
                    child.sex,
                    child.age,
                    self.statuses,
                ));
            }
        }
        rows
    }
}

/// The days in `years` years of 365 and a quarter days.
fn days(years: u32) -> i32 {
    i32::try_from(years * 1461 / 4).expect("nobody is older than the life table goes")
}

impl Household {
    /// Draws a household, of which the document gives the people `named`.
    fn draw(seed: Seed, key: u64, rules: &Rules<'_>, named: &[Named<'_>]) -> Self {
        let head = named
            .iter()
            .find(|person| person.relation == Relation::Head);
        let mut spouses = named
            .iter()
            .filter(|person| person.relation == Relation::Spouse);
        // Of several spouses, the family is that of the first of the other sex.
        let first = spouses.clone().next();
        let spouse = spouses.find(|spouse| head.is_some_and(|head| head.sex != spouse.sex));
        let spouse = spouse.or(first);
        let partner = |person: &Named<'_>| Partner {
            sex: person.sex,
            age: person.age,
        };
        let children = named.iter();
        let children = children.filter(|person| person.relation == Relation::Child);
        let children: Vec<_> = children.map(|child| child.age).collect();
        let family = families::family(
            rules,
            draws(seed, key),
            head.map(partner),
            spouse.map(partner),
            &children,
        );

        let member = |relation, (sex, age), person: Option<&Named<'_>>| Member {
            relation,
            sex,
            age,
            named: person.map(|person| (person.key, person.statuses)),
        };
        let mut members = vec![member(Relation::Head, family.head, head)];
        let spouse_now = family.spouse;
        members.extend(spouse_now.map(|person| member(Relation::Spouse, person, spouse)));
        // The years of the marriage in which the children whom the document gives were born.
        let mut taken = BTreeSet::new();
        for person in named {
            let mut couple = [head, spouse].into_iter().flatten();
            if couple.any(|member| member.key == person.key) {
                continue;
            }
            let drawn = || {
                let mut stream = draws(seed, person.key)(purpose::NAMED_AGE, 0);
                match person.relation {
                    Relation::Spouse => rules.married_age(person.sex, family.years),
                    Relation::Child => rules.child_age(&mut stream, person.sex, &family),
                    _ => rules.grown_age(&mut stream, person.sex),
                }
            };
            let age = person.age.unwrap_or_else(drawn);
            if person.relation == Relation::Child {
                taken.extend(family.born_in(age));
            }
            // Validation finds a second head, and here they are one of the others.
            let relation = match person.relation {
                Relation::Head => Relation::Kin,
                relation => relation,
            };
            members.push(member(relation, (person.sex, age), Some(person)));
        }
        Self {
            key,
            members,
            children: family.children(rules, draws(seed, key), &taken),
            widowed: family.widowed,
        }
    }
}

/// What the mean size of household is found from: the ordinary households whose size the document
/// does not give, and their people.
#[derive(Default)]
struct Size<'a> {
    households: u64,
    /// The people who are there whatever the factor is.
    members: u64,
    /// The number of children by the least factor at which they were born.
    children: BTreeMap<u32, u64>,
    /// The number of dependants whom the households are to keep and the document does not give, by
    /// the status that the bond they are kept by gives them. Those kept by a hire have none.
    dependants: BTreeMap<Option<&'a Id>, u64>,
    /// The number of dependants whom the document gives, in the same way.
    given: BTreeMap<Option<&'a Id>, u64>,
}

impl<'a> Size<'a> {
    fn add(
        &mut self,
        society: &'a SocietySection,
        class: &'a Class,
        named: &[Named<'a>],
        household: &Household,
    ) {
        self.households += 1;
        self.members += household.members.len() as u64;
        for child in &household.children {
            *self.children.entry(child.births).or_default() += 1;
        }
        let mut given: BTreeMap<Option<&Id>, u64> = BTreeMap::new();
        for person in named {
            if person.relation == Relation::Dependant {
                *given.entry(person.bond).or_default() += 1;
                *self.given.entry(person.bond).or_default() += 1;
            }
        }
        // Those whom the document gives count towards the class's dependants of their status, in
        // the class's order.
        for dependant in &class.dependants {
            let number = u64::from(dependant.number.get());
            let bond = dependant.bond.as_ref();
            let bond = bond.and_then(|bond| society.bonds.get(bond.as_str()));
            let status = bond.map(|bond| &bond.status);
            let given = given.entry(status).or_default();
            *self.dependants.entry(status).or_default() += number.saturating_sub(*given);
            *given = given.saturating_sub(number);
        }
    }

    /// The number of people at a factor on births, with the dependants whom the households are to
    /// keep. Of those kept by a bond, with those whom the document gives, there are no more than
    /// the share of the people that the ruleset's priors give its status, if they give one.
    fn people(&self, births: u32, share: impl Fn(&Id) -> Option<u64>) -> u64 {
        let kin = self.members
            + self
                .children
                .range(..=births)
                .map(|(_, count)| count)
                .sum::<u64>();
        let mut people = kin + self.dependants.values().sum::<u64>();
        loop {
            // Fewer dependants make fewer people, of whom the share is less.
            let limit = |(status, &wanted): (&Option<&Id>, &u64)| {
                let share = status.and_then(&share);
                let given = self.given.get(status).copied().unwrap_or(0);
                share.map_or(wanted, |share| {
                    wanted.min((people * share / 2000).saturating_sub(given))
                })
            };
            let fewer = kin + self.dependants.iter().map(limit).sum::<u64>();
            if fewer == people {
                return people;
            }
            people = fewer;
        }
    }

    /// The factor on births that brings the mean size of the households within the range that the
    /// ruleset's priors give, and the mean at that factor. The factor is 1000 thousandths if the
    /// mean is within the range already, and otherwise the nearest that brings it to the range, or
    /// if none does, the last that a run allows.
    fn mean(&self, start: Start<'_>) -> MeanSize {
        let statuses = prior(start.ruleset, start.settlement_kind, |people| {
            (!people.statuses.is_empty()).then_some(&people.statuses)
        });
        // The least and the most added together, and so twice the midpoint.
        let share = |status: &Id| {
            let range = &statuses?.get(status.as_str())?.range;
            Some(u64::from(range.least.get()) + u64::from(range.most.get()))
        };
        let people = |births| self.people(births, share);
        let wanted = prior(start.ruleset, start.settlement_kind, |people| {
            let size = people.household_size.as_ref()?;
            Some((size.least.get(), size.most.get()))
        });
        let births = wanted.map_or(1000, |(least, most)| {
            let enough = |births: &u32| people(*births) >= self.households * u64::from(least);
            let few = |births: &u32| people(*births) <= self.households * u64::from(most);
            if enough(&1000) {
                let factor = (LEAST_BIRTHS..=1000).rev().find(few);
                factor.unwrap_or(LEAST_BIRTHS)
            } else {
                (1000..=MOST_BIRTHS).find(enough).unwrap_or(MOST_BIRTHS)
            }
        });
        let mean = 1000 * people(births) + self.households / 2;
        MeanSize {
            births,
            mean: mean.checked_div(self.households).unwrap_or(0),
            wanted,
        }
    }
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

/// The people whom the document gives, by household, in the order of their identifiers.
fn named<'a>(
    start: Start<'_>,
    society: &'a SocietySection,
) -> Result<BTreeMap<Handle<AuthoredHousehold>, Vec<Named<'a>>>, PopulateError> {
    let persons = &start.layers.actors.persons;
    let mut named: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (id, person) in persons.index().iter() {
        let Some((_, row)) = persons.get(person) else {
            continue;
        };
        // A run starts on the first day of its year, so those born in the year before are not yet
        // one year old.
        let age = row
            .born
            .map(|born| i64::from(start.year) - 1 - i64::from(born));
        let age = age.map(|age| u32::try_from(age).ok().filter(|age| *age < OLDEST));
        if age == Some(None) {
            return Err(PopulateError::NotLiving { person: id.clone() });
        }
        let mut held = row.statuses.iter().filter_map(|given| {
            let status = society.statuses.get(given.status.as_str())?;
            status.bondable.then_some(&status.id)
        });
        named.entry(row.household).or_default().push(Named {
            relation: match relation_to_head(start.layers, start.ruleset, person) {
                None => Relation::Head,
                Some(AuthoredRelation::Spouse) => Relation::Spouse,
                Some(AuthoredRelation::Child) => Relation::Child,
                Some(AuthoredRelation::Kin) => Relation::Kin,
                Some(AuthoredRelation::Dependant) => Relation::Dependant,
            },
            sex: row.sex,
            age: age.flatten(),
            key: text_key(id.as_str()),
            statuses: statuses(society, &row.statuses)?,
            bond: held.next(),
        });
    }
    Ok(named)
}

/// The status in each dimension of a person to whom the document gives the statuses `given`: the
/// one given, or else the dimension's default.
fn statuses(
    society: &SocietySection,
    given: &[PersonStatus],
) -> Result<[u8; MAX_DIMENSIONS], PopulateError> {
    let mut held = [0; MAX_DIMENSIONS];
    for (held, dimension) in held.iter_mut().zip(&society.dimensions) {
        let given = given.iter().find(|given| given.dimension == dimension.id);
        let status = given.map_or(&dimension.default, |given| &given.status);
        let statuses = society.statuses.iter();
        let mut statuses = statuses.filter(|status| status.dimension == dimension.id);
        let at = statuses.position(|declared| declared.id == *status);
        let at = at.ok_or_else(|| PopulateError::Undeclared {
            what: "status of its dimension",
            id: status.clone(),
        })?;
        *held = u8::try_from(at).map_err(|_| PopulateError::TooMany {
            what: "statuses in a dimension",
        })?;
    }
    Ok(held)
}

#[cfg(test)]
mod tests;
