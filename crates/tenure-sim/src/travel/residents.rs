//! Giving out the facilities to the households of a run, at a dawn and in the weekly work.
//!
//! The weekly work passes over the kinds without any limit, since what is nearest to a home changes
//! only with the streets. So a system that makes a household, moves one or takes its home away must
//! have it take its facilities on the same day. Nothing else would do so before the next edit.

use tenure_core::fixed::Quantity;
use tenure_core::layers::{Layers, dwellings};
use tenure_core::random::random;
use tenure_core::table::Handle;

use super::giving::{FacilityUse, Home, Seeker, WALKING_SPEED};
use super::kinds::{FacilityKind, middle_of};
use super::network::Network;
use crate::claims::Claimant;
use crate::needs::DailyNeed;
use crate::population::{Household, HouseholdId};
use crate::purpose::FACILITY_LOT;
use crate::span::Span;
use crate::step::{Rows, Run};

/// A household, with its home if it may be given anything that is being given out.
struct Resident {
    household: (HouseholdId, Handle<Household>),
    home: Option<Home>,
}

impl Run {
    /// The facility that a household uses of the kind with the number `kind`, which is its position
    /// among the [kinds of facility](Run::facility_kinds). It is `None` for a household that has no
    /// home or can reach no facility, and before the first day. If a facility of the kind has a
    /// limit, it is also `None` for a household that seeks nothing that the kind provides.
    #[must_use]
    pub fn facility(&self, household: Handle<Household>, kind: u8) -> Option<FacilityUse> {
        if usize::from(kind) >= self.facility_kinds().len() {
            return None;
        }
        let id = *self.population.households().id(household)?;
        self.facility_uses.get((id, household), kind)
    }

    /// Gives out every kind of facility at the dawn of `day`. The kind whose day it is is then not
    /// given out again in the weekly work.
    pub(crate) fn give_out_all_facilities(&mut self, day: u32, rows: &mut Rows) {
        self.give_out_facilities(|_, _| true, day, rows);
        self.facility_uses.all_given_on = Some(day);
    }

    /// Gives out the kinds of facility that have limits and whose day of the week `day` is, unless
    /// every kind was given out at its dawn.
    pub(crate) fn give_out_weekly_facilities(&mut self, day: u32, rows: &mut Rows) {
        if self.facility_uses.all_given_on != Some(day) {
            let week = Span::Week.days();
            let is_due = |number: u8, kind: &FacilityKind| {
                kind.has_limits() && u32::from(number) % week == day % week
            };
            self.give_out_facilities(is_due, day, rows);
        }
    }

    /// Gives out the kinds of facility that `is_due` picks, by the needs of `day`. A household that
    /// has no home then uses none, and neither does one that seeks nothing of a kind with limits.
    ///
    /// Of a kind without any limit, a household that seeks nothing is given a facility too. It may
    /// seek some on a later day, such as a feast, and the kind is not given out again for that.
    ///
    /// If there are any, every household is counted once in `rows`.
    fn give_out_facilities(
        &mut self,
        is_due: impl Fn(u8, &FacilityKind) -> bool,
        day: u32,
        rows: &mut Rows,
    ) {
        let kinds = (0..=u8::MAX).zip(self.travel.kinds());
        let due: Vec<_> = kinds
            .filter(|&(number, kind)| is_due(number, kind))
            .collect();
        if due.is_empty() {
            return;
        }
        rows.add(self.population.households().len());
        let tables = self.travel.tables();
        let tables = tables.expect("a step makes the tables that it lacks before its systems run");
        let network = tables.city.foot().network();
        let kinds: Vec<&FacilityKind> = due.iter().map(|&(_, kind)| kind).collect();
        let (residents, sought) = self.residents(network, &kinds, day);
        let carriage = self.ruleset.mechanisms.markets.carriage.as_ref();
        let speed = carriage.map_or(WALKING_SPEED, |carriage| carriage.walking_speed.get());

        for (at, (number, kind)) in due.into_iter().enumerate() {
            let mut households = Vec::new();
            let mut seekers = Vec::new();
            for (resident, sought) in residents.iter().zip(sought.chunks_exact(kinds.len())) {
                let household = resident.household;
                let sought = sought[at];
                let home = resident.home.filter(|_| may_use(kind, sought));
                let Some(home) = home else {
                    self.facility_uses.set(household, number, None);
                    continue;
                };
                let id = household.0.get();
                let old = self.facility_uses.get(household, number);
                households.push(household);
                seekers.push(Seeker {
                    claimant: Claimant {
                        id,
                        lot: random(self.seed, id, day, FACILITY_LOT, number.into()),
                    },
                    home,
                    sought,
                    uses: old.map(|old| old.facility),
                });
            }
            let access = &tables.facilities[usize::from(number)];
            let given = kind.give_out(network, access, speed, &seekers);
            for (household, uses) in households.into_iter().zip(given.uses) {
                self.facility_uses.set(household, number, uses);
            }
        }
    }

    /// Every household of the city, in the order of the table, and how much of what each of
    /// `kinds` provides each seeks on `day`, first for the first household, then for the second, and
    /// so on. `network` is the foot network.
    fn residents(
        &self,
        network: &Network,
        kinds: &[&FacilityKind],
        day: u32,
    ) -> (Vec<Resident>, Vec<Quantity>) {
        let households = self.population.households();
        let mut needs = Vec::new();
        let mut residents = Vec::with_capacity(households.len());
        let mut sought = Vec::with_capacity(households.len() * kinds.len());
        for household in households.table().iter() {
            let row = households.table().get(household);
            let Some((&id, row)) = households.id(household).zip(row) else {
                continue;
            };
            needs.clear();
            let dwellings = self.population.dwellings().table();
            let dwelling = row.home.and_then(|home| dwellings.get(home));
            let dwelling = dwelling.map(|dwelling| dwelling.feature);
            let head = self.population.members(household).next();
            if let (Some(_), Some((_, head))) = (dwelling, head) {
                let eaters = self.population.members(household);
                let eaters = eaters.map(|(_, person)| person);
                let rules = &self.need_rules;
                rules.of_household(row.standing, &head.statuses, eaters, day, &mut needs);
            }
            let start = sought.len();
            sought.extend(kinds.iter().map(|kind| sought_of(kind.good, &needs)));
            let mut of_kinds = kinds.iter().zip(&sought[start..]);
            let dwelling =
                dwelling.filter(|_| of_kinds.any(|(kind, &sought)| may_use(kind, sought)));
            residents.push(Resident {
                household: (id, household),
                home: dwelling.and_then(|dwelling| home(&self.place, network, dwelling)),
            });
        }
        (residents, sought)
    }
}

/// Whether a household that seeks `sought` of what a kind provides in a day is given a facility of it.
fn may_use(kind: &FacilityKind, sought: Quantity) -> bool {
    sought > Quantity(0) || !kind.has_limits()
}

/// How much of a good a household seeks in an ordinary day: as much as fills those of its `needs`
/// for which it prefers the good. Those that it has only on the days of a mark are left out, since a
/// facility is given out for a week.
fn sought_of(good: u8, needs: &[DailyNeed]) -> Quantity {
    let daily = needs.iter().filter(|need| need.marks.is_empty());
    let preferred = daily.map(|need| (&need.goods[0], need.amount));
    let sought = preferred.filter(|(preferred, _)| preferred.good == good);
    let sought = sought.map(|(preferred, amount)| preferred.to_fill(amount).0);
    Quantity(sought.fold(0, i64::saturating_add))
}

/// Where the household of a dwelling lives. `network` is the foot network of the city.
fn home(layers: &Layers, network: &Network, dwelling: Handle<dwellings::Dwelling>) -> Option<Home> {
    let ((_, dwellings), dwelling) = layers.dwellings.block(dwelling)?;
    let structure = dwellings.structure[dwelling];
    let ((_, buildings), building) = layers.physical.structures.block(structure)?;
    Some(Home {
        place: network.structure_place(&layers.physical, structure),
        parcel: buildings.parcel[building],
        at: middle_of(&buildings.footprint[building])?,
    })
}

#[cfg(test)]
mod tests;
