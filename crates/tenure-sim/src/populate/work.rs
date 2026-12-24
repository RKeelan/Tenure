//! The establishments that a run starts with, who runs them, and what people do.
//!
//! "Establishments" and "Occupations" in `docs/specs/run-state.md` specify the rules, in the order
//! of this file: the operators of the establishments that the document leaves open, the members of
//! institutional households, the posts that the operators' households fill, and the shares of
//! occupations among the heads who are left. A person who has an occupation already, by the
//! document or by a term of hire, keeps it.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::document::Id;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::establishments::{OpenOperator, Operator, Premises};
use tenure_core::layers::holdings::Party;
use tenure_core::layers::structures::Structure;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::society::{Class, Status};
use tenure_core::ruleset::work::{
    EstablishmentKind, InstitutionKind, Occupation, PostNumber, Source,
};
use tenure_core::table::Handle;

use super::holdings::Made;
use super::statuses::by_dimension;
use super::strangers::in_group;
use super::{
    Home, OccupationCount, Opening, Options, Planned, PopulateError, Start, Tally, check_count,
    occupation_at, position, prior, turns,
};
use crate::establishments::{EstablishmentRow, Establishments};
use crate::holdings::{Holder, Holdings, Object};
use crate::population::{Household, PersonId, PersonRow, Population, Position, Relation, Standing};
use crate::purpose::OCCUPATION_TURN;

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

/// Gives the people of a town their occupations, but for those who have one already. `households`
/// are those of the planned ones. Gives the positions of the establishments that nobody fills, and
/// how many heads follow each occupation that the priors give a share.
pub(super) fn occupations(
    start: Start<'_>,
    planned: &[Planned<'_>],
    households: &[Handle<Household>],
    establishments: &Establishments,
    population: &mut Population,
) -> Result<(Vec<Opening>, Vec<OccupationCount>), PopulateError> {
    let rules = Rules::read(start.ruleset);
    let kinds = &start.ruleset.mechanisms.work.institutional_households;
    for (planned, &household) in planned.iter().zip(households) {
        if let Options::Institution(kind) = planned.options {
            let kind = kinds.iter().nth(usize::from(kind));
            let kind = kind.expect("a position is that of a kind");
            members(&rules, kind, household, population)?;
        }
    }
    let openings = posts(&rules, establishments, population)?;
    let run = establishments.establishments().table();
    let run = run.iter().filter_map(|row| run.get(row)?.operator);
    let operators: BTreeSet<_> = run
        .filter_map(|operator| match operator {
            Holder::Household(household) => Some(household),
            Holder::Actor(_) => None,
        })
        .collect();
    let counts = shares(start, &rules, planned, households, &operators, population)?;
    Ok((openings, counts))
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
) -> Result<Vec<Opening>, PopulateError> {
    let kinds = &rules.ruleset.mechanisms.work.establishments;
    let rows = establishments.establishments();
    let mut at_work = BTreeSet::new();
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
        for (at, post) in kind.posts.iter().enumerate() {
            let number = match &post.number {
                PostNumber::Fixed { count } => count.get(),
                // Nothing has been made yet, so there is no output to go by.
                PostNumber::Output { .. } => 1,
            };
            // An earlier source has the first claim.
            let first = post.sources.first();
            let own = operator.filter(|_| first == Some(&Source::Household));
            let mut left = number;
            if let Some(household) = own {
                let followed = rules.occupation(&post.occupation)?;
                let able = workers(rules, population, household, at == 0, followed, &at_work);
                for (person, _) in able.into_iter().zip(0..number) {
                    give(population, person, followed.0);
                    at_work.insert(person);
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
    at_work: &BTreeSet<PersonId>,
) -> Vec<PersonId> {
    let able = population.members(household).filter(|(person, row)| {
        let able = match row.occupation {
            Some(own) => own == at,
            None => (first || row.relation != Relation::Head) && rules.may_follow(row, occupation),
        };
        able && !at_work.contains(person)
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

/// Gives occupations to the heads of ordinary households who have none, by the shares of the
/// occupations within each class, as [`Tally::choose`] does. The shares are of all the heads of the
/// class. Those who run an establishment, the `operators`, are left as they are.
fn shares(
    start: Start<'_>,
    rules: &Rules<'_>,
    planned: &[Planned<'_>],
    households: &[Handle<Household>],
    operators: &BTreeSet<Handle<Household>>,
    population: &mut Population,
) -> Result<Vec<OccupationCount>, PopulateError> {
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
