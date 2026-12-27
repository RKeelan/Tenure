//! The facilities that households use in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};

use tenure_core::layers::PhysicalLayers;

use super::{FacilityUses, NONE, feature};
use crate::population::Population;
use crate::snapshot::{
    BadValue, Column, FeatureValues, Reader, SnapshotError, Writer, features_in_order, row_count,
};
use crate::travel::giving::{FacilityUse, OWN_WELL};
use crate::travel::kinds::{FacilityFeature, FacilityKind};

/// The name and the version of the section.
const USES: (&str, u32) = ("facility-uses", 1);

impl FacilityUses {
    /// Writes the facilities that the households of `population` use. `kinds` are the run's kinds
    /// of facility and `city` is its city.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub(crate) fn save<W: Write>(
        &self,
        population: &Population,
        kinds: &[FacilityKind],
        city: &PhysicalLayers,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        let rows: Vec<_> = self.rows(population).collect();
        let (name, version) = USES;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 5)?;
        section.column("household", rows.iter().map(|&(household, ..)| household))?;
        section.column("kind", rows.iter().map(|&(_, kind, _)| kind))?;
        let features = || {
            let rows = rows.iter();
            rows.map(|&(_, kind, uses)| feature(&kinds[usize::from(kind)], uses.facility))
        };
        let of_water = FeatureValues::new(&city.water);
        let water = features().map(|feature| match feature {
            Some(FacilityFeature::Water(water)) => of_water.of(water),
            _ => 0,
        });
        section.column("facility-uses.water", water)?;
        let of_structures = FeatureValues::new(&city.structures);
        let structures = features().map(|feature| match feature {
            Some(FacilityFeature::Building(building)) => of_structures.of(building),
            _ => 0,
        });
        section.column("facility-uses.structure", structures)?;
        let metres = rows.iter().map(|&(.., uses)| uses.metres);
        section.column("facility-uses.metres", metres)?;
        section.finish()
    }

    /// Reads what [`save`](FacilityUses::save) wrote. The other arguments are what the snapshot
    /// gave before, and the kinds of facility that its city has.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub(crate) fn load<R: Read>(
        reader: &mut Reader<R>,
        population: &Population,
        kinds: &[FacilityKind],
        city: &PhysicalLayers,
    ) -> Result<Self, SnapshotError> {
        let saved = SavedUses::read(reader)?;
        let table = saved.table(population, kinds, city);
        table.map_err(|bad| reader.bad_value(USES.0, bad))
    }
}

/// The columns of the facilities that households use.
struct SavedUses {
    household: Column<u64>,
    kind: Column<u8>,
    water: Column<u32>,
    structure: Column<u32>,
    metres: Column<u16>,
}

impl SavedUses {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = USES;
        let mut section = reader.section(name, version)?;
        section.table(5)?;
        let saved = Self {
            household: section.named_column("household")?,
            kind: section.named_column("kind")?,
            water: section.named_column("facility-uses.water")?,
            structure: section.named_column("facility-uses.structure")?,
            metres: section.named_column("facility-uses.metres")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// The table of these rows.
    fn table(
        &self,
        population: &Population,
        kinds: &[FacilityKind],
        city: &PhysicalLayers,
    ) -> Result<FacilityUses, BadValue> {
        let waters = features_in_order(&city.water);
        let structures = features_in_order(&city.structures);
        let mut table = FacilityUses::new(kinds.len());
        for row in 0..self.household.len() {
            let key = |row| (self.household.get(row), self.kind.get(row));
            self.household.check_order(row, key)?;
            let household = population.saved_household(&self.household, row)?;
            let household = self.household.required(row, household)?;
            let id = population.households().id(household);
            let id = *id.expect("it was found there");
            let number = self.kind.get(row);
            let kind = kinds.get(usize::from(number)).ok_or_else(|| {
                let message = format!("there is no kind of facility {number}");
                self.kind.bad(row, message)
            })?;
            let water = self.water.feature(row, &waters)?;
            let structure = self.structure.feature(row, &structures)?;
            let (column, feature) = match (water, structure) {
                (Some(_), Some(_)) => {
                    return Err(self.structure.bad(row, "a facility is one feature"));
                }
                (Some(water), None) => (&self.water, Some(FacilityFeature::Water(water))),
                (None, Some(building)) => {
                    (&self.structure, Some(FacilityFeature::Building(building)))
                }
                (None, None) => (&self.water, None),
            };
            let facility = match feature {
                Some(feature) => {
                    let facility = kind.number_of(city, feature);
                    facility.ok_or_else(|| {
                        let message = format!("the feature is not a facility of kind {number}");
                        column.bad(row, message)
                    })?
                }
                None if kind.own_wells.is_empty() => {
                    let message =
                        format!("kind {number} has no wells that serve only their own parcels");
                    return Err(column.bad(row, message));
                }
                // The household may have lost its home since it was given the well.
                None => OWN_WELL,
            };
            let metres = self.metres.get(row);
            if metres == NONE {
                let message = format!("the distance is more than {} m", NONE - 1);
                return Err(self.metres.bad(row, message));
            }
            let uses = FacilityUse { facility, metres };
            table.set((id, household), number, Some(uses));
        }
        Ok(table)
    }
}

#[cfg(test)]
mod tests;
