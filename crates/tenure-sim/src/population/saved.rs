//! The households, dwellings and people in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::iter;

use tenure_core::layers::actors::Sex;
use tenure_core::layers::dwellings::Dwellings;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::society::MAX_DIMENSIONS;
use tenure_core::table::{Handle, KeyedTable};

use super::{
    Dwelling, DwellingColumns, DwellingRow, Group, Household, HouseholdColumns, HouseholdRow,
    PersonColumns, PersonId, PersonRow, Population, Position, Relation, Standing,
};
use crate::groups::GroupedRows;
use crate::snapshot::{
    BadValue, Column, FeatureValues, Identifiers, Reader, SnapshotError, Writer, byte,
    features_in_order, position_value, row_count,
};

/// The names and the versions of the sections.
const HOUSEHOLDS: (&str, u32) = ("households", 1);
const DWELLINGS: (&str, u32) = ("dwellings", 1);
const PEOPLE: (&str, u32) = ("people", 1);

impl Population {
    /// Writes the households, the dwellings and the people. `features` are the dwellings of the
    /// run's place.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If a dwelling is one that `features` does not have.
    pub fn save<W: Write>(&self, features: &Dwellings, writer: &mut Writer<W>) -> io::Result<()> {
        // Every field and every column is named here and below, so that a new one cannot be left
        // out unseen.
        let Self {
            households: _,
            people: _,
            // Loading works them out from where it puts the people.
            addresses: _,
            dwellings: _,
            // They are in the section of identifiers.
            household_ids: _,
            person_ids: _,
            dwelling_ids: _,
        } = self;
        self.save_households(writer)?;
        self.save_dwellings(features, writer)?;
        self.save_people(writer)
    }

    /// Reads what [`save`](Population::save) wrote. The other arguments are what the snapshot gave
    /// before: `identifiers`, the ruleset, and the dwellings of the place as `features`.
    ///
    /// # Errors
    ///
    /// If the next sections are others or are damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        identifiers: &Identifiers,
        ruleset: &Ruleset,
        features: &Dwellings,
    ) -> Result<Self, SnapshotError> {
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut population = Self {
            // The tables are filled below, and the addresses with the people.
            households: KeyedTable::default(),
            people: GroupedRows::default(),
            addresses: BTreeMap::new(),
            dwellings: KeyedTable::default(),
            household_ids: identifiers.allocator(),
            person_ids: identifiers.allocator(),
            dwelling_ids: identifiers.allocator(),
        };
        let households = SavedHouseholds::read(reader)?;
        let added = population.add_saved_households(&households, ruleset);
        added.map_err(|bad| reader.bad_value(HOUSEHOLDS.0, bad))?;
        let dwellings = SavedDwellings::read(reader)?;
        let added = population.add_saved_dwellings(&dwellings, features);
        added.map_err(|bad| reader.bad_value(DWELLINGS.0, bad))?;
        let people = SavedPeople::read(reader)?;
        let added = population.add_saved_people(&people, ruleset);
        added.map_err(|bad| reader.bad_value(PEOPLE.0, bad))?;
        Ok(population)
    }

    /// The household that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved_household(
        &self,
        column: &Column<u64>,
        row: usize,
    ) -> Result<Option<Handle<Household>>, BadValue> {
        column.reference(row, &self.household_ids, &self.households)
    }

    /// The dwelling that the value in a row of `column` refers to, or `None` if it is 0.
    pub(crate) fn saved_dwelling(
        &self,
        column: &Column<u64>,
        row: usize,
    ) -> Result<Option<Handle<Dwelling>>, BadValue> {
        column.reference(row, &self.dwelling_ids, &self.dwellings)
    }

    /// The people whose identifiers a table has as its key, in ascending order.
    pub(crate) fn saved_people(&self, column: &Column<u64>) -> Result<Vec<PersonId>, BadValue> {
        let people = column.identifiers(&self.person_ids)?;
        for (row, person) in people.iter().enumerate() {
            if !self.addresses.contains_key(person) {
                return Err(column.bad(row, "there is no row with the identifier"));
            }
        }
        Ok(people)
    }

    fn save_households<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let HouseholdColumns {
            standing,
            // The people name their household.
            people: _,
            // The dwelling names the household whose home it is.
            home: _,
        } = self.households.table().columns();
        let rows = || self.households.index().iter();
        let standings = || rows().map(move |(_, household)| standing[household.slot()]);
        let (name, version) = HOUSEHOLDS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 4)?;
        section.column("households.id", rows().map(|(id, _)| id.get()))?;
        let classes = standings().map(|standing| match standing {
            Standing::Ordinary { class, .. } => Some(class.into()),
            Standing::Institution { .. } => None,
        });
        section.column("households.class", classes.map(position_value))?;
        let grades = standings().map(|standing| match standing {
            Standing::Ordinary { grade, .. } => grade.map(usize::from),
            Standing::Institution { .. } => None,
        });
        section.column("households.grade", grades.map(position_value))?;
        let kinds = standings().map(|standing| match standing {
            Standing::Ordinary { .. } => None,
            Standing::Institution { kind } => Some(kind.into()),
        });
        section.column("households.institution", kinds.map(position_value))?;
        section.finish()
    }

    fn save_dwellings<W: Write>(
        &self,
        features: &Dwellings,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        let DwellingColumns { feature, household } = self.dwellings.table().columns();
        let features = FeatureValues::new(features);
        let rows = || self.dwellings.index().iter();
        let (name, version) = DWELLINGS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 3)?;
        section.column("dwellings.id", rows().map(|(id, _)| id.get()))?;
        let values = rows().map(|(_, dwelling)| features.of(feature[dwelling.slot()]));
        section.column("dwellings.feature", values)?;
        let residents = rows().map(|(_, dwelling)| {
            household[dwelling.slot()].map_or(0, |household| {
                let id = self.households.id(household);
                id.expect("a household that ends leaves its home").get()
            })
        });
        section.column("dwellings.household", residents)?;
        section.finish()
    }

    fn save_people<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let (ids, columns) = self.people.columns();
        let PersonColumns {
            born,
            sex,
            relation,
            statuses,
            occupation,
            kept_by,
        } = columns;
        let groups = &self.households.table().columns().people;
        let households = || {
            let households = self.households.index().iter();
            households.map(move |(id, household)| (id.get(), groups[household.slot()]))
        };
        let mut slots = Vec::with_capacity(self.person_count());
        for (_, group) in households() {
            let head = slots.len();
            slots.extend(group.slots());
            if let Some(others) = slots.get_mut(head + 1..) {
                others.sort_unstable_by_key(|&slot| ids[slot]);
            }
        }
        let slots = || slots.iter().copied();
        let (name, version) = PEOPLE;
        let mut section = writer.section(name, version)?;
        section.table(row_count(slots().len()), 8)?;
        section.column("people.id", slots().map(|slot| ids[slot].get()))?;
        let owners = households().flat_map(|(id, group)| iter::repeat_n(id, group.len()));
        section.column("people.household", owners)?;
        section.column("people.born", slots().map(|slot| born[slot]))?;
        let sexes = slots().map(|slot| u8::from(sex[slot] == Sex::Male));
        section.column("people.sex", sexes)?;
        let relations = slots().map(|slot| relation[slot] as u8);
        section.column("people.relation", relations)?;
        section.column("people.statuses", slots().map(|slot| statuses[slot]))?;
        let value = |position: Option<Position>| position_value(position.map(Position::get));
        let occupations = slots().map(|slot| value(occupation[slot]));
        section.column("people.occupation", occupations)?;
        let kept_by = slots().map(|slot| value(kept_by[slot]));
        section.column("people.kept-by", kept_by)?;
        section.finish()
    }

    fn add_saved_households(
        &mut self,
        saved: &SavedHouseholds,
        ruleset: &Ruleset,
    ) -> Result<(), BadValue> {
        let mechanisms = &ruleset.mechanisms;
        let classes = mechanisms.society.classes.iter();
        let grades: Vec<usize> = classes.map(|class| class.grades.len()).collect();
        let kinds = mechanisms.work.institutional_households.len();
        let ids = saved.id.identifiers(&self.household_ids)?;
        for (row, id) in ids.into_iter().enumerate() {
            let household = HouseholdRow {
                standing: saved.standing(row, &grades, kinds)?,
                people: Group::default(),
                home: None,
            };
            let added = self.households.insert(id, household);
            added.expect("no identifier is there twice");
        }
        Ok(())
    }

    fn add_saved_dwellings(
        &mut self,
        saved: &SavedDwellings,
        features: &Dwellings,
    ) -> Result<(), BadValue> {
        let features = features_in_order(features);
        let ids = saved.id.identifiers(&self.dwelling_ids)?;
        for (row, id) in ids.into_iter().enumerate() {
            let feature = saved.feature.feature(row, &features)?;
            let resident = &saved.household;
            let household = self.saved_household(resident, row)?;
            let dwelling = DwellingRow {
                feature: saved.feature.required(row, feature)?,
                household,
            };
            let added = self.dwellings.insert(id, dwelling);
            let dwelling = added.expect("no identifier is there twice");
            if let Some(household) = household {
                let home = &mut self.households.columns_mut().home[household.slot()];
                if home.replace(dwelling).is_some() {
                    return Err(resident.bad(row, "the household has another home"));
                }
            }
        }
        Ok(())
    }

    fn add_saved_people(&mut self, saved: &SavedPeople, ruleset: &Ruleset) -> Result<(), BadValue> {
        let lists = Lists::of(ruleset);
        for row in 0..saved.id.len() {
            // A household's people are together, since the rows are in the order of households.
            let owners = &saved.household;
            let owner = |row| owners.get(row);
            if row > 0 && owner(row) < owner(row - 1) {
                return Err(owners.bad(row, "the household is before that of the row before"));
            }
            let first = row == 0 || owner(row) != owner(row - 1);
            let household = self.saved_household(owners, row)?;
            let household = owners.required(row, household)?;

            let person = saved.person(row, &lists)?;
            if first != (person.relation == Relation::Head) {
                let message = "the first person of a household is its head, and nobody else is";
                return Err(saved.relation.bad(row, message));
            }
            let id = saved.id.identifier(row, &self.person_ids)?;
            // The row before is the head's if it is the first of the household.
            let after_head = !first && saved.relation.get(row - 1) == Relation::Head as u8;
            if !first && !after_head && saved.id.get(row) <= saved.id.get(row - 1) {
                let message = "the identifier is not after that of the row before";
                return Err(saved.id.bad(row, message));
            }
            if self.addresses.contains_key(&id) {
                return Err(saved.id.bad(row, "the person is there twice"));
            }
            self.join(household, id, person);
        }
        Ok(())
    }
}

/// The columns of the households.
struct SavedHouseholds {
    id: Column<u64>,
    class: Column<u16>,
    grade: Column<u16>,
    institution: Column<u16>,
}

impl SavedHouseholds {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = HOUSEHOLDS;
        let mut section = reader.section(name, version)?;
        section.table(4)?;
        let saved = Self {
            id: section.named_column("households.id")?,
            class: section.named_column("households.class")?,
            grade: section.named_column("households.grade")?,
            institution: section.named_column("households.institution")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// The standing in a row. `grades` has the number of grades of each class, and `kinds` is the
    /// number of kinds of institutional household.
    fn standing(&self, row: usize, grades: &[usize], kinds: usize) -> Result<Standing, BadValue> {
        let class = self.class.position(row, "class", grades.len(), byte)?;
        let what = "kind of institutional household";
        let kind = self.institution.position(row, what, kinds, byte)?;
        match (class, kind) {
            (Some(class), None) => {
                let count = grades[usize::from(class)];
                let grade = self.grade.position(row, "grade", count, byte)?;
                Ok(Standing::Ordinary { class, grade })
            }
            (None, Some(kind)) if self.grade.get(row) == 0 => Ok(Standing::Institution { kind }),
            (None, Some(_)) => {
                let message = "an institutional household has no grade";
                Err(self.grade.bad(row, message))
            }
            (Some(_), Some(_)) | (None, None) => {
                let message = "a household has either a class or a kind of institutional household";
                Err(self.class.bad(row, message))
            }
        }
    }
}

/// The columns of the dwellings.
struct SavedDwellings {
    id: Column<u64>,
    feature: Column<u32>,
    household: Column<u64>,
}

impl SavedDwellings {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = DWELLINGS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            id: section.named_column("dwellings.id")?,
            feature: section.named_column("dwellings.feature")?,
            household: section.named_column("dwellings.household")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the people.
struct SavedPeople {
    id: Column<u64>,
    household: Column<u64>,
    born: Column<i32>,
    sex: Column<u8>,
    relation: Column<u8>,
    statuses: Column<[u8; MAX_DIMENSIONS]>,
    occupation: Column<u16>,
    kept_by: Column<u16>,
}

impl SavedPeople {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = PEOPLE;
        let mut section = reader.section(name, version)?;
        section.table(8)?;
        let saved = Self {
            id: section.named_column("people.id")?,
            household: section.named_column("people.household")?,
            born: section.named_column("people.born")?,
            sex: section.named_column("people.sex")?,
            relation: section.named_column("people.relation")?,
            statuses: section.named_column("people.statuses")?,
            occupation: section.named_column("people.occupation")?,
            kept_by: section.named_column("people.kept-by")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// What a row says of its person.
    fn person(&self, row: usize, lists: &Lists) -> Result<PersonRow, BadValue> {
        let sex = match self.sex.get(row) {
            0 => Sex::Female,
            1 => Sex::Male,
            _ => return Err(self.sex.bad(row, "a sex is 0 or 1")),
        };
        let relation = match self.relation.get(row) {
            0 => Relation::Head,
            1 => Relation::Spouse,
            2 => Relation::Child,
            3 => Relation::Kin,
            4 => Relation::Dependant,
            _ => return Err(self.relation.bad(row, "a relation is from 0 to 4")),
        };
        let statuses = self.statuses.get(row);
        for (at, (&status, count)) in statuses.iter().zip(lists.statuses).enumerate() {
            if usize::from(status) >= count {
                let message = format!("there is no status {status} in dimension {at}");
                return Err(self.statuses.bad(row, message));
            }
        }
        let occupations = lists.occupations;
        let kept_by = lists.kept_by;
        Ok(PersonRow {
            born: self.born.get(row),
            sex,
            relation,
            statuses,
            occupation: self
                .occupation
                .position(row, "occupation", occupations, Position::new)?,
            kept_by: self
                .kept_by
                .position(row, "bond or term of hire", kept_by, Position::new)?,
        })
    }
}

/// The lengths of the lists of the ruleset in which a person has positions.
struct Lists {
    /// The statuses of each dimension. A dimension that the ruleset does not have counts as one
    /// with a single status, since everybody has 0 in it.
    statuses: [usize; MAX_DIMENSIONS],
    occupations: usize,
    /// The bonds and the terms of hire together.
    kept_by: usize,
}

impl Lists {
    fn of(ruleset: &Ruleset) -> Self {
        let (society, work) = (&ruleset.mechanisms.society, &ruleset.mechanisms.work);
        let mut statuses = [1; MAX_DIMENSIONS];
        for (count, dimension) in statuses.iter_mut().zip(&society.dimensions) {
            let declared = society.statuses.iter();
            let held = declared.filter(|status| status.dimension == dimension.id);
            *count = held.count();
        }
        Self {
            statuses,
            occupations: work.occupations.len(),
            kept_by: society.bonds.len() + work.terms_of_hire.len(),
        }
    }
}

#[cfg(test)]
mod tests;
