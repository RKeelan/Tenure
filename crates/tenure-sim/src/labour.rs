//! The hours that the people of the rural units have for work.
//!
//! "Hours" and "Work on land" in `docs/specs/economy.md` specify the rules.

use tenure_core::layers::actors::Sex;
use tenure_core::ruleset::Ruleset;
use tenure_core::table::Handle;

use crate::populate::strangers::in_group;
use crate::rural::{AgeBands, RuralUnit, RuralUnits};
use crate::step::Rows;

/// The labour groups of a ruleset, by position, and who of the people of a rural unit is in each.
pub(crate) struct LabourGroups {
    /// The group of the women and the men of each band of age, if they are in one.
    of_bands: Vec<[Option<usize>; 2]>,
    /// The share of a working day that somebody in each group can work, in thousandths.
    shares: Vec<u32>,
}

impl LabourGroups {
    pub(crate) fn read(ruleset: &Ruleset) -> Self {
        let groups = &ruleset.mechanisms.work.labour_groups;
        let bands = AgeBands::read(ruleset);
        let bands = bands.starts().iter();
        Self {
            of_bands: bands
                .map(|&age| {
                    [Sex::Female, Sex::Male]
                        .map(|sex| groups.iter().position(|group| in_group(group, sex, age)))
                })
                .collect(),
            shares: groups.iter().map(|group| group.share.get()).collect(),
        }
    }
}

/// The minutes that the people of a rural unit have left on a day, by labour group.
pub(crate) struct Hands(Vec<u64>);

impl Hands {
    /// Those of all the people of a unit on a day with this many minutes of work in it. The people
    /// and their bands of age are added to `rows`.
    pub(crate) fn of_unit(
        groups: &LabourGroups,
        rural: &RuralUnits,
        unit: Handle<RuralUnit>,
        minutes: u16,
        rows: &mut Rows,
    ) -> Self {
        let mut left = vec![0; groups.shares.len()];
        for people in rural.people_of(unit) {
            rows.add(1 + groups.of_bands.len());
            for (band, groups_of) in rural.bands_of(&people).zip(&groups.of_bands) {
                for (number, group) in [band.female, band.male].into_iter().zip(groups_of) {
                    if let Some(group) = *group {
                        let each = u32::from(minutes) * groups.shares[group] / 1000;
                        left[group] += u64::from(number) * u64::from(each);
                    }
                }
            }
        }
        Self(left)
    }

    /// Takes `wanted` minutes from the groups at these positions, or all that they have if it is
    /// less, and returns how many it took. Each gives in proportion to what it has. The odd minutes
    /// come from the first of them that have any left.
    pub(crate) fn take(&mut self, groups: &[usize], wanted: u64) -> u64 {
        let all: u64 = groups.iter().map(|&group| self.0[group]).sum();
        let taken = wanted.min(all);
        if taken == 0 {
            return 0;
        }
        let mut rest = taken;
        for &group in groups {
            let left = &mut self.0[group];
            let part = u128::from(*left) * u128::from(taken) / u128::from(all);
            let part = u64::try_from(part).expect("a group gives no more than it has");
            *left -= part;
            rest -= part;
        }
        for &group in groups {
            let left = &mut self.0[group];
            let part = rest.min(*left);
            *left -= part;
            rest -= part;
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_give_in_proportion_to_what_they_have() {
        let mut hands = Hands(vec![600, 300, 50]);
        assert_eq!(hands.take(&[0, 1], 90), 90);
        assert_eq!(hands.0, [540, 270, 50]);
        // The odd minute is the first group's.
        assert_eq!(hands.take(&[1, 0], 100), 100);
        assert_eq!(hands.0, [474, 236, 50]);
        assert_eq!(hands.take(&[0, 1], 2000), 710);
        assert_eq!(hands.take(&[0, 1], 1), 0);
        assert_eq!(hands.take(&[], 1), 0);
        assert_eq!(hands.0, [0, 0, 50]);
    }
}
