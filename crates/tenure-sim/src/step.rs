//! A run, and the step that advances it by one day.
//!
//! A step runs the systems in the order of [`System`]. The state of the run changes only within a
//! step, except when the host applies the queued commands between steps. The first step runs day 0.
//! `docs/specs/simulation-step.md` specifies the step.
//!
//! The simulation cannot read a clock, so the host measures a system through an [`Observer`], which
//! is called as each system begins and ends and is told how many rows it touched. A host that
//! doesn't want them passes `()`, whose calls are empty and are compiled away.

use std::sync::Arc;

use tenure_core::layers::Layers;
use tenure_core::random::Seed;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::working_time::Latitude;
use tenure_core::table::Handle;

use crate::accounts::Accounts;
use crate::actors::Actors;
use crate::command::{CommandQueue, CommandSink};
use crate::debts::{self, Debts};
use crate::digest::Digest;
use crate::establishments::Establishments;
use crate::events::EventQueue;
use crate::herds::{self, Herds};
use crate::holdings::Holdings;
use crate::hours;
use crate::jobs::Jobs;
use crate::markets::Markets;
use crate::markets::demand::MarketDemand;
use crate::needs::NeedRules;
use crate::outside::OutsideRoutes;
use crate::place::add_streets_to_digest;
use crate::populate::Populated;
use crate::population::{Household, HouseholdId, Population};
use crate::production::{self, Batches, Selling};
use crate::rural::RuralUnits;
use crate::rural::eating::{self, Tillage};
use crate::snapshot;
use crate::span::Span;
use crate::travel::{FacilityUses, StartError, TravelHost, TravelState};

/// The systems, in the order in which they run within a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum System {
    /// Applies the commands that are queued.
    Commands,
    /// Makes the travel tables again, if the streets have changed or there are none, and gives out
    /// the facilities if the tables differ from those of the day before. It runs only on days when
    /// tables are made.
    Travel,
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

/// The systems after [`System::Travel`] that have work to do, in order.
const PASSES: &[(System, Pass)] = &[
    (System::Monthly, eating::eat),
    (System::Weekly, do_weekly_work),
    (System::Production, do_production),
    (System::Payments, debts::pay),
];

/// Does the weekly work of `day`: gives out the facilities whose day it is, and allots the hours of the
/// households whose day it is.
fn do_weekly_work(run: &mut Run, day: u32, rows: &mut Rows) {
    run.give_out_weekly_facilities(day, rows);
    hours::allot(run, day, rows);
}

/// Does the production of `day`: the establishments make goods, and then the land is worked.
fn do_production(run: &mut Run, day: u32, rows: &mut Rows) {
    production::work(run, day, rows);
    herds::tend(run, day, rows);
}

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

/// A run: the city and the ruleset it was started with, and everything in it that changes.
pub struct Run {
    /// The households and their people.
    pub population: Population,
    /// The corporate actors and their funds.
    pub actors: Actors,
    /// The holdings of the lots, the dwellings and whole rural units.
    pub holdings: Holdings,
    /// The establishments, and who runs each.
    pub establishments: Establishments,
    /// Who works at each establishment, in which of its posts.
    pub jobs: Jobs,
    /// The batches that the establishments have in hand.
    pub batches: Batches,
    /// The markets.
    pub markets: Markets,
    /// What has been sought at the markets.
    pub market_demand: MarketDemand,
    /// The rural units, their land, its holdings, and their households and people.
    pub rural: RuralUnits,
    /// The herds that the people of the rural units keep. They follow from the land, but for the
    /// labour done for them.
    pub(crate) herds: Herds,
    /// The masters of the people under a bond in the rural units, and the land that the people of
    /// each unit work. They follow from the holdings, and are not saved.
    pub(crate) tillage: Tillage,
    /// The accounts of money and goods. Each household, each fund, each rural unit and each
    /// establishment has one, which is opened by whatever adds the owner to the run and closed by
    /// whatever removes it.
    pub accounts: Accounts,
    /// What the holders of accounts and the outside world owe one another.
    pub debts: Debts,
    /// The date of day 0, as a number of days from 1 January 1970 in the modern calendar, negative
    /// before it. The date of any other day of the run is as many days from it. A run that
    /// [`populate`](crate::populate::populate) has not filled starts on 1 January 1970.
    pub first_day: i64,
    /// The kind of settlement that the city is, as its position among those that the ruleset
    /// declares. A run that [`populate`](crate::populate::populate) has not filled has none.
    pub settlement_kind: Option<u32>,
    /// The latitude of the city, by which it is light for longer or shorter. A run has none if
    /// [`populate`](crate::populate::populate) has not filled it, or was given none.
    pub latitude: Option<Latitude>,
    /// The ways from the outside markets to the city's gateways. A run has none if
    /// [`populate`](crate::populate::populate) has not filled it, or was given none.
    pub outside_routes: OutsideRoutes,
    /// The events that are to come, and the count of days.
    pub events: EventQueue,
    /// How people and goods get about.
    pub(crate) travel: TravelState,
    /// Which facility of each kind each household uses.
    pub(crate) facility_uses: FacilityUses,
    /// Where the establishments sell what they make, once it has been found. It follows from the
    /// rest, and is not saved.
    pub(crate) selling: Option<Selling>,
    /// The seed, by which every random draw is keyed.
    pub(crate) seed: Seed,
    /// The hash of the city that the run started from, before any command.
    pub(crate) document_hash: blake3::Hash,
    /// The hash of the ruleset that the run started from.
    pub(crate) ruleset_hash: blake3::Hash,
    /// The run's own version of the city, which only commands change.
    pub(crate) place: Layers,
    /// The ruleset.
    pub(crate) ruleset: Arc<Ruleset>,
    /// What the ruleset says that households need.
    pub(crate) need_rules: NeedRules,
    /// The commands that have not been applied.
    pub(crate) commands: CommandQueue,
}

impl Run {
    /// A run in the city `place` before day 0, with no households, actors, holdings,
    /// establishments, jobs or rural units.
    ///
    /// It writes out the whole city and the ruleset once, for their hashes, bakes the terrain, and
    /// finds the facilities.
    ///
    /// # Errors
    ///
    /// If the city cannot be saved, as [`place_files`](snapshot::place_files) says, is too large for
    /// a plane, has terrain that cannot be baked, has a street segment whose kind or works the
    /// ruleset does not declare, or has facilities that cannot be listed, as
    /// [`FacilityKind::read_all`](crate::travel::FacilityKind::read_all) says.
    pub fn new(place: Layers, ruleset: Arc<Ruleset>, seed: Seed) -> Result<Self, StartError> {
        let document_hash = snapshot::hash(&snapshot::place_files(&place)?);
        let ruleset_hash = snapshot::hash(&ruleset.files());
        let travel = TravelState::new(&place, &ruleset)?;
        Ok(Self {
            population: Population::default(),
            actors: Actors::default(),
            holdings: Holdings::default(),
            establishments: Establishments::default(),
            jobs: Jobs::default(),
            batches: Batches::default(),
            markets: Markets::default(),
            market_demand: MarketDemand::default(),
            selling: None,
            rural: RuralUnits::default(),
            herds: Herds::default(),
            tillage: Tillage::default(),
            accounts: Accounts::new(ruleset.mechanisms.goods.goods.len()),
            debts: Debts::default(),
            first_day: 0,
            settlement_kind: None,
            latitude: None,
            outside_routes: OutsideRoutes::default(),
            events: EventQueue::default(),
            facility_uses: FacilityUses::new(travel.kinds().len()),
            travel,
            seed,
            document_hash,
            ruleset_hash,
            place,
            need_rules: NeedRules::read(&ruleset),
            ruleset,
            commands: CommandQueue::default(),
        })
    }

    /// A run in the city `place` before day 0, with the households, actors, holdings,
    /// establishments, jobs, rural units, accounts, first day, kind of settlement, latitude, ways
    /// from the outside markets and seed that [`populate`](crate::populate::populate) made from the
    /// same city and ruleset.
    ///
    /// The run does not keep the rest of `populated`, which says how well the homes of the city
    /// fit its ruleset.
    ///
    /// # Errors
    ///
    /// As [`Run::new`].
    pub fn filled(
        place: Layers,
        ruleset: Arc<Ruleset>,
        populated: Populated,
    ) -> Result<Self, StartError> {
        // Every field is named, so that a new part of the run state cannot be left out unseen.
        let Populated {
            seed,
            first_day,
            settlement_kind,
            latitude,
            outside_routes,
            population,
            actors,
            holdings,
            establishments,
            jobs,
            markets,
            market_demand,
            rural,
            accounts,
            classes: _,
            size: _,
            widowed: _,
            dependants: _,
            statuses: _,
            fit: _,
            openings: _,
            occupations: _,
        } = populated;
        Ok(Self {
            herds: Herds::read(&ruleset, &rural, &holdings),
            tillage: Tillage::read(&rural, &holdings),
            population,
            actors,
            holdings,
            establishments,
            jobs,
            markets,
            market_demand,
            rural,
            accounts,
            first_day,
            settlement_kind: Some(settlement_kind),
            latitude,
            outside_routes,
            ..Self::new(place, ruleset, seed)?
        })
    }

    /// The city as the commands applied so far have left it.
    #[must_use]
    pub fn place(&self) -> &Layers {
        &self.place
    }

    /// The ruleset.
    #[must_use]
    pub fn ruleset(&self) -> &Ruleset {
        &self.ruleset
    }

    /// Runs one day, which is [`next_day`](EventQueue::next_day). It first applies the queued
    /// commands, and sends the outcome of each to `sink`. If the day needs new travel tables, it
    /// makes them on the thread that calls this.
    ///
    /// # Panics
    ///
    /// If an event is filed under the day and no system takes events of its kind.
    pub fn step(&mut self, observer: &mut impl Observer, sink: &mut impl CommandSink) {
        self.step_with(observer, sink, &mut ());
    }

    /// Runs one day as [`step`](Run::step) does, but gives the job of making travel tables to
    /// `host`.
    ///
    /// # Panics
    ///
    /// As [`step`](Run::step), or if `host` returns the result of another job.
    pub fn step_with(
        &mut self,
        observer: &mut impl Observer,
        sink: &mut impl CommandSink,
        host: &mut impl TravelHost,
    ) {
        self.step_through(PASSES, observer, sink, host);
    }

    /// Runs one day with the given systems after the commands and travel.
    fn step_through(
        &mut self,
        passes: &[(System, Pass)],
        observer: &mut impl Observer,
        sink: &mut impl CommandSink,
        host: &mut impl TravelHost,
    ) {
        let systems = passes.iter().map(|&(system, _)| system);
        assert!(
            [System::Commands, System::Travel]
                .into_iter()
                .chain(systems)
                .is_sorted_by(|a, b| a < b),
            "the systems run in the order of `System`, each once"
        );
        // The commands are applied before the day begins, as they are when the host applies them.
        let mut rows = Rows::default();
        observer.begin(System::Commands);
        self.apply_commands(sink, &mut rows);
        observer.end(System::Commands, rows.0);
        let day = self.events.begin_day();
        if self.travel.needs_tables() {
            let mut rows = Rows::default();
            observer.begin(System::Travel);
            // A run that lacks only the tables was loaded, and its facilities were given out by
            // the same tables before it was saved.
            let is_changed = !self.travel.is_current();
            let made = host.rebuild(self.travel.job(&self.place, &self.ruleset));
            self.travel.put_in_force(made);
            rows.add(self.place.physical.streets.segments.len());
            if is_changed {
                self.give_out_all_facilities(day, &mut rows);
            }
            observer.end(System::Travel, rows.0);
        }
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

    /// The digest of the run between days: its state, the next day, the events to come, how its
    /// streets are travelled, the facilities that its households use, and the street graph, which
    /// commands change.
    ///
    /// # Panics
    ///
    /// If commands are queued, since the digest does not cover them. The host applies them first.
    /// Also if it is taken within a step, while the day has events that no system has taken.
    #[must_use]
    pub fn digest(&self) -> Digest {
        assert!(
            self.commands.is_empty(),
            "the queued commands must be applied before a digest is taken"
        );
        let mut digest = Digest::default();
        add_streets_to_digest(&self.place.physical, &mut digest);
        self.population
            .add_to_digest(&self.place.dwellings, &mut digest);
        self.actors
            .add_to_digest(&self.place.actors.actors, &mut digest);
        self.holdings
            .add_to_digest(&self.place, &self.population, &self.actors, &mut digest);
        self.establishments
            .add_to_digest(&self.place, &self.population, &self.actors, &mut digest);
        self.jobs.add_to_digest(&self.establishments, &mut digest);
        self.batches.add_to_digest(&mut digest);
        self.markets
            .add_to_digest(&self.place.physical.structures, &mut digest);
        self.market_demand.add_to_digest(&mut digest);
        self.rural.add_to_digest(
            &self.place.region.rural_units,
            &self.population,
            &self.actors,
            &self.holdings,
            &mut digest,
        );
        self.herds.add_to_digest(&mut digest);
        self.accounts.add_to_digest(&mut digest);
        self.debts.add_to_digest(&mut digest);
        self.events.add_to_digest(&mut digest);
        self.travel.add_to_digest(&mut digest);
        self.facility_uses.add_to_digest(
            &self.population,
            self.travel.kinds(),
            &self.place.physical,
            &mut digest,
        );
        digest
    }
}

#[cfg(test)]
mod tests;
