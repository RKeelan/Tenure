//! The holdings in a snapshot, as `docs/specs/snapshots.md` specifies, and the columns that name
//! a [`Holder`].

use std::io::{self, Read, Write};

use tenure_core::layers::Layers;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::region::RuralUnit;
use tenure_core::ruleset::Ruleset;
use tenure_core::table::{Handle, KeyedTable};

use super::{Holder, Holding, HoldingColumns, HoldingRow, Holdings, Object};
use crate::actors::Actors;
use crate::id::Kind;
use crate::population::Population;
use crate::snapshot::{
    BadValue, Column, FeatureValues, Identifiers, Reader, SnapshotError, Writer, byte,
    features_in_order, position_value, row_count,
};

/// The name and the version of the section.
const HOLDINGS: (&str, u32) = ("holdings", 1);

impl Holder {
    /// The value that stands for `holder`, or for nobody.
    ///
    /// # Panics
    ///
    /// If the holder has ended. A household leaves what it holds and what it runs before it ends.
    pub(crate) fn value(holder: Option<Self>, population: &Population, actors: &Actors) -> u64 {
        holder.map_or(0, |holder| {
            let id = holder.id(population, actors);
            id.expect("a household that ends leaves what it holds")
        })
    }

    /// The holder that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved(
        column: &Column<u64>,
        row: usize,
        population: &Population,
        actors: &Actors,
    ) -> Result<Option<Self>, BadValue> {
        let value = column.get(row);
        if value == 0 {
            return Ok(None);
        }
        match Kind::of(value) {
            Some(Kind::Household) => {
                let household = population.saved_household(column, row)?;
                Ok(household.map(Self::Household))
            }
            Some(Kind::Actor) => Ok(actors.saved_actor(column, row)?.map(Self::Actor)),
            _ => {
                let message =
                    format!("{value:#x} is not the identifier of a household or an actor");
                Err(column.bad(row, message))
            }
        }
    }
}

impl Holdings {
    /// Writes the holdings. `layers` are those of the run's place, and `population` and `actors`
    /// are the run's.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If a holding refers to a feature or a row that is not there.
    pub fn save<W: Write>(
        &self,
        layers: &Layers,
        population: &Population,
        actors: &Actors,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        // Every field and every column is named, so that a new one cannot be left out unseen.
        let Self {
            holdings,
            // They are in the section of identifiers.
            ids: _,
        } = self;
        let HoldingColumns {
            feature,
            object,
            tenure,
            superior,
            holder,
        } = holdings.table().columns();
        let features = FeatureValues::new(&layers.holdings);
        let parcels = FeatureValues::new(&layers.physical.cadastre.parcels);
        let units = FeatureValues::new(&layers.region.rural_units);
        let rows = || holdings.index().iter();
        let slots = || rows().map(|(_, holding)| holding.slot());
        let (name, version) = HOLDINGS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 8)?;
        section.column("holdings.id", rows().map(|(id, _)| id.get()))?;
        let values = slots().map(|slot| feature[slot].map_or(0, |feature| features.of(feature)));
        section.column("holdings.feature", values)?;
        let values = slots().map(|slot| match object[slot] {
            Object::Parcel(parcel) => parcels.of(parcel),
            Object::Dwelling(_) | Object::RuralUnit(_) => 0,
        });
        section.column("holdings.parcel", values)?;
        let values = slots().map(|slot| match object[slot] {
            Object::Dwelling(dwelling) => {
                let id = population.dwellings().id(dwelling);
                id.expect("a dwelling that is held is in the table").get()
            }
            Object::Parcel(_) | Object::RuralUnit(_) => 0,
        });
        section.column("holdings.dwelling", values)?;
        let values = slots().map(|slot| match object[slot] {
            Object::RuralUnit(unit) => units.of(unit),
            Object::Parcel(_) | Object::Dwelling(_) => 0,
        });
        section.column("holdings.rural-unit", values)?;
        let tenures = slots().map(|slot| position_value(Some(tenure[slot].into())));
        section.column("holdings.tenure", tenures)?;
        let superiors = slots().map(|slot| {
            superior[slot].map_or(0, |superior| {
                let id = holdings.id(superior);
                id.expect("a holding of which others are held is in the table")
                    .get()
            })
        });
        section.column("holdings.superior", superiors)?;
        let holders = slots().map(|slot| Holder::value(holder[slot], population, actors));
        section.column("holdings.holder", holders)?;
        section.finish()
    }

    /// Reads what [`save`](Holdings::save) wrote. The other arguments are what the snapshot gave
    /// before.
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
        let mut holdings = Self {
            holdings: KeyedTable::default(),
            ids: identifiers.allocator(),
        };
        let tenures = ruleset.mechanisms.holdings.tenures.len();
        let saved = SavedHoldings::read(reader)?;
        let added = holdings.add_saved(&saved, tenures, layers, population, actors);
        added.map_err(|bad| reader.bad_value(HOLDINGS.0, bad))?;
        Ok(holdings)
    }

    /// The holding that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved_holding(
        &self,
        column: &Column<u64>,
        row: usize,
    ) -> Result<Option<Handle<Holding>>, BadValue> {
        column.reference(row, &self.ids, &self.holdings)
    }

    fn add_saved(
        &mut self,
        saved: &SavedHoldings,
        tenures: usize,
        layers: &Layers,
        population: &Population,
        actors: &Actors,
    ) -> Result<(), BadValue> {
        let features = features_in_order(&layers.holdings);
        let parcels = features_in_order(&layers.physical.cadastre.parcels);
        let units = features_in_order(&layers.region.rural_units);
        let ids = saved.id.identifiers(&self.ids)?;
        let mut added = Vec::with_capacity(ids.len());
        for (row, id) in ids.into_iter().enumerate() {
            let feature = saved.feature.feature(row, &features)?;
            let object = saved.object(row, &parcels, &units, population)?;
            let tenure = saved.tenure.position(row, "tenure", tenures, byte)?;
            let holding = HoldingRow {
                feature,
                object,
                tenure: saved.tenure.required(row, tenure)?,
                superior: None,
                holder: Holder::saved(&saved.holder, row, population, actors)?,
            };
            let holding = self.holdings.insert(id, holding);
            added.push(holding.expect("no identifier is there twice"));
        }
        // A holding may be held of one in a later row.
        for (row, holding) in added.into_iter().enumerate() {
            let superior = self.saved_holding(&saved.superior, row)?;
            if superior == Some(holding) {
                return Err(saved.superior.bad(row, "the holding is held of itself"));
            }
            if let Some(superior) = superior {
                self.set_superior(holding, superior);
            }
        }
        Ok(())
    }
}

/// The columns of the holdings.
struct SavedHoldings {
    id: Column<u64>,
    feature: Column<u32>,
    parcel: Column<u32>,
    dwelling: Column<u64>,
    rural_unit: Column<u32>,
    tenure: Column<u16>,
    superior: Column<u64>,
    holder: Column<u64>,
}

impl SavedHoldings {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = HOLDINGS;
        let mut section = reader.section(name, version)?;
        section.table(8)?;
        let saved = Self {
            id: section.named_column("holdings.id")?,
            feature: section.named_column("holdings.feature")?,
            parcel: section.named_column("holdings.parcel")?,
            dwelling: section.named_column("holdings.dwelling")?,
            rural_unit: section.named_column("holdings.rural-unit")?,
            tenure: section.named_column("holdings.tenure")?,
            superior: section.named_column("holdings.superior")?,
            holder: section.named_column("holdings.holder")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// What the holding in a row holds.
    fn object(
        &self,
        row: usize,
        parcels: &[Handle<Parcel>],
        units: &[Handle<RuralUnit>],
        population: &Population,
    ) -> Result<Object, BadValue> {
        let parcel = self.parcel.feature(row, parcels)?;
        let dwelling = population.saved_dwelling(&self.dwelling, row)?;
        let unit = self.rural_unit.feature(row, units)?;
        match (parcel, dwelling, unit) {
            (Some(parcel), None, None) => Ok(Object::Parcel(parcel)),
            (None, Some(dwelling), None) => Ok(Object::Dwelling(dwelling)),
            (None, None, Some(unit)) => Ok(Object::RuralUnit(unit)),
            _ => {
                let message = "a holding is of one parcel, one dwelling or one rural unit";
                Err(self.parcel.bad(row, message))
            }
        }
    }
}

#[cfg(test)]
mod tests;
