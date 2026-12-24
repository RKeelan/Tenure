//! The statuses of the people that a run starts with, beyond those that the document gives.
//!
//! "Statuses" in `docs/specs/run-state.md` specifies the rules, in the order of this file: what a
//! class needs of its head, what children have from their parents, and the statuses that a share of
//! the town's people hold. Nothing here changes a status that the document gives.

use tenure_core::document::Id;
use tenure_core::layers::actors::{PersonStatus, Sex};
use tenure_core::random::Seed;
use tenure_core::ruleset::society::{
    Birth, Class, Dimension, MAX_DIMENSIONS, SocietySection, Status,
};

use super::families::draws;
use super::people::{Household, Member, share_of};
use super::strangers::{Held, adult, held};
use super::{PopulateError, Start, StatusCount, asked_by, is_made_by};
use crate::population::Relation;
use crate::purpose;

/// Settles the statuses of the people of a town. `classes` gives the class of each of the
/// households, as its position, or `None` for an institutional one. `defaults` are the default
/// statuses. Gives the number who hold each status of which the priors give a share.
pub(super) fn settle(
    start: Start<'_>,
    classes: &[Option<usize>],
    households: &mut [Household],
    defaults: [u8; MAX_DIMENSIONS],
) -> Result<Vec<StatusCount>, PopulateError> {
    let society = &start.ruleset.mechanisms.society;
    for dimension in &society.dimensions {
        if let Birth::Drawn { .. } = dimension.birth {
            let dimension = dimension.id.clone();
            return Err(PopulateError::DrawnAtBirth { dimension });
        }
    }
    let declared: Vec<_> = society.classes.iter().collect();
    let asked = declared.iter().map(|class| {
        let statuses = asked_by(class).into_iter();
        statuses.map(|status| held(society, status)).collect()
    });
    let asked = asked.collect::<Result<Vec<Vec<Held>>, _>>()?;
    for (household, class) in households.iter_mut().zip(classes) {
        if let Some(class) = *class {
            qualify(society, declared[class], &mut household.members[0])?;
            for (dimension, &default) in (0..society.dimensions.len()).zip(&defaults) {
                inherit(society, dimension, default, &mut household.members);
            }
        }
    }

    let residents: u64 = households.iter().map(|own| own.members.len() as u64).sum();
    let mut counts = Vec::new();
    for (at, status) in (0..).zip(&society.statuses) {
        let Some(range) = share_of(start, &status.id) else {
            continue;
        };
        let given = Shared::read(start, status, defaults)?;
        let wanted = residents * range / 2000;
        let all = households.iter();
        let mut holders: u64 = all.map(|own| given.holders(&own.members)).sum();
        if !status.bondable && given.default != given.held.1 {
            let open: Vec<_> = declared
                .iter()
                .map(|class| given.is_open_to(class))
                .collect();
            for turn in turns(start.seed, at, households) {
                let Some(class) = classes[turn].filter(|&class| open[class]) else {
                    continue;
                };
                let members = &mut households[turn].members;
                let taken = given.taken_by(members);
                // The head keeps a status that makes the household one of the class.
                let asked = &asked[class];
                if !asked.is_empty() && !asked.iter().any(|&status| taken[0].holds(status)) {
                    continue;
                }
                let more = given.holders(&taken).saturating_sub(given.holders(members));
                if holders + more <= wanted {
                    *members = taken;
                    holders += more;
                }
            }
        }
        counts.push(StatusCount {
            status: status.id.clone(),
            wanted,
            holders,
        });
    }
    Ok(counts)
}

/// The order in which households have their turns to take the status at the position `status` among
/// the ruleset's, as their indices. This is the one place that says which are first.
fn turns(seed: Seed, status: u32, households: &[Household]) -> Vec<usize> {
    let turn = |at: &usize| {
        let key = households[*at].key;
        let drawn = draws(seed, key)(purpose::STATUS_TURN, status).below(u64::MAX);
        (drawn, key)
    };
    let mut order: Vec<_> = (0..households.len()).collect();
    order.sort_by_cached_key(turn);
    order
}

/// The ruleset's statuses in each dimension, both in its order. A person's status in a dimension is
/// a position among them.
pub(super) fn by_dimension(society: &SocietySection) -> Vec<Vec<&Status>> {
    let dimensions = society.dimensions.iter();
    let of = |dimension: &Dimension| {
        let statuses = society.statuses.iter();
        let statuses = statuses.filter(|status| status.dimension == dimension.id);
        statuses.collect()
    };
    dimensions.map(of).collect()
}

/// The statuses of a dimension that a class sits within.
fn within<'a>(
    society: &'a SocietySection,
    class: &'a Class,
    dimension: &'a Id,
) -> impl Iterator<Item = &'a Id> {
    class.statuses.iter().filter(move |status| {
        let status = society.statuses.get(status.as_str());
        status.is_some_and(|status| status.dimension == *dimension)
    })
}

/// Gives the head of a household the statuses that its class needs: in each dimension of the
/// statuses that the class sits within, one of them, and if each of its tests asks for a status,
/// one that a test asks for. It is the first of them that the ruleset lists, unless the head holds
/// one already.
fn qualify(
    society: &SocietySection,
    class: &Class,
    head: &mut Member,
) -> Result<(), PopulateError> {
    let mut needs = |statuses: Vec<&Id>| -> Result<(), PopulateError> {
        let choices = statuses.into_iter().map(|status| held(society, status));
        let choices = choices.collect::<Result<Vec<_>, _>>()?;
        if !choices.iter().any(|&choice| head.holds(choice)) {
            let mut open = choices.into_iter().filter(|(at, _)| !head.given[*at]);
            if let Some((dimension, position)) = open.next() {
                head.statuses[dimension] = position;
            }
        }
        Ok(())
    };
    for dimension in &society.dimensions {
        needs(within(society, class, &dimension.id).collect())?;
    }
    needs(asked_by(class))
}

/// Gives the children among the members of a household their status in the dimension at an index,
/// as it is set at birth: that of the mother, the father or the head, if it passes to children, or
/// else the default. Where the parent is dead or absent, it is that of the head, who is the other.
fn inherit(society: &SocietySection, at: usize, default: u8, members: &mut [Member]) {
    let dimension = society.dimensions.iter().nth(at);
    let sex = match dimension.map(|dimension| &dimension.birth) {
        Some(Birth::Mother {}) => Some(Sex::Female),
        Some(Birth::Father {}) => Some(Sex::Male),
        _ => None,
    };
    // The spouse whose family it is comes next to the head.
    let head = members[0];
    let spouse = members.get(1);
    let spouse = spouse.filter(|member| member.relation == Relation::Spouse);
    let parent = spouse.filter(|spouse| sex == Some(spouse.sex) && head.sex != spouse.sex);
    let status = parent.unwrap_or(&head).statuses[at];
    let passes = status_of(society, at, status).is_some_and(|status| status.passes_to_children);
    let status = if passes { status } else { default };
    for member in members {
        if member.relation == Relation::Child && !member.given[at] {
            member.statuses[at] = status;
        }
    }
}

/// The status at a position among those of the dimension at an index.
fn status_of(society: &SocietySection, dimension: usize, position: u8) -> Option<&Status> {
    let dimension = society.dimensions.iter().nth(dimension)?;
    let statuses = society.statuses.iter();
    let mut statuses = statuses.filter(|status| status.dimension == dimension.id);
    statuses.nth(usize::from(position))
}

/// A status that a share of the town's people hold.
struct Shared<'a> {
    society: &'a SocietySection,
    status: &'a Status,
    held: Held,
    /// The default status of its dimension.
    default: u8,
    adult: u32,
    /// The transitions into it.
    routes: Vec<Route>,
}

/// A transition into a status.
struct Route {
    from: Held,
    /// The statuses that it asks for. In each of their dimensions, the person holds one of them.
    statuses: Vec<Held>,
}

impl Route {
    fn is_open_to(&self, person: &Member) -> bool {
        self.statuses.iter().all(|&(dimension, _)| {
            let mut statuses = self.statuses.iter();
            statuses.any(|&status| status.0 == dimension && person.holds(status))
        })
    }
}

impl<'a> Shared<'a> {
    fn read(
        start: Start<'a>,
        status: &'a Status,
        defaults: [u8; MAX_DIMENSIONS],
    ) -> Result<Self, PopulateError> {
        let society = &start.ruleset.mechanisms.society;
        let into = society.transitions.iter();
        let into = into.filter(|transition| transition.to == status.id);
        let routes = into.map(|transition| {
            let statuses = transition.statuses.iter();
            let statuses = statuses.map(|status| held(society, status));
            Ok(Route {
                from: held(society, &transition.from)?,
                statuses: statuses.collect::<Result<_, _>>()?,
            })
        });
        let routes = routes.collect::<Result<_, PopulateError>>()?;
        let held = held(society, &status.id)?;
        Ok(Self {
            society,
            status,
            held,
            default: defaults[held.0],
            adult: adult(start.ruleset),
            routes,
        })
    }

    fn holders(&self, members: &[Member]) -> u64 {
        members
            .iter()
            .filter(|member| member.holds(self.held))
            .count() as u64
    }

    /// Whether the heads of a class's households may hold the status. One that alone makes a
    /// household one of a class is held by the heads of such a class only.
    fn is_open_to(&self, class: &Class) -> bool {
        let given = [PersonStatus {
            dimension: self.status.dimension.clone(),
            status: self.status.id.clone(),
        }];
        let mut within = within(self.society, class, &self.status.dimension).peekable();
        let is_within = within.peek().is_none() || within.any(|own| *own == self.status.id);
        let mut classes = self.society.classes.iter();
        let is_made = |class: &Class| is_made_by(class, &given);
        is_within && (is_made(class) || !classes.any(is_made))
    }

    /// Whether a person may take the status: an adult who has the default in its dimension, not by
    /// the document, and whom a transition into it admits, if there is any.
    fn may_take(&self, person: &Member) -> bool {
        let dimension = self.held.0;
        person.age >= self.adult
            && !person.given[dimension]
            && person.statuses[dimension] == self.default
            && (self.routes.is_empty() || self.routes.iter().any(|route| route.is_open_to(person)))
    }

    /// The members of an ordinary household as they are once it has taken the status, or as they
    /// were if its head may not hold it.
    fn taken_by(&self, members: &[Member]) -> Vec<Member> {
        let mut members = members.to_vec();
        if !members[0].holds(self.held) && !self.may_take(&members[0]) {
            return members;
        }
        let (dimension, position) = self.held;
        for member in &mut members {
            let family = !matches!(member.relation, Relation::Child | Relation::Dependant);
            if family && self.may_take(member) {
                member.statuses[dimension] = position;
            }
        }
        inherit(self.society, dimension, self.default, &mut members);
        // A child who is grown has the status from birth or by a transition from that one.
        for member in &mut members {
            let mut routes = self.routes.iter();
            if member.relation == Relation::Child
                && self.may_take(member)
                && routes.any(|route| member.holds(route.from) && route.is_open_to(member))
            {
                member.statuses[dimension] = position;
            }
        }
        members
    }
}

#[cfg(test)]
mod tests;
