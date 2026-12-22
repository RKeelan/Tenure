//! The people of the city's dwellings, and what they eat and drink at the least.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use super::RATION;
use crate::layers::holdings::{Holder, HoldingObject, Party};
use crate::ruleset::Ruleset;
use crate::ruleset::work::Residence;
use crate::validate::Context;

/// What people consume in a day at the least, each in billionths of a ration.
struct Appetite {
    /// A grown person of the age and sex that consume least.
    grown: u128,
    /// Anyone, of the age and sex that consume least.
    other: u128,
    /// The fewest persons of a household, by any row of priors.
    persons: u32,
}

impl Appetite {
    fn read(ruleset: &Ruleset) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let priors = mechanisms.generation.priors.iter();
        let persons = priors
            .filter_map(|prior| prior.people.as_ref()?.household_size.as_ref())
            .map(|size| size.least.get())
            .min();
        // The age at which some labour group does the whole of an adult's work.
        let adulthood = mechanisms
            .work
            .labour_groups
            .iter()
            .filter(|group| group.share.get() >= 1000)
            .map(|group| {
                let least = group.age.as_ref().and_then(|age| age.at_least.as_ref());
                least.map_or(0, |age| age.get())
            })
            .min()
            .unwrap_or(0);
        let least = |from: u32| {
            let bands = mechanisms.society.scale.iter().filter(|band| {
                let below = band.age.as_ref().and_then(|age| age.below.as_ref());
                below.is_none_or(|below| below.get() > from)
            });
            let share = bands.map(|band| band.share.get()).min().unwrap_or(1000);
            u128::from(share) * (RATION / 1000)
        };
        Self {
            grown: least(adulthood),
            other: least(0),
            persons: persons.unwrap_or(1).max(1),
        }
    }

    /// What a household of `persons` consumes, one of them grown.
    fn household(&self, persons: u32) -> u128 {
        self.grown + u128::from(persons.saturating_sub(1)) * self.other
    }
}

/// The least that the people of the city's dwellings consume in a day, in billionths of a ration,
/// with every dwelling lived in. What the members of institutional households consume is not part
/// of it, nor is what a household would in a dwelling that they may live in. `None` if the
/// document does not say how many an institutional household has.
pub(super) fn of_dwellings(context: &mut Context<'_>, ruleset: &Ruleset) -> Option<u128> {
    let layers = context.layers();
    let appetite = Appetite::read(ruleset);

    let mut dwellings = BTreeMap::new();
    let mut parcels = BTreeMap::new();
    for (_, handle) in layers.holdings.index().iter() {
        if let Some((_, row)) = context.get(&layers.holdings, handle) {
            match row.object {
                HoldingObject::Dwelling(dwelling) => occupy(&mut dwellings, dwelling, row.holder),
                HoldingObject::Parcel(parcel) => occupy(&mut parcels, parcel, row.holder),
                HoldingObject::RuralUnit(..) => {}
            }
        }
    }

    // Shares are listed from the largest down, so the first is the whole of a building.
    let shares = &ruleset.mechanisms.society.dwelling_shares;
    let whole = shares.iter().next().map(|share| share.id.as_str());
    let mut need = 0_u128;
    let mut of_actors: BTreeMap<_, u128> = BTreeMap::new();
    let mut of_households: BTreeMap<_, u128> = BTreeMap::new();
    for (_, handle) in layers.dwellings.index().iter() {
        let Some((_, row)) = context.get(&layers.dwellings, handle) else {
            continue;
        };
        let persons = if whole == Some(row.share.as_str()) {
            appetite.persons
        } else {
            1
        };
        let home = appetite.household(persons);
        need = need.saturating_add(home);
        let occupier = dwellings.get(&handle).or_else(|| {
            let (_, structure) = context.get(&layers.physical.structures, row.structure)?;
            parcels.get(&structure.parcel)
        });
        let homes = match occupier {
            Some(Holder::Party(Party::Actor(actor))) => of_actors.entry(*actor).or_insert(0),
            Some(Holder::Party(Party::Household(household))) => {
                of_households.entry(*household).or_insert(0)
            }
            _ => continue,
        };
        *homes = homes.saturating_add(home);
    }

    // Each authored household leaves the dwellings it occupies, or those of its actor, to be
    // counted by its own people.
    let kinds = &ruleset.mechanisms.work.institutional_households;
    let mut fewer = 0_u128;
    for (_, handle) in layers.actors.households.index().iter() {
        let Some((_, row)) = context.get(&layers.actors.households, handle) else {
            continue;
        };
        let actor = row.keeper.or(row.family_of);
        let homes = of_households
            .remove(&handle)
            .unwrap_or(0)
            .saturating_add(actor.and_then(|a| of_actors.remove(&a)).unwrap_or(0));
        let less = if let Some(kind) = &row.kind {
            let at_home = kinds
                .get(kind.as_str())
                .is_some_and(|kind| !matches!(kind.residence, Residence::Full));
            if at_home {
                homes
            } else {
                // Its members may live in any of the dwellings, each in place of a grown person.
                homes.max(appetite.grown.saturating_mul(row.size?.into()))
            }
        } else {
            let usual = appetite.persons;
            let own = appetite.household(row.size.map_or(usual, |size| size.min(usual)));
            // One that occupies none in the document lives in one of them all the same.
            let homes = if homes == 0 {
                appetite.household(usual)
            } else {
                homes
            };
            homes.saturating_sub(own)
        };
        fewer = fewer.saturating_add(less);
    }
    Some(need.saturating_sub(fewer))
}

/// Records that `holder` holds `object`. Of several holders in a chain, the occupier is taken to be
/// an authored household before an open one, whom an ordinary household fills, and that before an
/// actor.
fn occupy<K: Ord>(occupiers: &mut BTreeMap<K, Holder>, object: K, holder: Holder) {
    let rank = |holder: &Holder| match holder {
        Holder::Party(Party::Actor(_)) => 0,
        Holder::Open(_) => 1,
        Holder::Party(Party::Household(_)) => 2,
    };
    match occupiers.entry(object) {
        Entry::Vacant(vacant) => {
            vacant.insert(holder);
        }
        Entry::Occupied(mut occupied) => {
            if rank(&holder) > rank(occupied.get()) {
                occupied.insert(holder);
            }
        }
    }
}
