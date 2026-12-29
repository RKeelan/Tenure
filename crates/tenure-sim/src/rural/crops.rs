//! The crops that are grown, the land they have, and the seed that they take.
//!
//! "Farm stock" in `docs/specs/run-state.md` and "What its animals eat" in
//! `docs/specs/population.md` specify the seed.

use std::collections::BTreeMap;

use tenure_core::fixed::Quantity;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::calendar::DateExpr;
use tenure_core::ruleset::production::{Course, Crop};
use tenure_core::table::Handle;

use super::produce::Conversion;
use super::{RuralUnits, WorkedLand};
use crate::accounts::Good;
use crate::holdings::Holdings;
use crate::needs::filling::Goods;
use crate::needs::good_position;
use crate::population::Household;
use crate::switches::is_in_force;

/// The parts in which the share of a kind of land that a crop has is counted.
pub(crate) const LAND_PARTS: u128 = 1_000_000;

/// The square metres of a hectare.
const HECTARE: u128 = 10_000;

/// The crops that are grown.
pub(crate) fn crops(ruleset: &Ruleset) -> impl Iterator<Item = &Crop> {
    let crops = ruleset.mechanisms.production.crops.iter();
    crops.filter(|crop| is_in_force(ruleset, crop.when.as_ref()))
}

/// The kind of land on which a crop is grown, as its position among the ruleset's.
pub(crate) fn field(ruleset: &Ruleset, crop: &Crop) -> u8 {
    let land_use = ruleset.mechanisms.production.land_use.as_ref();
    let mut kinds = land_use.into_iter().flat_map(|land_use| &land_use.kinds);
    let kind = kinds.position(|kind| kind.id == crop.land_kind);
    let kind = kind.and_then(|kind| u8::try_from(kind).ok());
    kind.expect("a run has room for the ruleset's kinds of land, and loading resolves them")
}

/// The last day of a span of days, the first time that it ends on the day `from` or later. It is
/// `None` if its days are not worked out.
pub(crate) fn last_day(ruleset: &Ruleset, span: &DateExpr, from: i64) -> Option<i64> {
    let mechanisms = &ruleset.mechanisms;
    let calendar = &mechanisms.time.calendar;
    calendar.next_last_day(span, &mechanisms.production.crops, from)
}

/// The share of its kind of land that a crop is grown on in a year, in [`LAND_PARTS`], as the
/// crop of a course and as a second crop.
pub(crate) fn share_of_land(ruleset: &Ruleset, crop: &Crop) -> u128 {
    let land_use = ruleset.mechanisms.production.land_use.as_ref();
    let kind = land_use.and_then(|land_use| land_use.kinds.get(crop.land_kind.as_str()));
    let courses = kind.map_or(&[][..], |kind| &kind.courses);
    let shares = courses.iter().map(|course| {
        let Course::Crop {
            crop: first,
            share,
            second_crop,
        } = course
        else {
            return 0;
        };
        let second = second_crop.as_ref().filter(|second| second.crop == crop.id);
        let second = second.map_or(0, |second| second.share.get());
        let first = if *first == crop.id { 1000 } else { 0 };
        u128::from(share.get()) * u128::from(first + second)
    });
    shares.sum()
}

/// The square metres of each kind of land that people work, by the position of the kind among the
/// ruleset's.
pub(crate) fn areas(land: &[WorkedLand]) -> BTreeMap<u8, u64> {
    let mut areas = BTreeMap::new();
    for land in land {
        *areas.entry(land.kind).or_default() += land.area;
    }
    areas
}

/// The square metres of each kind of land that each household of the city works, by the position of the
/// kind among the ruleset's. Those that work none are left out.
pub(crate) fn worked_by_city(
    rural: &RuralUnits,
    holdings: &Holdings,
) -> BTreeMap<Handle<Household>, BTreeMap<u8, u64>> {
    let mut worked: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
    for (household, holding) in rural.worked_by_city(holdings) {
        let of_household = worked.entry(household).or_default();
        *of_household.entry(holding.kind).or_default() += u64::from(holding.area);
    }
    worked
}

/// The seed of each crop that is sown before its next harvest, in the ruleset's order.
pub(crate) struct Seeds(Vec<Seed>);

struct Seed {
    good: Good,
    /// How much of it a hectare of the crop takes.
    per_hectare: u128,
    /// The kind of land on which the crop is grown.
    field: u8,
    /// The share of that land which it is grown on, in [`LAND_PARTS`].
    share: u128,
}

impl Seeds {
    /// The seeds on a date, in days from 1 January 1970 in the modern calendar. A crop whose dates
    /// are not worked out has none.
    pub(crate) fn read(ruleset: &Ruleset, date: i64) -> Self {
        let sown = crops(ruleset).filter_map(|crop| {
            let (seed, sowing) = crop.seed.as_ref().zip(crop.sowing.as_ref())?;
            let sowing = last_day(ruleset, sowing, date)?;
            let harvest = last_day(ruleset, &crop.harvest, date)?;
            (sowing < harvest).then(|| Seed {
                good: Good(good_position(ruleset, &seed.good)),
                per_hectare: seed.quantity.get().0.unsigned_abs().into(),
                field: field(ruleset, crop),
                share: share_of_land(ruleset, crop),
            })
        });
        Self(sown.collect())
    }

    /// The seed for the next sowing of some land, given as the square metres of each kind by its
    /// position among the ruleset's, or `None` if it is too much to count. A good that is the seed
    /// of several crops may be there several times.
    pub(crate) fn on(&self, land: &BTreeMap<u8, u64>) -> Option<Vec<(Good, Quantity)>> {
        let sown = self.0.iter().filter_map(|seed| {
            let area = land.get(&seed.field).filter(|&&area| area > 0)?;
            Some((seed, u128::from(*area) * seed.share))
        });
        let sown = sown.map(|(seed, area)| {
            let quantity = area.checked_mul(seed.per_hectare)?;
            let quantity = quantity.div_ceil(LAND_PARTS * HECTARE);
            Some((seed.good, Quantity(i64::try_from(quantity).ok()?)))
        });
        sown.collect()
    }

    /// How much of `store` is seed for the next sowing of some land, given as for [`Self::on`].
    /// What `conversions` can still make of the store, such as grain of sheaves, counts as part of
    /// the seed, so that much less of the grain is. If the seed is too much to count, it is all of
    /// the store.
    pub(crate) fn kept(
        &self,
        land: &BTreeMap<u8, u64>,
        conversions: &[Conversion],
        store: &Goods,
    ) -> Goods {
        let Some(seed) = self.on(land) else {
            return store.clone();
        };
        let mut kept = Goods::new();
        for (good, quantity) in seed {
            let sum = kept.entry(good.0).or_default();
            *sum = quantity.0.saturating_add(*sum);
        }
        for conversion in conversions {
            let sheaves = store.get(&conversion.from).copied().unwrap_or(0);
            for (good, made) in conversion.made_of(sheaves) {
                let kept = kept.entry(good);
                kept.and_modify(|kept| *kept = kept.saturating_sub(made));
            }
        }
        kept.retain(|good, kept| {
            *kept = store.get(good).copied().unwrap_or(0).min(*kept);
            *kept > 0
        });
        kept
    }
}
