//! The people of a household who are not kin of its head: the members of an institutional
//! household.
//!
//! Who they are is drawn as "Institutional households" in `docs/specs/run-state.md` specifies.

use tenure_core::document::Id;
use tenure_core::layers::actors::Sex;
use tenure_core::random::{Purpose, Stream};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::society::{MAX_DIMENSIONS, Sex as RulesetSex};
use tenure_core::ruleset::work::{Admission, InstitutionKind, LabourGroup, Places};

use super::families::{LifeTable, OLDEST, place, weighted};
use super::people::status_at;
use super::{PopulateError, Start};
use crate::purpose;

/// The ages that a stranger of each sex may be of, in order. One sex at least has some.
pub(super) struct Ages([Vec<u32>; 2]);

impl Ages {
    /// The ages of the people who fall in one of the labour groups, of which there is one at least.
    fn of_groups(groups: &[&LabourGroup]) -> Self {
        Self([Sex::Female, Sex::Male].map(|sex| {
            let admits = |group: &&LabourGroup, age: u32| {
                let of_sex = match group.sex {
                    None => true,
                    Some(RulesetSex::Female) => sex == Sex::Female,
                    Some(RulesetSex::Male) => sex == Sex::Male,
                };
                let ages = group.age.as_ref();
                let least = ages.and_then(|ages| ages.at_least.as_ref());
                let below = ages.and_then(|ages| ages.below.as_ref());
                of_sex
                    && least.is_none_or(|least| age >= least.get().min(OLDEST - 1))
                    && below.is_none_or(|below| age < below.get())
            };
            let ages = (0..OLDEST).filter(|&age| groups.iter().any(|group| admits(group, age)));
            ages.collect()
        }))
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
        if let Some(status) = bond.map(|bond| &bond.status) {
            for (held, dimension) in statuses.iter_mut().zip(&society.dimensions) {
                let status = society.statuses.get(status.as_str());
                if let Some(status) = status.filter(|status| status.dimension == dimension.id) {
                    *held = status_at(society, dimension, &status.id)?;
                }
            }
        }

        let switch = kind.places.switch();
        let switch = switch.and_then(|id| mechanisms.time.switches.get(id.as_str()));
        let places = kind
            .places
            .get(switch.map_or("", |switch| switch.default.as_str()));
        Ok(Self {
            ages: Ages::of_groups(&admitted.collect::<Vec<_>>()),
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
