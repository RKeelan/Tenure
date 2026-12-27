//! Giving out the facilities of a kind to the households that seek what they provide.

use tenure_core::fixed::Quantity;
use tenure_core::geom::Point;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::{Layers, Shape};
use tenure_core::query::piece_length;
use tenure_core::random::{Seed, random, text_key};
use tenure_core::ruleset::Ruleset;
use tenure_core::table::Handle;

use super::facilities::{FEW, Nearby, NearestFew};
use super::kinds::{Facility, FacilityKind, TooManyFacilities, middle};
use super::level::nearest;
use super::network::Network;
use super::place::Place;
use crate::claims::{Choice, Claimant, assign};
use crate::needs::NeedRules;
use crate::population::{Household, Population};
use crate::purpose::FACILITY_LOT;

/// The speed at which people walk, in metres an hour, under a ruleset that gives none.
const WALKING_SPEED: u32 = 5000;

/// What stands in place of a facility's number for the nearest well on a household's own parcel,
/// one of a kind's [own wells](FacilityKind::own_wells). No facility has it for a number.
pub const OWN_WELL: u16 = u16::MAX;

/// Where a household lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Home {
    /// Its place on the foot network, if that has any segments.
    pub place: Option<Place>,
    /// The parcel that it is on.
    pub parcel: Handle<Parcel>,
    /// The middle of its building.
    pub at: Point,
}

/// A household that seeks what a kind of facility provides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seeker {
    /// The household's identifier and lot.
    pub claimant: Claimant,
    /// Where it lives.
    pub home: Home,
    /// How much it seeks in a day.
    pub sought: Quantity,
    /// The number of the facility that it uses already, or [`OWN_WELL`], if it uses one.
    pub uses: Option<u16>,
}

/// The facility of a kind that a household uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacilityUse {
    /// The facility's number, or [`OWN_WELL`].
    pub facility: u16,
    /// The level distance to it in metres, or the most that 16 bits hold if it is farther.
    pub metres: u16,
}

/// Which facility of a kind each household uses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GivenOut {
    /// The facility of each seeker, in the order in which they were given, or `None` for one that
    /// can reach none.
    pub uses: Vec<Option<FacilityUse>>,
    /// The seekers that were sent to a facility that was full, by their positions, in order.
    pub crowded: Vec<usize>,
}

/// A kind of facility with the households that use it.
#[derive(Clone, Debug)]
pub struct KindInUse {
    /// The kind and its facilities.
    pub kind: FacilityKind,
    /// The facilities nearest to each node of the foot network.
    pub nearest: NearestFew,
    /// The households that seek what the kind provides, in the order of the run's rows.
    pub households: Vec<Handle<Household>>,
    /// The facility that each of them uses.
    pub given: GivenOut,
}

impl KindInUse {
    /// Gives out every kind of facility to the households of a city when a run starts, by their
    /// needs on its first day. `network` is the foot network.
    ///
    /// # Errors
    ///
    /// If anyone may use more than 65,535 facilities of a kind.
    pub fn at_start(
        layers: &Layers,
        ruleset: &Ruleset,
        network: &Network,
        population: &Population,
        seed: Seed,
    ) -> Result<Vec<Self>, TooManyFacilities> {
        let kinds = FacilityKind::read_all(ruleset, &layers.physical, network)?;
        let residents = residents(layers, ruleset, network, population);
        let carriage = ruleset.mechanisms.markets.carriage.as_ref();
        let speed = carriage.map_or(WALKING_SPEED, |carriage| carriage.walking_speed.get());
        let kinds = (0..).zip(kinds).map(|(number, kind)| {
            let mut households = Vec::new();
            let mut seekers = Vec::new();
            for resident in &residents {
                let sought = resident.sought[usize::from(kind.good)];
                if sought > Quantity(0) {
                    households.push(resident.household);
                    seekers.push(Seeker {
                        claimant: Claimant {
                            id: resident.id,
                            lot: random(seed, resident.key, 0, FACILITY_LOT, number),
                        },
                        home: resident.home,
                        sought,
                        uses: None,
                    });
                }
            }
            let nearest = kind.nearest(network);
            let given = kind.give_out(network, &nearest, speed, &seekers);
            Self {
                kind,
                nearest,
                households,
                given,
            }
        });
        Ok(kinds.collect())
    }
}

/// A household with a home.
struct Resident {
    household: Handle<Household>,
    id: u64,
    /// The key of the home's identifier in the document.
    key: u64,
    home: Home,
    /// How much of each of the ruleset's goods it seeks in a day.
    sought: Vec<Quantity>,
}

/// The households that have a home, with what they seek on the first day of a run: for each of
/// their needs, the good that they prefer.
fn residents(
    layers: &Layers,
    ruleset: &Ruleset,
    network: &Network,
    population: &Population,
) -> Vec<Resident> {
    let rules = NeedRules::read(ruleset);
    let goods = ruleset.mechanisms.goods.goods.len();
    let households = population.households();
    let mut needs = Vec::new();
    let mut residents = Vec::new();
    for household in households.table().iter() {
        let Some((id, row)) = households
            .id(household)
            .zip(households.table().get(household))
        else {
            continue;
        };
        let home = row.home.and_then(|home| {
            let feature = population.dwellings().table().get(home)?.feature;
            let key = text_key(layers.dwellings.id(feature)?.as_str());
            let (_, dwelling) = layers.dwellings.get(feature)?;
            let (_, building) = layers.physical.structures.get(dwelling.structure)?;
            let home = Home {
                place: network.structure_place(&layers.physical, dwelling.structure),
                parcel: building.parcel,
                at: middle(&Shape::Area(building.footprint))?,
            };
            Some((key, home))
        });
        let head = population.members(household).next();
        let (Some((key, home)), Some((_, head))) = (home, head) else {
            continue;
        };
        let eaters = population.members(household).map(|(_, person)| person);
        rules.of_household(row.standing, &head.statuses, eaters, 0, &mut needs);
        let mut sought = vec![Quantity(0); goods];
        for need in &needs {
            let preferred = &need.goods[0];
            let sum = &mut sought[usize::from(preferred.good)].0;
            *sum = sum.saturating_add(preferred.to_fill(need.amount).0);
        }
        residents.push(Resident {
            household,
            id: id.get(),
            key,
            home,
            sought,
        });
    }
    residents
}

impl FacilityKind {
    /// The facilities nearest to each node of the foot network, of those that anyone may use.
    #[must_use]
    pub fn nearest(&self, network: &Network) -> NearestFew {
        self.nearest_open(network, |_| true)
    }

    /// The same of only those facilities whose numbers `is_open` takes.
    fn nearest_open(&self, network: &Network, is_open: impl Fn(u16) -> bool) -> NearestFew {
        let open = self.numbered().filter(|&(number, _)| is_open(number));
        let places = open.filter_map(|(number, facility)| Some((number, facility.place?)));
        NearestFew::new(network, places, None)
    }

    /// The facilities that anyone may use, with their numbers.
    fn numbered(&self) -> impl Iterator<Item = (u16, &Facility)> {
        (0..OWN_WELL).zip(&self.facilities)
    }

    /// Gives each of `seekers` one of the facilities near its home, by the rule for claims. Those
    /// that live nearest, in whole minutes of walking, come first, then those that use the facility
    /// already, and then those with the best lots.
    ///
    /// Those that none of their four facilities could take are given a second search among the
    /// facilities that still have openings. Any that are left go to the nearest, though it is full.
    ///
    /// `near` are the facilities [nearest](Self::nearest) to each node of `network`, the foot
    /// network, and `speed` is that of a person who walks, in metres an hour.
    ///
    /// # Panics
    ///
    /// If two seekers have the same identifier, or `speed` is 0.
    #[must_use]
    pub fn give_out(
        &self,
        network: &Network,
        near: &NearestFew,
        speed: u32,
        seekers: &[Seeker],
    ) -> GivenOut {
        let all: Vec<usize> = (0..seekers.len()).collect();
        let first = self.choices(network, near, seekers, &all);
        let mut openings = self.openings(seekers);
        let mut chosen = settle(&mut openings, seekers, &all, &first, speed);

        // One that has no choice at all would find none in the second search either.
        let left = |chosen: &[Option<Nearby>]| -> Vec<usize> {
            let left = (0..seekers.len()).filter(|&at| chosen[at].is_none());
            left.filter(|&at| !first[at].is_empty()).collect()
        };
        let again = left(&chosen);
        if !again.is_empty() && openings.iter().any(|&openings| openings > 0) {
            let is_open = |number: u16| openings[usize::from(number)] > 0;
            let near = self.nearest_open(network, is_open);
            let second = self.choices(network, &near, seekers, &again);
            let found = settle(&mut openings, seekers, &again, &second, speed);
            for (&at, found) in again.iter().zip(found) {
                chosen[at] = found;
            }
        }
        let crowded = left(&chosen);
        for &at in &crowded {
            chosen[at] = first[at].first().copied();
        }
        let uses = chosen.into_iter().map(|chosen| {
            chosen.map(|Nearby { level, facility }| FacilityUse {
                facility,
                metres: u16::try_from(nearest(level.into(), 10)).unwrap_or(u16::MAX),
            })
        });
        GivenOut {
            uses: uses.collect(),
            crowded,
        }
    }

    /// How many households each facility takes: as many as it could supply if each sought the
    /// average, and at least one if it has any capacity. The last is for the wells on the
    /// households' own parcels, which have no limit and so are one place.
    fn openings(&self, seekers: &[Seeker]) -> Vec<u32> {
        let whole = |quantity: Quantity| u128::from(quantity.0.max(0).unsigned_abs());
        let total: u128 = seekers.iter().map(|seeker| whole(seeker.sought)).sum();
        let openings = self.facilities.iter().map(|facility| {
            let Some(capacity) = facility.capacity.map(whole) else {
                return u32::MAX;
            };
            let taken = capacity * seekers.len() as u128 / total.max(1);
            u32::try_from(taken.max(capacity.min(1))).unwrap_or(u32::MAX)
        });
        openings.chain([u32::MAX]).collect()
    }

    /// The facilities that each of the seekers at the positions `of` may be given, the nearest
    /// first and at most four: those in `near`, and the nearest well on its own parcel.
    fn choices(
        &self,
        network: &Network,
        near: &NearestFew,
        seekers: &[Seeker],
        of: &[usize],
    ) -> Vec<Vec<Nearby>> {
        let choices = of.iter().map(|&at| {
            let home = &seekers[at].home;
            let shared = home.place.iter().flat_map(|home| near.of(network, home));
            let own = self.own_well(home).map(|level| Nearby {
                level,
                facility: OWN_WELL,
            });
            let mut choices: Vec<_> = shared.chain(own).collect();
            choices.sort_unstable();
            choices.truncate(FEW);
            choices
        });
        choices.collect()
    }

    /// The distance from a home to the nearest well on its own parcel, if there is one.
    fn own_well(&self, home: &Home) -> Option<u32> {
        let wells = &self.own_wells;
        let start = wells.partition_point(|well| well.parcel < home.parcel);
        let wells = wells[start..].iter();
        let wells = wells.take_while(|well| well.parcel == home.parcel);
        let nearest = wells.map(|well| piece_length(home.at, well.at)).min()?;
        Some(u32::try_from(nearest).unwrap_or(u32::MAX))
    }
}

/// Settles the claims of the seekers at the positions `of`, whose choices are `choices`, and gives
/// what each gets. It takes the places given from `openings`, the last of which is for the
/// households' own wells.
fn settle(
    openings: &mut [u32],
    seekers: &[Seeker],
    of: &[usize],
    choices: &[Vec<Nearby>],
    speed: u32,
) -> Vec<Option<Nearby>> {
    let claimants: Vec<_> = of.iter().map(|&at| seekers[at].claimant).collect();
    let own_wells = openings.len() - 1;
    let place_of = |near: &Nearby| match near.facility {
        OWN_WELL => own_wells,
        number => number.into(),
    };
    let given = assign(openings, &claimants, |claimant, n| {
        let near = choices[claimant].get(n)?;
        let is_new = seekers[of[claimant]].uses != Some(near.facility);
        let rank = 2 * minutes(near.level, speed) + u64::from(is_new);
        Some(Choice {
            place: place_of(near) as u32,
            rank: u32::try_from(rank).unwrap_or(u32::MAX),
        })
    });
    let given = given.into_iter().zip(choices).map(|(place, choices)| {
        let place = place? as usize;
        openings[place] -= 1;
        let mut choices = choices.iter();
        choices.find(|near| place_of(near) == place).copied()
    });
    given.collect()
}

/// The minutes that a person who walks `speed` metres an hour takes for a level distance in
/// decimetres, to the nearest minute, with halves up.
fn minutes(level: u32, speed: u32) -> u64 {
    // The metres are a tenth of the level distance, and an hour is 60 minutes.
    nearest(u128::from(level) * 6, speed.into()) as u64
}
