//! The establishments in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};

use tenure_core::layers::Layers;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::structures::Structure;
use tenure_core::ruleset::Ruleset;
use tenure_core::table::{Handle, KeyedTable};

use super::{
    Actors, Establishment, EstablishmentColumns, EstablishmentRow, Establishments, Holder,
    Population, Premises,
};
use crate::snapshot::{
    BadValue, Column, FeatureValues, Identifiers, Reader, SnapshotError, Writer, byte,
    features_in_order, position_value, row_count,
};

/// The name and the version of the section.
const ESTABLISHMENTS: (&str, u32) = ("establishments", 1);

impl Establishments {
    /// Writes the establishments. `layers` are those of the run's place, and `population` and
    /// `actors` are the run's.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If an establishment refers to a feature or a row that is not there.
    pub fn save<W: Write>(
        &self,
        layers: &Layers,
        population: &Population,
        actors: &Actors,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        // Every field and every column is named, so that a new one cannot be left out unseen.
        let Self {
            establishments,
            // They are in the section of identifiers.
            ids: _,
        } = self;
        let EstablishmentColumns {
            feature,
            kind,
            premises,
            operator,
        } = establishments.table().columns();
        let features = FeatureValues::new(&layers.establishments);
        let structures = FeatureValues::new(&layers.physical.structures);
        let parcels = FeatureValues::new(&layers.physical.cadastre.parcels);
        let rows = || establishments.index().iter();
        let slots = || rows().map(|(_, establishment)| establishment.slot());
        let (name, version) = ESTABLISHMENTS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 6)?;
        section.column("establishments.id", rows().map(|(id, _)| id.get()))?;
        let values = slots().map(|slot| feature[slot].map_or(0, |feature| features.of(feature)));
        section.column("establishments.feature", values)?;
        let kinds = slots().map(|slot| position_value(Some(kind[slot].into())));
        section.column("establishments.kind", kinds)?;
        let values = slots().map(|slot| match premises[slot] {
            Premises::Structure(structure) => structures.of(structure),
            Premises::Parcel(_) => 0,
        });
        section.column("establishments.structure", values)?;
        let values = slots().map(|slot| match premises[slot] {
            Premises::Parcel(parcel) => parcels.of(parcel),
            Premises::Structure(_) => 0,
        });
        section.column("establishments.parcel", values)?;
        let operators = slots().map(|slot| Holder::value(operator[slot], population, actors));
        section.column("establishments.operator", operators)?;
        section.finish()
    }

    /// Reads what [`save`](Establishments::save) wrote. The other arguments are what the snapshot
    /// gave before.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        identifiers: &Identifiers,
        ruleset: &Ruleset,
        layers: &Layers,
        population: &Population,
        actors: &Actors,
    ) -> Result<Self, SnapshotError> {
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut establishments = Self {
            establishments: KeyedTable::default(),
            ids: identifiers.allocator(),
        };
        let kinds = ruleset.mechanisms.work.establishments.len();
        let saved = SavedEstablishments::read(reader)?;
        let added = establishments.add_saved(&saved, kinds, layers, population, actors);
        added.map_err(|bad| reader.bad_value(ESTABLISHMENTS.0, bad))?;
        Ok(establishments)
    }

    /// The establishment that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved_establishment(
        &self,
        column: &Column<u64>,
        row: usize,
    ) -> Result<Option<Handle<Establishment>>, BadValue> {
        column.reference(row, &self.ids, &self.establishments)
    }

    fn add_saved(
        &mut self,
        saved: &SavedEstablishments,
        kinds: usize,
        layers: &Layers,
        population: &Population,
        actors: &Actors,
    ) -> Result<(), BadValue> {
        let features = features_in_order(&layers.establishments);
        let structures = features_in_order(&layers.physical.structures);
        let parcels = features_in_order(&layers.physical.cadastre.parcels);
        let ids = saved.id.identifiers(&self.ids)?;
        for (row, id) in ids.into_iter().enumerate() {
            let feature = saved.feature.feature(row, &features)?;
            let kind = saved
                .kind
                .position(row, "kind of establishment", kinds, byte)?;
            let establishment = EstablishmentRow {
                feature,
                kind: saved.kind.required(row, kind)?,
                premises: saved.premises(row, &structures, &parcels)?,
                operator: Holder::saved(&saved.operator, row, population, actors)?,
            };
            let added = self.establishments.insert(id, establishment);
            added.expect("no identifier is there twice");
        }
        Ok(())
    }
}

/// The columns of the establishments.
struct SavedEstablishments {
    id: Column<u64>,
    feature: Column<u32>,
    kind: Column<u16>,
    structure: Column<u32>,
    parcel: Column<u32>,
    operator: Column<u64>,
}

impl SavedEstablishments {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = ESTABLISHMENTS;
        let mut section = reader.section(name, version)?;
        section.table(6)?;
        let saved = Self {
            id: section.named_column("establishments.id")?,
            feature: section.named_column("establishments.feature")?,
            kind: section.named_column("establishments.kind")?,
            structure: section.named_column("establishments.structure")?,
            parcel: section.named_column("establishments.parcel")?,
            operator: section.named_column("establishments.operator")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// Where the establishment in a row is.
    fn premises(
        &self,
        row: usize,
        structures: &[Handle<Structure>],
        parcels: &[Handle<Parcel>],
    ) -> Result<Premises, BadValue> {
        let structure = self.structure.feature(row, structures)?;
        let parcel = self.parcel.feature(row, parcels)?;
        match (structure, parcel) {
            (Some(structure), None) => Ok(Premises::Structure(structure)),
            (None, Some(parcel)) => Ok(Premises::Parcel(parcel)),
            (Some(_), Some(_)) | (None, None) => {
                let message = "an establishment is in one structure or on one parcel";
                Err(self.structure.bad(row, message))
            }
        }
    }
}

#[cfg(test)]
mod tests;
