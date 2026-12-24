//! A run, and the step that advances it by one day.
//!
//! A step runs the systems in the order of [`System`]. The state of the run changes only within a
//! step, except when a command is given while the run is paused, which is applied at once. The
//! first step runs day 0. `docs/specs/simulation-step.md` specifies the step.
//!
//! The simulation cannot read a clock, so the host measures a system through an [`Observer`], which
//! is called as each system begins and ends and is told how many rows it touched. A host that
//! doesn't want them passes `()`, whose calls are empty and are compiled away.

use tenure_core::layers::dwellings::Dwellings;
use tenure_core::table::Handle;

use crate::digest::Digest;
use crate::events::EventQueue;
use crate::population::{Household, HouseholdId, Population};
use crate::span::Span;

/// The systems, in the order in which they run within a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum System {
    /// Applies the commands queued during the previous day.
    Commands,
    /// Raises what the calendar makes due: a season, a harvest, a levy, a feast.
    Calendar,
    /// Does the monthly work of the rows whose day it is.
    Monthly,
    /// Does the weekly work of the rows whose day it is.
    Weekly,
    /// Resolves fires, floods and failures of works.
    Hazards,
    /// Makes goods in the establishments.
    Production,
    /// Allots carriage among shipments and moves them.
    Carriage,
    /// Sells goods to households and adjusts prices.
    Buying,
    /// Consumes the households' food, fuel and water.
    Consumption,
    /// Carries out the health events filed under the day.
    Health,
    /// Pays the levies, wages, rents, loans and upkeep that fall due.
    Payments,
    /// Rolls up totals and metrics.
    Totals,
}

/// What a system does in a day. It is given the run, the day and the count of its rows.
///
/// A pass over households works on their people as they were when it began. It gathers the moves
/// between households and the households that end, and applies them after its last visit.
type Pass = fn(&mut Run, u32, &mut Rows);

/// The systems that have work to do, in order.
const PASSES: &[(System, Pass)] = &[];

/// The count of the rows that a system touches in a day: those it reads or writes, and the events
/// it takes. A row that a pass visits is counted once for that pass. The count is the same on every
/// machine, and is not part of the run state.
#[derive(Debug, Default)]
pub struct Rows(u64);

impl Rows {
    /// Adds `rows` to the count. A pass that visits every row of a table adds the table's length
    /// once.
    pub fn add(&mut self, rows: usize) {
        self.0 += rows as u64;
    }
}

/// What the host does as each system begins and ends, such as reading its clock.
///
/// It is given nothing of the run, and so cannot change what happens.
pub trait Observer {
    /// Called just before a system runs.
    fn begin(&mut self, system: System);

    /// Called just after a system has run, with the number of rows it touched.
    fn end(&mut self, system: System, rows: u64);
}

/// Observes nothing.
impl Observer for () {
    fn begin(&mut self, _: System) {}

    fn end(&mut self, _: System, _: u64) {}
}

/// A run: everything in it that changes from day to day.
#[derive(Default)]
pub struct Run {
    /// The households and their people.
    pub population: Population,
    /// The events that are to come, and the count of days.
    pub events: EventQueue,
}

impl Run {
    /// Runs one day, which is [`next_day`](EventQueue::next_day).
    ///
    /// # Panics
    ///
    /// If an event is filed under the day and no system takes events of its kind.
    pub fn step(&mut self, observer: &mut impl Observer) {
        self.step_through(PASSES, observer);
    }

    /// Runs one day with the given systems.
    fn step_through(&mut self, passes: &[(System, Pass)], observer: &mut impl Observer) {
        assert!(
            passes.is_sorted_by(|a, b| a.0 < b.0),
            "the systems run in the order of `System`, each once"
        );
        let day = self.events.begin_day();
        for &(system, pass) in passes {
            let mut rows = Rows::default();
            observer.begin(system);
            pass(self, day, &mut rows);
            observer.end(system, rows.0);
        }
        self.events.check_all_taken();
    }

    /// The households that do the work of `span` on `day`, by identifier.
    ///
    /// Every household is counted in `rows`, since the identifier of each is read. The caller
    /// therefore doesn't count those it visits.
    ///
    /// A handle holds only until its household ends, so a pass ends households after its last
    /// visit.
    ///
    /// The order matters to a pass that gives out identifiers, as a birth does, because the slots
    /// of the table may differ between a run and the same run saved and loaded.
    #[must_use]
    pub fn households_due(
        &self,
        span: Span,
        day: u32,
        rows: &mut Rows,
    ) -> Vec<(HouseholdId, Handle<Household>)> {
        let households = self.population.households();
        rows.add(households.len());
        let ids = households.ids();
        let mut due: Vec<_> = households
            .table()
            .iter()
            .map(|household| (ids[household.slot()], household))
            .filter(|&(id, _)| span.is_due(id, day))
            .collect();
        due.sort_unstable_by_key(|&(id, _)| id);
        due
    }

    /// The digest of the run between days: its state, the next day and the events to come.
    /// `features` are the dwellings of the city document that the run started from.
    ///
    /// # Panics
    ///
    /// If it is taken within a step, while the day has events that no system has taken.
    #[must_use]
    pub fn digest(&self, features: &Dwellings) -> Digest {
        let mut digest = Digest::default();
        self.population.add_to_digest(features, &mut digest);
        self.events.add_to_digest(&mut digest);
        digest
    }
}

#[cfg(test)]
mod tests;
