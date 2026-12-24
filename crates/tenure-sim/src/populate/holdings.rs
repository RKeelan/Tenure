//! The holdings that a run starts with, and their holders.
//!
//! "Holdings" in `docs/specs/run-state.md` specifies the rules, in the order of this file: the
//! holdings of the document, the landlords of those that are let, the holders of the others by
//! which nobody lives, and the leases of the dwellings of which the document gives no holding. The
//! land of the rural units is in `land`, and their households and people are in `villages`.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::geom::{Point, centroid};
use tenure_core::layers::actors::Actor as ActorFeature;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::holdings::{
    Holder as DocumentHolder, Holding as Feature, HoldingObject, Party,
};
use tenure_core::random::{random, text_key};
use tenure_core::ruleset::holdings::{ObjectKind, Superior, Tenure, TenureTerm};
use tenure_core::ruleset::society::{Class, SocietySection, Status};
use tenure_core::table::Handle;

use super::{Home, Options, Planned, PopulateError, Start, check_count, position};
use crate::actors::{Actor, Actors};
use crate::holdings::{Holder, Holding, HoldingRow, Holdings, Object};
use crate::population::{Dwelling, Household, Population};
use crate::purpose;
use crate::rural::RuralUnits;
use land::Given;
use nearby::Nearby;

mod land;
mod nearby;
mod villages;

/// What of the run is there already.
pub(super) struct Made<'a> {
    pub(super) population: &'a Population,
    /// The dwellings, in the order of the homes.
    pub(super) dwellings: &'a [Handle<Dwelling>],
    /// The households, in the order in which they are planned.
    pub(super) households: &'a [Handle<Household>],
    pub(super) actors: &'a Actors,
}

/// Makes the holdings of the document that are of a lot, a dwelling or the whole of a rural unit,
/// in the order of their identifiers, and then the leases that it leaves out. Makes the rural units
/// as well, with the holdings of their land and those who live there.
pub(super) fn holdings(
    start: Start<'_>,
    homes: &[Home<'_>],
    planned: &[Planned<'_>],
    made: &Made<'_>,
) -> Result<(Holdings, RuralUnits), PopulateError> {
    let actors = made.actors.actors().table();
    let actors: BTreeMap<_, _> = actors
        .iter()
        .filter_map(|actor| Some((actors.get(actor)?.feature, actor)))
        .collect();
    let (mut document, open) = document(start, homes, planned, made, &actors)?;
    let claimants = claimants(start, homes, planned, made, &actors, &document);
    let (let_lots, others): (Vec<_>, Vec<_>) = open.into_iter().partition(|lot| lot.lets);
    landlords(start, &claimants, &let_lots, &mut document);
    nearest(start, &claimants, &others, &mut document);
    let leases = leases(start, homes, made, &claimants, &document);
    let rural = land::rural_units(start, &claimants, &document)?;
    let mut holdings = document.holdings;
    for lease in leases {
        holdings.add(lease);
    }
    Ok((holdings, rural))
}

/// The holdings of the document, as rows of the run.
#[derive(Default)]
struct Document {
    holdings: Holdings,
    of_features: BTreeMap<Handle<Feature>, Handle<Holding>>,
    /// The holdings that are held of each holding.
    inferiors: BTreeMap<Handle<Holding>, Vec<Handle<Holding>>>,
    /// The holdings of land in the rural units, which are not among `holdings`.
    land: Vec<Given>,
}

/// A holding of a lot, or of a dwelling on it, whose holder is still to be found.
struct Lot<'a> {
    holding: Handle<Holding>,
    parcel: Handle<Parcel>,
    centre: Option<Point>,
    /// Its tenure, with its position among the ruleset's.
    tenure: (u8, &'a Tenure),
    /// The class of the household that holds it, if the document gives it.
    class: Option<u8>,
    /// Whether its holder lets it.
    lets: bool,
}

/// Makes the holdings of the document, and gives those of lots and dwellings that have no holder
/// yet. The others are held by whom the document names or by the household that lives there.
fn document<'a>(
    start: Start<'a>,
    homes: &[Home<'_>],
    planned: &[Planned<'_>],
    made: &Made<'_>,
    actors: &BTreeMap<Handle<ActorFeature>, Handle<Actor>>,
) -> Result<(Document, Vec<Lot<'a>>), PopulateError> {
    let mechanisms = &start.ruleset.mechanisms;
    let section = &mechanisms.holdings;
    check_count("tenures", section.tenures.len())?;
    // The authored households, and the holdings by which any household lives in its home.
    let mut authored = BTreeMap::new();
    let mut lived_by = BTreeMap::new();
    for (planned, &household) in planned.iter().zip(made.households) {
        authored.extend(planned.authored.map(|feature| (feature, household)));
        let holding = planned.home.and_then(|home| homes[home].lives_by);
        lived_by.extend(holding.map(|holding| (holding, household)));
    }
    let dwellings: BTreeMap<_, _> = homes
        .iter()
        .zip(made.dwellings)
        .map(|(home, &dwelling)| (home.feature, (dwelling, home.parcel)))
        .collect();

    let mut document = Document::default();
    let mut lots = Vec::new();
    let mut held_of = Vec::new();
    for (_, feature) in start.layers.holdings.index().iter() {
        let Some((_, row)) = start.layers.holdings.get(feature) else {
            continue;
        };
        let at = position(&section.tenures, "tenure", &row.tenure)?;
        let mut class = None;
        let mut lets = false;
        let holder = match &row.holder {
            DocumentHolder::Party(Party::Actor(actor)) => {
                actors.get(actor).copied().map(Holder::Actor)
            }
            DocumentHolder::Party(Party::Household(household)) => {
                authored.get(household).copied().map(Holder::Household)
            }
            DocumentHolder::Open(open) => {
                position(&section.owner_kinds, "kind of owner", &open.owner_kind)?;
                let owner = section.owner_kinds.get(open.owner_kind.as_str());
                lets = owner.is_some_and(|owner| owner.lets);
                if let Some(given) = &open.class {
                    class = Some(position(&mechanisms.society.classes, "class", given)?);
                }
                lived_by.get(&feature).copied().map(Holder::Household)
            }
        };
        let (object, parcel) = match row.object {
            HoldingObject::Parcel(parcel) => (Object::Parcel(parcel), Some(parcel)),
            HoldingObject::Dwelling(dwelling) => {
                let Some(&(dwelling, parcel)) = dwellings.get(&dwelling) else {
                    continue;
                };
                (Object::Dwelling(dwelling), Some(parcel))
            }
            HoldingObject::RuralUnit(unit, None) => (Object::RuralUnit(unit), None),
            HoldingObject::RuralUnit(unit, Some(land)) => {
                document.land.push(Given {
                    feature,
                    unit,
                    kind: land::kind(start, &land.kind)?,
                    tenure: at,
                    held_of: row.held_of,
                    holder,
                    class: class.filter(|_| !lets),
                    number: land.number.get(),
                    area: land.area,
                });
                continue;
            }
        };
        let holding = document.holdings.add(HoldingRow {
            feature: Some(feature),
            object,
            tenure: at,
            superior: None,
            holder,
        });
        document.of_features.insert(feature, holding);
        held_of.extend(row.held_of.map(|superior| (holding, superior)));
        let tenure = section.tenures.get(row.tenure.as_str());
        if let (None, Some(tenure), Some(parcel)) = (holder, tenure, parcel) {
            lots.push(Lot {
                holding,
                parcel,
                centre: centre(start, parcel),
                tenure: (at, tenure),
                class,
                lets,
            });
        }
    }
    for (holding, superior) in held_of {
        if let Some(&superior) = document.of_features.get(&superior) {
            document.holdings.set_superior(holding, superior);
            let inferiors = document.inferiors.entry(superior);
            inferiors.or_default().push(holding);
        }
    }
    Ok((document, lots))
}

/// The centre of a lot, to the nearest decimetre.
fn centre(start: Start<'_>, lot: Handle<Parcel>) -> Option<Point> {
    let (_, lot) = start.layers.physical.cadastre.parcels.get(lot)?;
    Some(centroid(&lot.ring)?.round())
}

/// Who holds something in the same chain as a holding, and so does not come to hold it as well.
#[derive(Default)]
struct Chain {
    /// The households that hold above or below it.
    households: BTreeSet<Handle<Household>>,
    /// The actors that hold above it.
    actors: BTreeSet<Handle<Actor>>,
}

impl Chain {
    /// Adds one who holds above.
    fn add_above(&mut self, holder: Option<Holder>) {
        match holder {
            Some(Holder::Household(household)) => {
                self.households.insert(household);
            }
            Some(Holder::Actor(actor)) => {
                self.actors.insert(actor);
            }
            None => {}
        }
    }
}

impl Document {
    /// Who holds above and below a holding, as far as holders have been found.
    fn chain(&self, holding: Handle<Holding>) -> Chain {
        let table = self.holdings.holdings().table();
        let mut chain = Chain::default();
        // The document may have holdings held of one another in a circle.
        let mut seen = BTreeSet::from([holding]);
        let mut above = table.get(holding).and_then(|row| row.superior);
        while let Some(row) = above.filter(|&above| seen.insert(above)) {
            let row = table.get(row);
            chain.add_above(row.as_ref().and_then(|row| row.holder));
            above = row.and_then(|row| row.superior);
        }
        let mut below = vec![holding];
        while let Some(superior) = below.pop() {
            for &inferior in self.inferiors.get(&superior).into_iter().flatten() {
                if !seen.insert(inferior) {
                    continue;
                }
                let row = table.get(inferior);
                if let Some(Holder::Household(household)) = row.and_then(|row| row.holder) {
                    chain.households.insert(household);
                }
                below.push(inferior);
            }
        }
        chain
    }
}

/// A household, with what decides what it may come to hold.
struct Claimant<'a> {
    household: Handle<Household>,
    /// The key of its draws.
    key: u64,
    /// Its class, or `None` if it is an institution.
    class: Option<(u8, &'a Class)>,
    /// The statuses of its head.
    statuses: Vec<&'a Status>,
    /// The actor whose family it is, or that keeps it.
    of_actor: Option<Handle<Actor>>,
    /// Its home, as an index into the homes.
    home: Option<usize>,
    /// The lot of its home, and the centre of that.
    lot: Option<Handle<Parcel>>,
    centre: Option<Point>,
    /// Whether it holds the lot that it lives on.
    holds_lot: bool,
}

impl Claimant<'_> {
    /// Whether it is an ordinary household, of the class `wanted` if there is one, that may hold on
    /// the tenure.
    fn may_hold(&self, wanted: Option<u8>, tenure: &Tenure, society: &SocietySection) -> bool {
        self.class.is_some_and(|(class, _)| {
            wanted.is_none_or(|wanted| wanted == class)
                && tenure.admits_household(&self.statuses, society)
        })
    }

    /// Whether it may hold on the lot's tenure, and is of the lot's class if the document gives it.
    /// All the lots of one class and one tenure have the same answer.
    fn qualifies(&self, lot: &Lot<'_>, society: &SocietySection) -> bool {
        self.may_hold(lot.class, lot.tenure.1, society)
    }

    /// Whether it has no part in a chain, by itself or through the actor whose family it is or that
    /// keeps it.
    fn is_outside(&self, chain: &Chain) -> bool {
        let of_actor = self.of_actor;
        !chain.households.contains(&self.household)
            && of_actor.is_none_or(|actor| !chain.actors.contains(&actor))
    }

    /// Whether it neither lives on the lot nor has a part in the chain of the lot's holding.
    fn is_apart_from(&self, lot: &Lot<'_>, chain: &Chain) -> bool {
        self.lot != Some(lot.parcel) && self.is_outside(chain)
    }
}

/// The households of the run, in the order in which they are planned.
fn claimants<'a>(
    start: Start<'a>,
    homes: &[Home<'_>],
    planned: &[Planned<'_>],
    made: &Made<'_>,
    actors: &BTreeMap<Handle<ActorFeature>, Handle<Actor>>,
    document: &Document,
) -> Vec<Claimant<'a>> {
    let society = &start.ruleset.mechanisms.society;
    let statuses: Vec<Vec<&Status>> = society
        .dimensions
        .iter()
        .map(|dimension| {
            let statuses = society.statuses.iter();
            let statuses = statuses.filter(|status| status.dimension == dimension.id);
            statuses.collect()
        })
        .collect();
    let rows = document.holdings.holdings().table();
    let lots_held: BTreeSet<_> = rows
        .iter()
        .filter_map(|holding| rows.get(holding))
        .filter_map(|row| match (row.holder, row.object) {
            (Some(Holder::Household(household)), Object::Parcel(lot)) => Some((household, lot)),
            _ => None,
        })
        .collect();
    let claimant = |(planned, &household): (&Planned<'_>, &Handle<Household>)| {
        let head = made.population.members(household).next();
        let held = head.map_or_else(Vec::new, |(_, head)| {
            let held = statuses.iter().zip(head.statuses);
            held.filter_map(|(statuses, at)| statuses.get(usize::from(at)).copied())
                .collect()
        });
        let authored = planned
            .authored
            .and_then(|authored| start.layers.actors.households.get(authored));
        let of_actor = authored.and_then(|(_, row)| row.keeper.or(row.family_of));
        let lot = planned.home.map(|home| homes[home].parcel);
        Claimant {
            household,
            key: text_key(planned.key.as_str()),
            class: match &planned.options {
                Options::Institution(_) => None,
                Options::Classes(classes) => {
                    let class = society.classes.iter().nth(usize::from(classes[0]));
                    class.map(|class| (classes[0], class))
                }
            },
            statuses: held,
            of_actor: of_actor.and_then(|actor| actors.get(&actor).copied()),
            home: planned.home,
            lot,
            centre: lot.and_then(|lot| centre(start, lot)),
            holds_lot: lot.is_some_and(|lot| lots_held.contains(&(household, lot))),
        }
    };
    planned.iter().zip(made.households).map(claimant).collect()
}

/// Finds the landlords of `lots`, which are let by households that the document leaves open. This
/// is the one place that says who the landlords are and which lots each has.
///
/// They are the households of the richest band of wealth that any household of the run has. If no
/// class has a band, they are those that hold the lot they live on, or if there are none, all. For
/// a lot whose class the document gives, they are the households of that class. Each lot in order
/// goes to the one with the fewest so far, and of several, to the first by a draw for each.
fn landlords(
    start: Start<'_>,
    claimants: &[Claimant<'_>],
    lots: &[Lot<'_>],
    document: &mut Document,
) {
    let society = &start.ruleset.mechanisms.society;
    let band = |class: &Class| {
        let band = class.wealth_band.as_ref()?;
        let mut bands = society.wealth_bands.iter();
        bands.position(|declared| declared.id == *band)
    };
    let richest = claimants.iter().filter_map(|claimant| claimant.class);
    let richest = richest.filter_map(|(_, class)| band(class)).max();
    let mut ordinary = claimants.iter().filter(|claimant| claimant.class.is_some());
    let some_hold_lots = ordinary.any(|claimant| claimant.holds_lot);
    let is_landlord = |claimant: &Claimant<'_>| match richest {
        Some(_) => claimant.class.and_then(|(_, class)| band(class)) == richest,
        None => claimant.holds_lot || !some_hold_lots,
    };

    // The landlords for each class and tenure, each as the number of lots that they have, their
    // draw and their index.
    let mut had = vec![0_u32; claimants.len()];
    let mut pools: BTreeMap<_, BTreeSet<(u32, u64, usize)>> = BTreeMap::new();
    for lot in lots {
        let pool = pools.entry((lot.class, lot.tenure.0)).or_insert_with(|| {
            let landlords = claimants.iter().enumerate().filter(|(_, claimant)| {
                claimant.qualifies(lot, society) && (lot.class.is_some() || is_landlord(claimant))
            });
            let turn = |key| random(start.seed, key, 0, purpose::LANDLORD_TURN, 0);
            landlords
                .map(|(at, claimant)| (had[at], turn(claimant.key), at))
                .collect()
        });
        let chain = document.chain(lot.holding);
        let mut apart = pool.iter().copied();
        let next = apart.find(|&(_, _, at)| claimants[at].is_apart_from(lot, &chain));
        let Some((lots_had, turn, at)) = next else {
            continue;
        };
        for pool in pools.values_mut() {
            if pool.remove(&(lots_had, turn, at)) {
                pool.insert((lots_had + 1, turn, at));
            }
        }
        had[at] += 1;
        let landlord = Holder::Household(claimants[at].household);
        document.holdings.set_holder(lot.holding, Some(landlord));
    }
}

/// Finds the holders of `lots`, which are not let and by which nobody lives, such as gardens. Each
/// in order goes to a household that holds the lot it lives on, or if none of those may have it,
/// to any that has a home: to one with the fewest so far, and of those to the nearest, and of
/// several as near to the first in the order of the homes.
fn nearest(
    start: Start<'_>,
    claimants: &[Claimant<'_>],
    lots: &[Lot<'_>],
    document: &mut Document,
) {
    let society = &start.ruleset.mechanisms.society;
    let mut had = vec![0; claimants.len()];
    // The households for each class and tenure that hold the lot they live on, and that do not.
    let mut pools = BTreeMap::new();
    for lot in lots {
        let Some(from) = lot.centre else {
            continue;
        };
        let chain = document.chain(lot.holding);
        let next = [true, false].into_iter().find_map(|holds_lot| {
            let pool = pools
                .entry((lot.class, lot.tenure.0, holds_lot))
                .or_insert_with(|| {
                    let claimants = claimants.iter().enumerate().filter(|(_, claimant)| {
                        claimant.holds_lot == holds_lot && claimant.qualifies(lot, society)
                    });
                    let homes = claimants
                        .filter_map(|(at, claimant)| Some((claimant.centre?, at, had[at])));
                    Nearby::new(homes.collect())
                });
            pool.nearest(from, |at| claimants[at].is_apart_from(lot, &chain))
        });
        let Some(at) = next else {
            continue;
        };
        had[at] += 1;
        for pool in pools.values_mut() {
            pool.add_lot(at);
        }
        let holder = Holder::Household(claimants[at].household);
        document.holdings.set_holder(lot.holding, Some(holder));
    }
}

/// The leases of the households that live neither by a holding of the document nor in a home of the
/// actor whose family they are or that keeps them. Each holds its home of whoever holds that, on
/// the first of the ruleset's tenures that is a lease that it may have.
fn leases(
    start: Start<'_>,
    homes: &[Home<'_>],
    made: &Made<'_>,
    claimants: &[Claimant<'_>],
    document: &Document,
) -> Vec<HoldingRow> {
    let mechanisms = &start.ruleset.mechanisms;
    let (section, society) = (&mechanisms.holdings, &mechanisms.society);
    let lease = |claimant: &Claimant<'_>| {
        let at = claimant.home?;
        let home = &homes[at];
        if home.lives_by.is_some() {
            return None;
        }
        let superior = *document.of_features.get(&home.held?)?;
        let lessor = document.holdings.holdings().table().get(superior)?.holder?;
        if claimant.of_actor.map(Holder::Actor) == Some(lessor) {
            return None;
        }
        let share = society.dwelling_shares.get(home.share.as_str());
        let by_night = share.is_some_and(|share| share.by_night);
        let fits = |tenure: &Tenure| {
            is_lease(tenure, by_night) && tenure.admits_household(&claimant.statuses, society)
        };
        let mut tenures = (0..=u8::MAX).zip(&section.tenures);
        let (tenure, _) = tenures.find(|(_, tenure)| fits(tenure))?;
        Some(HoldingRow {
            feature: None,
            object: Object::Dwelling(made.dwellings[at]),
            tenure,
            superior: Some(superior),
            holder: Some(Holder::Household(claimant.household)),
        })
    };
    // The households with homes are planned in the order of the homes.
    claimants.iter().filter_map(lease).collect()
}

/// Whether a dwelling is let on the tenure, of any holder: by the night, or for years or at will.
fn is_lease(tenure: &Tenure, by_night: bool) -> bool {
    let term = match tenure.term {
        TenureTerm::Night {} => by_night,
        TenureTerm::Years { .. } | TenureTerm::Will {} => !by_night,
        _ => false,
    };
    term && tenure.holds(ObjectKind::Dwelling) && matches!(tenure.superior, Superior::Any {})
}

#[cfg(test)]
mod tests;
