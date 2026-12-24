//! The bands of age by which the people of the rural units are counted.

use std::collections::BTreeSet;
use std::ops::Range;

use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::population::BySex;
use tenure_core::ruleset::population::disease::Occurrence;
use tenure_core::ruleset::society::AgeBounds;

/// The bands of age of a ruleset. One begins at birth, and one at each age at which something
/// changes that a person's work, food, births or death depends on. So all the people of a sex in a
/// band are alike in these, and are in the same labour group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgeBands {
    /// The first age of each band, in completed years. The first is 0.
    starts: Vec<u32>,
}

impl AgeBands {
    /// The bands of `ruleset`.
    #[must_use]
    pub fn read(ruleset: &Ruleset) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let mut starts = BTreeSet::from([0]);

        let population = &mechanisms.population;
        let rates = &population.vital_rates;
        starts.extend(rates.mortality.iter().map(|band| band.age.get()));
        starts.extend(rates.fertility.bands.iter().map(|band| band.age.get()));
        let marriage = &rates.marriage;
        let ages = marriage.ages.iter().map(|row| &row.age);
        let both = |ages: &BySex| [ages.female.get(), ages.male.get()];
        starts.extend(ages.chain([&marriage.age]).flat_map(both));
        for disease in &population.diseases {
            if let Occurrence::Epidemic { course, .. } = &disease.occurrence {
                starts.extend(course.ages.iter().map(|band| band.age.get()));
            }
        }

        let work = &mechanisms.work;
        if let Some(budget) = &work.labour_budget {
            starts.extend(budget.leaving_home.iter().map(|row| row.age.get()));
        }
        let groups = work.labour_groups.iter();
        let groups = groups.filter_map(|group| group.age.as_ref());
        let scale = mechanisms.society.scale.iter();
        let scale = scale.filter_map(|band| band.age.as_ref());
        // A band begins at the first age that the bounds admit, and at the first past them.
        let bounds = |ages: &AgeBounds| {
            let bounds = [&ages.at_least, &ages.below];
            bounds.map(|age| age.as_ref().map_or(0, Number::get))
        };
        starts.extend(groups.chain(scale).flat_map(bounds));
        Self {
            starts: starts.into_iter().collect(),
        }
    }

    /// The first age of each band, in completed years, youngest first.
    #[must_use]
    pub fn starts(&self) -> &[u32] {
        &self.starts
    }

    /// The ages of each band, youngest first, up to but not including `oldest`. A band that begins
    /// later than that has none.
    pub fn ages(&self, oldest: u32) -> impl Iterator<Item = Range<u32>> {
        let ends = self.starts.iter().skip(1).copied().chain([oldest]);
        let bands = self.starts.iter().zip(ends);
        bands.map(move |(&start, end)| start.min(oldest)..end.min(oldest))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn bands(ruleset: &str) -> AgeBands {
        let rulesets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rulesets");
        AgeBands::read(&Ruleset::read_dir(&rulesets.join(ruleset)).unwrap())
    }

    #[test]
    fn a_band_begins_wherever_a_schedule_of_the_ruleset_changes() {
        let france = bands("high-medieval-france");
        assert_eq!(france.starts(), [0, 1, 5, 15, 18, 20, 23, 25, 44, 55, 85]);
        let rome = bands("imperial-rome");
        assert_eq!(rome.starts(), [0, 1, 5, 10, 15, 18, 28, 40, 43, 60]);
    }

    #[test]
    fn the_bands_hold_every_age_once() {
        let ages: Vec<_> = bands("imperial-rome").ages(110).flatten().collect();
        assert_eq!(ages, (0..110).collect::<Vec<_>>());
        // Nobody reaches the last three bands.
        let few: Vec<_> = bands("imperial-rome").ages(30).collect();
        assert_eq!(few[6..], [28..30, 30..30, 30..30, 30..30]);
    }
}
