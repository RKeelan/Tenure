//! Tests of giving out facilities to households.

use std::collections::BTreeMap;
use std::sync::Arc;

use tenure_core::fixed::Quantity;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::table::{Handle, Slots};

use super::facilities::{at, street};
use super::*;
use crate::claims::Claimant;

/// The speed of the walkers of the tests, at which each 16 m take a minute to the nearest one, as
/// long as they are few.
const SPEED: u32 = 1000;

/// A street with facilities and homes, all at its nodes, which are 16 m apart.
struct Village {
    city: PhysicalLayers,
    network: Network,
    parcels: Slots<Parcel>,
    kind: FacilityKind,
    /// The wells of the kind that serve only their own parcels.
    own_wells: Vec<OwnWell>,
    /// The place of each facility of the kind.
    places: Vec<Option<Place>>,
    seekers: Vec<Seeker>,
}

impl Village {
    fn new() -> Self {
        let (city, network) = street();
        Self {
            city,
            network,
            parcels: Slots::new(),
            kind: FacilityKind {
                good: 0,
                facilities: Vec::new(),
                own_wells: Arc::default(),
            },
            own_wells: Vec::new(),
            places: Vec::new(),
            seekers: Vec::new(),
        }
    }

    /// Adds a facility that anyone may use at a node.
    fn well(&mut self, node: &str, capacity: Option<i64>) {
        let place = at(&self.city, &self.network, node);
        self.facility(Some(place), capacity);
    }

    fn facility(&mut self, place: Option<Place>, capacity: Option<i64>) {
        self.places.push(place);
        self.kind.facilities.push(Facility {
            feature: FacilityFeature::Water(Slots::new().allocate()),
            capacity: capacity.map(Quantity),
        });
    }

    /// Adds a well for the homes on a parcel, which comes after those that have one.
    fn own_well(&mut self, parcel: Handle<Parcel>, at: Point) {
        self.own_wells.push(OwnWell {
            parcel,
            water: Slots::new().allocate(),
            at,
        });
    }

    /// Adds a household that seeks 10 at a node, on a parcel of its own. Its identifier and its lot
    /// are its number.
    fn home(&mut self, node: &str) -> Handle<Parcel> {
        let place = at(&self.city, &self.network, node);
        let parcel = self.parcels.allocate();
        let number = self.seekers.len() as u64;
        self.seekers.push(Seeker {
            claimant: Claimant {
                id: number,
                lot: number,
            },
            home: Home {
                place: Some(place),
                parcel,
                at: place.at,
            },
            sought: Quantity(10),
            uses: None,
        });
        parcel
    }

    fn give_out(&self) -> GivenOut {
        let places = vec![self.places.clone()];
        let access = FacilityAccess::of_places(&self.network, places, &Alone);
        let kind = FacilityKind {
            own_wells: self.own_wells.clone().into(),
            ..self.kind.clone()
        };
        kind.give_out(&self.network, &access[0], SPEED, &self.seekers)
    }

    /// The number of the facility that each household is given.
    fn given(&self) -> Vec<Option<u16>> {
        let uses = self.give_out().uses.into_iter();
        uses.map(|uses| uses.map(|uses| uses.facility)).collect()
    }
}

#[test]
fn a_facility_takes_those_who_live_nearest_up_to_its_capacity() {
    let mut village = Village::new();
    // Enough for two of the four, who seek 10 each.
    village.well("a-000", Some(29));
    village.well("a-009", None);
    for node in ["a-003", "a-001", "a-002", "a-000"] {
        village.home(node);
    }
    let given = village.give_out();
    let uses = |facility, metres| Some(FacilityUse { facility, metres });
    let expected = [uses(1, 96), uses(0, 16), uses(1, 112), uses(0, 0)];
    assert_eq!(given.uses, expected);
    assert!(given.crowded.is_empty());
}

#[test]
fn a_capacity_is_divided_by_what_the_average_household_seeks() {
    let mut village = Village::new();
    village.well("a-000", Some(30));
    village.well("a-009", None);
    for sought in [2, 2, 26, 30] {
        village.home("a-000");
        village.seekers.last_mut().unwrap().sought = Quantity(sought);
    }
    // The average is 15, so there is room for two, whatever they seek themselves.
    assert_eq!(village.given(), [Some(0), Some(0), Some(1), Some(1)]);
}

#[test]
fn a_household_keeps_its_facility_from_others_as_near_but_not_from_those_nearer() {
    let mut village = Village::new();
    village.well("a-004", Some(10));
    village.well("a-009", None);
    village.home("a-003");
    village.home("a-005");
    // Of two that are equally near, the one with the better lot comes first.
    assert_eq!(village.given(), [Some(0), Some(1)]);
    village.seekers[1].uses = Some(0);
    assert_eq!(village.given(), [Some(1), Some(0)]);
    village.home("a-004");
    assert_eq!(village.given(), [Some(1), Some(1), Some(0)]);
}

#[test]
fn those_whom_no_near_facility_takes_have_a_second_search_and_then_go_to_the_nearest() {
    let mut village = Village::new();
    // Each has room for one, though none has enough even for that.
    for node in ["a-000", "a-001", "a-002", "a-003", "a-004"] {
        village.well(node, Some(1));
    }
    for _ in 0..7 {
        village.home("a-000");
    }
    let given = village.give_out();
    let numbers = given.uses.iter().map(|uses| uses.unwrap().facility);
    let numbers: Vec<_> = numbers.collect();
    assert_eq!(numbers, [0, 1, 2, 3, 4, 0, 0]);
    assert_eq!(given.crowded, [5, 6]);
}

#[test]
fn a_household_that_can_reach_no_facility_has_none() {
    let mut village = Village::new();
    village.home("a-000");
    assert_eq!(village.give_out().uses, [None]);
    assert!(village.give_out().crowded.is_empty());
    village.facility(None, None);
    assert_eq!(village.given(), [None]);
}

#[test]
fn a_well_that_a_holder_keeps_serves_only_the_homes_on_its_parcel() {
    let mut village = Village::new();
    let parcel = village.home("a-000");
    village.home("a-000");
    // The nearer of the parcel's wells is 3 m from both homes, and the public one 32 m.
    village.own_well(parcel, Point::new(0, 90));
    village.own_well(parcel, Point::new(0, 30));
    village.well("a-002", None);
    let given = village.give_out();
    let expected = [(OWN_WELL, 3), (0, 32)];
    let expected = expected.map(|(facility, metres)| Some(FacilityUse { facility, metres }));
    assert_eq!(given.uses, expected);

    // A home that has no way to a street still has its own well.
    village.seekers[0].home.place = None;
    village.seekers[1].home.place = None;
    assert_eq!(village.given(), [Some(OWN_WELL), None]);
}

#[test]
fn there_may_be_more_parcels_with_wells_than_facilities_with_numbers() {
    let mut village = Village::new();
    village.well("a-002", None);
    village.well("a-000", Some(1));
    let first = village.home("a-000");
    village.own_well(first, Point::new(0, 30));
    for _ in 0..70_000 {
        let parcel = village.parcels.allocate();
        village.own_well(parcel, Point::new(0, 30));
    }
    let last = village.home("a-009");
    village.own_well(last, Point::new(1440, 30));
    village.home("a-000");
    village.home("a-000");
    // The public well beside three of the homes has room for one, and two go to the other.
    let expected = [Some(1), Some(OWN_WELL), Some(0), Some(0)];
    assert_eq!(village.given(), expected);
    // With a worse lot than theirs, the first household turns to its own well.
    village.seekers[0].claimant.lot = 9;
    let expected = [Some(OWN_WELL), Some(OWN_WELL), Some(1), Some(0)];
    assert_eq!(village.given(), expected);
}

#[test]
fn distances_are_kept_in_metres_to_the_nearest() {
    let mut village = Village::new();
    village.well("a-000", None);
    for aside in [4, 5, 700_000] {
        village.home("a-000");
        let home = &mut village.seekers.last_mut().unwrap().home;
        home.place.as_mut().unwrap().aside = aside;
    }
    let uses = village.give_out().uses;
    let metres: Vec<_> = uses.iter().map(|uses| uses.unwrap().metres).collect();
    assert_eq!(metres, [0, 1, 65_534]);
}

#[test]
fn the_order_of_the_households_does_not_matter() {
    let mut village = Village::new();
    for (node, capacity) in [("a-001", 20), ("a-003", 10), ("a-004", 10), ("a-006", 20)] {
        village.well(node, Some(capacity));
    }
    for n in 0..30 {
        village.home(&format!("a-{:03}", n * 7 % 10));
    }
    let outcome = |village: &Village| {
        let given = village.give_out();
        let ids = village.seekers.iter().map(|seeker| seeker.claimant.id);
        let crowded = given.crowded.iter();
        let mut crowded: Vec<_> = crowded.map(|&at| village.seekers[at].claimant.id).collect();
        crowded.sort_unstable();
        (ids.zip(given.uses).collect::<BTreeMap<_, _>>(), crowded)
    };
    let before = outcome(&village);
    assert!(!before.1.is_empty());
    village.seekers.reverse();
    assert_eq!(outcome(&village), before);
    village.seekers.rotate_left(11);
    assert_eq!(outcome(&village), before);
}
