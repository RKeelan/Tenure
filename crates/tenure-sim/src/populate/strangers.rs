//! The people of a household who are not kin of its head: the dependants of an ordinary household,
//! and the members of an institutional one.
//!
//! Who they are is drawn as "Dependants" and "Institutional households" in
//! `docs/specs/run-state.md` specify.

use tenure_core::document::Id;
use tenure_core::layers::actors::Sex;
use tenure_core::random::{Purpose, Stream};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::society::{Class, MAX_DIMENSIONS, Sex as RulesetSex, SocietySection};
use tenure_core::ruleset::work::{Admission, InstitutionKind, LabourGroup, Places};

use super::families::{LifeTable, OLDEST, place, weighted};
use super::people::{married_ages, status_at};
use super::{PopulateError, Start, occupation_at};
use crate::population::Position;
use crate::purpose;

/// The ages that a stranger of each sex may be of, in order. One sex at least has some.
pub(super) struct Ages([Vec<u32>; 2]);

/// The age from which people are adults: the least of the labour groups that do the greatest share
/// of an adult's work, which is the whole of it in most rulesets.
pub(super) fn adult(ruleset: &Ruleset) -> u32 {
    let groups = &ruleset.mechanisms.work.labour_groups;
    let share = |group: &LabourGroup| group.share.get();
    let most = groups.iter().map(share).max();
    let most = groups.iter().filter(|group| Some(share(group)) == most);
    let least = most.map(|group| {
        let least = group.age.as_ref().and_then(|ages| ages.at_least.as_ref());
        least.map_or(0, |least| least.get())
    });
    least.min().unwrap_or(0).min(OLDEST - 1)
}

/// Whether people of a sex and age are in a labour group.
pub(super) fn in_group(group: &LabourGroup, sex: Sex, age: u32) -> bool {
    let ages = group.age.as_ref();
    let least = ages.and_then(|ages| ages.at_least.as_ref());
    let below = ages.and_then(|ages| ages.below.as_ref());
    is_of(group.sex, sex)
        && least.is_none_or(|least| age >= least.get().min(OLDEST - 1))
        && below.is_none_or(|below| age < below.get())
}

/// Whether a sex that the ruleset gives, if it does, is `sex`.
fn is_of(given: Option<RulesetSex>, sex: Sex) -> bool {
    given.is_none_or(|given| (given == RulesetSex::Female) == (sex == Sex::Female))
}

impl Ages {
    fn new(admits: impl Fn(Sex, u32) -> bool) -> Self {
        Self([Sex::Female, Sex::Male].map(|sex| {
            let ages = (0..OLDEST).filter(|&age| admits(sex, age));
            ages.collect()
        }))
    }

    /// The ages of the people who fall in one of the labour groups, of which there is one at least.
    fn of_groups(groups: &[&LabourGroup]) -> Self {
        Self::new(|sex, age| groups.iter().any(|group| in_group(group, sex, age)))
    }

    /// The ages of the people held under a bond when a run starts: those of adults of either sex.
    /// This is the one place that says so.
    fn bonded(ruleset: &Ruleset) -> Self {
        let adult = adult(ruleset);
        Self::new(|_, age| age >= adult)
    }

    /// The ages of the people hired under a term to live in. Where the young leave home for it,
    /// they are of the ages from then until they would marry. Otherwise they are adults of the
    /// occupation's labour groups.
    fn hired(ruleset: &Ruleset, hire: &Id) -> Self {
        let work = &ruleset.mechanisms.work;
        let budget = work.labour_budget.as_ref();
        let leaving = budget.map_or(&[][..], |budget| &budget.leaving_home);
        let leaving: Vec<_> = leaving.iter().filter(|row| row.hire == *hire).collect();
        if !leaving.is_empty() {
            return Self::new(|sex, age| {
                leaving.iter().any(|row| {
                    let least = row.age.get().min(OLDEST - 1);
                    let married = married_ages(ruleset, &row.class)[place(sex)];
                    is_of(row.sex, sex) && (least..married.max(least + 1)).contains(&age)
                })
            });
        }
        let occupation = work.terms_of_hire.get(hire.as_str());
        let occupation = occupation.and_then(|hire| work.occupations.get(hire.occupation.as_str()));
        let named = occupation.map_or(&[][..], |occupation| &occupation.groups);
        let all = work.labour_groups.iter();
        let groups = all.filter(|group| named.is_empty() || named.contains(&group.id));
        let groups: Vec<_> = groups.collect();
        let adult = adult(ruleset);
        let ages = Self::new(|sex, age| {
            age >= adult && groups.iter().any(|group| in_group(group, sex, age))
        });
        if ages.0.iter().all(Vec::is_empty) {
            return Self::of_groups(&groups);
        }
        ages
    }

    /// Draws a person: each sex that has any ages is as likely as the other, and the age is by the
    /// life table.
    pub(super) fn draw(
        &self,
        life: &LifeTable,
        draws: impl Fn(Purpose, u32) -> Stream,
        at: u32,
    ) -> (Sex, u32) {
        let mut sexes = [Sex::Female, Sex::Male].to_vec();
        sexes.retain(|&sex| !self.0[place(sex)].is_empty());
        let drawn = draws(purpose::STRANGER_SEX, at).below(sexes.len() as u64);
        let sex = if drawn == 0 { sexes[0] } else { sexes[1] };
        (
            sex,
            self.draw_age(life, &mut draws(purpose::STRANGER_AGE, at), sex),
        )
    }

    /// Draws the age of a person of a sex, among those of the other sex if theirs has none.
    pub(super) fn draw_age(&self, life: &LifeTable, stream: &mut Stream, sex: Sex) -> u32 {
        let [women, men] = &self.0;
        let ages = match sex {
            Sex::Female if women.is_empty() => men,
            Sex::Male if men.is_empty() => women,
            _ => &self.0[place(sex)],
        };
        let living = ages.iter().map(|&age| life.living(sex, age));
        ages[weighted(stream, living) as usize]
    }
}

/// The dimension of a status, as an index into the ruleset's, and the status's position in it.
pub(super) type Held = (usize, u8);

/// Where the status `id` is among the ruleset's.
pub(super) fn held(society: &SocietySection, id: &Id) -> Result<Held, PopulateError> {
    let status = society.statuses.get(id.as_str());
    let dimensions = society.dimensions.iter().enumerate();
    let mut dimensions = dimensions
        .filter(|(_, dimension)| status.is_some_and(|status| status.dimension == dimension.id));
    let (at, dimension) = dimensions.next().ok_or_else(|| PopulateError::Undeclared {
        what: "status of its dimension",
        id: id.clone(),
    })?;
    Ok((at, status_at(society, dimension, id)?))
}

/// Where a bond is in the list of the ruleset's bonds and then its terms of hire, which is how a run
/// says what keeps a dependant.
pub(super) fn bond_at(ruleset: &Ruleset, id: &Id) -> Option<Position> {
    let mut bonds = ruleset.mechanisms.society.bonds.iter();
    Position::new(bonds.position(|bond| bond.id == *id)?)
}

/// Where a term of hire is in the same list.
pub(super) fn term_at(ruleset: &Ruleset, id: &Id) -> Option<Position> {
    let mut terms = ruleset.mechanisms.work.terms_of_hire.iter();
    let at = terms.position(|term| term.id == *id)?;
    Position::new(ruleset.mechanisms.society.bonds.len() + at)
}

/// A kind of dependant that the households of a class keep.
pub(super) struct Kind<'a> {
    /// The class, as its position.
    pub(super) class: usize,
    /// Its place among the kinds that the class's households keep.
    pub(super) place: u32,
    /// The bond or the term of hire by which they are kept.
    pub(super) kept_by: &'a Id,
    /// Where that is among the ruleset's bonds and terms of hire.
    pub(super) kept_at: Option<Position>,
    /// The occupation of the term of hire.
    pub(super) occupation: Option<Position>,
    /// The status that a bond gives them, and where it is among the ruleset's.
    pub(super) status: Option<&'a Id>,
    pub(super) bond: Option<Held>,
    pub(super) number: u64,
    pub(super) cap: Option<u64>,
    pub(super) ages: Ages,
    pub(super) statuses: [u8; MAX_DIMENSIONS],
}

impl<'a> Kind<'a> {
    /// The kinds of dependant that a class's households keep, in the class's order. `defaults` are
    /// the default statuses.
    pub(super) fn of_class(
        ruleset: &'a Ruleset,
        at: usize,
        class: &'a Class,
        defaults: [u8; MAX_DIMENSIONS],
    ) -> Result<Vec<Self>, PopulateError> {
        let society = &ruleset.mechanisms.society;
        let terms = &ruleset.mechanisms.work.terms_of_hire;
        let mut kinds = Vec::new();
        for (place, dependant) in (0..).zip(&class.dependants) {
            let bond = dependant.bond.as_ref();
            let bond = bond.and_then(|bond| society.bonds.get(bond.as_str()));
            let bond_status = bond.map(|bond| &bond.status);
            let mut occupation = None;
            let (kept_by, kept_at, ages, status) = match (&dependant.bond, &dependant.hire) {
                (Some(id), _) => (id, bond_at(ruleset, id), Ages::bonded(ruleset), bond_status),
                (None, Some(id)) => {
                    let term = terms.get(id.as_str());
                    let status = term.and_then(|term| term.status.as_ref());
                    let follows = term.map(|term| occupation_at(ruleset, &term.occupation));
                    occupation = follows.transpose()?;
                    (id, term_at(ruleset, id), Ages::hired(ruleset, id), status)
                }
                (None, None) => continue,
            };
            let status = status.map(|id| held(society, id)).transpose()?;
            let mut statuses = defaults;
            if let Some((dimension, position)) = status {
                statuses[dimension] = position;
            }
            kinds.push(Self {
                class: at,
                place,
                kept_by,
                kept_at,
                occupation,
                status: bond_status,
                bond: status.filter(|_| bond.is_some()),
                number: dependant.number.get().into(),
                cap: dependant.cap.as_ref().map(|cap| cap.get().into()),
                ages,
                statuses,
            });
        }
        Ok(kinds)
    }
}

/// What the ruleset says of the members of a kind of institutional household.
pub(super) struct Institution<'a> {
    pub(super) ages: Ages,
    /// The status in each dimension of a member of whom the document does not give it.
    pub(super) statuses: [u8; MAX_DIMENSIONS],
    places: &'a Places,
}

impl<'a> Institution<'a> {
    /// Reads a kind. `defaults` are the default statuses.
    pub(super) fn read(
        ruleset: &'a Ruleset,
        kind: &'a InstitutionKind,
        defaults: [u8; MAX_DIMENSIONS],
    ) -> Result<Self, PopulateError> {
        let mechanisms = &ruleset.mechanisms;
        let society = &mechanisms.society;
        let members = kind.members.as_ref();
        let groups = members.map_or(&[][..], |members| &members.groups);
        let all = mechanisms.work.labour_groups.iter();
        let admitted = all.filter(|group| groups.is_empty() || groups.contains(&group.id));

        let mut statuses = defaults;
        let named = members.map_or(&[][..], |members| &members.statuses);
        for (held, dimension) in statuses.iter_mut().zip(&society.dimensions) {
            let of_dimension = |id: &&Id| {
                let status = society.statuses.get(id.as_str());
                status.is_some_and(|status| status.dimension == dimension.id)
            };
            let mut named = named.iter().filter(of_dimension);
            if let Some(first) = named.clone().next()
                && !named.any(|id| *id == dimension.default)
            {
                *held = status_at(society, dimension, first)?;
            }
        }
        // Whoever is held under a bond holds its status.
        let bond = kind.admission.iter().find_map(|way| match way {
            Admission::Bond { bond } => society.bonds.get(bond.as_str()),
            _ => None,
        });
        if let Some(bond) = bond {
            let (dimension, position) = held(society, &bond.status)?;
            statuses[dimension] = position;
        }
        let ages = if bond.is_some() && groups.is_empty() {
            Ages::bonded(ruleset)
        } else {
            Ages::of_groups(&admitted.collect::<Vec<_>>())
        };

        let switch = kind.places.switch();
        let switch = switch.and_then(|id| mechanisms.time.switches.get(id.as_str()));
        let places = kind
            .places
            .get(switch.map_or("", |switch| switch.default.as_str()));
        Ok(Self {
            ages,
            statuses,
            places: places.expect("a ruleset gives a value for every value of a switch"),
        })
    }

    /// The number of places, one at least, in a town with `people` in its ordinary households.
    pub(super) fn places(&self, start: Start<'_>, people: u64) -> u64 {
        let places = match self.places {
            Places::Fixed { count } => u64::from(count.get()),
            Places::PerThousand { count } => {
                (u64::from(count.get()) * people).saturating_add(500) / 1000
            }
            Places::PerEstablishment {
                count,
                establishment_kind,
            } => {
                let establishments = &start.layers.establishments;
                let served = establishments.iter().filter(|&establishment| {
                    let row = establishments.get(establishment);
                    row.is_some_and(|(_, row)| row.kind == *establishment_kind)
                });
                u64::from(count.get()) * served.count() as u64
            }
        };
        places.max(1)
    }
}

#[cfg(test)]
mod tests;
