//! Water: what the people of the city's dwellings need to drink and use, against what the city
//! provides.
//!
//! The document gives no feature of water a capacity, so a city with any water drawn is not
//! measured. Nor is one with a recipe that yields water, such as a waterworks', which the ruleset
//! limits only by the hands that work it. What remains is what buildings provide.

use super::{RATION, WATER_SHORT, available, establishments, needed, people, worth};
use crate::finding::{Finding, Severity};
use crate::ruleset::Ruleset;
use crate::ruleset::goods::Need;
use crate::ruleset::production::Venue;
use crate::ruleset::settlements::{OutletServes, WaterRole};
use crate::validate::Context;
use crate::validate::topology::{count, measure};

/// Reports a city that provides less water than its people need. A city with water drawn, or no
/// dwellings, does not read the ruleset.
pub(super) fn check(context: &mut Context<'_>) -> Option<Finding> {
    let layers = context.layers();
    let dwellings = layers.dwellings.len();
    if dwellings == 0 || !layers.physical.water.is_empty() {
        return None;
    }
    let ruleset = context.ruleset()?;
    let worths = worth::of_need(ruleset, |need| is_water(ruleset, need))?;
    let goods = &ruleset.mechanisms.goods.goods;
    let in_cisterns = |good: &str| {
        let flow = goods.get(good).and_then(|good| good.flow.as_ref());
        flow.is_some_and(|flow| flow.cistern)
    };
    if worths.keys().any(|good| in_cisterns(good.as_str())) {
        return None;
    }
    let mut provided = 0_u128;
    for (_, handle) in layers.physical.structures.index().iter() {
        let Some((_, row)) = context.get(&layers.physical.structures, handle) else {
            continue;
        };
        let work = ruleset.mechanisms.settlements.works.get(row.kind.as_str());
        for flow in work
            .and_then(|work| work.building())
            .map_or(&[][..], |building| &building.flows)
        {
            let worth = worths.get(&flow.good).copied().unwrap_or(0);
            let capacity = worth::positive(flow.capacity.get().0);
            provided = provided.checked_add(worth.checked_mul(capacity)?)?;
        }
    }
    let establishments = establishments(context, ruleset);
    let made = ruleset.mechanisms.production.recipes.iter().any(|recipe| {
        let here = match &recipe.venue {
            Venue::Establishment { establishment_kind } => {
                establishments.contains(establishment_kind)
            }
            _ => true,
        };
        here && recipe
            .outputs
            .iter()
            .any(|output| worths.contains_key(&output.good))
    });
    if made {
        return None;
    }
    let need = needed(people::of_dwellings(context, ruleset)?);
    let provided = available(provided);
    if need <= provided {
        return None;
    }
    // The least of any of the goods that a ration is, in thousandths of its unit.
    let ration = worths.values().map(|worth| RATION / worth).min()?;
    let message = format!(
        "If every dwelling is lived in all year, the people of the city's {dwellings} dwellings \
         need the water of at least {need} grown men a day, and the city provides that of \
         {provided}: it has no well, spring, river or other water, only what its buildings give. \
         Draw the wells, fountains or river the people take their water from."
    );
    Some(
        Finding::new(Severity::Error, WATER_SHORT, Vec::new(), message)
            .with("rations_needed", measure(need))
            .with("rations_provided", measure(provided))
            .with("ration", measure(ration))
            .with("dwellings", count(dwellings)),
    )
}

/// Whether a need is of water: every good that fills it is a flow good, measured and not counted
/// as a bath or an attendance is, that some kind of outlet of the water networks serves.
fn is_water(ruleset: &Ruleset, need: &Need) -> bool {
    let Some(water) = &ruleset.mechanisms.settlements.water else {
        return false;
    };
    need.members.iter().all(|member| {
        let good = ruleset.mechanisms.goods.goods.get(member.good.as_str());
        good.is_some_and(|good| good.is_flow() && !good.unit.is_counted())
            && water.kinds.iter().any(|kind| {
                matches!(
                    &kind.role,
                    WaterRole::Outlet {
                        serves: OutletServes::Facility { good, .. },
                        ..
                    } if *good == member.good
                )
            })
    })
}
