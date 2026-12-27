//! The travel of a run in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};

use tenure_core::geom::{COORD_LIMIT, Point, Rect};
use tenure_core::layers::Layers;
use tenure_core::plane::Plane;
use tenure_core::ruleset::Ruleset;

use super::{TravelState, grouping_words, numbered};
use crate::snapshot::{BadValue, Column, Reader, SnapshotError, Writer, row_count};
use crate::travel::carriage::Groupings;
use crate::travel::zones::{GREATEST_SIDE, Grouping};

/// The names and the versions of the sections.
const TRAVEL: (&str, u32) = ("travel", 1);
const NETWORKS: (&str, u32) = ("travel-networks", 1);

impl TravelState {
    /// Writes the travel of a run.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub(crate) fn save<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        // Every field is named, so that a new one cannot be left out unseen.
        let Self {
            plane,
            groupings,
            is_current,
            // Loading or the next step makes these.
            ground: _,
            kinds: _,
            tables: _,
            stamp: _,
        } = self;
        let bounds = plane.bounds();
        let (name, version) = TRAVEL;
        let mut section = writer.section(name, version)?;
        section.table(1, 5)?;
        section.column("travel.west", [bounds.min().x])?;
        section.column("travel.south", [bounds.min().y])?;
        section.column("travel.east", [bounds.max().x])?;
        section.column("travel.north", [bounds.max().y])?;
        section.column("travel.current", [u8::from(*is_current)])?;
        section.finish()?;

        let rows: Vec<_> = numbered(groupings)
            .map(|(network, grouping)| (network, grouping_words(grouping)))
            .collect();
        let (name, version) = NETWORKS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 3)?;
        let networks = rows.iter().map(|&(network, _)| network);
        section.column("travel-networks.network", networks)?;
        let kinds = rows.iter().map(|&(_, (kind, _))| kind);
        section.column("travel-networks.grouping", kinds)?;
        let sides = rows.iter().map(|&(_, (_, side))| side);
        section.column("travel-networks.side", sides)?;
        section.finish()
    }

    /// Reads what [`save`](TravelState::save) wrote. The other arguments are what the snapshot gave
    /// before.
    ///
    /// # Errors
    ///
    /// If one of the next two sections is another or is damaged, or a value breaks a rule of the run
    /// state.
    pub(crate) fn load<R: Read>(
        reader: &mut Reader<R>,
        ruleset: &Ruleset,
        place: &Layers,
    ) -> Result<Self, SnapshotError> {
        let saved = SavedTravel::read(reader)?;
        let networks = SavedNetworks::read(reader)?;
        let bad = |message: String| reader.bad_section(TRAVEL.0, message);
        if saved.west.len() != 1 {
            return Err(bad("there is one row".to_owned()));
        }
        let plane = saved.plane();
        let plane = plane.map_err(|bad| reader.bad_value(TRAVEL.0, bad))?;
        let is_current = match saved.current.get(0) {
            0 => false,
            1 => true,
            other => {
                let error = saved.current.bad(0, format!("{other} is not 0 or 1"));
                return Err(reader.bad_value(TRAVEL.0, error));
            }
        };
        let groupings = networks.groupings();
        let groupings = groupings.map_err(|bad| reader.bad_value(NETWORKS.0, bad))?;
        if is_current && groupings.foot.is_none() {
            let message = "the foot network has no grouping".to_owned();
            return Err(reader.bad_section(NETWORKS.0, message));
        }
        let state = Self::on(plane, place, ruleset).map_err(|error| bad(error.to_string()))?;
        Ok(Self {
            groupings,
            is_current,
            ..state
        })
    }
}

/// The columns of the travel of a run.
struct SavedTravel {
    west: Column<i32>,
    south: Column<i32>,
    east: Column<i32>,
    north: Column<i32>,
    current: Column<u8>,
}

impl SavedTravel {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = TRAVEL;
        let mut section = reader.section(name, version)?;
        section.table(5)?;
        let saved = Self {
            west: section.named_column("travel.west")?,
            south: section.named_column("travel.south")?,
            east: section.named_column("travel.east")?,
            north: section.named_column("travel.north")?,
            current: section.named_column("travel.current")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// The plane around the bounds.
    fn plane(&self) -> Result<Plane, BadValue> {
        for (least, greatest) in [(&self.west, &self.east), (&self.south, &self.north)] {
            for column in [least, greatest] {
                let at = column.get(0);
                if at.unsigned_abs() > COORD_LIMIT.unsigned_abs() {
                    return Err(column.bad(0, format!("{at} is beyond the coordinate limit")));
                }
            }
            if least.get(0) > greatest.get(0) {
                return Err(least.bad(0, "the bounds end before they begin"));
            }
        }
        let bounds = Rect::new(
            Point::new(self.west.get(0), self.south.get(0)),
            Point::new(self.east.get(0), self.north.get(0)),
        );
        let plane = Plane::around(bounds).map_err(|error| self.west.bad(0, error.to_string()))?;
        if plane.bounds() != bounds {
            return Err(self.west.bad(0, "the bounds are not whole cells"));
        }
        Ok(plane)
    }
}

/// The columns of the networks that have groupings.
struct SavedNetworks {
    network: Column<u8>,
    grouping: Column<u8>,
    side: Column<u32>,
}

impl SavedNetworks {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = NETWORKS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            network: section.named_column("travel-networks.network")?,
            grouping: section.named_column("travel-networks.grouping")?,
            side: section.named_column("travel-networks.side")?,
        };
        section.finish()?;
        Ok(saved)
    }

    fn groupings(&self) -> Result<Groupings, BadValue> {
        let mut groupings = Groupings::default();
        for row in 0..self.network.len() {
            self.network.check_order(row, |row| self.network.get(row))?;
            let of_network = match self.network.get(row) {
                1 => &mut groupings.foot,
                2 => &mut groupings.cart,
                3 => &mut groupings.water,
                other => {
                    return Err(self
                        .network
                        .bad(row, format!("there is no network {other}")));
                }
            };
            let side = self.side.get(row);
            let (grouping, sides) = match self.grouping.get(row) {
                1 => (Grouping::Nodes, 0..=0),
                2 => (Grouping::Cells(side), 1..=GREATEST_SIDE),
                3 => (Grouping::Undivided(side), 1..=GREATEST_SIDE),
                other => {
                    let message = format!("there is no kind of grouping {other}");
                    return Err(self.grouping.bad(row, message));
                }
            };
            if !sides.contains(&side) {
                let message = format!("the cells cannot have a side of {side} m");
                return Err(self.side.bad(row, message));
            }
            *of_network = Some(grouping);
        }
        Ok(groupings)
    }
}

#[cfg(test)]
mod tests;
