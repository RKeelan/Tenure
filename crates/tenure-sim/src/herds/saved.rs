//! The herds of the rural units in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};

use tenure_core::ruleset::Ruleset;

use super::{HerdRow, Herds, kinds};
use crate::holdings::Holdings;
use crate::rural::RuralUnits;
use crate::snapshot::{BadValue, Column, Reader, SnapshotError, Writer, position_value, row_count};
use crate::span::Span;

/// The name and the version of the section.
const HERDS: (&str, u32) = ("herds", 1);

impl Herds {
    /// Writes the labour done for each herd that has had any since the last monthly work.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub(crate) fn save<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        // Every field is named here, so that a new one cannot be left out unseen. How many animals
        // there are follows from the land.
        let rows = self.0.iter().map(|row| {
            let HerdRow {
                unit,
                herd,
                head: _,
                minutes,
            } = *row;
            (unit.get(), position_value(Some(herd.into())), minutes)
        });
        let rows: Vec<_> = rows.filter(|&(.., minutes)| minutes > 0).collect();
        let (name, version) = HERDS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 4)?;
        // The people of a unit keep the herds there.
        section.column("worker", rows.iter().map(|&(unit, ..)| unit))?;
        section.column("unit", rows.iter().map(|&(unit, ..)| unit))?;
        section.column("herd", rows.iter().map(|&(_, herd, _)| herd))?;
        section.column("herds.minutes", rows.iter().map(|&(.., minutes)| minutes))?;
        section.finish()
    }

    /// Reads what [`save`](Herds::save) wrote. `rural` and `holdings` are the run's.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub(crate) fn load<R: Read>(
        reader: &mut Reader<R>,
        ruleset: &Ruleset,
        rural: &RuralUnits,
        holdings: &Holdings,
    ) -> Result<Self, SnapshotError> {
        let saved = SavedHerds::read(reader)?;
        let mut herds = Self::read(ruleset, rural, holdings);
        let added = saved.add_to(&mut herds, ruleset, rural);
        added.map_err(|bad| reader.bad_value(HERDS.0, bad))?;
        Ok(herds)
    }
}

/// The columns of the herds.
struct SavedHerds {
    worker: Column<u64>,
    unit: Column<u64>,
    herd: Column<u16>,
    minutes: Column<u64>,
}

impl SavedHerds {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = HERDS;
        let mut section = reader.section(name, version)?;
        section.table(4)?;
        let saved = Self {
            worker: section.named_column("worker")?,
            unit: section.named_column("unit")?,
            herd: section.named_column("herd")?,
            minutes: section.named_column("herds.minutes")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// Adds the labour in the rows to the herds that they name.
    fn add_to(
        &self,
        herds: &mut Herds,
        ruleset: &Ruleset,
        rural: &RuralUnits,
    ) -> Result<(), BadValue> {
        let kinds: Vec<_> = kinds(ruleset).collect();
        let count = ruleset.mechanisms.production.herds.len();
        for row in 0..self.worker.len() {
            let key = |row| (self.worker.get(row), self.unit.get(row), self.herd.get(row));
            self.worker.check_order(row, key)?;
            let unit = rural.saved_unit(&self.unit, row)?;
            let unit = *rural.units().id(unit).expect("it was found there");
            if self.worker.get(row) != unit.get() {
                let message = "the herds of a rural unit are kept by its own people";
                return Err(self.worker.bad(row, message));
            }
            let make = |at| u16::try_from(at).ok();
            let herd = self.herd.position(row, "herd", count, make)?;
            let herd = self.herd.required(row, herd)?;
            let key = |row: &HerdRow| (row.unit, row.herd);
            let kept = herds.0.binary_search_by_key(&(unit, herd), key);
            let kept = kept.map_err(|_| self.herd.bad(row, "the unit keeps no such herd"))?;
            let kept = &mut herds.0[kept];
            let kind = kinds.iter().find(|kind| kind.position == herd);
            let kind = kind.expect("a herd that is kept is one that may be");
            let minutes = self.minutes.get(row);
            if minutes == 0 {
                return Err(self.minutes.bad(row, "no labour is done"));
            }
            if minutes > kind.minutes_wanted(kept.head, Span::Month.days()) {
                let message = "it is more labour than the herd takes in 28 days";
                return Err(self.minutes.bad(row, message));
            }
            kept.minutes = minutes;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
