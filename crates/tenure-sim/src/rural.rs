//! The rural units: the areas of land in each, by kind, who holds them, and the households and
//! people who live there.
//!
//! A rural unit is one of the city document's. A holding of land in it stands for several holdings
//! of one kind of land, tenure and superior, with their number and their area together. Its holder
//! is a household or an actor, or the unit's households of one class, which have no rows of their
//! own as the city's do.
//!
//! The whole of a rural unit is held by one of the [`Holdings`], as a lord holds a manor.
//!
//! The households of a rural unit are counted by class, and its people by status, sex and
//! [band of age](AgeBands).

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::columns;
use tenure_core::layers::region;
use tenure_core::random::text_key;
use tenure_core::ruleset::society::MAX_DIMENSIONS;
use tenure_core::table::{Handle, KeyedTable};

use crate::actors::Actors;
use crate::digest::{Digest, list_word};
use crate::groups::{Group, GroupedRows};
use crate::holdings::{Holder, Holding, Holdings, Object};
use crate::id::{IdAllocator, Identified, Kind, RunId};
use crate::population::{Household, Population};

mod ages;
pub(crate) mod crops;
pub(crate) mod eating;
pub mod needs;
pub(crate) mod produce;
mod saved;
pub(crate) mod sites;

pub use ages::AgeBands;

/// The most [bands of age](AgeBands) that a run can have.
pub const MOST_BANDS: usize = 128;

/// The most rows of [`BandRow`] that a run can have when it starts or in a snapshot. That is the
/// number of its rows of [`PeopleRow`] times its bands of age.
pub const MOST_BAND_ROWS: usize = 1 << 25;

/// The kind of the rural units' rows.
pub struct RuralUnit;

/// The kind of the rows of holdings of land.
pub struct LandHolding;

impl Identified for RuralUnit {
    const KIND: Kind = Kind::RuralUnit;
}

impl Identified for LandHolding {
    const KIND: Kind = Kind::LandHolding;
}

/// A rural unit's identifier.
pub type RuralUnitId = RunId<RuralUnit>;

/// The identifier of a holding of land.
pub type LandHoldingId = RunId<LandHolding>;

columns! {
    /// A rural unit.
    pub struct RuralUnitRow in RuralUnitColumns {
        /// The rural unit of the city document that it is.
        pub feature: Handle<region::RuralUnit>,
        /// Where its land is among the rows that [`RuralUnits::land_of`] lists.
        pub land: Group,
        /// Where its holdings are among the rows that [`RuralUnits::holdings_of`] lists.
        pub holdings: Group,
        /// Where its households are among the rows that [`RuralUnits::households_of`] lists.
        pub households: Group,
        /// Where its people are among the rows that [`RuralUnits::people_of`] lists.
        pub people: Group,
    }
}

columns! {
    /// The land of one kind in a rural unit.
    pub struct LandRow in LandColumns {
        /// The kind of land, as a position among the ruleset's kinds, from 0.
        pub kind: u8,
        /// The area, in square metres.
        pub area: u64,
    }
}

/// What a holding of land is held of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandSuperior {
    /// A holding of something other than an area of land, such as the whole of the rural unit.
    Holding(Handle<Holding>),
    /// Another holding of land.
    Land(LandHoldingId),
}

/// Who holds a holding of land.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandHolder {
    /// A household of the city, or an actor.
    One(Holder),
    /// Households of the rural unit, of the class at this position among the ruleset's, from 0.
    Class(u8),
}

columns! {
    /// Holdings of one kind of land in a rural unit, on one tenure and of one superior.
    pub struct LandHoldingRow in LandHoldingColumns {
        /// The kind of land, as a position among the ruleset's kinds, from 0.
        pub kind: u8,
        /// The tenure, as a position among the ruleset's tenures, from 0.
        pub tenure: u8,
        /// What the holdings are held of, or `None` if it is nobody.
        pub superior: Option<LandSuperior>,
        /// Who holds them, or `None` if nobody does.
        pub holder: Option<LandHolder>,
        /// The number of holdings.
        pub number: u32,
        /// The area of them all, in square metres.
        pub area: u32,
    }
}

columns! {
    /// The households of one class in a rural unit.
    pub struct ClassRow in ClassColumns {
        /// The class, as a position among the ruleset's classes, from 0.
        pub class: u8,
        /// The number of households.
        pub number: u32,
    }
}

columns! {
    /// The people of a rural unit who are alike in status, and who all live in households or are
    /// all under one bond.
    pub struct PeopleRow in PeopleColumns {
        /// Their status in each of the ruleset's dimensions of status, as a
        /// [person's](crate::population::PersonRow) is held.
        pub statuses: [u8; MAX_DIMENSIONS],
        /// The bond of those who live in no household of the unit, as a position among the
        /// ruleset's bonds, from 0. It is `None` for the people of the unit's households.
        pub bond: Option<u8>,
        /// Where their numbers are among the rows that [`RuralUnits::bands_of`] lists.
        pub bands: Group,
    }
}

columns! {
    /// The number of people in one of the [`AgeBands`].
    pub struct BandRow in BandColumns {
        /// The number of women and girls.
        pub female: u32,
        /// The number of men and boys.
        pub male: u32,
    }
}

/// Land of one kind that the people of a rural unit work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkedLand {
    /// The kind of land, as a position among the ruleset's kinds, from 0.
    pub kind: u8,
    /// The tenure on which it is held, as a position among the ruleset's tenures, or `None` if it
    /// is in no holding.
    pub tenure: Option<u8>,
    /// The area, in square metres.
    pub area: u64,
}

/// The rural units of the city document that are held whole, by anybody or by nobody in particular.
fn held_whole(holdings: &Holdings) -> BTreeSet<Handle<region::RuralUnit>> {
    let table = holdings.holdings().table();
    let objects = table.iter().filter_map(|holding| table.get(holding));
    let units = objects.filter_map(|holding| match holding.object {
        Object::RuralUnit(unit) => Some(unit),
        Object::Parcel(_) | Object::Dwelling(_) => None,
    });
    units.collect()
}

/// The household of the city that holds a holding of land, if one does.
fn city_household(holding: &LandHoldingRow) -> Option<Handle<Household>> {
    match holding.holder {
        Some(LandHolder::One(Holder::Household(household))) => Some(household),
        _ => None,
    }
}

/// The rural units with their land, its holdings, and their households and people, and the
/// identifiers of units and holdings.
#[derive(Default)]
pub struct RuralUnits {
    units: KeyedTable<RuralUnit, RuralUnitId, RuralUnitColumns>,
    land: GroupedRows<LandColumns>,
    holdings: GroupedRows<(Vec<LandHoldingId>, LandHoldingColumns)>,
    households: GroupedRows<ClassColumns>,
    people: GroupedRows<PeopleColumns>,
    bands: GroupedRows<BandColumns>,
    unit_ids: IdAllocator<RuralUnit>,
    holding_ids: IdAllocator<LandHolding>,
}

impl RuralUnits {
    /// Adds a rural unit of the city document with its land, each kind of it once, and no
    /// holding of that, households or people yet.
    pub fn add(
        &mut self,
        feature: Handle<region::RuralUnit>,
        land: Vec<LandRow>,
    ) -> Handle<RuralUnit> {
        let mut group = Group::default();
        self.land.extend(&mut group, land);
        let row = RuralUnitRow {
            feature,
            land: group,
            holdings: Group::default(),
            households: Group::default(),
            people: Group::default(),
        };
        self.units
            .insert(self.unit_ids.next_id(), row)
            .expect("an allocator never gives an identifier twice")
    }

    /// Adds holdings of land in a rural unit, after those that it has, and returns their
    /// identifiers.
    ///
    /// # Panics
    ///
    /// If there is no such rural unit.
    pub fn add_holdings(
        &mut self,
        unit: Handle<RuralUnit>,
        holdings: Vec<LandHoldingRow>,
    ) -> Vec<LandHoldingId> {
        self.check(unit);
        let holdings = holdings.into_iter();
        let holdings: Vec<_> = holdings
            .map(|holding| (self.holding_ids.next_id(), holding))
            .collect();
        let ids = holdings.iter().map(|&(id, _)| id).collect();
        let group = &mut self.units.columns_mut().holdings[unit.slot()];
        self.holdings.extend(group, holdings);
        ids
    }

    /// Adds households to a rural unit, those of each class once and of a class that has none there
    /// yet.
    ///
    /// # Panics
    ///
    /// If there is no such rural unit.
    pub fn add_households(&mut self, unit: Handle<RuralUnit>, households: Vec<ClassRow>) {
        self.check(unit);
        let group = &mut self.units.columns_mut().households[unit.slot()];
        self.households.extend(group, households);
    }

    /// Adds people to a rural unit, who have statuses or a bond that none of its people have
    /// together yet. `bands` gives the number in each of the [`AgeBands`], in order.
    ///
    /// # Panics
    ///
    /// If there is no such rural unit.
    pub fn add_people(
        &mut self,
        unit: Handle<RuralUnit>,
        statuses: [u8; MAX_DIMENSIONS],
        bond: Option<u8>,
        bands: Vec<BandRow>,
    ) {
        self.check(unit);
        let mut group = Group::default();
        self.bands.extend(&mut group, bands);
        let row = PeopleRow {
            statuses,
            bond,
            bands: group,
        };
        let people = &mut self.units.columns_mut().people[unit.slot()];
        self.people.push(people, row);
    }

    /// Makes the holding at `position` among a rural unit's held of `superior`.
    ///
    /// # Panics
    ///
    /// If there is no such holding, or it would be held of itself.
    pub fn set_superior(
        &mut self,
        unit: Handle<RuralUnit>,
        position: usize,
        superior: LandSuperior,
    ) {
        let group = self.group(unit);
        assert!(position < group.len(), "there is no such holding of land");
        let (ids, columns) = self.holdings.columns_mut();
        let slot = group.slots().start + position;
        let itself = LandSuperior::Land(ids[slot]);
        assert!(superior != itself, "a holding is not held of itself");
        columns.superior[slot] = Some(superior);
    }

    /// The table of rural units.
    #[must_use]
    pub fn units(&self) -> &KeyedTable<RuralUnit, RuralUnitId, RuralUnitColumns> {
        &self.units
    }

    /// The land in a rural unit, each kind of it once.
    pub fn land_of(&self, unit: Handle<RuralUnit>) -> impl Iterator<Item = LandRow> {
        let unit = self.units.table().get(unit);
        let group = unit.map_or_else(Group::default, |unit| unit.land);
        (0..group.len()).filter_map(move |position| self.land.get(group, position))
    }

    /// The holdings of land in a rural unit.
    pub fn holdings_of(
        &self,
        unit: Handle<RuralUnit>,
    ) -> impl Iterator<Item = (LandHoldingId, LandHoldingRow)> {
        let group = self.group(unit);
        (0..group.len()).filter_map(move |position| self.holdings.get(group, position))
    }

    /// The households of a rural unit, by class.
    pub fn households_of(&self, unit: Handle<RuralUnit>) -> impl Iterator<Item = ClassRow> {
        let unit = self.units.table().get(unit);
        let group = unit.map_or_else(Group::default, |unit| unit.households);
        (0..group.len()).filter_map(move |position| self.households.get(group, position))
    }

    /// The people of a rural unit, by status and bond.
    pub fn people_of(&self, unit: Handle<RuralUnit>) -> impl Iterator<Item = PeopleRow> {
        let unit = self.units.table().get(unit);
        let group = unit.map_or_else(Group::default, |unit| unit.people);
        (0..group.len()).filter_map(move |position| self.people.get(group, position))
    }

    /// The number of `people` in each of the [`AgeBands`], in order.
    pub fn bands_of(&self, people: &PeopleRow) -> impl Iterator<Item = BandRow> {
        let group = people.bands;
        (0..group.len()).filter_map(move |position| self.bands.get(group, position))
    }

    /// Every holding of land, unit by unit, with its unit, each with only the area that its holder
    /// works. That is its own area less what others hold of it of the same kind of land. Together
    /// they have no more of a kind than the unit does: the first in the order of the holdings have
    /// theirs. Land that is in no holding goes with the whole of the unit, and is not here.
    pub fn worked(&self) -> impl Iterator<Item = (Handle<RuralUnit>, LandHoldingRow)> {
        let mut let_out: BTreeMap<_, u64> = BTreeMap::new();
        for (_, _, holding) in self.all_holdings() {
            if let Some(LandSuperior::Land(superior)) = holding.superior {
                let area = let_out.entry((superior, holding.kind)).or_default();
                *area += u64::from(holding.area);
            }
        }
        // What is left of each kind of land of the unit whose holdings are being read.
        let mut left: (Option<Handle<RuralUnit>>, BTreeMap<u8, u64>) = Default::default();
        self.all_holdings().map(move |(unit, id, holding)| {
            if left.0 != Some(unit) {
                let land = self.land_of(unit).map(|land| (land.kind, land.area));
                left = (Some(unit), land.collect());
            }
            let let_out = let_out.get(&(id, holding.kind)).copied().unwrap_or(0);
            // The document may have more held of a holding than its own area.
            let let_out = u32::try_from(let_out).unwrap_or(u32::MAX);
            let area = holding.area.saturating_sub(let_out);
            let left = left.1.entry(holding.kind).or_default();
            // The document may have more of the land held than there is.
            let area = u32::try_from(*left).map_or(area, |left| area.min(left));
            *left -= u64::from(area);
            (unit, LandHoldingRow { area, ..holding })
        })
    }

    /// The land that the households of the city work in the rural units, unit by unit, each with who
    /// works it. That is what they hold with nothing held of it, except in a unit whose people
    /// [work all of its land](Self::worked_by_units). `holdings` are the run's.
    pub fn worked_by_city(
        &self,
        holdings: &Holdings,
    ) -> impl Iterator<Item = (Handle<Household>, LandHoldingRow)> {
        let whole = held_whole(holdings);
        self.worked().filter_map(move |(unit, holding)| {
            let household = city_household(&holding)?;
            (!self.works_for_holders(unit, &whole)).then_some((household, holding))
        })
    }

    /// The land that the people of each rural unit work, for every unit in the order of their
    /// identifiers. The land of one kind may be in several rows. `holdings` are the run's.
    ///
    /// It is all but what a household of the city works, or none if the unit has neither
    /// households nor people under a bond. If it has only people under a bond, and is not held
    /// whole, those who hold its land are their masters, and the people work all of it.
    pub fn worked_by_units(
        &self,
        holdings: &Holdings,
    ) -> Vec<(Handle<RuralUnit>, Vec<WorkedLand>)> {
        let whole = held_whole(holdings);
        let mut worked: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (unit, holding) in self.worked() {
            worked.entry(unit.slot()).or_default().push(holding);
        }
        let units = self.units.index().iter();
        let units = units.map(|(_, unit)| {
            let holdings = worked.remove(&unit.slot()).unwrap_or_default();
            if !self.is_settled(unit) && !self.has_bonded(unit) {
                return (unit, Vec::new());
            }
            let all = self.works_for_holders(unit, &whole);
            let mut unheld: BTreeMap<_, _> = self
                .land_of(unit)
                .map(|land| (land.kind, land.area))
                .collect();
            for holding in &holdings {
                if let Some(unheld) = unheld.get_mut(&holding.kind) {
                    *unheld -= u64::from(holding.area);
                }
            }
            let theirs = holdings
                .iter()
                .filter(|holding| all || city_household(holding).is_none());
            let mut land: Vec<_> = theirs
                .map(|holding| WorkedLand {
                    kind: holding.kind,
                    tenure: Some(holding.tenure),
                    area: holding.area.into(),
                })
                .collect();
            land.extend(unheld.into_iter().map(|(kind, area)| WorkedLand {
                kind,
                tenure: None,
                area,
            }));
            land.retain(|land| land.area > 0);
            (unit, land)
        });
        units.collect()
    }

    /// Whether the people of a unit work all of its land for those who hold it. They do if they are
    /// all under a bond and the unit is not one of `whole`, those that are held whole, since the
    /// holders are then their masters.
    fn works_for_holders(
        &self,
        unit: Handle<RuralUnit>,
        whole: &BTreeSet<Handle<region::RuralUnit>>,
    ) -> bool {
        let row = self.units.table().get(unit);
        let held_whole = row.is_some_and(|row| whole.contains(&row.feature));
        !held_whole && self.has_bonded(unit) && !self.is_settled(unit)
    }

    /// Whether any households live in a unit.
    fn is_settled(&self, unit: Handle<RuralUnit>) -> bool {
        self.households_of(unit).any(|class| class.number > 0)
    }

    /// Whether any people under a bond live in a unit.
    fn has_bonded(&self, unit: Handle<RuralUnit>) -> bool {
        self.people_of(unit).any(|people| people.bond.is_some())
    }

    /// Every holding of land, unit by unit.
    fn all_holdings(
        &self,
    ) -> impl Iterator<Item = (Handle<RuralUnit>, LandHoldingId, LandHoldingRow)> {
        let units = self.units.index().iter();
        units.flat_map(move |(_, unit)| {
            let holdings = self.holdings_of(unit);
            holdings.map(move |(id, holding)| (unit, id, holding))
        })
    }

    /// Checks that there is such a rural unit.
    fn check(&self, unit: Handle<RuralUnit>) {
        assert!(
            self.units.table().contains(unit),
            "there is no such rural unit"
        );
    }

    /// Where the holdings of a rural unit are.
    fn group(&self, unit: Handle<RuralUnit>) -> Group {
        let unit = self.units.table().get(unit);
        unit.map_or_else(Group::default, |unit| unit.holdings)
    }

    /// How many identifiers have been given of each kind of row that is here.
    pub(crate) fn identifiers_given(&self) -> [(Kind, u64); 2] {
        [self.unit_ids.tally(), self.holding_ids.tally()]
    }

    /// Adds every rural unit, its land, its holdings, its households and its people to `digest`,
    /// and how many identifiers have been given. `features` are the rural units of the city
    /// document that the run started from, whose identifiers stand for them. The others are the
    /// run's.
    pub fn add_to_digest(
        &self,
        features: &region::RuralUnits,
        population: &Population,
        actors: &Actors,
        holdings: &Holdings,
        digest: &mut Digest,
    ) {
        digest.add("rural-units.identifiers-given", 0, self.unit_ids.given());
        digest.add("land.identifiers-given", 0, self.holding_ids.given());
        for (unit_id, unit) in self.units.index().iter() {
            let unit_id = unit_id.get();
            digest.add("rural-units.id", unit_id, unit_id);
            let feature = features.id(self.units.table().columns().feature[unit.slot()]);
            let feature = feature.map_or(0, |feature| text_key(feature.as_str()));
            digest.add("rural-units.feature", unit_id, feature);
            for land in self.land_of(unit) {
                // An identifier is below 2⁵³, so the kind can go beneath it.
                let row = (unit_id << u8::BITS) | u64::from(land.kind);
                digest.add("rural-units.land", row, land.area);
            }
            for households in self.households_of(unit) {
                let row = (unit_id << u8::BITS) | u64::from(households.class);
                digest.add("rural-units.households", row, households.number.into());
            }
            for people in self.people_of(unit) {
                let mut statuses = [0; 8];
                statuses[..MAX_DIMENSIONS].copy_from_slice(&people.statuses);
                let statuses = u64::from_le_bytes(statuses);
                let bond = people.bond.map_or(0, |bond| u64::from(bond) + 1);
                // No two of a unit's values have the statuses, the bond and the band the same.
                for (band, BandRow { female, male }) in (0..).zip(self.bands_of(&people)) {
                    if female > 0 || male > 0 {
                        let word = list_word([statuses, bond, band, female.into(), male.into()]);
                        digest.add("rural-units.people", unit_id, word);
                    }
                }
            }
            for (id, row) in self.holdings_of(unit) {
                let id = id.get();
                digest.add("land.id", id, id);
                digest.add("land.unit", id, unit_id);
                digest.add("land.kind", id, u64::from(row.kind) + 1);
                digest.add("land.tenure", id, u64::from(row.tenure) + 1);
                // An identifier says of which kind its row is.
                let superior = row.superior.and_then(|superior| match superior {
                    LandSuperior::Holding(holding) => Some(holdings.holdings().id(holding)?.get()),
                    LandSuperior::Land(land) => Some(land.get()),
                });
                digest.add("land.superior", id, superior.unwrap_or(0));
                match row.holder {
                    Some(LandHolder::One(holder)) => {
                        let holder = holder.id(population, actors);
                        digest.add("land.holder", id, holder.unwrap_or(0));
                    }
                    Some(LandHolder::Class(class)) => {
                        digest.add("land.class", id, u64::from(class) + 1);
                    }
                    None => {}
                }
                digest.add("land.number", id, u64::from(row.number));
                digest.add("land.area", id, u64::from(row.area));
            }
        }
    }
}
