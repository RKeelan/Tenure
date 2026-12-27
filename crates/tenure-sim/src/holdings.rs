//! The holdings: who holds each lot, dwelling and rural unit, on what tenure and of whom.
//!
//! A holding starts as one of the city document's, or is made in the run, such as a lease. Its
//! holder and its superior are rows of the run, by handle. A household that ends therefore leaves
//! its holdings to somebody, or to nobody, first. That is a rule of the simulation, which
//! [`Holdings`] does not choose.
//!
//! The buildings on a lot go with it, but for the dwellings that have holdings of their own.

use tenure_core::columns;
use tenure_core::layers::Layers;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::holdings;
use tenure_core::layers::region::RuralUnit;
use tenure_core::random::text_key;
use tenure_core::table::{Handle, KeyedTable};

use crate::actors::{Actor, Actors};
use crate::digest::Digest;
use crate::id::{IdAllocator, Identified, Kind, RunId};
use crate::population::{Dwelling, Household, Population};

mod saved;

/// The kind of the holdings' rows.
pub struct Holding;

impl Identified for Holding {
    const KIND: Kind = Kind::Holding;
}

/// A holding's identifier.
pub type HoldingId = RunId<Holding>;

/// What a holding holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Object {
    /// A lot, with its buildings.
    Parcel(Handle<Parcel>),
    /// A dwelling.
    Dwelling(Handle<Dwelling>),
    /// The whole of a rural unit.
    RuralUnit(Handle<RuralUnit>),
}

/// Who holds a holding, or runs an [establishment](crate::establishments).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    /// A household.
    Household(Handle<Household>),
    /// A corporate actor.
    Actor(Handle<Actor>),
}

impl Holder {
    /// The holder's identifier, which says of which kind it is, or `None` if it has ended.
    pub(crate) fn id(self, population: &Population, actors: &Actors) -> Option<u64> {
        match self {
            Self::Household(household) => Some(population.households().id(household)?.get()),
            Self::Actor(actor) => Some(actors.actors().id(actor)?.get()),
        }
    }
}

columns! {
    /// A holding.
    pub struct HoldingRow in HoldingColumns {
        /// The holding of the city document that it started as, or `None` if it was made in the
        /// run.
        pub feature: Option<Handle<holdings::Holding>>,
        /// What it holds.
        pub object: Object,
        /// Its tenure, as a position among the ruleset's tenures, from 0.
        pub tenure: u8,
        /// The holding that it is held of, or `None` if it is held of nobody.
        pub superior: Option<Handle<Holding>>,
        /// Who holds it, or `None` if nobody does.
        pub holder: Option<Holder>,
    }
}

/// The holdings, with their identifiers.
#[derive(Default)]
pub struct Holdings {
    holdings: KeyedTable<Holding, HoldingId, HoldingColumns>,
    ids: IdAllocator<Holding>,
}

impl Holdings {
    /// Adds a holding.
    pub fn add(&mut self, row: HoldingRow) -> Handle<Holding> {
        self.holdings
            .insert(self.ids.next_id(), row)
            .expect("an allocator never gives an identifier twice")
    }

    /// Makes `holding` held of `superior`.
    ///
    /// # Panics
    ///
    /// If there is no such holding, or the two are the same.
    pub fn set_superior(&mut self, holding: Handle<Holding>, superior: Handle<Holding>) {
        assert!(
            self.holdings.table().contains(holding),
            "there is no such holding"
        );
        assert!(superior != holding, "a holding is not held of itself");
        self.holdings.columns_mut().superior[holding.slot()] = Some(superior);
    }

    /// Gives a holding to `holder`, or to nobody.
    ///
    /// # Panics
    ///
    /// If there is no such holding.
    pub fn set_holder(&mut self, holding: Handle<Holding>, holder: Option<Holder>) {
        assert!(
            self.holdings.table().contains(holding),
            "there is no such holding"
        );
        self.holdings.columns_mut().holder[holding.slot()] = holder;
    }

    /// The table of holdings.
    #[must_use]
    pub fn holdings(&self) -> &KeyedTable<Holding, HoldingId, HoldingColumns> {
        &self.holdings
    }

    /// How many identifiers have been given of each kind of row that is here.
    pub(crate) fn identifiers_given(&self) -> [(Kind, u64); 1] {
        [self.ids.tally()]
    }

    /// Adds every holding to `digest`, and how many identifiers have been given. `layers` are
    /// those of the city document that the run started from, whose identifiers stand for its
    /// features. `population` and `actors` are the run's.
    pub fn add_to_digest(
        &self,
        layers: &Layers,
        population: &Population,
        actors: &Actors,
        digest: &mut Digest,
    ) {
        digest.add("holdings.identifiers-given", 0, self.ids.given());
        let table = self.holdings.table();
        for (id, holding) in self.holdings.index().iter() {
            let Some(row) = table.get(holding) else {
                continue;
            };
            let id = id.get();
            digest.add("holdings.id", id, id);
            let feature = row.feature.and_then(|feature| layers.holdings.id(feature));
            let feature = feature.map_or(0, |feature| text_key(feature.as_str()));
            digest.add("holdings.feature", id, feature);
            match row.object {
                Object::Parcel(parcel) => {
                    let parcel = layers.physical.cadastre.parcels.id(parcel);
                    let parcel = parcel.map_or(0, |parcel| text_key(parcel.as_str()));
                    digest.add("holdings.parcel", id, parcel);
                }
                Object::Dwelling(dwelling) => {
                    let dwelling = population.dwellings().id(dwelling);
                    let dwelling = dwelling.map_or(0, |dwelling| dwelling.get());
                    digest.add("holdings.dwelling", id, dwelling);
                }
                Object::RuralUnit(unit) => {
                    let unit = layers.region.rural_units.id(unit);
                    let unit = unit.map_or(0, |unit| text_key(unit.as_str()));
                    digest.add("holdings.rural-unit", id, unit);
                }
            }
            digest.add("holdings.tenure", id, u64::from(row.tenure) + 1);
            let superior = row.superior.and_then(|superior| self.holdings.id(superior));
            let superior = superior.map_or(0, |superior| superior.get());
            digest.add("holdings.superior", id, superior);
            let holder = row.holder.and_then(|holder| holder.id(population, actors));
            digest.add("holdings.holder", id, holder.unwrap_or(0));
        }
    }
}
