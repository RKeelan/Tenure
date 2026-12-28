//! The batches in hand in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};
use std::num::NonZeroU32;

use tenure_core::ruleset::Ruleset;

use super::{Batch, Batches, WHOLE_BATCH, maker_kind};
use crate::establishments::Establishments;
use crate::snapshot::{BadValue, Column, Reader, SnapshotError, Writer, position_value, row_count};

/// The name and the version of the section.
const WORK: (&str, u32) = ("work", 1);

impl Batches {
    /// Writes the batches.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub fn save<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        // Every field is named, so that a new one cannot be left out unseen.
        let Self { batches } = self;
        let rows = || {
            let rows = batches.iter();
            rows.map(|&batch| {
                let Batch {
                    establishment,
                    recipe,
                    done,
                } = batch;
                (establishment, recipe, done)
            })
        };
        let (name, version) = WORK;
        let mut section = writer.section(name, version)?;
        section.table(row_count(batches.len()), 3)?;
        let establishments = rows().map(|(establishment, ..)| establishment.get());
        section.column("work.establishment", establishments)?;
        let recipes = rows().map(|(_, recipe, _)| position_value(Some(recipe.into())));
        section.column("work.recipe", recipes)?;
        section.column("work.done", rows().map(|(.., done)| done.get()))?;
        section.finish()
    }

    /// Reads what [`save`](Batches::save) wrote. The other arguments are what the snapshot gave
    /// before.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        ruleset: &Ruleset,
        establishments: &Establishments,
    ) -> Result<Self, SnapshotError> {
        let saved = SavedBatches::read(reader)?;
        let batches = saved.batches(ruleset, establishments);
        batches.map_err(|bad| reader.bad_value(WORK.0, bad))
    }
}

/// The columns of the batches.
struct SavedBatches {
    establishment: Column<u64>,
    recipe: Column<u16>,
    done: Column<u32>,
}

impl SavedBatches {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = WORK;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            establishment: section.named_column("work.establishment")?,
            recipe: section.named_column("work.recipe")?,
            done: section.named_column("work.done")?,
        };
        section.finish()?;
        Ok(saved)
    }

    fn batches(
        &self,
        ruleset: &Ruleset,
        establishments: &Establishments,
    ) -> Result<Batches, BadValue> {
        let mechanisms = &ruleset.mechanisms;
        let recipes: Vec<_> = mechanisms.production.recipes.iter().collect();
        let kinds: Vec<_> = mechanisms.work.establishments.iter().collect();
        let establishments_table = establishments.establishments();
        let mut batches = Vec::new();
        for row in 0..self.establishment.len() {
            let key = |row| (self.establishment.get(row), self.recipe.get(row));
            self.establishment.check_order(row, key)?;
            let establishment = establishments.saved_establishment(&self.establishment, row)?;
            let establishment = self.establishment.required(row, establishment)?;
            let kind = establishments_table.table().get(establishment);
            let kind = kinds[usize::from(kind.expect("it was found there").kind)];
            let number = |at| u16::try_from(at).ok();
            let recipe = self.recipe.position(row, "recipe", recipes.len(), number)?;
            let recipe = self.recipe.required(row, recipe)?;
            if maker_kind(recipes[usize::from(recipe)]) != Some(&kind.id) {
                let message = "the establishment does not work the recipe";
                return Err(self.recipe.bad(row, message));
            }
            let done = self
                .done
                .required(row, NonZeroU32::new(self.done.get(row)))?;
            if done.get() >= WHOLE_BATCH {
                return Err(self.done.bad(row, "a finished batch is not in hand"));
            }
            let id = establishments_table.id(establishment);
            batches.push(Batch {
                establishment: *id.expect("it was found there"),
                recipe,
                done,
            });
        }
        Ok(Batches { batches })
    }
}

#[cfg(test)]
mod tests {
    use tenure_core::layers::establishments::Premises;

    use super::*;
    use crate::establishments::EstablishmentRow;
    use crate::fixtures::town_run;
    use crate::snapshot::features_in_order;
    use crate::snapshot::tests::file_of;
    use crate::step::Run;

    /// The establishments of [`two_brewhouses`] and its bathhouse.
    const FIRST: u64 = (9 << 48) + 1;
    const SECOND: u64 = FIRST + 1;
    const BATHHOUSE: u64 = FIRST + 2;

    /// The values of a row: the establishment, the recipe and the millionths done.
    type Row = (u64, u16, u32);

    /// The small town of the fixtures with two brewhouses and a bathhouse. The second recipe of the
    /// ruleset is that of a brewhouse, the third is one that it works for customers, and the fourth
    /// is that of a bathhouse.
    fn two_brewhouses() -> Run {
        let mut run = town_run();
        let ground = features_in_order(&run.place.physical.cadastre.parcels)[0];
        for kind in [2, 2, 1] {
            run.establishments.add(EstablishmentRow {
                feature: None,
                kind,
                premises: Premises::Parcel(ground),
                operator: None,
            });
        }
        run
    }

    fn write(rows: &[Row], writer: &mut Writer<Vec<u8>>) {
        let mut section = writer.section("work", 1).unwrap();
        section.table(row_count(rows.len()), 3).unwrap();
        let establishments = rows.iter().map(|row| row.0);
        section
            .column("work.establishment", establishments)
            .unwrap();
        let recipes = rows.iter().map(|row| row.1);
        section.column("work.recipe", recipes).unwrap();
        let done = rows.iter().map(|row| row.2);
        section.column("work.done", done).unwrap();
        section.finish().unwrap();
    }

    /// Reads a file with these rows, and gives the batches, or the error.
    fn read(rows: &[Row]) -> Result<Batches, SnapshotError> {
        let run = two_brewhouses();
        let file = file_of(|writer| write(rows, writer));
        let mut reader = Reader::open(&file[..], u64::MAX)?;
        let batches = Batches::load(&mut reader, run.ruleset(), &run.establishments)?;
        reader.end()?;
        Ok(batches)
    }

    #[test]
    fn batches_have_the_rows_that_are_specified_and_come_back() {
        let run = two_brewhouses();
        let ids = run.establishments.establishments().index().iter();
        let ids: Vec<_> = ids.map(|(&id, _)| id).collect();
        let mut batches = Batches::default();
        batches.set(ids[2], 3, 1);
        batches.set(ids[0], 1, 999_999);
        let rows = [(FIRST, 2, 999_999), (BATHHOUSE, 4, 1)];
        let file = file_of(|writer| batches.save(writer).unwrap());
        assert_eq!(file, file_of(|writer| write(&rows, writer)));
        assert_eq!(read(&rows).unwrap(), batches);
        assert_eq!(read(&[]).unwrap(), Batches::default());
    }

    #[test]
    fn a_batch_that_breaks_a_rule_is_refused() {
        for (row, column, message) in [
            ((0, 2, 1), "establishment", "the value is missing"),
            (
                (SECOND + 2, 2, 1),
                "establishment",
                "0x9000000000004 is not a given Establishment identifier",
            ),
            ((SECOND, 0, 1), "recipe", "the value is missing"),
            ((SECOND, 10, 1), "recipe", "there is no recipe 9"),
            // One that it works for customers, and one of another kind.
            (
                (SECOND, 3, 1),
                "recipe",
                "the establishment does not work the recipe",
            ),
            (
                (SECOND, 4, 1),
                "recipe",
                "the establishment does not work the recipe",
            ),
            ((SECOND, 2, 0), "done", "the value is missing"),
            (
                (SECOND, 2, 1_000_000),
                "done",
                "a finished batch is not in hand",
            ),
        ] {
            let error = read(&[row]).unwrap_err().to_string();
            let expected = format!(
                "section `work`, column `work.{column}`, row 0: {message} (written by version 1 of \
                 the game)"
            );
            assert_eq!(error, expected);
        }
        let row = (SECOND, 2, 5);
        for after in [row, (FIRST, 2, 5)] {
            let error = read(&[row, after]).unwrap_err();
            assert_eq!(
                (error.column, error.row),
                (Some("work.establishment"), Some(1))
            );
        }
    }
}
