//! The dwellings, and which household lives in each.

use tenure_core::columns;
use tenure_core::layers::dwellings::{self, Dwellings};
use tenure_core::random::text_key;
use tenure_core::table::{Handle, KeyedTable};

use super::{Household, Population, PopulationError};
use crate::digest::Digest;
use crate::id::{Identified, Kind, RunId};

/// The kind of the dwellings' rows.
pub struct Dwelling;

impl Identified for Dwelling {
    const KIND: Kind = Kind::Dwelling;
}

/// A dwelling's identifier.
pub type DwellingId = RunId<Dwelling>;

columns! {
    /// A dwelling.
    pub struct DwellingRow in DwellingColumns {
        /// The dwelling of the city document that it is, which gives its building, share and floor
        /// area.
        pub feature: Handle<dwellings::Dwelling>,
        /// The household whose home it is, or `None` if it is empty.
        pub household: Option<Handle<Household>>,
    }
}

impl Population {
    /// Adds a dwelling of the city document, with nobody in it.
    pub fn add_dwelling(&mut self, feature: Handle<dwellings::Dwelling>) -> Handle<Dwelling> {
        let row = DwellingRow {
            feature,
            household: None,
        };
        self.dwellings
            .insert(self.dwelling_ids.next_id(), row)
            .expect("an allocator never gives an identifier twice")
    }

    /// Makes `home` the household's home, or leaves it without one. The home that it had is then
    /// empty.
    ///
    /// # Errors
    ///
    /// If the household has ended, or `home` is not a dwelling or is another household's home.
    /// Nothing is then changed.
    pub fn set_home(
        &mut self,
        household: Handle<Household>,
        home: Option<Handle<Dwelling>>,
    ) -> Result<(), PopulationError> {
        let row = self.households.table().get(household);
        let old = row.ok_or(PopulationError::NoHousehold)?.home;
        if let Some(home) = home {
            let dwelling = self.dwellings.table().get(home);
            let resident = dwelling.ok_or(PopulationError::NoDwelling)?.household;
            if resident.is_some_and(|resident| resident != household) {
                return Err(PopulationError::Occupied);
            }
        }
        let residents = &mut self.dwellings.columns_mut().household;
        if let Some(old) = old {
            residents[old.slot()] = None;
        }
        if let Some(home) = home {
            residents[home.slot()] = Some(household);
        }
        self.households.columns_mut().home[household.slot()] = home;
        Ok(())
    }

    /// The table of dwellings.
    #[must_use]
    pub fn dwellings(&self) -> &KeyedTable<Dwelling, DwellingId, DwellingColumns> {
        &self.dwellings
    }

    /// Adds every dwelling to `digest`. A household's home is the other side of the dwelling's
    /// household, so it is not written as well.
    pub(super) fn add_dwellings_to_digest(&self, features: &Dwellings, digest: &mut Digest) {
        digest.add("dwellings.identifiers-given", 0, self.dwelling_ids.given());
        let columns = self.dwellings.table().columns();
        for (id, dwelling) in self.dwellings.index().iter() {
            let id = id.get();
            digest.add("dwellings.id", id, id);
            let feature = features.id(columns.feature[dwelling.slot()]);
            let feature = feature.map_or(0, |feature| text_key(feature.as_str()));
            digest.add("dwellings.feature", id, feature);
            let household = columns.household[dwelling.slot()];
            let household = household.and_then(|household| self.households.id(household));
            let household = household.map_or(0, |household| household.get());
            digest.add("dwellings.household", id, household);
        }
    }
}

#[cfg(test)]
mod tests {
    use tenure_core::document::{Frame, Id, Status};
    use tenure_core::table::Slots;

    use super::super::Standing;
    use super::*;

    /// Dwellings of a city document, in a building that is not part of it.
    fn features(ids: &[&str]) -> Dwellings {
        let mut features = Dwellings::default();
        let structure = Slots::new().allocate();
        for id in ids {
            let frame = Frame {
                status: Status::Canon,
                external: None,
            };
            let row = dwellings::DwellingRow {
                structure,
                share: Id::new("room").unwrap(),
                floor_area: 20,
            };
            features.insert(Id::new(id).unwrap(), (frame, row)).unwrap();
        }
        features
    }

    #[test]
    fn a_household_moves_and_its_old_home_is_empty() {
        let features = features(&["cellar", "garret"]);
        let mut population = Population::default();
        let homes: Vec<_> = features
            .iter()
            .map(|feature| population.add_dwelling(feature))
            .collect();
        let [first, second] =
            [0, 1].map(|class| population.add_household(Standing::Ordinary { class, grade: None }));
        let residents = |population: &Population| {
            let table = population.dwellings().table();
            [homes[0], homes[1]].map(|home| table.get(home).unwrap().household)
        };
        population.set_home(first, Some(homes[0])).unwrap();
        assert_eq!(residents(&population), [Some(first), None]);
        population.set_home(first, Some(homes[0])).unwrap();
        assert_eq!(residents(&population), [Some(first), None]);
        assert_eq!(
            population.set_home(second, Some(homes[0])),
            Err(PopulationError::Occupied)
        );
        population.set_home(first, Some(homes[1])).unwrap();
        population.set_home(second, Some(homes[0])).unwrap();
        assert_eq!(residents(&population), [Some(second), Some(first)]);

        population.remove_household(second).unwrap();
        assert_eq!(residents(&population), [None, Some(first)]);
        assert_eq!(
            population.set_home(second, None),
            Err(PopulationError::NoHousehold)
        );
        let nowhere = Slots::new().allocate();
        assert_eq!(
            Population::default().set_home(first, Some(nowhere)),
            Err(PopulationError::NoHousehold)
        );
        let mut homeless = Population::default();
        let household = homeless.add_household(Standing::Institution { kind: 0 });
        assert_eq!(
            homeless.set_home(household, Some(nowhere)),
            Err(PopulationError::NoDwelling)
        );
    }

    #[test]
    fn every_value_of_a_dwelling_counts_in_the_digest() {
        let features = features(&["cellar", "garret"]);
        let total = |feature: &str, resident: Option<usize>| {
            let mut population = Population::default();
            let home = population.add_dwelling(features.handle(feature).unwrap());
            let households = [0, 1]
                .map(|class| population.add_household(Standing::Ordinary { class, grade: None }));
            if let Some(resident) = resident {
                population
                    .set_home(households[resident], Some(home))
                    .unwrap();
            }
            let mut digest = Digest::default();
            population.add_to_digest(&features, &mut digest);
            digest.total()
        };
        let base = total("cellar", None);
        assert_ne!(total("garret", None), base);
        assert_ne!(total("cellar", Some(0)), base);
        assert_ne!(total("cellar", Some(0)), total("cellar", Some(1)));
    }
}
