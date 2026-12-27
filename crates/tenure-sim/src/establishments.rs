//! The establishments: the bakeries, mills and other workplaces of the city, and who runs each.
//!
//! An establishment starts as one of the city document's, or is opened in the run. What every
//! establishment of a kind shares, such as its posts, is the ruleset's. Its operator is a row of
//! the run, by handle. A household that ends therefore leaves its establishments to somebody, or to
//! nobody, first, as it does its [holdings](crate::holdings).

use tenure_core::columns;
use tenure_core::layers::Layers;
use tenure_core::layers::establishments::{self, Premises};
use tenure_core::random::text_key;
use tenure_core::table::{Handle, KeyedTable};

use crate::actors::Actors;
use crate::digest::Digest;
use crate::holdings::Holder;
use crate::id::{IdAllocator, Identified, Kind, RunId};
use crate::population::Population;

mod saved;

/// The kind of the establishments' rows.
pub struct Establishment;

impl Identified for Establishment {
    const KIND: Kind = Kind::Establishment;
}

/// An establishment's identifier.
pub type EstablishmentId = RunId<Establishment>;

columns! {
    /// An establishment.
    pub struct EstablishmentRow in EstablishmentColumns {
        /// The establishment of the city document that it started as, or `None` if it was opened
        /// in the run.
        pub feature: Option<Handle<establishments::Establishment>>,
        /// Its kind, as a position among the ruleset's kinds of establishment, from 0.
        pub kind: u8,
        /// The building or the open ground that it is in.
        pub premises: Premises,
        /// The household or the actor that runs it, or `None` if nobody does.
        pub operator: Option<Holder>,
    }
}

/// The establishments, with their identifiers.
#[derive(Default)]
pub struct Establishments {
    establishments: KeyedTable<Establishment, EstablishmentId, EstablishmentColumns>,
    ids: IdAllocator<Establishment>,
}

impl Establishments {
    /// Adds an establishment.
    pub fn add(&mut self, row: EstablishmentRow) -> Handle<Establishment> {
        self.establishments
            .insert(self.ids.next_id(), row)
            .expect("an allocator never gives an identifier twice")
    }

    /// The table of establishments.
    #[must_use]
    pub fn establishments(
        &self,
    ) -> &KeyedTable<Establishment, EstablishmentId, EstablishmentColumns> {
        &self.establishments
    }

    /// How many identifiers have been given of each kind of row that is here.
    pub(crate) fn identifiers_given(&self) -> [(Kind, u64); 1] {
        [self.ids.tally()]
    }

    /// Adds every establishment to `digest`, and how many identifiers have been given. `layers`
    /// are those of the city document that the run started from, whose identifiers stand for its
    /// features. `population` and `actors` are the run's.
    pub fn add_to_digest(
        &self,
        layers: &Layers,
        population: &Population,
        actors: &Actors,
        digest: &mut Digest,
    ) {
        digest.add("establishments.identifiers-given", 0, self.ids.given());
        let table = self.establishments.table();
        for (id, establishment) in self.establishments.index().iter() {
            let Some(row) = table.get(establishment) else {
                continue;
            };
            let id = id.get();
            digest.add("establishments.id", id, id);
            let feature = row.feature;
            let feature = feature.and_then(|feature| layers.establishments.id(feature));
            let feature = feature.map_or(0, |feature| text_key(feature.as_str()));
            digest.add("establishments.feature", id, feature);
            digest.add("establishments.kind", id, u64::from(row.kind) + 1);
            match row.premises {
                Premises::Structure(structure) => {
                    let structure = layers.physical.structures.id(structure);
                    let structure = structure.map_or(0, |structure| text_key(structure.as_str()));
                    digest.add("establishments.structure", id, structure);
                }
                Premises::Parcel(parcel) => {
                    let parcel = layers.physical.cadastre.parcels.id(parcel);
                    let parcel = parcel.map_or(0, |parcel| text_key(parcel.as_str()));
                    digest.add("establishments.parcel", id, parcel);
                }
            }
            let operator = row
                .operator
                .and_then(|operator| operator.id(population, actors));
            digest.add("establishments.operator", id, operator.unwrap_or(0));
        }
    }
}
