//! The section of a snapshot that says how many identifiers a run has given of each kind.

use std::io::{self, Read, Write};

use super::tables::row_count;
use super::{Reader, SnapshotError, Writer};
use crate::id::{IdAllocator, Identified, Kind};
use crate::step::Run;

/// The name and the version of the section.
const SECTION: (&str, u32) = ("identifiers", 2);

/// The most identifiers of a kind that a run that is loaded may have given. It has at least as many
/// still to give, less one, so no file can make a run that soon has none left.
const MOST_GIVEN: u64 = 1 << 47;

/// How many identifiers a run has given of each kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identifiers {
    /// The number for each of [`Kind::ALL`].
    given: [u64; Kind::ALL.len()],
}

impl Identifiers {
    /// Those that `run` has given.
    #[must_use]
    pub fn of(run: &Run) -> Self {
        let given = [
            &run.population.identifiers_given()[..],
            &run.actors.identifiers_given(),
            &run.holdings.identifiers_given(),
            &run.rural.identifiers_given(),
            &run.establishments.identifiers_given(),
            &run.markets.identifiers_given(),
        ]
        .concat();
        Self {
            given: Kind::ALL.map(|kind| {
                let given = given.iter().find(|(counted, _)| *counted == kind);
                given.expect("a table gives the identifiers of each kind").1
            }),
        }
    }

    /// Whether `value` is the number of an identifier of `kind` that has been given.
    pub(crate) fn has_given(&self, kind: Kind, value: u64) -> bool {
        kind.has(value, self.given(kind))
    }

    /// How many identifiers of `kind` have been given.
    fn given(&self, kind: Kind) -> u64 {
        let mut given = Kind::ALL.iter().zip(self.given);
        let given = given.find(|(counted, _)| **counted == kind);
        given.expect("every kind is in the list").1
    }

    /// What gives the identifiers of one kind, going on from the last of these.
    pub(crate) fn allocator<T: Identified>(&self) -> IdAllocator<T> {
        IdAllocator::resumed(self.given(T::KIND))
    }
}

impl<W: Write> Writer<W> {
    /// Writes how many identifiers have been given.
    ///
    /// # Errors
    ///
    /// If more of a kind have been given than a run that is loaded may have given, or any from
    /// writing.
    pub fn identifiers(&mut self, identifiers: &Identifiers) -> io::Result<()> {
        if identifiers.given.iter().any(|&given| given > MOST_GIVEN) {
            let message = "the run has given more identifiers of a kind than a snapshot takes";
            return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        }
        let (name, version) = SECTION;
        let mut section = self.section(name, version)?;
        section.table(row_count(Kind::ALL.len()), 2)?;
        section.column("kind", Kind::ALL.map(|kind| kind as u8))?;
        section.column("given", identifiers.given)?;
        section.finish()
    }
}

impl<R: Read> Reader<R> {
    /// Reads how many identifiers have been given.
    ///
    /// # Errors
    ///
    /// If the next section is not of identifiers, does not have a row for each kind in the order of
    /// their numbers, or gives more of one than a run that is loaded may have given.
    pub fn identifiers(&mut self) -> Result<Identifiers, SnapshotError> {
        let (name, version) = SECTION;
        let mut section = self.section(name, version)?;
        let (rows, all) = (section.table(2)?, Kind::ALL.len());
        if rows != row_count(all) {
            return Err(section.invalid(format!("there are {all} kinds and not {rows}")));
        }
        let kinds = section.named_column::<u8>("kind")?;
        let given = section.named_column::<u64>("given")?;
        section.finish()?;
        let mut identifiers = Identifiers {
            given: [0; Kind::ALL.len()],
        };
        for (row, kind) in Kind::ALL.into_iter().enumerate() {
            if kinds.get(row) != kind as u8 {
                let message = format!("the row is for kind {}", kind as u8);
                return Err(self.bad_value(name, kinds.bad(row, message)));
            }
            identifiers.given[row] = given.get(row);
            if given.get(row) > MOST_GIVEN {
                let bad = given.bad(row, "a run cannot have given so many identifiers");
                return Err(self.bad_value(name, bad));
            }
        }
        Ok(identifiers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::town_run;
    use crate::population::{Household, Standing};
    use crate::snapshot::tests::file_of;

    /// Writes the section with any rows, right or wrong.
    fn write_rows(writer: &mut Writer<Vec<u8>>, rows: &[(u8, u64)]) {
        let mut section = writer.section("identifiers", 2).unwrap();
        section
            .table(u32::try_from(rows.len()).unwrap(), 2)
            .unwrap();
        section
            .column("kind", rows.iter().map(|row| row.0))
            .unwrap();
        section
            .column("given", rows.iter().map(|row| row.1))
            .unwrap();
        section.finish().unwrap();
    }

    fn read(file: &[u8]) -> Result<Identifiers, SnapshotError> {
        let mut reader = Reader::open(file, u64::MAX)?;
        let identifiers = reader.identifiers()?;
        reader.end()?;
        Ok(identifiers)
    }

    #[test]
    fn a_kind_goes_on_from_its_own_count() {
        let mut run = town_run();
        for class in 0..3 {
            run.population
                .add_household(Standing::Ordinary { class, grade: None });
        }
        let identifiers = Identifiers::of(&run);
        assert_eq!(identifiers.given, [3, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let file = file_of(|writer| writer.identifiers(&identifiers).unwrap());
        let rows: Vec<_> = (1..=10)
            .map(|kind| (kind, u64::from(kind == 1) * 3))
            .collect();
        assert_eq!(file, file_of(|writer| write_rows(writer, &rows)));
        let read = read(&file).unwrap();
        assert_eq!(read, identifiers);
        let mut households = read.allocator::<Household>();
        assert_eq!(households.next_id().get(), (1 << 48) + 4);
    }

    #[test]
    fn every_kind_has_a_row_and_a_count_that_leaves_as_many_to_give() {
        type Change = fn(&mut Vec<(u8, u64)>);
        let problem = |change: Change| {
            let mut rows: Vec<_> = (1..=10).map(|kind| (kind, 5)).collect();
            change(&mut rows);
            let read = read(&file_of(|writer| write_rows(writer, &rows)));
            read.err().map(|error| {
                let at = error.column.zip(error.row);
                (at, error.problem.to_string())
            })
        };
        assert_eq!(problem(|_| {}), None);
        assert_eq!(problem(|rows| rows[9].1 = 1 << 47), None);
        let changes: [(Change, _, &str); 4] = [
            (
                |rows| rows[9].1 = (1 << 47) + 1,
                Some(("given", 9)),
                "a run cannot have given so many identifiers",
            ),
            (
                |rows| rows.swap(2, 3),
                Some(("kind", 2)),
                "the row is for kind 3",
            ),
            (
                |rows| rows.truncate(9),
                None,
                "there are 10 kinds and not 9",
            ),
            (
                |rows| rows.push((11, 0)),
                None,
                "there are 10 kinds and not 11",
            ),
        ];
        for (change, at, message) in changes {
            assert_eq!(problem(change), Some((at, message.to_owned())));
        }
    }

    #[test]
    fn a_run_past_the_limit_is_not_written() {
        let rows: Vec<_> = (1..=10).map(|kind| (kind, MOST_GIVEN)).collect();
        let mut identifiers = read(&file_of(|writer| write_rows(writer, &rows))).unwrap();
        let write = |identifiers: &Identifiers| Writer::tables(Vec::new()).identifiers(identifiers);
        write(&identifiers).unwrap();
        identifiers.given[9] += 1;
        let error = write(&identifiers).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
