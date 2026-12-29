//! The markets of the city: where each is held and of which form it is, as "Where they are" in
//! `docs/specs/economy.md` specifies. [`MarketFinder`] says whose market is whose.
//!
//! A market is a row of the run. The city document has no markets: each building or open ground of
//! a kind that is among the places of a form is a market of that form when the run starts.

use std::collections::BTreeMap;

use tenure_core::columns;
use tenure_core::layers::structures::{Structure, Structures};
use tenure_core::random::text_key;
use tenure_core::ruleset::Ruleset;
use tenure_core::table::{Handle, KeyedTable};

use crate::digest::Digest;
use crate::id::{IdAllocator, Identified, Kind, RunId};

pub mod demand;
mod finder;
pub mod level;
mod saved;

pub use finder::{MarketFinder, Site};

/// The kind of the markets' rows.
pub struct Market;

impl Identified for Market {
    const KIND: Kind = Kind::Market;
}

/// A market's identifier.
pub type MarketId = RunId<Market>;

columns! {
    /// A market.
    pub struct MarketRow in MarketColumns {
        /// The building or the open ground at which it is held.
        pub structure: Handle<Structure>,
        /// Its form, as a position among the ruleset's forms of market, from 0.
        pub form: u8,
    }
}

/// The markets, with their identifiers.
#[derive(Default)]
pub struct Markets {
    markets: KeyedTable<Market, MarketId, MarketColumns>,
    ids: IdAllocator<Market>,
}

impl Markets {
    /// The markets of a city when its run starts, in the order of the identifiers of the
    /// buildings and grounds at which they are held. The ruleset has no more forms than a run has
    /// room for.
    pub(crate) fn of_city(ruleset: &Ruleset, structures: &Structures) -> Self {
        let forms = ruleset.mechanisms.markets.forms.iter();
        let forms = forms.zip(0..=u8::MAX);
        let places =
            forms.flat_map(|(form, at)| form.places.iter().flatten().map(move |place| (place, at)));
        let places: BTreeMap<_, _> = places.map(|(place, at)| (place.as_str(), at)).collect();
        let mut markets = Self::default();
        for (_, structure) in structures.index().iter() {
            let row = structures.get(structure);
            if let Some(&form) = row.and_then(|(_, row)| places.get(row.kind.as_str())) {
                markets.add(MarketRow { structure, form });
            }
        }
        markets
    }

    /// Adds a market.
    pub fn add(&mut self, row: MarketRow) -> Handle<Market> {
        self.markets
            .insert(self.ids.next_id(), row)
            .expect("an allocator never gives an identifier twice")
    }

    /// The table of markets.
    #[must_use]
    pub fn markets(&self) -> &KeyedTable<Market, MarketId, MarketColumns> {
        &self.markets
    }

    /// How many identifiers have been given of each kind of row that is here.
    pub(crate) fn identifiers_given(&self) -> [(Kind, u64); 1] {
        [self.ids.tally()]
    }

    /// Adds every market to `digest`, and how many identifiers have been given. `structures` are
    /// those of the run's place, whose identifiers stand for them.
    pub fn add_to_digest(&self, structures: &Structures, digest: &mut Digest) {
        digest.add("markets.identifiers-given", 0, self.ids.given());
        let table = self.markets.table();
        for (id, market) in self.markets.index().iter() {
            let Some(row) = table.get(market) else {
                continue;
            };
            let id = id.get();
            digest.add("markets.id", id, id);
            let structure = structures.id(row.structure);
            let structure = structure.map_or(0, |structure| text_key(structure.as_str()));
            digest.add("markets.structure", id, structure);
            digest.add("markets.form", id, u64::from(row.form) + 1);
        }
    }
}

#[cfg(test)]
mod tests;
