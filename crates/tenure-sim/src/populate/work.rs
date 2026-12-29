//! The establishments that a run starts with, who runs them, and what people do.
//!
//! "Establishments" and "Occupations" in `docs/specs/run-state.md` specify the rules, in the order
//! of this file: the operators of the establishments that the document leaves open, the members of
//! institutional households, the posts that the operators' households fill, those that are filled
//! by hire, and the shares of occupations among the heads who are left. A person who has an
//! occupation already, by the document or by a term of hire, keeps it.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::document::Id;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::establishments::{OpenOperator, Operator, Premises};
use tenure_core::layers::holdings::Party;
use tenure_core::layers::structures::Structure;
use tenure_core::random::{random, text_key};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::society::{Class, Status};
use tenure_core::ruleset::work::{
    EstablishmentKind, InstitutionKind, Keep, Occupation, Post, PostNumber, Source,
};
use tenure_core::table::Handle;

use super::holdings::Made;
use super::statuses::by_dimension;
use super::strangers::{in_group, term_at};
use super::{
    Home, OccupationCount, Opening, Options, Planned, PopulateError, Start, Tally, check_count,
    check_most, occupation_at, position, prior, turns,
};
use crate::claims::{Choice, Claimant, assign};
use crate::establishments::{EstablishmentRow, Establishments};
use crate::holdings::{Holder, Holdings, Object};
use crate::jobs::{JobRow, Jobs};
use crate::population::{Household, PersonId, PersonRow, Population, Position, Relation, Standing};
use crate::production::MOST_RECIPES;
use crate::purpose::{HIRE_LOT, OCCUPATION_TURN};

/// Makes the establishments of the document, in the order of their identifiers, and finds the
/// operators of those that it leaves open.
pub(super) fn establishments(
    start: Start<'_>,
    homes: &[Home<'_>],
    planned: &[Planned<'_>],
    made: &Made<'_>,
    holdings: &Holdings,
) -> Result<Establishments, PopulateError> {
    let mechanisms = &start.ruleset.mechanisms;
    let kinds = &mechanisms.work.establishments;
    check_count("kinds of establishment", kinds.len())?;
    let recipes = mechanisms.production.recipes.len();
    check_most("recipes", recipes, MOST_RECIPES)?;
    for kind in kinds {
        check_count("posts in a kind of establishment", kind.posts.len())?;
    }
    let actors = made.actors.actors().table();
    let actors: BTreeMap<_, _> = actors
        .iter()
        .filter_map(|actor| Some((actors.get(actor)?.feature, actor)))
        .collect();
    let authored: BTreeMap<_, _> = (0..)
        .zip(planned)
        .filter_map(|(at, planned)| Some((planned.authored?, at)))
        .collect();

    let features = &start.layers.establishments;
    let mut residents = Residents::new(start, homes, planned, made, holdings);
    for feature in features.iter() {
        if let Some((_, row)) = features.get(feature)
            && let Operator::Party(Party::Household(household)) = row.operator
            && let Some(&at) = authored.get(&household)
        {
            residents.runs[at] += 1;
        }
    }
    let mut establishments = Establishments::default();
    for (_, feature) in features.index().iter() {
        let Some((_, row)) = features.get(feature) else {
            continue;
        };
        let kind = position(kinds, "kind of establishment", &row.kind)?;
        let operator = match &row.operator {
            Operator::Party(Party::Actor(actor)) => actors.get(actor).copied().map(Holder::Actor),
            Operator::Party(Party::Household(household)) => {
                let at = authored.get(household);
                at.map(|&at| Holder::Household(made.households[at]))
            }
            Operator::Open(open) => {
                let declared = kinds.get(row.kind.as_str());
                let declared = declared.expect("the position of the kind was found");
                let operator = residents.operator(row.premises, open, declared)?;
                operator.map(Holder::Household)
            }
        };
        establishments.add(EstablishmentRow {
            feature: Some(feature),
            kind,
            premises: row.premises,
            operator,
        });
    }
    Ok(establishments)
}

/// The households that live in each building or live on or hold each lot, which may come to run
/// what is there.
struct Residents<'a> {
    start: Start<'a>,
    rules: Rules<'a>,
    planned: &'a [Planned<'a>],
    made: &'a Made<'a>,
    /// The households with homes in each building, as indices into the planned ones, in the order
    /// of the homes.
    of_structures: BTreeMap<Handle<Structure>, Vec<usize>>,
    of_parcels: BTreeMap<Handle<Parcel>, Vec<usize>>,
    /// The households that hold their home, or the lot that it is on, each with the tenure of the
    /// holding, as its position among the ruleset's.
    holds: BTreeSet<(usize, u8)>,
    /// The households that hold each lot on each tenure, wherever they live.
    holders: BTreeMap<(Handle<Parcel>, u8), Vec<usize>>,
    /// The number of establishments that each household runs.
    runs: Vec<u32>,
}

impl<'a> Residents<'a> {
    fn new(
        start: Start<'a>,
        homes: &[Home<'_>],
        planned: &'a [Planned<'a>],
        made: &'a Made<'a>,
        holdings: &Holdings,
    ) -> Self {
        let mut of_structures: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut of_parcels: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let indices: BTreeMap<_, _> = made.households.iter().copied().zip(0..).collect();
        // The households with homes are planned in the order of the homes.
        for (at, planned) in planned.iter().enumerate() {
            let Some(home) = planned.home else {
                continue;
            };
            let Home {
                structure, parcel, ..
            } = homes[home];
            of_structures.entry(structure).or_default().push(at);
            of_parcels.entry(parcel).or_default().push(at);
        }
        let rows = holdings.holdings().table();
        let mut holds = BTreeSet::new();
        let mut holders: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for row in rows.iter().filter_map(|holding| rows.get(holding)) {
            let Some(Holder::Household(household)) = row.holder else {
                continue;
            };
            let at = indices[&household];
            if let Object::Parcel(parcel) = row.object {
                holders.entry((parcel, row.tenure)).or_default().push(at);
            }
            let is_own = |home: usize| {
                let dwelling = Object::Dwelling(made.dwellings[home]);
                [dwelling, Object::Parcel(homes[home].parcel)].contains(&row.object)
            };
            if planned[at].home.is_some_and(is_own) {
                holds.insert((at, row.tenure));
            }
        }
        Self {
            start,
            rules: Rules::read(start.ruleset),
            planned,
            made,
            of_structures,
            of_parcels,
            holds,
            holders,
            runs: vec![0; planned.len()],
        }
    }

    /// Finds the household that runs an open establishment of the kind `kind`, if one can, and
    /// counts it. This is the one place that says which household it is.
    fn operator(
        &mut self,
        premises: Premises,
        open: &OpenOperator,
        kind: &EstablishmentKind,
    ) -> Result<Option<Handle<Household>>, PopulateError> {
        let section = &self.start.ruleset.mechanisms.holdings;
        position(&section.owner_kinds, "kind of owner", &open.owner_kind)?;
        let tenure = position(&section.tenures, "tenure", &open.tenure)?;
        let Some(post) = kind.posts.first() else {
            return Ok(None);
        };
        let structures = &self.start.layers.physical.structures;
        let (within, lot) = match premises {
            Premises::Structure(structure) => {
                let lot = structures.get(structure).map(|(_, row)| row.parcel);
                (self.of_structures.get(&structure), lot)
            }
            Premises::Parcel(parcel) => (None, Some(parcel)),
        };
        // Those who live in the building, then those who live on its lot, and then its holders.
        let on_lot = lot.and_then(|lot| self.of_parcels.get(&lot));
        let holders = lot.and_then(|lot| self.holders.get(&(lot, tenure)));
        let resident = |at: &usize| self.holds.contains(&(*at, tenure));
        let own = [within, on_lot].map(|there| {
            let there = there.into_iter().flatten().copied();
            there.filter(resident).collect::<Vec<_>>()
        });
        let holders = holders.cloned().unwrap_or_default();
        let trade = occupation_at(self.start.ruleset, &post.occupation)?;
        let operator = own.into_iter().chain([holders]).find_map(|there| {
            let can_run = there.into_iter().filter_map(|at| {
                let other_trade = self.other_trade(at, trade, &post.occupation)?;
                Some((other_trade, self.runs[at], at))
            });
            can_run.min()
        });
        let Some((_, _, at)) = operator else {
            return Ok(None);
        };
        self.runs[at] += 1;
        Ok(Some(self.made.households[at]))
    }

    /// Whether the head of a planned household has another occupation than that of the first post,
    /// or `None` if the household may not run the establishment, since the post's is not open to
    /// its class with the head's statuses.
    fn other_trade(&self, at: usize, trade: Position, occupation: &Id) -> Option<bool> {
        let Options::Classes(classes) = &self.planned[at].options else {
            return None;
        };
        let society = &self.start.ruleset.mechanisms.society;
        let class = society.classes.iter().nth(usize::from(classes[0]))?;
        let mut members = self.made.population.members(self.made.households[at]);
        let (_, head) = members.next()?;
        let admitted = class.admits(occupation, &self.rules.held(&head), society);
        admitted.then(|| head.occupation.is_some_and(|own| own != trade))
    }
}

/// What the ruleset says of who may follow an occupation.
struct Rules<'a> {
    ruleset: &'a Ruleset,
    /// The statuses in each dimension.
    statuses: Vec<Vec<&'a Status>>,
}

impl<'a> Rules<'a> {
    fn read(ruleset: &'a Ruleset) -> Self {
        Self {
            ruleset,
            statuses: by_dimension(&ruleset.mechanisms.society),
        }
    }

    /// The statuses that a person holds, one in each dimension.
    fn statuses_of(&self, person: &PersonRow) -> impl Iterator<Item = &'a Status> {
        let held = self.statuses.iter().zip(person.statuses);
        held.filter_map(|(statuses, at)| statuses.get(usize::from(at)).copied())
    }

    /// The identifiers of the statuses that a person holds.
    fn held(&self, person: &PersonRow) -> Vec<&'a Id> {
        self.statuses_of(person).map(|status| &status.id).collect()
    }

    /// Whether a person may follow an occupation: one of their statuses does not close it, and they
    /// are in one of its labour groups, or in any group if it names none.
    fn may_follow(&self, person: &PersonRow, occupation: &Occupation) -> bool {
        let age = person.age_on(0);
        let mut groups = self.ruleset.mechanisms.work.labour_groups.iter();
        let named = &occupation.groups;
        groups.any(|group| {
            (named.is_empty() || named.contains(&group.id)) && in_group(group, person.sex, age)
        }) && self
            .statuses_of(person)
            .all(|status| status.opens(&occupation.id))
    }

    /// The occupation `id`, with its position.
    fn occupation(&self, id: &Id) -> Result<(Position, &'a Occupation), PopulateError> {
        let at = occupation_at(self.ruleset, id)?;
        let occupations = &self.ruleset.mechanisms.work.occupations;
        let occupation = occupations.get(id.as_str());
        Ok((at, occupation.expect("its position was found")))
    }
}

/// What the people of a town do when a run starts, but for their occupations.
pub(super) struct Work {
    pub(super) jobs: Jobs,
    /// The positions of the establishments that nobody fills.
    pub(super) openings: Vec<Opening>,
    /// How many heads follow each occupation that the priors give a share.
    pub(super) occupations: Vec<OccupationCount>,
}

/// The households of a town, whose heads are hired or take an occupation from the shares.
struct Heads<'a> {
    start: Start<'a>,
    rules: Rules<'a>,
    planned: &'a [Planned<'a>],
    /// The households of the planned ones.
    households: &'a [Handle<Household>],
    /// The households that run an establishment, whose heads do neither.
    operators: BTreeSet<Handle<Household>>,
}

/// Gives the people of a town their jobs, and an occupation to those who have none yet.
/// `households` are those of the planned ones.
pub(super) fn work<'a>(
    start: Start<'a>,
    planned: &'a [Planned<'a>],
    households: &'a [Handle<Household>],
    establishments: &Establishments,
    population: &mut Population,
) -> Result<Work, PopulateError> {
    let rules = Rules::read(start.ruleset);
    let kinds = &start.ruleset.mechanisms.work.institutional_households;
    for (planned, &household) in planned.iter().zip(households) {
        if let Options::Institution(kind) = planned.options {
            let kind = kinds.iter().nth(usize::from(kind));
            let kind = kind.expect("a position is that of a kind");
            members(&rules, kind, household, population)?;
        }
    }
    let mut jobs = Jobs::default();
    let mut openings = posts(&rules, establishments, population, &mut jobs)?;
    let run = establishments.establishments().table();
    let run = run.iter().filter_map(|row| run.get(row)?.operator);
    let operators: BTreeSet<_> = run
        .filter_map(|operator| match operator {
            Holder::Household(household) => Some(household),
            Holder::Actor(_) => None,
        })
        .collect();
    let heads = Heads {
        start,
        rules,
        planned,
        households,
        operators,
    };
    hire(&heads, establishments, &mut openings, population, &mut jobs)?;
    let occupations = shares(&heads, population)?;
    Ok(Work {
        jobs,
        openings,
        occupations,
    })
}

/// Gives the members of an institutional household the occupations of its kind in turn: each has
/// the one that the fewest members follow so far, of those that they may, and the first in the
/// kind's order of several.
fn members(
    rules: &Rules<'_>,
    kind: &InstitutionKind,
    household: Handle<Household>,
    population: &mut Population,
) -> Result<(), PopulateError> {
    let followed = kind.work.as_ref().map_or(&[][..], |work| &work.occupations);
    let followed = followed.iter().map(|id| rules.occupation(id));
    let followed = followed.collect::<Result<Vec<_>, _>>()?;
    let mut counts = vec![0_u32; followed.len()];
    let mut idle = Vec::new();
    for (person, row) in population.members(household) {
        match row.occupation {
            Some(own) => {
                if let Some(at) = followed.iter().position(|(at, _)| *at == own) {
                    counts[at] += 1;
                }
            }
            None => idle.push((person, row)),
        }
    }
    idle.sort_unstable_by_key(|&(person, _)| person);
    for (person, row) in idle {
        let open = followed.iter().enumerate();
        let open = open.filter(|(_, (_, occupation))| rules.may_follow(&row, occupation));
        if let Some((at, &(occupation, _))) = open.min_by_key(|&(at, _)| counts[at]) {
            counts[at] += 1;
            give(population, person, occupation);
        }
    }
    Ok(())
}

/// Gives a person of the run an occupation.
fn give(population: &mut Population, person: PersonId, occupation: Position) {
    let given = population.set_occupation(person, Some(occupation));
    given.expect("nobody has left the run yet");
}

/// Fills the posts of the establishments that households run from those households, one position
/// for each person. Gives the positions that are left, with all those of the other establishments.
fn posts(
    rules: &Rules<'_>,
    establishments: &Establishments,
    population: &mut Population,
    jobs: &mut Jobs,
) -> Result<Vec<Opening>, PopulateError> {
    let kinds = &rules.ruleset.mechanisms.work.establishments;
    let rows = establishments.establishments();
    let mut openings = Vec::new();
    for (_, establishment) in rows.index().iter() {
        let Some(row) = rows.table().get(establishment) else {
            continue;
        };
        let kind = kinds.iter().nth(usize::from(row.kind));
        let kind = kind.expect("a position is that of a kind");
        let operator = match row.operator {
            Some(Holder::Household(household)) => Some(household),
            _ => None,
        };
        let operator = operator.filter(|&household| {
            let households = population.households().table();
            let row = households.get(household);
            row.is_some_and(|row| matches!(row.standing, Standing::Ordinary { .. }))
        });
        for (at, post) in (0..=u8::MAX).zip(&kind.posts) {
            let number = positions(post);
            // An earlier source has the first claim.
            let first = post.sources.first();
            let own = operator.filter(|_| first == Some(&Source::Household));
            let mut left = number;
            if let Some(household) = own {
                let id = population.households().id(household);
                let id = *id.expect("whoever runs an establishment is in the table");
                let followed = rules.occupation(&post.occupation)?;
                let able = workers(rules, population, household, at == 0, followed, jobs);
                for (person, _) in able.into_iter().zip(0..number) {
                    give(population, person, followed.0);
                    let (post, term) = (at, None);
                    jobs.add(
                        establishment,
                        JobRow {
                            person,
                            post,
                            term,
                            minutes: 0,
                            called: 0,
                            household: id,
                        },
                    );
                    left -= 1;
                }
            }
            if left > 0 {
                openings.push(Opening {
                    establishment,
                    post: at,
                    positions: left,
                });
            }
        }
    }
    Ok(openings)
}

/// The number of positions of a post when a run starts.
fn positions(post: &Post) -> u32 {
    match &post.number {
        PostNumber::Fixed { count } => count.get(),
        // Nothing has been made yet, so there is no output to go by.
        PostNumber::Output { .. } => 1,
    }
}

/// The people of an operator's household who can fill a post, in the order in which they do. This
/// is the one place that says who comes first.
///
/// Those who have an occupation already fill only posts of it, and come before others of the same
/// relation to the head. The head fills the `first` post of a
/// kind or none, but for one of the head's own occupation.
fn workers(
    rules: &Rules<'_>,
    population: &Population,
    household: Handle<Household>,
    first: bool,
    (at, occupation): (Position, &Occupation),
    jobs: &Jobs,
) -> Vec<PersonId> {
    let able = population.members(household).filter(|(person, row)| {
        let able = match row.occupation {
            Some(own) => own == at,
            None => (first || row.relation != Relation::Head) && rules.may_follow(row, occupation),
        };
        able && jobs.workplace(*person).is_none()
    });
    let turn = |relation| match relation {
        Relation::Head => 0,
        Relation::Dependant => 1,
        Relation::Child => 2,
        Relation::Kin => 3,
        Relation::Spouse => 4,
    };
    let mut able: Vec<_> = able
        .map(|(person, row)| (turn(row.relation), row.occupation.is_none(), person))
        .collect();
    able.sort_unstable();
    able.into_iter().map(|(.., person)| person).collect()
}

/// An occupation in which there are positions to be filled by hire.
struct Trade<'a> {
    at: Position,
    occupation: &'a Occupation,
    /// The term on which its workers are hired.
    term: Position,
    /// The openings of its posts, as indices into all of them.
    openings: Vec<usize>,
    /// The number of their positions, or the most that the type holds, if they are more.
    positions: u32,
}

/// A head who may be hired.
struct Applicant {
    person: PersonId,
    claimant: Claimant,
    /// The trades that the head may be hired for, as indices into all of them, in their order.
    trades: Vec<u32>,
}

/// Fills positions by hire from the heads who have no work, and takes them out of the `openings`.
///
/// The positions of a trade are all alike, and go by lot. Those who win one take the positions in
/// the order of the openings, the lowest lot first.
fn hire(
    heads: &Heads<'_>,
    establishments: &Establishments,
    openings: &mut Vec<Opening>,
    population: &mut Population,
    jobs: &mut Jobs,
) -> Result<(), PopulateError> {
    let trades = trades(&heads.rules, establishments, openings)?;
    let applicants = applicants(heads, &trades, population);
    let places: Vec<_> = trades.iter().map(|trade| trade.positions).collect();
    let claimants: Vec<_> = applicants.iter().map(|head| head.claimant).collect();
    let given = assign(&places, &claimants, |head, choice| {
        let place = *applicants[head].trades.get(choice)?;
        Some(Choice { place, rank: 0 })
    });
    let mut hired = vec![Vec::new(); trades.len()];
    for (head, trade) in applicants.iter().zip(given) {
        if let Some(trade) = trade {
            hired[trade as usize].push((head.claimant.lot, head.person));
        }
    }
    for (trade, mut hired) in trades.iter().zip(hired) {
        hired.sort_unstable();
        let mut hired = hired.into_iter();
        for &at in &trade.openings {
            let opening = &mut openings[at];
            for (_, person) in hired.by_ref().take(opening.positions as usize) {
                give(population, person, trade.at);
                let household = population.household_of(person);
                let household = household.expect("an applicant lives somewhere");
                let (post, term) = (opening.post, Some(trade.term));
                jobs.add(
                    opening.establishment,
                    JobRow {
                        person,
                        post,
                        term,
                        minutes: 0,
                        called: 0,
                        household,
                    },
                );
                opening.positions -= 1;
            }
        }
    }
    openings.retain(|opening| opening.positions > 0);
    Ok(())
}

/// The occupations in which some of the `openings` are to be filled by hire, in the ruleset's
/// order.
///
/// Somebody must run the establishment, and no source but its household may come before hire. The
/// term is the first of the occupation's by which the worker does not live with the employer and
/// takes no status, since one who is hired stays at home and keeps the statuses they have.
fn trades<'a>(
    rules: &Rules<'a>,
    establishments: &Establishments,
    openings: &[Opening],
) -> Result<Vec<Trade<'a>>, PopulateError> {
    let work = &rules.ruleset.mechanisms.work;
    let rows = establishments.establishments().table();
    let mut trades = BTreeMap::new();
    for (index, opening) in openings.iter().enumerate() {
        let row = rows.get(opening.establishment);
        let row = row.expect("no establishment has closed yet");
        let kind = work.establishments.iter().nth(usize::from(row.kind));
        let kind = kind.expect("a position is that of a kind");
        let post = &kind.posts[usize::from(opening.post)];
        let mut sources = post.sources.iter();
        let source = sources.find(|source| **source != Source::Household);
        if row.operator.is_none() || source != Some(&Source::Hire) {
            continue;
        }
        let mut terms = work.terms_of_hire.iter();
        let term = terms.find(|term| {
            term.occupation == post.occupation
                && term.keep != Some(Keep::Resident)
                && term.status.is_none()
        });
        let Some(term) = term.and_then(|term| term_at(rules.ruleset, &term.id)) else {
            continue;
        };
        let (at, occupation) = rules.occupation(&post.occupation)?;
        let trade = trades.entry(at).or_insert_with(|| Trade {
            at,
            occupation,
            term,
            openings: Vec::new(),
            positions: 0,
        });
        trade.openings.push(index);
        trade.positions = trade.positions.saturating_add(opening.positions);
    }
    Ok(trades.into_values().collect())
}

/// The heads who may be hired in some of the `trades`. This is the one place that says who may.
///
/// They are the heads of ordinary households that run no establishment. A head who has an
/// occupation may be hired only in that.
fn applicants(heads: &Heads<'_>, trades: &[Trade<'_>], population: &Population) -> Vec<Applicant> {
    let Heads { start, rules, .. } = heads;
    let society = &start.ruleset.mechanisms.society;
    let mut applicants = Vec::new();
    for (planned, household) in heads.planned.iter().zip(heads.households) {
        let Options::Classes(options) = &planned.options else {
            continue;
        };
        let Some((person, head)) = population.members(*household).next() else {
            continue;
        };
        if heads.operators.contains(household) {
            continue;
        }
        let class = society.classes.iter().nth(usize::from(options[0]));
        let class = class.expect("a position is that of a class");
        let held = rules.held(&head);
        let open = (0..).zip(trades).filter(|(_, trade)| {
            let id = &trade.occupation.id;
            head.occupation.is_none_or(|own| own == trade.at)
                && lives_by(class, id, &held)
                && class.admits(id, &held, society)
                && rules.may_follow(&head, trade.occupation)
        });
        let trades: Vec<_> = open.map(|(at, _)| at).collect();
        if !trades.is_empty() {
            let key = text_key(planned.key.as_str());
            applicants.push(Applicant {
                person,
                claimant: Claimant {
                    id: person.get(),
                    lot: random(start.seed, key, 0, HIRE_LOT, 0),
                },
                trades,
            });
        }
    }
    applicants
}

/// Whether a test of the class names the occupation, and asks for no status or for one of those
/// `held`. A class that any occupation will do for, such as one of those with a little land, does
/// not live by it.
fn lives_by(class: &Class, occupation: &Id, held: &[&Id]) -> bool {
    class.tests.iter().any(|test| {
        let asked = &test.statuses;
        test.occupations.contains(occupation)
            && (asked.is_empty() || held.iter().any(|id| asked.contains(id)))
    })
}

/// Gives occupations to the heads of ordinary households who have none, by the shares of the
/// occupations within each class, as [`Tally::choose`] does. The shares are of all the heads of the
/// class. Where more heads than its share have an occupation already, the others are
/// [set aside](Tally::set_aside) from it. Those who run an establishment are left as they are.
fn shares(
    heads: &Heads<'_>,
    population: &mut Population,
) -> Result<Vec<OccupationCount>, PopulateError> {
    let Heads {
        start,
        rules,
        planned,
        households,
        operators,
    } = heads;
    let given = prior(start.ruleset, start.settlement_kind, |people| {
        (!people.occupations.is_empty()).then_some(&people.occupations)
    });
    let Some(given) = given else {
        return Ok(Vec::new());
    };
    let society = &start.ruleset.mechanisms.society;
    let classes = &society.classes;
    // The households of each class, in the order in which their heads choose.
    let mut of_classes = vec![Vec::new(); classes.len()];
    let keys = planned.iter().map(|planned| planned.key);
    for at in turns(start.seed, OCCUPATION_TURN, keys) {
        if let Options::Classes(options) = &planned[at].options {
            of_classes[usize::from(options[0])].push(households[at]);
        }
    }
    let mut results = Vec::new();
    for (class, own) in classes.iter().zip(&of_classes) {
        let Some(shares) = given.get(class.id.as_str()) else {
            continue;
        };
        let shares = &shares.shares;
        let followed = shares.iter().map(|share| rules.occupation(&share.id));
        let followed = followed.collect::<Result<Vec<_>, _>>()?;
        let weights = shares.iter().map(|share| i64::from(share.share.get()));
        let mut tally = Tally::new(weights.collect(), own.len());
        let mut choosers = Vec::new();
        let mut options = Vec::new();
        for household in own {
            let Some((person, head)) = population.members(*household).next() else {
                continue;
            };
            if let Some(own) = head.occupation {
                if let Some(at) = followed.iter().position(|(at, _)| *at == own) {
                    tally.counts[at] += 1;
                }
                continue;
            }
            if operators.contains(household) {
                continue;
            }
            let open = (0..=u8::MAX).zip(&followed);
            let held = rules.held(&head);
            let open = open.filter(|(_, (_, occupation))| {
                rules.may_follow(&head, occupation) && class.admits(&occupation.id, &held, society)
            });
            let open: Vec<_> = open.map(|(at, _)| at).collect();
            if !open.is_empty() {
                choosers.push(person);
                options.push(open);
            }
        }
        tally.set_aside(&mut options);
        for (person, chosen) in choosers.into_iter().zip(tally.choose(&options)) {
            give(population, person, followed[usize::from(chosen)].0);
        }
        results.extend(count(class, &followed, &tally));
    }
    Ok(results)
}

/// How many heads of a class follow each of the occupations that have a share of them.
fn count(
    class: &Class,
    followed: &[(Position, &Occupation)],
    tally: &Tally,
) -> impl Iterator<Item = OccupationCount> {
    let results = followed.iter().zip(tally.results());
    results.map(|((_, occupation), (heads, wanted))| OccupationCount {
        class: class.id.clone(),
        occupation: occupation.id.clone(),
        heads,
        wanted,
    })
}

#[cfg(test)]
mod tests;
