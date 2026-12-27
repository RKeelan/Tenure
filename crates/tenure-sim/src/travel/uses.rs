//! Which facilities the households of a run use.

use tenure_core::layers::PhysicalLayers;
use tenure_core::random::text_key;
use tenure_core::table::Handle;

use super::giving::{FacilityUse, OWN_WELL};
use super::kinds::{FacilityFeature, FacilityKind};
use crate::digest::Digest;
use crate::population::{Household, HouseholdId, Population};

mod saved;

/// What stands in place of a distance for a household that uses no facility of a kind.
const NONE: u16 = u16::MAX;

/// The bits of an identifier, above which a row of the digest has the number of its kind.
const ID_BITS: u32 = 53;

/// The facility of each kind that each household uses, if it uses one.
///
/// The table has a row for each slot of the households, which grows as they do. The rows of a
/// household that has ended stay until another takes its slot, and count for nothing.
#[derive(Debug, Default)]
pub(crate) struct FacilityUses {
    /// The number of kinds.
    kinds: usize,
    /// The number of the identifier of the household whose facilities a slot has, or 0. A new
    /// household in the slot of an old one so has none of its facilities.
    households: Vec<u64>,
    /// The facility of each kind for the first slot, then for the second, and so on.
    facilities: Vec<u16>,
    /// The distance to each in metres, or [`NONE`].
    metres: Vec<u16>,
    /// The last day at whose dawn every kind was given out, or `None` if there has been none since
    /// the run was loaded. It matters only within that day, so it is not part of the run state.
    pub(super) all_given_on: Option<u32>,
}

impl FacilityUses {
    /// A table for a number of kinds, in which nobody uses any.
    pub(crate) fn new(kinds: usize) -> Self {
        Self {
            kinds,
            ..Self::default()
        }
    }

    /// The facility that a household uses of the kind with the number `kind`.
    pub(crate) fn get(
        &self,
        (id, household): (HouseholdId, Handle<Household>),
        kind: u8,
    ) -> Option<FacilityUse> {
        let slot = household.slot();
        if self.households.get(slot) != Some(&id.get()) {
            return None;
        }
        let at = self.at(slot, kind);
        let metres = self.metres[at];
        (metres != NONE).then(|| FacilityUse {
            facility: self.facilities[at],
            metres,
        })
    }

    /// Makes a household use `uses` of the kind with the number `kind`, or none.
    ///
    /// # Panics
    ///
    /// If there is no such kind, or the distance is more than 65,534 m.
    pub(crate) fn set(
        &mut self,
        (id, household): (HouseholdId, Handle<Household>),
        kind: u8,
        uses: Option<FacilityUse>,
    ) {
        let slot = household.slot();
        if slot >= self.households.len() {
            self.households.resize(slot + 1, 0);
            let cells = self.households.len() * self.kinds;
            self.facilities.resize(cells, 0);
            self.metres.resize(cells, NONE);
        }
        if self.households[slot] != id.get() {
            self.households[slot] = id.get();
            let row = slot * self.kinds..(slot + 1) * self.kinds;
            self.metres[row].fill(NONE);
        }
        let at = self.at(slot, kind);
        if let Some(FacilityUse { facility, metres }) = uses {
            assert_ne!(metres, NONE, "a distance is at most 65,534 m");
            self.facilities[at] = facility;
            self.metres[at] = metres;
        } else {
            self.metres[at] = NONE;
        }
    }

    /// Where the columns have the kind with the number `kind` for a slot.
    fn at(&self, slot: usize, kind: u8) -> usize {
        let kind = usize::from(kind);
        assert!(kind < self.kinds, "there is no kind of facility {kind}");
        slot * self.kinds + kind
    }

    /// Every facility that a household of `population` uses, with the household's identifier and
    /// the kind, in their order.
    fn rows(&self, population: &Population) -> impl Iterator<Item = (u64, u8, FacilityUse)> {
        let households = population.households().index().iter();
        households.flat_map(move |(&id, household)| {
            let kinds = (0..=u8::MAX).take(self.kinds);
            kinds.filter_map(move |kind| Some((id.get(), kind, self.get((id, household), kind)?)))
        })
    }

    /// Adds the facilities that the households of `population` use to `digest`. `kinds` are the
    /// run's kinds of facility and `city` is its city.
    pub(crate) fn add_to_digest(
        &self,
        population: &Population,
        kinds: &[FacilityKind],
        city: &PhysicalLayers,
        digest: &mut Digest,
    ) {
        for (household, kind, FacilityUse { facility, metres }) in self.rows(population) {
            let row = u64::from(kind) << ID_BITS | household;
            // A well of the household's own is neither, and is known by its distance alone.
            let (column, id) = match feature(&kinds[usize::from(kind)], facility) {
                Some(FacilityFeature::Water(water)) => {
                    ("facility-uses.water", city.water.id(water))
                }
                Some(FacilityFeature::Building(building)) => {
                    ("facility-uses.structure", city.structures.id(building))
                }
                None => ("facility-uses.water", None),
            };
            digest.add(column, row, id.map_or(0, |id| text_key(id.as_str())));
            digest.add("facility-uses.metres", row, u64::from(metres) + 1);
        }
    }
}

/// What the facility of a kind with the number `facility` is in the city, or `None` for a well of
/// the household's own.
fn feature(kind: &FacilityKind, facility: u16) -> Option<FacilityFeature> {
    (facility != OWN_WELL).then(|| kind.facilities[usize::from(facility)].feature)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::population::Standing;

    fn uses(facility: u16, metres: u16) -> Option<FacilityUse> {
        Some(FacilityUse { facility, metres })
    }

    /// Adds a household.
    fn household(population: &mut Population) -> (HouseholdId, Handle<Household>) {
        let household = population.add_household(Standing::Institution { kind: 0 });
        (*population.households().id(household).unwrap(), household)
    }

    #[test]
    fn a_household_uses_the_facility_that_it_was_last_given() {
        let mut population = Population::default();
        let [first, second, third] = [(); 3].map(|()| household(&mut population));
        let mut table = FacilityUses::new(2);
        table.set(second, 1, uses(7, 65_534));
        table.set(second, 0, uses(OWN_WELL, 0));
        for household in [first, third] {
            assert_eq!([0, 1].map(|kind| table.get(household, kind)), [None; 2]);
        }
        table.set(third, 1, uses(2, 40));
        table.set(second, 1, uses(3, 12));
        table.set(second, 0, None);
        let (second, third) = (second.0.get(), third.0.get());
        let expected = [(second, 1, uses(3, 12)), (third, 1, uses(2, 40))];
        let expected = expected.map(|(household, kind, uses)| (household, kind, uses.unwrap()));
        assert_eq!(table.rows(&population).collect::<Vec<_>>(), expected);
    }

    #[test]
    fn a_new_household_has_none_of_the_facilities_of_the_one_whose_slot_it_takes() {
        let mut population = Population::default();
        let old = household(&mut population);
        let mut table = FacilityUses::new(2);
        for kind in [0, 1] {
            table.set(old, kind, uses(5, 60));
        }
        population.remove_household(old.1).unwrap();
        assert_eq!(table.rows(&population).count(), 0);
        let new = household(&mut population);
        assert_eq!(new.1.slot(), old.1.slot());
        assert_eq!(table.rows(&population).count(), 0);
        table.set(new, 1, uses(6, 70));
        assert_eq!(table.get(new, 0), None);
        assert_eq!(table.get(new, 1), uses(6, 70));
        assert_eq!(table.get(old, 1), None);
    }

    #[test]
    #[should_panic(expected = "at most 65,534 m")]
    fn a_distance_that_stands_for_none_is_a_fault() {
        let household = household(&mut Population::default());
        FacilityUses::new(1).set(household, 0, uses(0, u16::MAX));
    }
}
