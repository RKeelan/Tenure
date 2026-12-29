//! A whole run as a snapshot, in two streams or in one.

use std::io::{self, Read, Write};
use std::sync::Arc;

use tenure_core::layers::Layers;
use tenure_core::ruleset::Ruleset;

use super::{
    Hashes, Header, Identifiers, Problem, RULESET_LIMIT, Reader, SnapshotError, Writer,
    place_files, size, write_end,
};
use crate::accounts::Accounts;
use crate::actors::Actors;
use crate::command::CommandQueue;
use crate::debts::Debts;
use crate::establishments::Establishments;
use crate::events::EventQueue;
use crate::herds::Herds;
use crate::holdings::Holdings;
use crate::jobs::Jobs;
use crate::markets::Markets;
use crate::markets::demand::MarketDemand;
use crate::needs::NeedRules;
use crate::outside::OutsideRoutes;
use crate::population::Population;
use crate::production::Batches;
use crate::rural::RuralUnits;
use crate::rural::eating::Tillage;
use crate::step::Run;
use crate::travel::{FacilityUses, TravelState};

/// What the first stream of a snapshot is written from: the header, the ruleset and the place of a
/// run. It has its own version of the place, so it can be written on another thread while the run
/// goes on.
pub struct SnapshotStart {
    header: Header,
    ruleset: Arc<Ruleset>,
    place: Layers,
}

impl SnapshotStart {
    /// Writes the first stream to `out`, and returns that and the hashes that [`write_end`] needs.
    /// `game` is the version of the game.
    ///
    /// # Errors
    ///
    /// If the ruleset takes more than [`RULESET_LIMIT`] or the place cannot be saved, as
    /// [`place_files`] says, or any from writing.
    ///
    /// # Panics
    ///
    /// If `game` is empty, longer than 255 bytes or not ASCII.
    pub fn write<W: Write>(&self, out: W, game: &str) -> io::Result<(W, Hashes)> {
        let ruleset = self.ruleset.files();
        if size(&ruleset) > RULESET_LIMIT {
            let message = "the ruleset of the run is larger than a snapshot takes";
            return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        }
        let mut writer = Writer::start(out, game)?;
        writer.header(&self.header)?;
        writer.ruleset(&ruleset)?;
        let place = place_files(&self.place);
        let place = place.map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        writer.place(&place)?;
        writer.finish()
    }
}

impl Run {
    /// Writes a snapshot of the run to `out`, and returns that. `game` is the version of the game.
    ///
    /// A host that can write on two threads uses [`snapshot_start`](Run::snapshot_start) and
    /// [`save_tables`](Run::save_tables) instead, and [`write_end`] to end the file.
    ///
    /// # Errors
    ///
    /// Those of [`SnapshotStart::write`] and [`save_tables`](Run::save_tables).
    ///
    /// # Panics
    ///
    /// As those do.
    pub fn save<W: Write>(&self, out: W, game: &str) -> io::Result<W> {
        let (out, first) = self.snapshot_start().write(out, game)?;
        let (mut out, tables) = self.save_tables(out)?;
        write_end(&mut out, &first, &tables)?;
        Ok(out)
    }

    /// What the first stream of a snapshot is written from. The second is that of
    /// [`save_tables`](Run::save_tables), called before the run changes.
    ///
    /// # Panics
    ///
    /// If commands are queued, since a snapshot does not hold them. The host applies them first.
    #[must_use]
    pub fn snapshot_start(&self) -> SnapshotStart {
        self.check_no_commands();
        SnapshotStart {
            header: Header::of(self),
            ruleset: Arc::clone(&self.ruleset),
            place: self.place.clone(),
        }
    }

    /// Writes the second stream of a snapshot, which has the tables of the run state, to `out`, and
    /// returns that and the hashes that [`write_end`] needs.
    ///
    /// # Errors
    ///
    /// If the run has more of something than a snapshot takes, or accounts that do not pass their
    /// [check](Accounts::check), or any from writing.
    ///
    /// # Panics
    ///
    /// If commands are queued, if the day has events that no system has taken, or if something in
    /// the run refers to a row that is not there.
    pub fn save_tables<W: Write>(&self, out: W) -> io::Result<(W, Hashes)> {
        self.check_no_commands();
        // Every field is named, so that a new part of the run state cannot be left out unseen.
        let Self {
            population,
            actors,
            holdings,
            establishments,
            jobs,
            batches,
            markets,
            market_demand,
            rural,
            herds,
            accounts,
            debts,
            events,
            travel,
            facility_uses,
            outside_routes,
            place,
            // These are in the first stream.
            first_day: _,
            settlement_kind: _,
            latitude: _,
            seed: _,
            document_hash: _,
            ruleset_hash: _,
            ruleset: _,
            need_rules: _,
            // These are worked out from the rest.
            selling: _,
            tillage: _,
            // There are none.
            commands: _,
        } = self;
        let mut stream = Writer::tables(out);
        let writer = &mut stream;
        writer.identifiers(&Identifiers::of(self))?;
        population.save(&place.dwellings, writer)?;
        actors.save(&place.actors.actors, writer)?;
        holdings.save(place, population, actors, writer)?;
        establishments.save(place, population, actors, writer)?;
        jobs.save(population, establishments, writer)?;
        let units = &place.region.rural_units;
        rural.save(units, population, actors, holdings, writer)?;
        accounts.save(population, actors, rural, establishments, writer)?;
        events.save(writer)?;
        travel.save(writer)?;
        facility_uses.save(population, travel.kinds(), &place.physical, writer)?;
        outside_routes.save(&place.region.gateways, writer)?;
        herds.save(writer)?;
        batches.save(writer)?;
        markets.save(&place.physical.structures, writer)?;
        market_demand.save(writer)?;
        debts.save(writer)?;
        stream.finish()
    }

    /// Reads a snapshot, of which at most `limit` bytes are read, and gives the run that was saved.
    ///
    /// # Errors
    ///
    /// If the file is not a snapshot that this build reads, is damaged, is longer than `limit`, or
    /// holds something that a run cannot have.
    pub fn load<R: Read>(input: R, limit: u64) -> Result<Self, SnapshotError> {
        let mut reader = Reader::open(input, limit)?;
        let start = SnapshotStart {
            header: reader.header()?,
            ruleset: Arc::new(reader.ruleset()?),
            place: reader.place()?,
        };
        let run = Self::load_tables(&mut reader, start)?;
        reader.end()?;
        Ok(run)
    }

    /// Reads the tables, and gives the run of them and of `start`, which is what the snapshot gave
    /// before.
    ///
    /// # Errors
    ///
    /// If the next sections are others or are damaged, or hold something that a run cannot have.
    fn load_tables<R: Read>(
        reader: &mut Reader<R>,
        start: SnapshotStart,
    ) -> Result<Self, SnapshotError> {
        let SnapshotStart {
            header,
            ruleset,
            place,
        } = start;
        let Header {
            seed,
            document_hash,
            ruleset_hash,
            first_day,
            next_day,
            settlement_kind,
            latitude,
        } = header;
        let declared = ruleset.mechanisms.settlements.settlement_kinds.len();
        if let Some(at) = settlement_kind.filter(|&at| at as usize >= declared) {
            let message = format!("there is no kind of settlement {at}");
            return Err(reader.error(Some("header"), Problem::Invalid(message)));
        }
        let ids = reader.identifiers()?;
        let population = Population::load(reader, &ids, &ruleset, &place.dwellings)?;
        let actors = Actors::load(reader, &ids, &ruleset, &place.actors.actors)?;
        let holdings = Holdings::load(reader, &ids, &ruleset, &place, &population, &actors)?;
        let establishments =
            Establishments::load(reader, &ids, &ruleset, &place, &population, &actors)?;
        let jobs = Jobs::load(reader, &ruleset, &population, &establishments, next_day)?;
        let units = &place.region.rural_units;
        let rural = RuralUnits::load(
            reader,
            &ids,
            &ruleset,
            units,
            &population,
            &actors,
            &holdings,
        )?;
        let accounts = Accounts::load(
            reader,
            &ruleset,
            &population,
            &actors,
            &rural,
            &establishments,
        )?;
        let events = EventQueue::load(reader, &ids, next_day)?;
        let travel = TravelState::load(reader, &ruleset, &place)?;
        let kinds = travel.kinds();
        let facility_uses = FacilityUses::load(reader, &population, kinds, &place.physical)?;
        let gateways = &place.region.gateways;
        let outside_routes = OutsideRoutes::load(reader, &ruleset, gateways)?;
        let herds = Herds::load(reader, &ruleset, &rural, &holdings)?;
        let batches = Batches::load(reader, &ruleset, &establishments)?;
        let markets = Markets::load(reader, &ids, &ruleset, &place.physical.structures)?;
        let goods = ruleset.mechanisms.goods.goods.len();
        let market_demand = MarketDemand::load(reader, goods, &markets)?;
        let debts = Debts::load(
            reader,
            &ruleset,
            &population,
            &actors,
            &rural,
            &establishments,
        )?;
        Ok(Self {
            tillage: Tillage::read(&rural, &holdings),
            population,
            actors,
            holdings,
            establishments,
            jobs,
            batches,
            markets,
            market_demand,
            rural,
            herds,
            accounts,
            debts,
            first_day,
            settlement_kind,
            latitude,
            outside_routes,
            events,
            travel,
            facility_uses,
            seed,
            document_hash,
            ruleset_hash,
            place,
            need_rules: NeedRules::read(&ruleset),
            ruleset,
            selling: None,
            commands: CommandQueue::default(),
        })
    }

    /// Checks that no command is queued.
    ///
    /// # Panics
    ///
    /// If one is.
    fn check_no_commands(&self) {
        assert!(
            self.commands.is_empty(),
            "the queued commands must be applied before a run is saved"
        );
    }
}

#[cfg(test)]
mod tests;
