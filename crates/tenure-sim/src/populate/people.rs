//! The people that a run's households start with: those whom the document gives, the family of each
//! ordinary household, with births that bring the households to the ruleset's mean size, and the
//! members of each institutional one.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::document::Id;
use tenure_core::layers::actors::{
    Household as AuthoredHousehold, PersonStatus, Relation as AuthoredRelation, Sex,
};
use tenure_core::query::relation_to_head;
use tenure_core::random::{Purpose, Seed, Stream, text_key};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::population::HouseholdFormation;
use tenure_core::ruleset::society::{
    Class, Dimension, MAX_DIMENSIONS, Sex as RulesetSex, SocietySection,
};
use tenure_core::ruleset::work::Admission;
use tenure_core::table::Handle;

use super::families::{self, Child, LifeTable, OLDEST, Partner, Rules, draws};
use super::sizes::{Headcount, Makeup, Present, Share, Want};
use super::strangers::{Ages, Held, Institution, Kind, bond_at, held};
use super::{
    DependantCount, Fit, Home, MOST_POSITIONS, MeanSize, Options, Planned, PopulateError, Start,
    StatusCount, check_most, occupation_at, prior, statuses,
};
use crate::population::{PersonRow, Position, Relation};
use crate::purpose;

/// The place in a household from which strangers have their birthdays drawn. The head's is 0, the
/// spouse's 1, and a child's 2 and the year of the marriage in which they were born.
const STRANGERS: u32 = 2 + OLDEST;

/// The people of the planned households.
pub(super) struct People {
    /// The people of each planned household.
    households: Vec<Household>,
    pub(super) size: MeanSize,
    pub(super) fit: Fit,
    pub(super) dependants: Vec<DependantCount>,
    pub(super) statuses: Vec<StatusCount>,
    seed: Seed,
}

/// The people of a household.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Household {
    /// The key of its draws.
    pub(super) key: u64,
    /// Its people, the head first and then the spouse whose family it is. The children who are
    /// drawn, and then the dependants who are, come last once it is settled who is there.
    pub(super) members: Vec<Member>,
    /// The children who may be there, until that is settled.
    children: Vec<Child>,
    widowed: bool,
}

/// A person of a household.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Member {
    pub(super) relation: Relation,
    pub(super) sex: Sex,
    pub(super) age: u32,
    /// The key and the place that their birthday is drawn for.
    pub(super) birthday: (u64, u32),
    pub(super) statuses: [u8; MAX_DIMENSIONS],
    /// Whether the document gives the status in each dimension.
    pub(super) given: [bool; MAX_DIMENSIONS],
    /// Their occupation, by the document or by the term of hire of a dependant.
    pub(super) occupation: Option<Position>,
    /// The bond or the term of hire by which the household keeps them.
    pub(super) kept_by: Option<Position>,
}

impl Member {
    /// Whether they hold a status.
    pub(super) fn holds(&self, (dimension, position): Held) -> bool {
        self.statuses[dimension] == position
    }
}

/// A person whom the document gives.
struct Named {
    relation: Relation,
    sex: Sex,
    /// Their age, if the document gives a year of birth.
    age: Option<u32>,
    key: u64,
    /// The statuses that the document gives them, by dimension.
    statuses: [Option<u8>; MAX_DIMENSIONS],
    /// The status they hold that is held under a bond, if any.
    bond: Option<Held>,
    /// The occupation that the document gives them.
    occupation: Option<Position>,
}

/// What the ruleset says of a town's people.
struct Rulebook<'a> {
    life: LifeTable,
    /// The kinds of dependant that households keep, in the order of their classes.
    kinds: Vec<Kind<'a>>,
    /// The default status in each dimension.
    defaults: [u8; MAX_DIMENSIONS],
    /// The bonds, each with the status that it gives and its own position.
    bonds: Vec<(&'a Id, Held, Option<Position>)>,
}

impl<'a> Rulebook<'a> {
    fn read(start: Start<'a>) -> Result<Self, PopulateError> {
        let mechanisms = &start.ruleset.mechanisms;
        let (bonds, work) = (&mechanisms.society.bonds, &mechanisms.work);
        check_most("occupations", work.occupations.len(), Position::MOST)?;
        let kept_by = bonds.len() + work.terms_of_hire.len();
        check_most("bonds and terms of hire", kept_by, Position::MOST)?;
        let rates = &mechanisms.population.vital_rates;
        if rates.household_formation != HouseholdFormation::NewHousehold {
            return Err(PopulateError::JoinsParents);
        }
        let mut factors = rates.mortality_factors.settlement_kinds.iter();
        let factor = factors.find(|row| row.settlement_kind == *start.settlement_kind);
        let factor = factor.map_or(1000, |row| row.factor.get());
        let defaults = defaults(&mechanisms.society)?;
        let mut kinds = Vec::new();
        for (at, class) in mechanisms.society.classes.iter().enumerate() {
            kinds.extend(Kind::of_class(start.ruleset, at, class, defaults)?);
        }
        let bonds = bonds.iter().map(|bond| {
            let status = held(&mechanisms.society, &bond.status)?;
            Ok((&bond.id, status, bond_at(start.ruleset, &bond.id)))
        });
        Ok(Self {
            life: LifeTable::new(&rates.mortality, factor),
            kinds,
            defaults,
            bonds: bonds.collect::<Result<_, PopulateError>>()?,
        })
    }

    /// The bond by which a household keeps a person: of those that give a status that they hold,
    /// the first by which its kind keeps people, `usual`, or if there is none, the ruleset's first.
    fn bond_of(&self, person: &Member, usual: &[&Id]) -> Option<Position> {
        let giving = self.bonds.iter();
        let mut giving = giving.filter(|(_, status, _)| person.holds(*status));
        let mut usual = usual.iter();
        let usual = usual.find_map(|&own| giving.clone().find(|(bond, ..)| *bond == own));
        usual.or_else(|| giving.next())?.2
    }

    /// The dependants that a household of the class at `class` keeps beyond those of `named` who
    /// are dependants. Each of those counts towards a kind that gives the status they are bonded
    /// in, or for one who is not bonded, a kind that is hired: first towards the number of each
    /// kind that the class's households keep, and then towards the most that they may.
    fn wants(&self, class: usize, named: &[Named]) -> Vec<Want> {
        let mut given: BTreeMap<Option<Held>, u64> = BTreeMap::new();
        for person in named {
            if person.relation == Relation::Dependant {
                *given.entry(person.bond).or_default() += 1;
            }
        }
        let mut count = |bond, most: u64| {
            let given = given.entry(bond).or_default();
            let counted = most.min(*given);
            *given -= counted;
            most - counted
        };
        let kinds = self.kinds.iter().enumerate();
        let kinds = kinds.filter(|(_, kind)| kind.class == class);
        let mut wants: Vec<_> = kinds
            .map(|(at, kind)| Want {
                kind: at,
                number: count(kind.bond, kind.number),
                more: kind.cap.map(|cap| cap - kind.number),
            })
            .collect();
        for want in &mut wants {
            let bond = self.kinds[want.kind].bond;
            want.more = want.more.map(|more| count(bond, more));
        }
        wants
    }
}

/// The people whom the document gives, by household.
type Authored = BTreeMap<Handle<AuthoredHousehold>, Vec<Named>>;

/// Draws the family of every ordinary household among the planned ones, with room for all.
/// `named` loses the people that the document gives them.
fn families(
    start: Start<'_>,
    rulebook: &Rulebook<'_>,
    homes: &[Home<'_>],
    planned: &[Planned<'_>],
    named: &mut Authored,
) -> (Vec<Option<Household>>, Vec<Makeup>) {
    let classes = start.ruleset.mechanisms.society.classes.iter();
    let rules = classes.map(|class| rules_of(start.ruleset, class, &rulebook.life));
    let rules: Vec<_> = rules.collect();
    let mut makeups = Vec::new();
    let mut draw = |planned: &Planned<'_>| {
        let Options::Classes(options) = &planned.options else {
            return None;
        };
        let class = usize::from(options[0]);
        let given = planned.authored.and_then(|own| named.remove(&own));
        let given = given.unwrap_or_default();
        let key = text_key(planned.key.as_str());
        let household = Household::draw(start.seed, key, &rules[class], &given, rulebook.defaults);
        makeups.push(Makeup {
            members: household.members.len() as u64,
            drawn_spouse: household.drawn_spouse(),
            children: household
                .children
                .iter()
                .map(|child| child.births)
                .collect(),
            wants: rulebook.wants(class, &given),
            size: size_of(start, planned),
            home: planned.home.and_then(|at| homes[at].holds).map(u64::from),
        });
        Some(household)
    };
    (planned.iter().map(&mut draw).collect(), makeups)
}

/// The number of people that the document gives a planned household, if it does.
fn size_of(start: Start<'_>, planned: &Planned<'_>) -> Option<u64> {
    let (_, row) = start.layers.actors.households.get(planned.authored?)?;
    row.size.map(u64::from)
}

/// Draws the people of the planned households, each of whose class is settled.
pub(super) fn people(
    start: Start<'_>,
    homes: &[Home<'_>],
    planned: &[Planned<'_>],
) -> Result<People, PopulateError> {
    let rulebook = Rulebook::read(start)?;
    let mut named = named(start)?;
    let (mut households, makeups) = families(start, &rulebook, homes, planned, &mut named);
    let mut town = Headcount {
        households: makeups,
        kinds: Vec::new(),
        shares: Vec::new(),
        others: 0,
    };

    let unlimited = town.unlimited();
    let mut overfull = 0;
    for (planned, household) in planned.iter().zip(&mut households) {
        let Options::Institution(kind) = planned.options else {
            continue;
        };
        let kinds = &start.ruleset.mechanisms.work.institutional_households;
        let kind = kinds.iter().nth(usize::from(kind));
        let kind = kind.expect("a position is that of a kind");
        let institution = Institution::read(start.ruleset, kind, rulebook.defaults)?;
        let given = planned.authored.and_then(|own| named.remove(&own));
        let given = given.unwrap_or_default();
        let size = size_of(start, planned);
        let size = size.unwrap_or_else(|| institution.places(start, unlimited));
        overfull += usize::from(given.len() as u64 > size);
        let key = text_key(planned.key.as_str());
        let members = members(start.seed, key, &institution, &rulebook.life, &given, size);
        town.others += members.len() as u64;
        *household = Some(Household::of(key, members));
    }
    let mut households: Vec<_> = households.into_iter().flatten().collect();

    limit(start, &rulebook, &households, &mut town);
    let wanted = prior(start.ruleset, start.settlement_kind, |people| {
        let size = people.household_size.as_ref()?;
        Some((size.least.get(), size.most.get()))
    });
    let ordinary = planned.iter().zip(&mut households);
    let ordinary = ordinary.filter(|(planned, _)| matches!(planned.options, Options::Classes(_)));
    let mut ordinary: Vec<_> = ordinary.map(|(_, household)| household).collect();
    let turn = |at: usize, kind: usize| {
        let household: &Household = ordinary[at];
        draws(start.seed, household.key)(purpose::DEPENDANT_TURN, rulebook.kinds[kind].place)
            .below(u64::MAX)
    };
    let mut settled = town.settle(wanted, turn);
    settled.fit.overfull += overfull;

    let mut dependants: Vec<_> = rulebook
        .kinds
        .iter()
        .map(|kind| DependantCount {
            class: class_at(start, kind.class).id.clone(),
            kept_by: kind.kept_by.clone(),
            wanted: 0,
            kept: 0,
        })
        .collect();
    let makeups = town.households.iter().zip(&settled.present);
    for (household, (makeup, present)) in ordinary.iter_mut().zip(makeups) {
        household.settle(present, rulebook.defaults);
        for (want, &number) in makeup.wants.iter().zip(&present.dependants) {
            dependants[want.kind].wanted += want.number;
            dependants[want.kind].kept += number;
            let kind = &rulebook.kinds[want.kind];
            household.keep(start.seed, &rulebook.life, kind, number);
        }
    }
    let classes = planned.iter().map(|planned| match &planned.options {
        Options::Classes(classes) => Some(usize::from(classes[0])),
        Options::Institution(_) => None,
    });
    let classes: Vec<_> = classes.collect();
    let statuses = statuses::settle(start, &classes, &mut households, rulebook.defaults)?;
    for (household, planned) in households.iter_mut().zip(planned) {
        let usual = usual_bonds(start, &planned.options);
        // A household is not the master of its own head, spouse or children.
        let institution = matches!(planned.options, Options::Institution(_));
        for member in &mut household.members {
            let kept = institution || member.relation == Relation::Dependant;
            if kept && member.kept_by.is_none() {
                member.kept_by = rulebook.bond_of(member, &usual);
            }
        }
    }
    Ok(People {
        households,
        size: settled.size,
        fit: settled.fit,
        dependants,
        statuses,
        seed: start.seed,
    })
}

/// The bonds by which a class keeps dependants, or a kind of institutional household admits its
/// members, in its own order.
fn usual_bonds<'a>(start: Start<'a>, options: &Options) -> Vec<&'a Id> {
    match options {
        Options::Classes(classes) => {
            let kept = class_at(start, usize::from(classes[0])).dependants.iter();
            kept.filter_map(|kind| kind.bond.as_ref()).collect()
        }
        Options::Institution(kind) => {
            let kinds = &start.ruleset.mechanisms.work.institutional_households;
            let kind = kinds.iter().nth(usize::from(*kind));
            let ways = kind.map_or(&[][..], |kind| &kind.admission).iter();
            let bonds = ways.filter_map(|way| match way {
                Admission::Bond { bond } => Some(bond),
                _ => None,
            });
            bonds.collect()
        }
    }
}

/// The class at a position.
fn class_at(start: Start<'_>, at: usize) -> &Class {
    let mut classes = start.ruleset.mechanisms.society.classes.iter();
    classes.nth(at).expect("a position is that of a class")
}

/// Limits the town's dependants to the shares of residents that the priors of its own kind of
/// settlement give the statuses held under a bond. `households` are everyone but the dependants.
fn limit(
    start: Start<'_>,
    rulebook: &Rulebook<'_>,
    households: &[Household],
    town: &mut Headcount,
) {
    let mut shares: Vec<Held> = Vec::new();
    town.kinds = Vec::new();
    for kind in &rulebook.kinds {
        let range = kind.status.and_then(|status| share_of(start, status));
        let share = range.zip(kind.bond).map(|(range, bond)| {
            let known = shares.iter().position(|share| *share == bond);
            known.unwrap_or_else(|| {
                let people = households.iter().flat_map(|household| &household.members);
                let held = people.filter(|person| person.holds(bond));
                town.shares.push(Share {
                    range,
                    held: held.count() as u64,
                });
                shares.push(bond);
                shares.len() - 1
            })
        });
        town.kinds.push(share);
    }
}

/// The share of residents who hold a status, as the ruleset's priors for the whole of the city's
/// own kind of settlement give it: the least and the most added together, in thousandths, and so
/// twice the midpoint.
pub(super) fn share_of(start: Start<'_>, status: &Id) -> Option<u64> {
    let priors = start.ruleset.mechanisms.generation.priors.iter();
    let mut own = priors.filter(|prior| {
        prior.location.is_none() && prior.settlement_kind == *start.settlement_kind
    });
    let share = own.find_map(|prior| prior.people.as_ref()?.statuses.get(status.as_str()))?;
    Some(u64::from(share.range.least.get()) + u64::from(share.range.most.get()))
}

impl People {
    /// The number of households that a widow or widower heads.
    pub(super) fn widowed(&self) -> usize {
        let households = self.households.iter();
        households.filter(|household| household.widowed).count()
    }

    /// The people of the planned household at the index `at`, the head first.
    pub(super) fn rows(&self, at: usize) -> Vec<PersonRow> {
        let row = |member: &Member| {
            let (key, place) = member.birthday;
            let mut birthday = draws(self.seed, key)(purpose::BIRTHDAY, place);
            let birthday = i32::try_from(birthday.below(365)).expect("it is below 365");
            PersonRow {
                born: -days(member.age) - 1 - birthday,
                sex: member.sex,
                relation: member.relation,
                statuses: member.statuses,
                occupation: member.occupation,
                kept_by: member.kept_by,
            }
        };
        self.households[at].members.iter().map(row).collect()
    }
}

/// The days in `years` years of 365 and a quarter days.
fn days(years: u32) -> i32 {
    i32::try_from(years * 1461 / 4).expect("nobody is older than the life table goes")
}

impl Household {
    /// A household of `members`, with no children to be drawn.
    pub(super) fn of(key: u64, members: Vec<Member>) -> Self {
        Self {
            key,
            members,
            children: Vec::new(),
            widowed: false,
        }
    }

    /// Whether it has a spouse whom the document does not give.
    fn drawn_spouse(&self) -> bool {
        let spouse = self.members.get(1);
        spouse.is_some_and(|spouse| {
            spouse.relation == Relation::Spouse && spouse.birthday.0 == self.key
        })
    }

    /// Leaves out those of the family who are not present. The children have the default statuses
    /// here.
    fn settle(&mut self, present: &Present, defaults: [u8; MAX_DIMENSIONS]) {
        if !present.spouse {
            self.members.remove(1);
        }
        let children = std::mem::take(&mut self.children);
        let children = present.children.iter().map(|&at| children[at]);
        self.members.extend(children.map(|child| Member {
            relation: Relation::Child,
            sex: child.sex,
            age: child.age,
            birthday: (self.key, 2 + child.year),
            statuses: defaults,
            given: [false; MAX_DIMENSIONS],
            occupation: None,
            kept_by: None,
        }));
    }

    /// Draws `number` dependants of a kind that the household's class keeps.
    fn keep(&mut self, seed: Seed, life: &LifeTable, kind: &Kind<'_>, number: u64) {
        // Each kind has places of its own, for as many as anyone keeps.
        let first = kind.place << 20;
        let key = self.key;
        let drawn = (first..).zip(0..number).map(|(at, _)| Member {
            occupation: kind.occupation,
            kept_by: kind.kept_at,
            ..stranger_at(key, at, draws(seed, key), life, &kind.ages, kind.statuses)
        });
        self.members.extend(drawn);
    }

    /// Draws an ordinary household, of which the document gives the people `named`.
    fn draw(
        seed: Seed,
        key: u64,
        rules: &Rules<'_>,
        named: &[Named],
        defaults: [u8; MAX_DIMENSIONS],
    ) -> Self {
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
        let partner = |person: &Named| Partner {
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

        let member = |relation, (sex, age), person: Option<&Named>| Member {
            relation,
            sex,
            age,
            birthday: person.map_or_else(
                || (key, u32::from(relation == Relation::Spouse)),
                |person| (person.key, 0),
            ),
            statuses: person.map_or(defaults, |person| person.statuses_or(defaults)),
            given: person.map_or([false; MAX_DIMENSIONS], Named::given),
            occupation: person.and_then(|person| person.occupation),
            kept_by: None,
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

impl Named {
    /// Their statuses: those that the document gives, and `others` in the other dimensions.
    fn statuses_or(&self, mut others: [u8; MAX_DIMENSIONS]) -> [u8; MAX_DIMENSIONS] {
        for (other, given) in others.iter_mut().zip(self.statuses) {
            *other = given.unwrap_or(*other);
        }
        others
    }

    /// Whether the document gives the status in each dimension.
    fn given(&self) -> [bool; MAX_DIMENSIONS] {
        self.statuses.map(|status| status.is_some())
    }
}

/// Draws a dependant of the household with the key `key`, at the place `at` among its strangers.
fn stranger_at(
    key: u64,
    at: u32,
    draws: impl Fn(Purpose, u32) -> Stream,
    life: &LifeTable,
    ages: &Ages,
    statuses: [u8; MAX_DIMENSIONS],
) -> Member {
    let (sex, age) = ages.draw(life, draws, at);
    Member {
        relation: Relation::Dependant,
        sex,
        age,
        birthday: (key, STRANGERS + at),
        statuses,
        given: [false; MAX_DIMENSIONS],
        occupation: None,
        kept_by: None,
    }
}

/// The members of an institutional household of `size` people, of whom the document gives `named`.
/// All of those are there, even if they are more. The head comes first: the one whom the document
/// gives, or else the first who is drawn, or if nobody is, the first whom it gives.
fn members(
    seed: Seed,
    key: u64,
    institution: &Institution<'_>,
    life: &LifeTable,
    named: &[Named],
    size: u64,
) -> Vec<Member> {
    let draws = |key| draws(seed, key);
    let given = named.iter().map(|person| {
        let mut stream = draws(person.key)(purpose::NAMED_AGE, 0);
        let drawn = || institution.ages.draw_age(life, &mut stream, person.sex);
        let age = person.age.unwrap_or_else(drawn);
        let statuses = person.statuses_or(institution.statuses);
        Member {
            relation: Relation::Dependant,
            sex: person.sex,
            age,
            birthday: (person.key, 0),
            statuses,
            given: person.given(),
            occupation: person.occupation,
            kept_by: None,
        }
    });
    let drawn = (0..size.saturating_sub(named.len() as u64)).map(|at| {
        let at = u32::try_from(at).expect("a household has fewer than 2^32 people");
        stranger_at(
            key,
            at,
            draws(key),
            life,
            &institution.ages,
            institution.statuses,
        )
    });
    let head = named
        .iter()
        .position(|person| person.relation == Relation::Head);
    let mut members: Vec<_> = given.chain(drawn).collect();
    let first = if members.len() > named.len() {
        named.len()
    } else {
        0
    };
    if !members.is_empty() {
        members[..=head.unwrap_or(first)].rotate_right(1);
        members[0].relation = Relation::Head;
    }
    members
}

/// The ages at marriage of the women and the men of a class. The city is in none of the ruleset's
/// weather regions, so the ages given for one do not apply.
pub(super) fn married_ages(ruleset: &Ruleset, class: &Id) -> [u32; 2] {
    let marriage = &ruleset.mechanisms.population.vital_rates.marriage;
    let mut ages = marriage.ages.iter();
    let own = ages.find(|row| row.region.is_none() && row.class.as_ref() == Some(class));
    let ages = own.map_or(&marriage.age, |row| &row.age);
    [ages.female.get(), ages.male.get()]
}

/// What the ruleset says of the families of a class.
fn rules_of<'a>(ruleset: &'a Ruleset, class: &Class, life: &'a LifeTable) -> Rules<'a> {
    let rates = &ruleset.mechanisms.population.vital_rates;
    let marriage = &rates.marriage;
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
        marriage: married_ages(ruleset, &class.id),
        // No household has heirs yet, so either share is as likely to be that of its head.
        never: never.map_or(0, |row| u32::midpoint(row.heir.get(), row.other.get())),
        births: &rates.fertility.bands,
        leaving,
    }
}

/// The people whom the document gives, by household, in the order of their identifiers.
fn named(start: Start<'_>) -> Result<Authored, PopulateError> {
    let society = &start.ruleset.mechanisms.society;
    let persons = &start.layers.actors.persons;
    let mut named: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (id, person) in persons.index().iter() {
        let Some((_, row)) = persons.get(person) else {
            continue;
        };
        // Ages are those of the first day of the run's year, so those born in the year before are
        // not yet one year old.
        let age = row
            .born
            .map(|born| i64::from(start.year) - 1 - i64::from(born));
        let age = age.map(|age| u32::try_from(age).ok().filter(|age| *age < OLDEST));
        if age == Some(None) {
            return Err(PopulateError::NotLiving { person: id.clone() });
        }
        let mut bondable = row.statuses.iter().filter(|given| {
            let status = society.statuses.get(given.status.as_str());
            status.is_some_and(|status| status.bondable)
        });
        let bond = bondable.next().map(|given| held(society, &given.status));
        let occupation = row.occupation.as_ref();
        let occupation = occupation.map(|occupation| occupation_at(start.ruleset, occupation));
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
            statuses: given(society, &row.statuses)?,
            bond: bond.transpose()?,
            occupation: occupation.transpose()?,
        });
    }
    Ok(named)
}

/// The statuses that the document gives a person, by dimension.
fn given(
    society: &SocietySection,
    given: &[PersonStatus],
) -> Result<[Option<u8>; MAX_DIMENSIONS], PopulateError> {
    let mut held = [None; MAX_DIMENSIONS];
    for (held, dimension) in held.iter_mut().zip(&society.dimensions) {
        let given = given.iter().find(|given| given.dimension == dimension.id);
        let status = given.map(|given| status_at(society, dimension, &given.status));
        *held = status.transpose()?;
    }
    Ok(held)
}

/// The default status in each dimension.
pub(super) fn defaults(society: &SocietySection) -> Result<[u8; MAX_DIMENSIONS], PopulateError> {
    let mut held = [0; MAX_DIMENSIONS];
    for (held, dimension) in held.iter_mut().zip(&society.dimensions) {
        *held = status_at(society, dimension, &dimension.default)?;
    }
    Ok(held)
}

/// The position of a status among those of its dimension.
pub(super) fn status_at(
    society: &SocietySection,
    dimension: &Dimension,
    status: &Id,
) -> Result<u8, PopulateError> {
    let statuses = society.statuses.iter();
    let mut statuses = statuses.filter(|status| status.dimension == dimension.id);
    let at = statuses.position(|declared| declared.id == *status);
    let at = at.ok_or_else(|| PopulateError::Undeclared {
        what: "status of its dimension",
        id: status.clone(),
    })?;
    u8::try_from(at).map_err(|_| PopulateError::TooMany {
        what: "statuses in a dimension",
        most: MOST_POSITIONS,
    })
}

#[cfg(test)]
mod tests;
