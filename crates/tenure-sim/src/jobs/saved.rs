//! The jobs in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};

use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::work::PostNumber;
use tenure_core::ruleset::working_time::MINUTES_IN_A_DAY;

use super::{Establishments, GroupedRows, JobColumns, JobRow, Jobs, Position};
use crate::population::Population;
use crate::snapshot::{
    BadValue, Column, Reader, SnapshotError, Writer, byte, position_value, row_count,
};

/// The name and the version of the section.
const JOBS: (&str, u32) = ("jobs", 3);

impl Jobs {
    /// Writes the jobs. `population` and `establishments` are the run's.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If a job is of a person or at an establishment that is not there.
    pub fn save<W: Write>(
        &self,
        population: &Population,
        establishments: &Establishments,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        // Every field and every column is named, so that a new one cannot be left out unseen.
        let Self {
            jobs,
            of_establishments,
            // Loading works them out from the jobs.
            workplaces: _,
        } = self;
        let JobColumns {
            person,
            post,
            term,
            minutes,
            called,
            // Loading finds it with the people.
            household: _,
        } = jobs.columns();
        let mut rows = Vec::with_capacity(self.len());
        for (&establishment, group) in of_establishments {
            let id = establishments.establishments().id(establishment);
            let id = id
                .expect("an establishment with jobs is in the table")
                .get();
            rows.extend(group.slots().map(|slot| (person[slot], id, slot)));
        }
        rows.sort_unstable();
        let (name, version) = JOBS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 6)?;
        let people = rows.iter().map(|&(person, ..)| {
            let address = population.address(person);
            address.expect("a person who is gone has left their job");
            person.get()
        });
        section.column("jobs.person", people)?;
        let workplaces = rows.iter().map(|&(_, establishment, _)| establishment);
        section.column("jobs.establishment", workplaces)?;
        let slots = || rows.iter().map(|&(.., slot)| slot);
        let posts = slots().map(|slot| position_value(Some(post[slot].into())));
        section.column("jobs.post", posts)?;
        let terms = slots().map(|slot| position_value(term[slot].map(Position::get)));
        section.column("jobs.term", terms)?;
        section.column("jobs.minutes", slots().map(|slot| minutes[slot]))?;
        section.column("jobs.called", slots().map(|slot| called[slot]))?;
        section.finish()
    }

    /// Reads what [`save`](Jobs::save) wrote. The other arguments are what the snapshot gave
    /// before, `next_day` being the first that has not begun.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        ruleset: &Ruleset,
        population: &Population,
        establishments: &Establishments,
        next_day: u32,
    ) -> Result<Self, SnapshotError> {
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut jobs = Self {
            jobs: GroupedRows::default(),
            of_establishments: BTreeMap::new(),
            workplaces: BTreeMap::new(),
        };
        let saved = SavedJobs::read(reader)?;
        let added = jobs.add_saved(&saved, ruleset, population, establishments, next_day);
        added.map_err(|bad| reader.bad_value(JOBS.0, bad))?;
        Ok(jobs)
    }

    fn add_saved(
        &mut self,
        saved: &SavedJobs,
        ruleset: &Ruleset,
        population: &Population,
        establishments: &Establishments,
        next_day: u32,
    ) -> Result<(), BadValue> {
        let mechanisms = &ruleset.mechanisms;
        let kinds = mechanisms.work.establishments.iter();
        let limits: Vec<Vec<_>> = kinds
            .map(|kind| kind.posts.iter().map(|post| limit(&post.number)).collect())
            .collect();
        // A term is a position in the list of the bonds and then the terms of hire.
        let bonds = mechanisms.society.bonds.len();
        let terms = bonds + mechanisms.work.terms_of_hire.len();
        let term_of_hire = |at| Position::new(at).filter(|_| at >= bonds);
        let table = establishments.establishments().table();
        let mut filled = BTreeMap::new();
        let people = population.saved_people(&saved.person)?;
        for (row, person) in people.into_iter().enumerate() {
            let establishment = establishments.saved_establishment(&saved.establishment, row)?;
            let establishment = saved.establishment.required(row, establishment)?;
            let kind = table.get(establishment).expect("it was found there").kind;
            let limits = &limits[usize::from(kind)];
            let post = saved.post.position(row, "post", limits.len(), byte)?;
            let post = saved.post.required(row, post)?;
            let filled = filled.entry((establishment, post)).or_insert(0);
            *filled += 1;
            if limits[usize::from(post)].is_some_and(|most| *filled > most) {
                return Err(saved
                    .post
                    .bad(row, "the post has more jobs than it may have"));
            }
            let what = "term of hire at position";
            let term = saved.term.position(row, what, terms, term_of_hire)?;
            let minutes = saved.minutes.get(row);
            if u32::from(minutes) > MINUTES_IN_A_DAY {
                let message = format!("a day does not have {minutes} minutes");
                return Err(saved.minutes.bad(row, message));
            }
            let called = saved.called.get(row);
            if called > next_day {
                let message = format!("day {} has not begun", called - 1);
                return Err(saved.called.bad(row, message));
            }
            let household = population.household_of(person);
            let job = JobRow {
                person,
                post,
                term,
                minutes,
                called,
                household: household.expect("a person who has a row lives somewhere"),
            };
            self.add(establishment, job);
        }
        Ok(())
    }
}

/// The most jobs that a post with this number of positions may have, or `None` if there is no
/// limit. How many positions the output gives it does not count, since that can fall while people
/// have the jobs.
fn limit(number: &PostNumber) -> Option<u32> {
    match number {
        PostNumber::Fixed { count } => Some(count.get()),
        PostNumber::Output { most } => most.as_ref().map(|most| most.get()),
    }
}

/// The columns of the jobs.
struct SavedJobs {
    person: Column<u64>,
    establishment: Column<u64>,
    post: Column<u16>,
    term: Column<u16>,
    minutes: Column<u16>,
    called: Column<u32>,
}

impl SavedJobs {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = JOBS;
        let mut section = reader.section(name, version)?;
        section.table(6)?;
        let saved = Self {
            person: section.named_column("jobs.person")?,
            establishment: section.named_column("jobs.establishment")?,
            post: section.named_column("jobs.post")?,
            term: section.named_column("jobs.term")?,
            minutes: section.named_column("jobs.minutes")?,
            called: section.named_column("jobs.called")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests;
