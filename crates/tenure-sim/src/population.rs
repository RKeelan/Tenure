//! The households, their people and their homes.
//!
//! Households are rows of a [`KeyedTable`]. People are not: a household's members lie side by side
//! in [`GroupedRows`], so that a pass over households reads their people in order, and a person
//! moves between households without becoming another person. A person is addressed as a household
//! and a position in it, which changes whenever the household does. Whatever refers to a person
//! for longer than a step stores the person's identifier, and [`Population::address`] says where
//! they are now.
//!
//! The first person of a household is its head, whose status and occupation are the household's.
//! [`Population`] keeps this so through every change. It does not choose who heads a household
//! next, nor what becomes of a household's property. Those are rules of the simulation, and it
//! refuses a change that would leave either undecided.
//!
//! A dwelling is home to one household at most, and a household has one home at most. Each stores
//! the other, and [`Population::set_home`] changes both.

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU8;

use tenure_core::columns;
use tenure_core::layers::actors::Sex;
use tenure_core::layers::dwellings::Dwellings;
use tenure_core::ruleset::society::MAX_DIMENSIONS;
use tenure_core::table::{Handle, KeyedTable};

use crate::digest::Digest;
use crate::groups::{Group, GroupedRows};
use crate::id::{IdAllocator, Identified, Kind, RunId};

mod homes;
mod saved;

pub use homes::{Dwelling, DwellingColumns, DwellingId, DwellingRow};

/// The kind of the households' rows.
pub struct Household;

/// The kind of the people's rows.
pub struct Person;

impl Identified for Household {
    const KIND: Kind = Kind::Household;
}

impl Identified for Person {
    const KIND: Kind = Kind::Person;
}

/// A household's identifier.
pub type HouseholdId = RunId<Household>;

/// A person's identifier.
pub type PersonId = RunId<Person>;

/// What sort of household it is. Each number is a position in a list of the run's ruleset, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// An ordinary household, which has a class.
    Ordinary {
        /// Its class, among the ruleset's classes.
        class: u8,
        /// Its grade, among the grades of its class, if it has one.
        grade: Option<u8>,
    },
    /// A household whose members are not kin, such as a garrison, which has a kind and no class.
    Institution {
        /// Its kind, among the ruleset's kinds of institutional household.
        kind: u8,
    },
}

/// What a person is to the head of their household.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Relation {
    /// The head.
    Head = 0,
    /// The head's wife or husband.
    Spouse = 1,
    /// A child of the head.
    Child = 2,
    /// Any other of the head's kin.
    Kin = 3,
    /// One who is not kin, such as a servant, a slave or a member of a garrison.
    Dependant = 4,
}

/// A position in a list of the run's ruleset, from 0, for a list of which a person may have an
/// item or none. An `Option` of one takes a byte, which has room for a list of [`Position::MOST`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position(NonZeroU8);

impl Position {
    /// The most items that the list may have.
    pub const MOST: usize = 255;

    /// The position `at`, or `None` if it is not below [`MOST`](Position::MOST).
    #[must_use]
    pub fn new(at: usize) -> Option<Self> {
        let number = u8::try_from(at.checked_add(1)?).ok()?;
        NonZeroU8::new(number).map(Self)
    }

    /// The position as a number.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get() as usize - 1
    }

    /// The word that stands for a position, or for none, in a digest.
    pub(crate) fn word(position: Option<Self>) -> u64 {
        position.map_or(0, |position| position.0.get().into())
    }
}

columns! {
    /// A household.
    pub struct HouseholdRow in HouseholdColumns {
        /// Its class, or its kind if it is an institution.
        pub standing: Standing,
        /// Where its people are among the rows of people, the head first.
        pub people: Group,
        /// Its home, if it has one.
        pub home: Option<Handle<Dwelling>>,
    }
}

columns! {
    /// A person.
    pub struct PersonRow in PersonColumns {
        /// The day of birth, counted from the first day of the run, and so negative for a person
        /// older than the run.
        pub born: i32,
        /// The person's sex.
        pub sex: Sex,
        /// What the person is to the head of the household.
        pub relation: Relation,
        /// The person's status in each of the ruleset's dimensions of status, in the ruleset's
        /// order: its position among the statuses of the dimension, from 0. It is 0 in a dimension
        /// the ruleset does not have.
        pub statuses: [u8; MAX_DIMENSIONS],
        /// The person's occupation, among the ruleset's occupations, or `None` if they have none.
        pub occupation: Option<Position>,
        /// The bond or the term of hire by which the household keeps the person, or `None` if it
        /// keeps them by neither. It is a position in one list, which is the ruleset's bonds and
        /// then its terms of hire.
        pub kept_by: Option<Position>,
    }
}

impl PersonRow {
    /// The person's age on the day `day` of the run, in full years of 365 and a quarter days
    /// counted from the day after the birth. It is 0 for one who is not yet born.
    #[must_use]
    pub fn age_on(&self, day: u32) -> u32 {
        let lived = i64::from(day) - i64::from(self.born) - 1;
        // The years `age` take the days `age * 1461 / 4`, rounded down.
        u32::try_from((lived.max(0) * 4 + 3) / 1461).unwrap_or(u32::MAX)
    }
}

/// Where a person is, until the household next changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersonAddress {
    /// The person's household.
    pub household: Handle<Household>,
    /// The person's position in it. The head's is 0.
    pub position: usize,
}

/// Why a change to the population was refused. The population is then unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopulationError {
    /// The household has ended.
    NoHousehold,
    /// The person is dead or has left.
    NoPerson,
    /// The first person of a household is its head, and nobody else is.
    HeadComesFirst,
    /// The person heads a household with others in it, who need another head first.
    HeadOfOthers,
    /// The person is already in the household.
    AlreadyThere,
    /// The household still has people.
    HasPeople,
    /// There is no such dwelling.
    NoDwelling,
    /// The dwelling is another household's home.
    Occupied,
}

impl fmt::Display for PopulationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoHousehold => "the household has ended",
            Self::NoPerson => "the person is dead or has left",
            Self::HeadComesFirst => "the first person of a household is its head, and nobody else",
            Self::HeadOfOthers => "the person heads a household with others in it",
            Self::AlreadyThere => "the person is already in the household",
            Self::HasPeople => "the household still has people",
            Self::NoDwelling => "there is no such dwelling",
            Self::Occupied => "the dwelling is another household's home",
        })
    }
}

impl std::error::Error for PopulationError {}

/// The households, their people and the dwellings, with the identifiers of each.
#[derive(Default)]
pub struct Population {
    households: KeyedTable<Household, HouseholdId, HouseholdColumns>,
    people: GroupedRows<(Vec<PersonId>, PersonColumns)>,
    addresses: BTreeMap<PersonId, PersonAddress>,
    dwellings: KeyedTable<Dwelling, DwellingId, DwellingColumns>,
    household_ids: IdAllocator<Household>,
    person_ids: IdAllocator<Person>,
    dwelling_ids: IdAllocator<Dwelling>,
}

impl Population {
    /// Adds a household with nobody in it yet and no home.
    pub fn add_household(&mut self, standing: Standing) -> Handle<Household> {
        let row = HouseholdRow {
            standing,
            people: Group::default(),
            home: None,
        };
        self.households
            .insert(self.household_ids.next_id(), row)
            .expect("an allocator never gives an identifier twice")
    }

    /// Ends a household, which leaves its home empty, and returns its identifier.
    ///
    /// # Errors
    ///
    /// If the household has already ended, or still has people.
    pub fn remove_household(
        &mut self,
        household: Handle<Household>,
    ) -> Result<HouseholdId, PopulationError> {
        if !self.group(household)?.is_empty() {
            return Err(PopulationError::HasPeople);
        }
        self.set_home(household, None)?;
        self.households
            .remove(household)
            .ok_or(PopulationError::NoHousehold)
    }

    /// Adds a person to a household.
    ///
    /// # Errors
    ///
    /// If the household has ended, or if `person` is its head and it has people, or is not its
    /// head and it has none.
    pub fn add_person(
        &mut self,
        household: Handle<Household>,
        person: PersonRow,
    ) -> Result<PersonId, PopulationError> {
        self.check_joins(household, person.relation)?;
        let id = self.person_ids.next_id();
        self.join(household, id, person);
        Ok(id)
    }

    /// Removes a person who dies or leaves the city, and returns what was known of them.
    ///
    /// # Errors
    ///
    /// If the person is already gone, or heads a household with others in it.
    pub fn remove_person(&mut self, person: PersonId) -> Result<PersonRow, PopulationError> {
        let address = self.check_leaves(person)?;
        Ok(self.leave(person, address))
    }

    /// Moves a person to another household, in which they are `relation` to the head. The person
    /// keeps their identifier. A household splits when some of its people move to a new one.
    ///
    /// # Errors
    ///
    /// If the person is gone, heads a household with others in it or is already in `household`,
    /// or as [`add_person`](Population::add_person) refuses.
    pub fn move_person(
        &mut self,
        person: PersonId,
        household: Handle<Household>,
        relation: Relation,
    ) -> Result<(), PopulationError> {
        let address = self.check_leaves(person)?;
        if address.household == household {
            return Err(PopulationError::AlreadyThere);
        }
        self.check_joins(household, relation)?;
        let row = self.leave(person, address);
        self.join(household, person, PersonRow { relation, ..row });
        Ok(())
    }

    /// Makes a person the head of their household. The former head stays in it and becomes
    /// `former` to the new one. What the others are to the head is left as it was, for the caller
    /// to correct with [`set_relation`](Population::set_relation). Nothing changes if the person
    /// is the head already.
    ///
    /// # Errors
    ///
    /// If the person is gone, or `former` is [`Relation::Head`].
    pub fn make_head(&mut self, person: PersonId, former: Relation) -> Result<(), PopulationError> {
        let address = self.address(person).ok_or(PopulationError::NoPerson)?;
        if former == Relation::Head {
            return Err(PopulationError::HeadComesFirst);
        }
        if address.position == 0 {
            return Ok(());
        }
        let group = self.group(address.household)?;
        self.people.swap(group, 0, address.position);
        let first = group.slots().start;
        let (ids, columns) = self.people.columns_mut();
        columns.relation[first] = Relation::Head;
        columns.relation[first + address.position] = former;
        let former_head = ids[first + address.position];
        self.set_position(person, 0);
        self.set_position(former_head, address.position);
        Ok(())
    }

    /// Changes what a person is to the head of their household, as when another person has become
    /// the head.
    ///
    /// # Errors
    ///
    /// If the person is gone or is the head, or `relation` is [`Relation::Head`], which only
    /// [`make_head`](Population::make_head) gives.
    pub fn set_relation(
        &mut self,
        person: PersonId,
        relation: Relation,
    ) -> Result<(), PopulationError> {
        let address = self.address(person).ok_or(PopulationError::NoPerson)?;
        if address.position == 0 || relation == Relation::Head {
            return Err(PopulationError::HeadComesFirst);
        }
        let slot = self.group(address.household)?.slots().start + address.position;
        self.people.columns_mut().1.relation[slot] = relation;
        Ok(())
    }

    /// Gives a person an occupation, or none.
    ///
    /// # Errors
    ///
    /// If the person is gone.
    pub fn set_occupation(
        &mut self,
        person: PersonId,
        occupation: Option<Position>,
    ) -> Result<(), PopulationError> {
        let address = self.address(person).ok_or(PopulationError::NoPerson)?;
        let slot = self.group(address.household)?.slots().start + address.position;
        self.people.columns_mut().1.occupation[slot] = occupation;
        Ok(())
    }

    /// Where a person is now, or `None` if they are gone.
    #[must_use]
    pub fn address(&self, person: PersonId) -> Option<PersonAddress> {
        self.addresses.get(&person).copied()
    }

    /// The household in which a person lives, or `None` if they are gone.
    #[must_use]
    pub fn household_of(&self, person: PersonId) -> Option<HouseholdId> {
        let household = self.address(person)?.household;
        self.households.id(household).copied()
    }

    /// What is known of a person, or `None` if they are gone.
    #[must_use]
    pub fn person(&self, person: PersonId) -> Option<PersonRow> {
        let address = self.address(person)?;
        let group = self.group(address.household).ok()?;
        self.people.get(group, address.position).map(|(_, row)| row)
    }

    /// The people of a household, the head first. There are none if it has ended.
    ///
    /// The order of the others depends on the changes the household has been through. A rule that
    /// chooses among them chooses by identifier or by a random draw keyed by it, never by position.
    pub fn members(
        &self,
        household: Handle<Household>,
    ) -> impl Iterator<Item = (PersonId, PersonRow)> {
        let group = self.group(household).unwrap_or_default();
        (0..group.len()).filter_map(move |position| self.people.get(group, position))
    }

    /// The table of households.
    #[must_use]
    pub fn households(&self) -> &KeyedTable<Household, HouseholdId, HouseholdColumns> {
        &self.households
    }

    /// The number of people.
    #[must_use]
    pub fn person_count(&self) -> usize {
        self.addresses.len()
    }

    /// How many identifiers have been given of each kind of row that is here.
    pub(crate) fn identifiers_given(&self) -> [(Kind, u64); 3] {
        [
            self.household_ids.tally(),
            self.person_ids.tally(),
            self.dwelling_ids.tally(),
        ]
    }

    /// Adds every household, person and dwelling to `digest`, and how many identifiers each has
    /// been given. `features` are the dwellings of the city document that the run started from,
    /// whose identifiers stand for them.
    pub fn add_to_digest(&self, features: &Dwellings, digest: &mut Digest) {
        self.add_dwellings_to_digest(features, digest);
        digest.add(
            "households.identifiers-given",
            0,
            self.household_ids.given(),
        );
        digest.add("people.identifiers-given", 0, self.person_ids.given());
        for (id, household) in self.households.index().iter() {
            let id = id.get();
            digest.add("households.id", id, id);
            let standing = self.households.table().columns().standing[household.slot()];
            match standing {
                Standing::Ordinary { class, grade } => {
                    digest.add("households.class", id, u64::from(class) + 1);
                    let grade = grade.map_or(0, |grade| u64::from(grade) + 1);
                    digest.add("households.grade", id, grade);
                }
                Standing::Institution { kind } => {
                    digest.add("households.institution", id, u64::from(kind) + 1);
                }
            }
            for (person, row) in self.members(household) {
                let person = person.get();
                digest.add("people.id", person, person);
                digest.add("people.household", person, id);
                digest.add("people.born", person, i64::from(row.born).cast_unsigned());
                digest.add("people.sex", person, u64::from(row.sex == Sex::Male));
                digest.add("people.relation", person, row.relation as u64);
                let mut statuses = [0; 8];
                statuses[..MAX_DIMENSIONS].copy_from_slice(&row.statuses);
                digest.add("people.statuses", person, u64::from_le_bytes(statuses));
                let occupation = Position::word(row.occupation);
                digest.add("people.occupation", person, occupation);
                digest.add("people.kept-by", person, Position::word(row.kept_by));
            }
        }
    }

    /// Where the people of a household are.
    fn group(&self, household: Handle<Household>) -> Result<Group, PopulationError> {
        let table = self.households.table();
        table
            .contains(household)
            .then(|| table.columns().people[household.slot()])
            .ok_or(PopulationError::NoHousehold)
    }

    /// Checks that a person who is `relation` to the head can join a household.
    fn check_joins(
        &self,
        household: Handle<Household>,
        relation: Relation,
    ) -> Result<(), PopulationError> {
        if self.group(household)?.is_empty() != (relation == Relation::Head) {
            return Err(PopulationError::HeadComesFirst);
        }
        Ok(())
    }

    /// Checks that a person can leave their household, and returns where they are.
    fn check_leaves(&self, person: PersonId) -> Result<PersonAddress, PopulationError> {
        let address = self.address(person).ok_or(PopulationError::NoPerson)?;
        if address.position == 0 && self.group(address.household)?.len() > 1 {
            return Err(PopulationError::HeadOfOthers);
        }
        Ok(address)
    }

    /// Puts a person last in a household.
    fn join(&mut self, household: Handle<Household>, person: PersonId, row: PersonRow) {
        let group = &mut self.households.columns_mut().people[household.slot()];
        let position = group.len();
        self.people.push(group, (person, row));
        self.addresses.insert(
            person,
            PersonAddress {
                household,
                position,
            },
        );
    }

    /// Takes a person out of a household. The last of its people takes their position.
    fn leave(&mut self, person: PersonId, address: PersonAddress) -> PersonRow {
        let group = &mut self.households.columns_mut().people[address.household.slot()];
        let (_, row) = self.people.swap_remove(group, address.position);
        let moved = self.people.get(*group, address.position);
        self.addresses.remove(&person);
        if let Some((moved, _)) = moved {
            self.set_position(moved, address.position);
        }
        row
    }

    fn set_position(&mut self, person: PersonId, position: usize) {
        self.addresses
            .get_mut(&person)
            .expect("everyone in a household has an address")
            .position = position;
    }
}

#[cfg(test)]
mod tests;
