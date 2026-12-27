//! The actors and their funds in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::collections::BTreeSet;
use std::io::{self, Read, Write};

use tenure_core::layers::actors::CorporateActors;
use tenure_core::ruleset::Ruleset;
use tenure_core::table::{Handle, KeyedTable};

use super::{Actor, ActorColumns, ActorRow, Actors, Fund, FundColumns, FundRow, Group};
use crate::groups::GroupedRows;
use crate::snapshot::{
    BadValue, Column, FeatureValues, Identifiers, Reader, SnapshotError, Writer, byte,
    features_in_order, position_value, row_count,
};

/// The names and the versions of the sections.
const ACTORS: (&str, u32) = ("actors", 1);
const FUNDS: (&str, u32) = ("funds", 1);

impl Actors {
    /// Writes the actors and the funds. `features` are the actors of the run's place.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If an actor is one that `features` does not have.
    pub fn save<W: Write>(
        &self,
        features: &CorporateActors,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        // Every field and every column is named here and below, so that a new one cannot be left
        // out unseen.
        let Self {
            actors: _,
            funds: _,
            // Each fund names its actor.
            of_actors: _,
            // They are in the section of identifiers.
            actor_ids: _,
            fund_ids: _,
        } = self;
        self.save_actors(features, writer)?;
        self.save_funds(writer)
    }

    /// Reads what [`save`](Actors::save) wrote. The other arguments are what the snapshot gave
    /// before: `identifiers`, the ruleset, and the actors of the place as `features`.
    ///
    /// # Errors
    ///
    /// If the next sections are others or are damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        identifiers: &Identifiers,
        ruleset: &Ruleset,
        features: &CorporateActors,
    ) -> Result<Self, SnapshotError> {
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut actors = Self {
            // The tables are filled below, and the groups with the funds.
            actors: KeyedTable::default(),
            funds: KeyedTable::default(),
            of_actors: GroupedRows::default(),
            actor_ids: identifiers.allocator(),
            fund_ids: identifiers.allocator(),
        };
        let kinds = ruleset.mechanisms.actors.actors.iter();
        let funds_of_kinds: Vec<usize> = kinds.map(|kind| kind.funds.len()).collect();
        let saved = SavedActors::read(reader)?;
        let added = actors.add_saved_actors(&saved, funds_of_kinds.len(), features);
        added.map_err(|bad| reader.bad_value(ACTORS.0, bad))?;
        let saved = SavedFunds::read(reader)?;
        let added = actors.add_saved_funds(&saved, &funds_of_kinds);
        added.map_err(|bad| reader.bad_value(FUNDS.0, bad))?;
        Ok(actors)
    }

    /// The actor that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved_actor(
        &self,
        column: &Column<u64>,
        row: usize,
    ) -> Result<Option<Handle<Actor>>, BadValue> {
        column.reference(row, &self.actor_ids, &self.actors)
    }

    /// The fund that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved_fund(
        &self,
        column: &Column<u64>,
        row: usize,
    ) -> Result<Option<Handle<Fund>>, BadValue> {
        column.reference(row, &self.fund_ids, &self.funds)
    }

    fn save_actors<W: Write>(
        &self,
        features: &CorporateActors,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        let ActorColumns {
            feature,
            kind,
            // Each fund names its actor.
            funds: _,
        } = self.actors.table().columns();
        let features = FeatureValues::new(features);
        let rows = || self.actors.index().iter();
        let (name, version) = ACTORS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 3)?;
        section.column("actors.id", rows().map(|(id, _)| id.get()))?;
        let values = rows().map(|(_, actor)| features.of(feature[actor.slot()]));
        section.column("actors.feature", values)?;
        let kinds = rows().map(|(_, actor)| position_value(Some(kind[actor.slot()].into())));
        section.column("actors.kind", kinds)?;
        section.finish()
    }

    fn save_funds<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let FundColumns { actor, position } = self.funds.table().columns();
        let rows = || self.funds.index().iter();
        let (name, version) = FUNDS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 3)?;
        section.column("funds.id", rows().map(|(id, _)| id.get()))?;
        let owners = rows().map(|(_, fund)| {
            let id = self.actors.id(actor[fund.slot()]);
            id.expect("an actor with funds is in the table").get()
        });
        section.column("funds.actor", owners)?;
        let positions = rows().map(|(_, fund)| position_value(Some(position[fund.slot()].into())));
        section.column("funds.position", positions)?;
        section.finish()
    }

    fn add_saved_actors(
        &mut self,
        saved: &SavedActors,
        kinds: usize,
        features: &CorporateActors,
    ) -> Result<(), BadValue> {
        let features = features_in_order(features);
        let ids = saved.id.identifiers(&self.actor_ids)?;
        for (row, id) in ids.into_iter().enumerate() {
            let feature = saved.feature.feature(row, &features)?;
            let kind = saved.kind.position(row, "kind of actor", kinds, byte)?;
            let actor = ActorRow {
                feature: saved.feature.required(row, feature)?,
                kind: saved.kind.required(row, kind)?,
                funds: Group::default(),
            };
            let added = self.actors.insert(id, actor);
            added.expect("no identifier is there twice");
        }
        Ok(())
    }

    /// Adds the funds. `funds_of_kinds` has the number of funds of each kind of actor.
    fn add_saved_funds(
        &mut self,
        saved: &SavedFunds,
        funds_of_kinds: &[usize],
    ) -> Result<(), BadValue> {
        let ids = saved.id.identifiers(&self.fund_ids)?;
        let mut given = BTreeSet::new();
        for (row, id) in ids.into_iter().enumerate() {
            let actor = self.saved_actor(&saved.actor, row)?;
            let actor = saved.actor.required(row, actor)?;
            let kind = self.actors.table().columns().kind[actor.slot()];
            let count = funds_of_kinds[usize::from(kind)];
            let position = saved.position.position(row, "fund", count, byte)?;
            let position = saved.position.required(row, position)?;
            if !given.insert((actor, position)) {
                let message = "the actor has another fund with the position";
                return Err(saved.position.bad(row, message));
            }
            let added = self.funds.insert(id, FundRow { actor, position });
            let fund = added.expect("no identifier is there twice");
            let group = &mut self.actors.columns_mut().funds[actor.slot()];
            self.of_actors.push(group, fund);
        }
        Ok(())
    }
}

/// The columns of the actors.
struct SavedActors {
    id: Column<u64>,
    feature: Column<u32>,
    kind: Column<u16>,
}

impl SavedActors {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = ACTORS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            id: section.named_column("actors.id")?,
            feature: section.named_column("actors.feature")?,
            kind: section.named_column("actors.kind")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the funds.
struct SavedFunds {
    id: Column<u64>,
    actor: Column<u64>,
    position: Column<u16>,
}

impl SavedFunds {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = FUNDS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            id: section.named_column("funds.id")?,
            actor: section.named_column("funds.actor")?,
            position: section.named_column("funds.position")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests;
