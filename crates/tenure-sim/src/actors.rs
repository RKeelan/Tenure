//! The corporate actors, such as a lordship or a commune, and their funds.
//!
//! An actor is one of the city document's, which gives its overlord, its seat and its
//! jurisdiction. A fund is one of those that the ruleset gives the actor's kind. Whatever is paid
//! to an actor or by it goes through one of its funds, so a fund has a row and an identifier of
//! its own.

use std::collections::BTreeSet;

use tenure_core::columns;
use tenure_core::layers::actors::{self, CorporateActors};
use tenure_core::random::text_key;
use tenure_core::table::{Handle, KeyedTable};

use crate::digest::Digest;
use crate::groups::{Group, GroupedRows};
use crate::id::{IdAllocator, Identified, Kind, RunId};

mod saved;

/// The kind of the actors' rows.
pub struct Actor;

/// The kind of the funds' rows.
pub struct Fund;

impl Identified for Actor {
    const KIND: Kind = Kind::Actor;
}

impl Identified for Fund {
    const KIND: Kind = Kind::Fund;
}

/// An actor's identifier.
pub type ActorId = RunId<Actor>;

/// A fund's identifier.
pub type FundId = RunId<Fund>;

columns! {
    /// A corporate actor.
    pub struct ActorRow in ActorColumns {
        /// The actor of the city document that it is.
        pub feature: Handle<actors::Actor>,
        /// Its kind, as a position among the ruleset's kinds of actor, from 0.
        pub kind: u8,
        /// Where its funds are among those that [`Actors::funds_of`] lists.
        pub funds: Group,
    }
}

columns! {
    /// A fund.
    pub struct FundRow in FundColumns {
        /// The actor whose fund it is.
        pub actor: Handle<Actor>,
        /// Which fund it is, as a position among those of the actor's kind, from 0.
        pub position: u8,
    }
}

/// The actors and their funds, with the identifiers of each.
#[derive(Default)]
pub struct Actors {
    actors: KeyedTable<Actor, ActorId, ActorColumns>,
    funds: KeyedTable<Fund, FundId, FundColumns>,
    of_actors: GroupedRows<Vec<Handle<Fund>>>,
    actor_ids: IdAllocator<Actor>,
    fund_ids: IdAllocator<Fund>,
}

impl Actors {
    /// Adds an actor of the city document, of the kind at the position `kind` in the ruleset's
    /// list, with the funds at the positions `funds` in the kind's.
    ///
    /// # Panics
    ///
    /// If a position is there twice.
    pub fn add(
        &mut self,
        feature: Handle<actors::Actor>,
        kind: u8,
        funds: impl IntoIterator<Item = u8>,
    ) -> Handle<Actor> {
        let row = ActorRow {
            feature,
            kind,
            funds: Group::default(),
        };
        let actor = self
            .actors
            .insert(self.actor_ids.next_id(), row)
            .expect("an allocator never gives an identifier twice");
        let mut given = BTreeSet::new();
        for position in funds {
            assert!(given.insert(position), "an actor has each fund once");
            let fund = self
                .funds
                .insert(self.fund_ids.next_id(), FundRow { actor, position })
                .expect("an allocator never gives an identifier twice");
            let group = &mut self.actors.columns_mut().funds[actor.slot()];
            self.of_actors.push(group, fund);
        }
        actor
    }

    /// The table of actors.
    #[must_use]
    pub fn actors(&self) -> &KeyedTable<Actor, ActorId, ActorColumns> {
        &self.actors
    }

    /// The table of funds.
    #[must_use]
    pub fn funds(&self) -> &KeyedTable<Fund, FundId, FundColumns> {
        &self.funds
    }

    /// The funds of an actor, in the order in which they were added. One that is seated outside
    /// the map has none.
    pub fn funds_of(&self, actor: Handle<Actor>) -> impl Iterator<Item = Handle<Fund>> {
        let actor = self.actors.table().get(actor);
        let group = actor.map_or_else(Group::default, |actor| actor.funds);
        (0..group.len()).filter_map(move |position| self.of_actors.get(group, position))
    }

    /// How many identifiers have been given of each kind of row that is here.
    pub(crate) fn identifiers_given(&self) -> [(Kind, u64); 2] {
        [self.actor_ids.tally(), self.fund_ids.tally()]
    }

    /// Adds every actor and fund to `digest`, and how many identifiers each has been given.
    /// `features` are the actors of the city document that the run started from, whose
    /// identifiers stand for them.
    pub fn add_to_digest(&self, features: &CorporateActors, digest: &mut Digest) {
        digest.add("actors.identifiers-given", 0, self.actor_ids.given());
        let columns = self.actors.table().columns();
        for (id, actor) in self.actors.index().iter() {
            let id = id.get();
            digest.add("actors.id", id, id);
            let feature = features.id(columns.feature[actor.slot()]);
            let feature = feature.map_or(0, |feature| text_key(feature.as_str()));
            digest.add("actors.feature", id, feature);
            let kind = u64::from(columns.kind[actor.slot()]) + 1;
            digest.add("actors.kind", id, kind);
        }
        digest.add("funds.identifiers-given", 0, self.fund_ids.given());
        let columns = self.funds.table().columns();
        for (id, fund) in self.funds.index().iter() {
            let id = id.get();
            digest.add("funds.id", id, id);
            let actor = self.actors.id(columns.actor[fund.slot()]);
            digest.add("funds.actor", id, actor.map_or(0, |actor| actor.get()));
            let position = u64::from(columns.position[fund.slot()]) + 1;
            digest.add("funds.position", id, position);
        }
    }
}

#[cfg(test)]
mod tests {
    use tenure_core::document::{Frame, Id, Status};
    use tenure_core::layers::actors::ActorRow as FeatureRow;

    use super::*;

    /// Actors of a city document.
    fn features(ids: &[&str]) -> CorporateActors {
        let mut features = CorporateActors::default();
        for id in ids {
            let frame = Frame {
                status: Status::Canon,
                external: None,
            };
            let row = FeatureRow {
                kind: Id::new("lordship").unwrap(),
                overlord: None,
                outside: false,
                authorised: false,
                jurisdiction: Vec::new(),
            };
            features.insert(Id::new(id).unwrap(), (frame, row)).unwrap();
        }
        features
    }

    #[test]
    fn each_actor_has_its_own_funds() {
        let features = features(&["abbey", "crown", "lord"]);
        let mut actors = Actors::default();
        let [abbey, crown, lord] = [("abbey", 0..3), ("crown", 0..0), ("lord", 0..2)]
            .map(|(id, funds)| actors.add(features.handle(id).unwrap(), 4, funds));
        let positions = |actor| -> Vec<u8> {
            let funds = actors.funds_of(actor);
            let rows = funds.map(|fund| actors.funds().table().get(fund).unwrap());
            rows.map(|row| {
                assert_eq!(row.actor, actor);
                row.position
            })
            .collect()
        };
        assert_eq!(positions(abbey), [0, 1, 2]);
        assert!(positions(crown).is_empty());
        assert_eq!(positions(lord), [0, 1]);
        let last = actors.funds_of(lord).last().unwrap();
        let id = actors.funds().id(last).unwrap();
        assert_eq!(format!("{id:?}"), "Fund(5)");
        assert_eq!(id.get(), (5 << 48) + 5);
        assert_eq!(actors.actors().id(lord).unwrap().get(), (4 << 48) + 3);
    }

    #[test]
    fn every_value_of_an_actor_and_a_fund_counts_in_the_digest() {
        let features = features(&["abbey", "lord"]);
        let total = |added: &[(&str, u8, &[u8])]| {
            let mut actors = Actors::default();
            for &(id, kind, funds) in added {
                let feature = features.handle(id).unwrap();
                actors.add(feature, kind, funds.iter().copied());
            }
            let mut digest = Digest::default();
            actors.add_to_digest(&features, &mut digest);
            digest.total()
        };
        assert_eq!(total(&[]), 0);
        let states: [&[(&str, u8, &[u8])]; 6] = [
            &[("abbey", 0, &[0]), ("lord", 0, &[])],
            &[("lord", 0, &[0]), ("abbey", 0, &[])],
            &[("abbey", 1, &[0]), ("lord", 0, &[])],
            &[("abbey", 0, &[1]), ("lord", 0, &[])],
            &[("abbey", 0, &[]), ("lord", 0, &[0])],
            &[("abbey", 0, &[]), ("lord", 0, &[])],
        ];
        let totals = states.map(total);
        for (at, one) in totals.iter().enumerate() {
            assert!(!totals[..at].contains(one), "{:?}", states[at]);
        }
    }
}
