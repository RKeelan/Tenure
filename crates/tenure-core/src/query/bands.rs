//! The band of wealth of each building, by which a tileset chooses how it looks.

use std::collections::BTreeMap;

use crate::document::Id;
use crate::layers::Layers;
use crate::layers::actors::Actor;
use crate::layers::holdings::{Holder, Holding, HoldingObject, HoldingRow, Party};
use crate::ruleset::Ruleset;
use crate::table::Handle;
use crate::validate::{Residents, last_holder};

/// The holdings of one parcel or dwelling, in identifier order.
type Held = Vec<(Handle<Holding>, HoldingRow)>;

/// The band of wealth that each structure of the document has, by the structure's identifier. One
/// for which the document or the ruleset gives no band is left out.
///
/// A structure with dwellings has the band of the households that live in the most dwelling floor
/// area, the poorer on a tie. A dwelling of whose household the document gives nothing does not
/// count. A structure with no dwellings has the band of its parcel's holder, unless its type can be
/// divided into dwellings. It then has the band of the household that lives there, if the document
/// gives one.
#[must_use]
pub fn starting_bands(layers: &Layers, ruleset: &Ruleset) -> BTreeMap<Id, Id> {
    let mut parcels: BTreeMap<_, Held> = BTreeMap::new();
    let mut homes: BTreeMap<_, Held> = BTreeMap::new();
    for (_, handle) in layers.holdings.index().iter() {
        let Some((_, row)) = layers.holdings.get(handle) else {
            continue;
        };
        match row.object {
            HoldingObject::Parcel(parcel) => {
                parcels.entry(parcel).or_default().push((handle, row));
            }
            HoldingObject::Dwelling(home) => homes.entry(home).or_default().push((handle, row)),
            HoldingObject::RuralUnit(..) => {}
        }
    }

    // The floor area of each band in each structure that has dwellings.
    let structures = &layers.physical.structures;
    let mut divided: BTreeMap<_, BTreeMap<&Id, u64>> = BTreeMap::new();
    let mut residents = Residents::default();
    for (_, handle) in layers.dwellings.index().iter() {
        let Some((_, row)) = layers.dwellings.get(handle) else {
            continue;
        };
        let areas = divided.entry(row.structure).or_default();
        let held = homes.get(&handle).or_else(|| {
            let (_, structure) = structures.get(row.structure)?;
            parcels.get(&structure.parcel)
        });
        let resident = held.and_then(|held| residents.resident(ruleset, held));
        if let Some(band) = resident.and_then(|holder| band_of(layers, ruleset, holder)) {
            *areas.entry(band).or_default() += u64::from(row.floor_area);
        }
    }

    let bands = &ruleset.mechanisms.society.wealth_bands;
    let works = &ruleset.mechanisms.settlements.works;
    let mut shown = BTreeMap::new();
    for (id, handle) in structures.index().iter() {
        let Some((_, structure)) = structures.get(handle) else {
            continue;
        };
        let held = parcels.get(&structure.parcel);
        let kind = works.get(structure.kind.as_str());
        let building = kind.and_then(|kind| kind.building());
        let band = if let Some(areas) = divided.get(&handle) {
            // Bands are listed from the poorest, and the last of equal keys is the greatest.
            let poorest_last = bands.iter().rev().map(|band| &band.id);
            poorest_last
                .filter(|band| areas.contains_key(band))
                .max_by_key(|band| areas.get(band))
        } else {
            let holder = if building.is_some_and(|building| !building.shares.is_empty()) {
                held.and_then(|held| residents.resident(ruleset, held))
            } else {
                held.and_then(|held| Some(last_holder(held)?.1))
            };
            holder.and_then(|holder| band_of(layers, ruleset, holder))
        };
        if let Some(band) = band {
            shown.insert(id.clone(), band.clone());
        }
    }
    shown
}

/// The band of a holder: of the class of a household, or of the kind of an actor. An
/// institutional household has the band of its keeper.
fn band_of<'r>(layers: &Layers, ruleset: &'r Ruleset, holder: &Holder) -> Option<&'r Id> {
    let class = match holder {
        Holder::Open(open) => open.class.clone(),
        Holder::Party(Party::Actor(actor)) => return actor_band(layers, ruleset, *actor),
        Holder::Party(Party::Household(household)) => {
            let (_, row) = layers.actors.households.get(*household)?;
            if let Some(keeper) = row.keeper {
                return actor_band(layers, ruleset, keeper);
            }
            row.class
        }
    };
    let classes = &ruleset.mechanisms.society.classes;
    classes.get(class?.as_str())?.wealth_band.as_ref()
}

fn actor_band<'r>(layers: &Layers, ruleset: &'r Ruleset, actor: Handle<Actor>) -> Option<&'r Id> {
    let (_, row) = layers.actors.actors.get(actor)?;
    let kinds = &ruleset.mechanisms.actors.actors;
    kinds.get(row.kind.as_str())?.wealth_band.as_ref()
}

#[cfg(test)]
mod tests;
