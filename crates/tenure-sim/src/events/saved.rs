//! The events in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};

use super::{EventQueue, KINDS, LAST_DAY, SUBJECT_BITS, in_order};
use crate::snapshot::{BadValue, Column, Identifiers, Reader, SnapshotError, Writer, row_count};

/// The name and the version of the section.
const EVENTS: (&str, u32) = ("events", 1);

impl EventQueue {
    /// Writes the events that are to come. The next day is in the header of the snapshot.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If the day in progress has events that no system has taken. A run is saved between days.
    pub fn save<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        self.check_all_taken();
        // Every field is named, so that a new one cannot be left out unseen.
        let Self {
            next_day: _,
            filed,
            // It is empty.
            today: _,
        } = self;
        let mut rows = Vec::new();
        for (&day, events) in filed {
            let events = in_order(events.clone());
            rows.extend(events.into_iter().map(|event| (day, event)));
        }
        let (name, version) = EVENTS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 2)?;
        section.column("day", rows.iter().map(|&(day, _)| day))?;
        section.column("event", rows.iter().map(|&(_, event)| event))?;
        section.finish()
    }

    /// Reads what [`save`](EventQueue::save) wrote. The other arguments are what the snapshot gave
    /// before.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        identifiers: &Identifiers,
        next_day: u32,
    ) -> Result<Self, SnapshotError> {
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut events = Self {
            next_day,
            filed: BTreeMap::new(),
            today: Vec::new(),
        };
        let saved = SavedEvents::read(reader)?;
        let added = events.add_saved(&saved, identifiers);
        added.map_err(|bad| reader.bad_value(EVENTS.0, bad))?;
        Ok(events)
    }

    fn add_saved(
        &mut self,
        saved: &SavedEvents,
        identifiers: &Identifiers,
    ) -> Result<(), BadValue> {
        for row in 0..saved.day.len() {
            let (day, event) = (saved.day.get(row), saved.event.get(row));
            let key = |row| (saved.day.get(row), saved.event.get(row));
            saved.day.check_order(row, key)?;
            if day < self.next_day {
                return Err(saved.day.bad(row, format!("day {day} has begun")));
            }
            if day > LAST_DAY {
                return Err(saved.day.bad(row, format!("a run has no day {day}")));
            }
            let number = event >> SUBJECT_BITS;
            let kind = KINDS.iter().find(|kind| kind.0 as u64 == number);
            let Some(&(_, subjects)) = kind else {
                let message = format!("there is no kind of event {number}");
                return Err(saved.event.bad(row, message));
            };
            // The subject may be gone, and the system that takes the event passes over it.
            let subject = event & ((1 << SUBJECT_BITS) - 1);
            if !identifiers.has_given(subjects, subject) {
                let message = format!("{subject:#x} is not a given {subjects:?} identifier");
                return Err(saved.event.bad(row, message));
            }
            self.filed.entry(day).or_default().push(event);
        }
        Ok(())
    }
}

/// The columns of the events.
struct SavedEvents {
    day: Column<u32>,
    event: Column<u64>,
}

impl SavedEvents {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = EVENTS;
        let mut section = reader.section(name, version)?;
        section.table(2)?;
        let saved = Self {
            day: section.named_column("day")?,
            event: section.named_column("event")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests;
