//! The rural units in a snapshot, as `docs/specs/snapshots.md` specifies: the units, their land,
//! and their households and people.

use std::io::{self, Read, Write};

use tenure_core::layers::region;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::society::MAX_DIMENSIONS;
use tenure_core::table::{Handle, KeyedTable};

use super::{
    AgeBands, BandColumns, BandRow, ClassColumns, ClassRow, Group, GroupedRows, LandColumns,
    LandRow, MOST_BAND_ROWS, MOST_BANDS, PeopleColumns, RuralUnit, RuralUnitColumns, RuralUnitRow,
    RuralUnits,
};
use crate::snapshot::{
    BadValue, Column, FeatureValues, Identifiers, Reader, SnapshotError, Writer, byte,
    features_in_order, position_value, row_count, status_counts,
};

/// The names and the versions of the sections.
const UNITS: (&str, u32) = ("rural-units", 1);
const LAND: (&str, u32) = ("rural-land", 1);
const HOUSEHOLDS: (&str, u32) = ("rural-households", 1);
const PEOPLE: (&str, u32) = ("rural-people", 1);

impl RuralUnits {
    /// Writes the rural units, their land, and their households and people. `features` are the
    /// rural units of the run's place.
    ///
    /// # Errors
    ///
    /// If there are more sets of people, times the bands of age, than [`MOST_BAND_ROWS`], or any
    /// from writing.
    ///
    /// # Panics
    ///
    /// If something refers to a feature or a row that is not there.
    pub fn save<W: Write>(
        &self,
        features: &region::RuralUnits,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        // Every field and every column is named here and below, so that a new one cannot be left
        // out unseen.
        let Self {
            units,
            land: _,
            holdings: _,
            households: _,
            people: _,
            bands: _,
            // They are in the section of identifiers.
            unit_ids: _,
            holding_ids: _,
        } = self;
        let RuralUnitColumns {
            feature,
            // The rows of each group name their unit.
            land: _,
            holdings: _,
            households: _,
            people: _,
        } = units.table().columns();
        let features = FeatureValues::new(features);
        let rows = || units.index().iter();
        let (name, version) = UNITS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 2)?;
        section.column("rural-units.id", rows().map(|(id, _)| id.get()))?;
        let values = rows().map(|(_, unit)| features.of(feature[unit.slot()]));
        section.column("rural-units.feature", values)?;
        section.finish()?;
        self.save_land(writer)?;
        self.save_households(writer)?;
        self.save_people(writer)
    }

    /// Reads what [`save`](RuralUnits::save) wrote, with no holdings of land. The other arguments
    /// are what the snapshot gave before, with the rural units of the place as `features`.
    ///
    /// # Errors
    ///
    /// If the next sections are others or are damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        identifiers: &Identifiers,
        ruleset: &Ruleset,
        features: &region::RuralUnits,
    ) -> Result<Self, SnapshotError> {
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut rural = Self {
            units: KeyedTable::default(),
            land: GroupedRows::default(),
            holdings: GroupedRows::default(),
            households: GroupedRows::default(),
            people: GroupedRows::default(),
            bands: GroupedRows::default(),
            unit_ids: identifiers.allocator(),
            holding_ids: identifiers.allocator(),
        };
        let lists = Lists::of(ruleset);
        let saved = SavedUnits::read(reader)?;
        let added = rural.add_saved_units(&saved, features);
        added.map_err(|bad| reader.bad_value(UNITS.0, bad))?;
        let saved = SavedLand::read(reader)?;
        let added = rural.add_saved_land(&saved, &lists);
        added.map_err(|bad| reader.bad_value(LAND.0, bad))?;
        let saved = SavedHouseholds::read(reader)?;
        let added = rural.add_saved_households(&saved, &lists);
        added.map_err(|bad| reader.bad_value(HOUSEHOLDS.0, bad))?;
        let saved = SavedPeople::read(reader)?;
        let added = rural.add_saved_people(&saved, &lists);
        added.map_err(|bad| reader.bad_value(PEOPLE.0, bad))?;
        Ok(rural)
    }

    /// The slots of the rows in `groups`, which has a group for each unit, with the identifier of
    /// the unit. They are in the order of the units and then of `key`.
    fn in_order<K: Ord>(&self, groups: &[Group], key: impl Fn(usize) -> K) -> Vec<(u64, usize)> {
        let mut rows = Vec::new();
        for (id, unit) in self.units.index().iter() {
            let start = rows.len();
            let slots = groups[unit.slot()].slots();
            rows.extend(slots.map(|slot| (id.get(), slot)));
            let rows = &mut rows[start..];
            rows.sort_unstable_by_key(|&(_, slot)| key(slot));
            let mut pairs = rows.windows(2);
            assert!(
                pairs.all(|pair| key(pair[0].1) < key(pair[1].1)),
                "a rural unit has two rows alike"
            );
        }
        rows
    }

    fn save_land<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let LandColumns { kind, area } = self.land.columns();
        let rows = self.in_order(&self.units.table().columns().land, |slot| kind[slot]);
        let (name, version) = LAND;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 3)?;
        section.column("unit", rows.iter().map(|&(unit, _)| unit))?;
        let slots = || rows.iter().map(|&(_, slot)| slot);
        let kinds = slots().map(|slot| position_value(Some(kind[slot].into())));
        section.column("kind", kinds)?;
        section.column("area", slots().map(|slot| area[slot]))?;
        section.finish()
    }

    fn save_households<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let ClassColumns { class, number } = self.households.columns();
        let groups = &self.units.table().columns().households;
        let rows = self.in_order(groups, |slot| class[slot]);
        let (name, version) = HOUSEHOLDS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 3)?;
        section.column("unit", rows.iter().map(|&(unit, _)| unit))?;
        let slots = || rows.iter().map(|&(_, slot)| slot);
        let classes = slots().map(|slot| position_value(Some(class[slot].into())));
        section.column("class", classes)?;
        section.column("number", slots().map(|slot| number[slot]))?;
        section.finish()
    }

    fn save_people<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let PeopleColumns {
            statuses,
            bond,
            bands,
        } = self.people.columns();
        let BandColumns { female, male } = self.bands.columns();
        let bonds = |set: usize| position_value(bond[set].map(usize::from));
        let groups = &self.units.table().columns().people;
        let mut sets = self.in_order(groups, |set| (statuses[set], bonds(set)));
        // A set or a band with nobody in it is left out.
        let anybody = |at: usize| female[at] > 0 || male[at] > 0;
        sets.retain(|&(_, set)| bands[set].slots().any(anybody));
        let room: usize = sets.iter().map(|&(_, set)| bands[set].len()).sum();
        if room > MOST_BAND_ROWS {
            let message = "the rural units have more sets of people than a snapshot takes";
            return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        }
        let rows = || {
            sets.iter().flat_map(|&(unit, set)| {
                let numbers = bands[set].slots().enumerate();
                let numbers = numbers.filter(|&(_, at)| anybody(at));
                numbers.map(move |(band, at)| {
                    let band = byte(band).expect("a run has at most 128 bands of age");
                    (unit, set, band, at)
                })
            })
        };
        let (name, version) = PEOPLE;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 6)?;
        section.column("unit", rows().map(|(unit, ..)| unit))?;
        section.column("statuses", rows().map(|(_, set, ..)| statuses[set]))?;
        section.column("bond", rows().map(|(_, set, ..)| bonds(set)))?;
        section.column("band", rows().map(|(_, _, band, _)| band))?;
        section.column("female", rows().map(|(.., at)| female[at]))?;
        section.column("male", rows().map(|(.., at)| male[at]))?;
        section.finish()
    }

    /// The rural unit that the value in a row of `column` refers to.
    fn saved_unit(&self, column: &Column<u64>, row: usize) -> Result<Handle<RuralUnit>, BadValue> {
        let unit = column.reference(row, &self.unit_ids, &self.units)?;
        column.required(row, unit)
    }

    fn add_saved_units(
        &mut self,
        saved: &SavedUnits,
        features: &region::RuralUnits,
    ) -> Result<(), BadValue> {
        let features = features_in_order(features);
        let ids = saved.id.identifiers(&self.unit_ids)?;
        for (row, id) in ids.into_iter().enumerate() {
            let feature = saved.feature.feature(row, &features)?;
            let unit = RuralUnitRow {
                feature: saved.feature.required(row, feature)?,
                land: Group::default(),
                holdings: Group::default(),
                households: Group::default(),
                people: Group::default(),
            };
            let added = self.units.insert(id, unit);
            added.expect("no identifier is there twice");
        }
        Ok(())
    }

    fn add_saved_land(&mut self, saved: &SavedLand, lists: &Lists) -> Result<(), BadValue> {
        for row in 0..saved.unit.len() {
            check_order(&saved.unit, row, |row| {
                (saved.unit.get(row), saved.kind.get(row))
            })?;
            let unit = self.saved_unit(&saved.unit, row)?;
            let land = LandRow {
                kind: lists.kind_of_land(&saved.kind, row)?,
                area: saved.area.get(row),
            };
            let group = &mut self.units.columns_mut().land[unit.slot()];
            self.land.push(group, land);
        }
        Ok(())
    }

    fn add_saved_households(
        &mut self,
        saved: &SavedHouseholds,
        lists: &Lists,
    ) -> Result<(), BadValue> {
        for row in 0..saved.unit.len() {
            check_order(&saved.unit, row, |row| {
                (saved.unit.get(row), saved.class.get(row))
            })?;
            let unit = self.saved_unit(&saved.unit, row)?;
            let class = saved.class.position(row, "class", lists.classes, byte)?;
            let households = ClassRow {
                class: saved.class.required(row, class)?,
                number: saved.number.get(row),
            };
            let group = &mut self.units.columns_mut().households[unit.slot()];
            self.households.push(group, households);
        }
        Ok(())
    }

    fn add_saved_people(&mut self, saved: &SavedPeople, lists: &Lists) -> Result<(), BadValue> {
        let rows = saved.unit.len();
        let set = |row| {
            let (unit, statuses) = (saved.unit.get(row), saved.statuses.get(row));
            (unit, statuses, saved.bond.get(row))
        };
        if rows > 0 && lists.bands > MOST_BANDS {
            let message = "the ruleset has too many bands of age";
            return Err(saved.band.bad(0, message));
        }
        // Every set takes room for all the bands, so the sets are counted before any is added.
        let mut room = 0;
        for row in 0..rows {
            check_order(&saved.unit, row, |row| (set(row), saved.band.get(row)))?;
            if row == 0 || set(row) != set(row - 1) {
                room += lists.bands;
            }
            if room > MOST_BAND_ROWS {
                let message = "the rural units have too many sets of people";
                return Err(saved.unit.bad(row, message));
            }
        }
        let mut row = 0;
        while row < rows {
            let first = set(row);
            let unit = self.saved_unit(&saved.unit, row)?;
            let statuses = saved.statuses.statuses(row, &lists.statuses)?;
            let bond = saved.bond.position(row, "bond", lists.bonds, byte)?;
            let nobody = BandRow { female: 0, male: 0 };
            let mut bands = vec![nobody.clone(); lists.bands];
            while row < rows && set(row) == first {
                let band = saved.band.get(row);
                let Some(numbers) = bands.get_mut(usize::from(band)) else {
                    let message = format!("there is no band of age {band}");
                    return Err(saved.band.bad(row, message));
                };
                numbers.female = saved.female.get(row);
                numbers.male = saved.male.get(row);
                if *numbers == nobody {
                    return Err(saved.female.bad(row, "nobody is in the band"));
                }
                row += 1;
            }
            self.add_people(unit, statuses, bond, bands);
        }
        Ok(())
    }
}

/// Checks that a row is after the one before it, by `key`. An error is that of the row's value in
/// `column`, the first of the key.
fn check_order<K: Ord>(
    column: &Column<u64>,
    row: usize,
    key: impl Fn(usize) -> K,
) -> Result<(), BadValue> {
    if row > 0 && key(row) <= key(row - 1) {
        return Err(column.bad(row, "the row is not after the row before"));
    }
    Ok(())
}

/// The lengths of the lists of the ruleset in which the rows have positions.
struct Lists {
    kinds_of_land: usize,
    classes: usize,
    bonds: usize,
    /// The statuses of each dimension.
    statuses: [usize; MAX_DIMENSIONS],
    /// The bands of age.
    bands: usize,
}

impl Lists {
    fn of(ruleset: &Ruleset) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let land_use = mechanisms.production.land_use.as_ref();
        Self {
            kinds_of_land: land_use.map_or(0, |land_use| land_use.kinds.len()),
            classes: mechanisms.society.classes.len(),
            bonds: mechanisms.society.bonds.len(),
            statuses: status_counts(&mechanisms.society),
            bands: AgeBands::read(ruleset).starts().len(),
        }
    }

    /// The kind of land in a row of `column`.
    fn kind_of_land(&self, column: &Column<u16>, row: usize) -> Result<u8, BadValue> {
        let kind = column.position(row, "kind of land", self.kinds_of_land, byte)?;
        column.required(row, kind)
    }
}

/// The columns of the rural units.
struct SavedUnits {
    id: Column<u64>,
    feature: Column<u32>,
}

impl SavedUnits {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = UNITS;
        let mut section = reader.section(name, version)?;
        section.table(2)?;
        let saved = Self {
            id: section.named_column("rural-units.id")?,
            feature: section.named_column("rural-units.feature")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the land of the units.
struct SavedLand {
    unit: Column<u64>,
    kind: Column<u16>,
    area: Column<u64>,
}

impl SavedLand {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = LAND;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            unit: section.named_column("unit")?,
            kind: section.named_column("kind")?,
            area: section.named_column("area")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the households of the units.
struct SavedHouseholds {
    unit: Column<u64>,
    class: Column<u16>,
    number: Column<u32>,
}

impl SavedHouseholds {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = HOUSEHOLDS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            unit: section.named_column("unit")?,
            class: section.named_column("class")?,
            number: section.named_column("number")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the people of the units.
struct SavedPeople {
    unit: Column<u64>,
    statuses: Column<[u8; MAX_DIMENSIONS]>,
    bond: Column<u16>,
    band: Column<u8>,
    female: Column<u32>,
    male: Column<u32>,
}

impl SavedPeople {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = PEOPLE;
        let mut section = reader.section(name, version)?;
        section.table(6)?;
        let saved = Self {
            unit: section.named_column("unit")?,
            statuses: section.named_column("statuses")?,
            bond: section.named_column("bond")?,
            band: section.named_column("band")?,
            female: section.named_column("female")?,
            male: section.named_column("male")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests;
