//! The markets in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};

use tenure_core::layers::structures::Structures;
use tenure_core::ruleset::Ruleset;
use tenure_core::table::KeyedTable;

use super::{MarketColumns, MarketId, MarketRow, Markets};
use crate::snapshot::{
    BadValue, Column, FeatureValues, Identifiers, Reader, SnapshotError, Writer, byte,
    features_in_order, position_value, row_count,
};

/// The name and the version of the section.
const MARKETS: (&str, u32) = ("markets", 1);

impl Markets {
    /// Writes the markets. `structures` are those of the run's place.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If a market is held at a structure that `structures` does not have.
    pub fn save<W: Write>(
        &self,
        structures: &Structures,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        // Every field and every column is named, so that a new one cannot be left out unseen.
        let Self {
            markets,
            // They are in the section of identifiers.
            ids: _,
        } = self;
        let MarketColumns { structure, form } = markets.table().columns();
        let structures = FeatureValues::new(structures);
        let rows = || markets.index().iter();
        let slots = || rows().map(|(_, market)| market.slot());
        let (name, version) = MARKETS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 3)?;
        section.column("markets.id", rows().map(|(id, _)| id.get()))?;
        let values = slots().map(|slot| structures.of(structure[slot]));
        section.column("markets.structure", values)?;
        let forms = slots().map(|slot| position_value(Some(form[slot].into())));
        section.column("markets.form", forms)?;
        section.finish()
    }

    /// Reads what [`save`](Markets::save) wrote. The other arguments are what the snapshot gave
    /// before: the identifiers, the ruleset, and the structures of the place.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        identifiers: &Identifiers,
        ruleset: &Ruleset,
        structures: &Structures,
    ) -> Result<Self, SnapshotError> {
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut markets = Self {
            markets: KeyedTable::default(),
            ids: identifiers.allocator(),
        };
        let forms = ruleset.mechanisms.markets.forms.len();
        let saved = SavedMarkets::read(reader)?;
        let added = markets.add_saved(&saved, forms, structures);
        added.map_err(|bad| reader.bad_value(MARKETS.0, bad))?;
        Ok(markets)
    }

    /// The market that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved_market(
        &self,
        column: &Column<u64>,
        row: usize,
    ) -> Result<Option<MarketId>, BadValue> {
        let market = column.reference(row, &self.ids, &self.markets)?;
        Ok(market.and_then(|market| self.markets.id(market).copied()))
    }

    fn add_saved(
        &mut self,
        saved: &SavedMarkets,
        forms: usize,
        structures: &Structures,
    ) -> Result<(), BadValue> {
        let structures = features_in_order(structures);
        let ids = saved.id.identifiers(&self.ids)?;
        for (row, id) in ids.into_iter().enumerate() {
            let structure = saved.structure.feature(row, &structures)?;
            let form = saved.form.position(row, "form of market", forms, byte)?;
            let market = MarketRow {
                structure: saved.structure.required(row, structure)?,
                form: saved.form.required(row, form)?,
            };
            let added = self.markets.insert(id, market);
            added.expect("no identifier is there twice");
        }
        Ok(())
    }
}

/// The columns of the markets.
struct SavedMarkets {
    id: Column<u64>,
    structure: Column<u32>,
    form: Column<u16>,
}

impl SavedMarkets {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = MARKETS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            id: section.named_column("markets.id")?,
            structure: section.named_column("markets.structure")?,
            form: section.named_column("markets.form")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests;
