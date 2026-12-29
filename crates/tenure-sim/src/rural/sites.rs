//! The sites on the land of the rural units, such as woods and quarries.
//!
//! "Sites" in `docs/specs/economy.md` specifies them.

use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::production::Venue;

use super::WorkedLand;
use crate::needs::filling::Goods;
use crate::switches::is_in_force;

/// The square metres of a hectare.
const HECTARE: u64 = 10_000;

/// What the sites on `land` yield in so many days, worked as far as their capacity goes. Each kind
/// of land has as many sites as it has room for, and each is worked by the first recipe for its
/// kind of site that takes no input and has no season.
pub(crate) fn yield_on(ruleset: &Ruleset, land: &[WorkedLand], days: u32) -> Goods {
    let production = &ruleset.mechanisms.production;
    let land_use = production.land_use.as_ref();
    let kinds = land_use.into_iter().flat_map(|land_use| &land_use.kinds);
    let goods = &ruleset.mechanisms.goods.goods;
    let mut yielded = Goods::new();
    for (position, kind) in (0..=u8::MAX).zip(kinds) {
        let Some(site) = &kind.site else {
            continue;
        };
        let recipe = production.recipes.iter().find_map(|recipe| {
            let Venue::Site {
                site_kind,
                capacity,
            } = &recipe.venue
            else {
                return None;
            };
            let is_worked = *site_kind == site.site_kind
                && recipe.inputs.is_empty()
                && recipe.season.is_none()
                && is_in_force(ruleset, recipe.when.as_ref());
            is_worked.then_some((recipe, capacity.get()))
        });
        let Some((recipe, capacity)) = recipe else {
            continue;
        };
        let area = land.iter().filter(|land| land.kind == position);
        let area: u64 = area.map(|land| land.area).sum();
        let sites = area / (u64::from(site.hectares.get()) * HECTARE);
        let batches = u128::from(sites) * u128::from(capacity) * u128::from(days);
        for (good, declared) in (0..=u8::MAX).zip(goods) {
            let outputs = recipe.outputs.iter();
            for output in outputs.filter(|output| output.good == declared.id) {
                let quantity = u128::from(output.quantity.get().0.unsigned_abs());
                let quantity = quantity.saturating_mul(batches);
                let quantity = i64::try_from(quantity).unwrap_or(i64::MAX);
                let sum: &mut i64 = yielded.entry(good).or_default();
                *sum = sum.saturating_add(quantity);
            }
        }
    }
    yielded
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_kind_of_land_has_as_many_sites_as_it_has_room_for() {
        let rulesets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rulesets");
        let ruleset = Ruleset::read_dir(&rulesets.join("high-medieval-france")).unwrap();
        let kinds = &ruleset.mechanisms.production.land_use.as_ref().unwrap();
        let kind = |name: &str| {
            let at = kinds.kinds.iter().position(|kind| kind.id.as_str() == name);
            u8::try_from(at.unwrap()).unwrap()
        };
        let good = |name: &str| {
            let mut goods = ruleset.mechanisms.goods.goods.iter();
            let at = goods.position(|good| good.id.as_str() == name);
            u8::try_from(at.unwrap()).unwrap()
        };
        let land = |name: &str, area| WorkedLand {
            kind: kind(name),
            tenure: None,
            area,
        };
        // Ten hectares of woodland are a site, at which twelve batches a day are 42 kg each. The
        // holdings of 29 hectares are taken together.
        let wood = [
            land("woodland", 150_000),
            land("pasture", 500_000),
            land("woodland", 140_000),
        ];
        let firewood = Goods::from([(good("firewood"), 2 * 12 * 42_000 * 28)]);
        assert_eq!(yield_on(&ruleset, &wood, 28), firewood);
        let clearing = [land("woodland", 99_999)];
        let none = yield_on(&ruleset, &clearing, 28);
        assert!(none.values().all(|&quantity| quantity == 0));
    }
}
