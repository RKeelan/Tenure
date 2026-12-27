//! The households and people that live in the rural units when a run starts.
//!
//! "Rural households" and "Rural people" in `docs/specs/run-state.md` specify the rules.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::layers::actors::Sex;
use tenure_core::layers::region::{RuralStanding, RuralUnitRow as UnitRow};
use tenure_core::random::{Seed, Stream, text_key};
use tenure_core::ruleset::society::{Class, ClassTest, MAX_DIMENSIONS, SocietySection};

use super::land::Given;
use crate::digest::list_word;
use crate::populate::families::{LifeTable, OLDEST};
use crate::populate::people::defaults;
use crate::populate::sizes::apportion;
use crate::populate::strangers::held;
use crate::populate::{PopulateError, Start, check_count, check_most, position, prior};
use crate::purpose;
use crate::rural::{AgeBands, BandRow, ClassRow, MOST_BANDS};

/// What the ruleset says of those who live in the rural units.
pub(super) struct Villages<'a> {
    society: &'a SocietySection,
    seed: Seed,
    /// The default status in each dimension.
    defaults: [u8; MAX_DIMENSIONS],
    /// The class of the households that hold no land.
    landless: u8,
    /// The least and the most people of a household added together, and so twice the midpoint, if
    /// the ruleset gives them.
    size: Option<u64>,
    /// How many of the people of a life table are women, and how many are men, in each band of age.
    living: Vec<[u64; 2]>,
}

/// How many live in a rural unit.
pub(super) struct Count {
    /// Its households: those that the document gives, and those that its people of a status form.
    pub(super) households: u32,
    /// The people of the households that the document gives.
    in_households: u32,
}

/// People of a rural unit who are alike in status and bond.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct People {
    pub(super) statuses: [u8; MAX_DIMENSIONS],
    pub(super) bond: Option<u8>,
    pub(super) bands: Vec<BandRow>,
}

impl<'a> Villages<'a> {
    pub(super) fn read(start: Start<'a>) -> Result<Self, PopulateError> {
        let mechanisms = &start.ruleset.mechanisms;
        let society = &mechanisms.society;
        check_count("bonds", society.bonds.len())?;
        // The country is of no kind of settlement, so no factor for one applies.
        let life = LifeTable::new(&mechanisms.population.vital_rates.mortality, 1000);
        let bands = AgeBands::read(start.ruleset);
        check_most("bands of age", bands.starts().len(), MOST_BANDS)?;
        let living = bands.ages(OLDEST).map(|ages| {
            [Sex::Female, Sex::Male].map(|sex| {
                let living = ages.clone().map(|age| life.living(sex, age));
                living.sum::<u64>()
            })
        });
        Ok(Self {
            society,
            seed: start.seed,
            defaults: defaults(society)?,
            landless: landless(society),
            size: prior(start.ruleset, start.settlement_kind, |people| {
                let size = people.household_size.as_ref()?;
                Some(u64::from(size.least.get()) + u64::from(size.most.get()))
            }),
            living: living.collect(),
        })
    }

    /// Counts who lives in the unit with the identifier `id`, and checks that a run has room for
    /// all of its households and all of its people. This is the one place that does.
    pub(super) fn count(&self, id: &Id, unit: &UnitRow) -> Result<Count, PopulateError> {
        let size = || self.size.ok_or(PopulateError::NoHouseholdSize);
        let mut households = u128::from(unit.households);
        let mut in_households = 0;
        if unit.households > 0 {
            // To the nearest one, with halves up.
            in_households = (households * u128::from(size()?)).div_ceil(2);
        }
        let mut people = in_households;
        for given in &unit.people {
            let number = u128::from(given.number.get());
            people += number;
            // Those under a bond head no household.
            if let RuralStanding::Status(_) = given.standing {
                let size = u128::from(size()?);
                // To the nearest one, with halves up.
                households += ((4 * number + size) / (2 * size)).max(1);
            }
        }
        let narrow = |what, number: u128| {
            let too_many = |_| PopulateError::TooManyInUnit {
                what,
                unit: id.clone(),
            };
            u32::try_from(number).map_err(too_many)
        };
        let households = narrow("households", households)?;
        narrow("people", people)?;
        Ok(Count {
            households,
            // These are some of the people.
            in_households: narrow("people", in_households)?,
        })
    }

    /// The number of households of each class in a unit that has `households` in all, and whose
    /// land the document gives as `holdings`.
    pub(super) fn households(&self, households: u32, holdings: &[&Given]) -> Vec<ClassRow> {
        let households = u64::from(households);
        // The largest holding of each class, and its holdings of each kind of land together.
        let mut classes: BTreeMap<u8, u64> = BTreeMap::new();
        let mut of_kinds: BTreeMap<(u8, u8), u64> = BTreeMap::new();
        for given in holdings {
            if let Some(class) = given.class {
                let number = u64::from(given.number);
                let largest = classes.entry(class).or_default();
                *largest = number.max(*largest);
                *of_kinds.entry((class, given.kind)).or_default() += number;
            }
        }
        let needed: u64 = classes.values().sum();
        if households < needed {
            // One for each class as far as they go, and the rest in proportion to what it lacks.
            let ones = households.min(classes.len() as u64);
            let more: Vec<_> = classes.values().map(|number| number - 1).collect();
            let more = apportion(households - ones, &more, |at| at as u64);
            for (at, (number, more)) in (0..).zip(classes.values_mut().zip(more)) {
                *number = u64::from(at < ones) + more;
            }
        } else {
            let mut spare = households - needed;
            for (&class, number) in &mut classes {
                let of_class = of_kinds.range((class, 0)..=(class, u8::MAX));
                let most = of_class.map(|(_, &number)| number).max().unwrap_or(0);
                let more = spare.min(most.saturating_sub(*number));
                *number += more;
                spare -= more;
            }
            *classes.entry(self.landless).or_default() += spare;
        }
        let rows = classes.into_iter().filter(|&(_, number)| number > 0);
        let rows = rows.map(|(class, number)| ClassRow {
            class,
            number: u32::try_from(number).expect("`count` checked the unit's households"),
        });
        rows.collect()
    }

    /// The people of the unit with the identifier `id`, of which `count` is the count: those of the
    /// households that the document gives, and those whom it gives besides.
    pub(super) fn people(
        &self,
        id: &Id,
        unit: &UnitRow,
        count: &Count,
    ) -> Result<Vec<People>, PopulateError> {
        let mut sets: Vec<People> = Vec::new();
        let mut add = |statuses: [u8; MAX_DIMENSIONS], bond: Option<u8>, number, key: [u64; 2]| {
            let bands = self.bands(number, list_word([text_key(id.as_str()), key[0], key[1]]));
            let same = |set: &&mut People| (set.statuses, set.bond) == (statuses, bond);
            if let Some(set) = sets.iter_mut().find(same) {
                // `count` checked that all of the unit's people together have room.
                for (band, more) in set.bands.iter_mut().zip(bands) {
                    band.female += more.female;
                    band.male += more.male;
                }
            } else {
                sets.push(People {
                    statuses,
                    bond,
                    bands,
                });
            }
        };
        if unit.households > 0 {
            add(self.defaults, None, count.in_households, [0, 0]);
        }
        for people in &unit.people {
            let (status, bond, key) = match &people.standing {
                RuralStanding::Status(status) => (status, None, [1, text_key(status.as_str())]),
                RuralStanding::Bond(name) => {
                    let at = position(&self.society.bonds, "bond", name)?;
                    let bond = self.society.bonds.get(name.as_str());
                    let bond = bond.expect("a bond with a position is declared");
                    (&bond.status, Some(at), [2, text_key(name.as_str())])
                }
            };
            let mut statuses = self.defaults;
            let (dimension, held) = held(self.society, status)?;
            statuses[dimension] = held;
            add(statuses, bond, people.number.get(), key);
        }
        Ok(sets)
    }

    /// Shares out `number` people among the bands of age and the sexes, as the people of a life
    /// table are. `key` is that of the draw.
    ///
    /// The people of the table stand in a line, in the order of the bands with the women of each
    /// first, and people are taken from it at equal distances. The draw says where the first of
    /// them stands. So each part has the whole number below its exact share or the one above, the
    /// parts add up to `number`, and over many units nobody is counted too often or too seldom.
    fn bands(&self, number: u32, key: u64) -> Vec<BandRow> {
        let line: u64 = self.living.iter().flatten().sum();
        let mut stream = Stream::new(self.seed, key, 0, purpose::RURAL_AGES);
        let start = stream.below(line);
        let (mut passed, mut taken) = (0_u64, 0_u128);
        let mut take = |living: u64| {
            passed += living;
            let until =
                (u128::from(passed) * u128::from(number) + u128::from(start)) / u128::from(line);
            let part = until - taken;
            taken = until;
            u32::try_from(part).expect("a part is no more than the whole")
        };
        let bands = self.living.iter().map(|&[female, male]| BandRow {
            female: take(female),
            male: take(male),
        });
        bands.collect()
    }
}

/// The class of the households of a rural unit that hold no land: the last that a household can be
/// in by its head's occupation alone, with the default statuses, and that is not one for the idle.
/// If there is none, it is the last class. This is the one place that says so.
fn landless(society: &SocietySection) -> u8 {
    let dimension = |status: &Id| {
        society
            .statuses
            .get(status.as_str())
            .map(|own| &own.dimension)
    };
    let is_default = |status: &Id| {
        let dimension = dimension(status).and_then(|own| society.dimensions.get(own.as_str()));
        dimension.is_some_and(|own| own.default == *status)
    };
    let is_open = |class: &Class| {
        class.statuses.iter().all(|status| {
            let mut statuses = class.statuses.iter();
            statuses.any(|other| dimension(other) == dimension(status) && is_default(other))
        })
    };
    let by_occupation = |test: &ClassTest| {
        let occupations = test.occupations.clone();
        let only_occupations = ClassTest {
            occupations,
            ..ClassTest::default()
        };
        !test.occupations.is_empty() && *test == only_occupations
    };
    let is_landless = |class: &Class| {
        is_open(class)
            && class.tests.iter().any(by_occupation)
            && !class.tests.iter().any(|test| test.idle)
    };
    let found = society.classes.iter().rposition(is_landless);
    let last = society.classes.len().saturating_sub(1);
    u8::try_from(found.unwrap_or(last)).expect("the classes were counted")
}

#[cfg(test)]
mod tests;
