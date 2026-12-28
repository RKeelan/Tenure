//! What the rural units have left of the last harvest when a run starts, and the seed of the
//! households of the city that farm.
//!
//! "Rural units" and "Farm stock" in `docs/specs/run-state.md` specify the rules.

use std::collections::BTreeMap;

use tenure_core::fixed::Quantity;
use tenure_core::layers::Layers;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::production::{Course, Crop, Recipe, Venue};

use self::shares::{FieldDues, SHARE_PARTS};
use super::farm::{HECTARE, crops, field, good, harvested, last_harvested};
use super::{Owners, give_goods};
use crate::accounts::{Account, Accounts, Good, Owner};
use crate::populate::PopulateError;
use crate::switches::is_in_force;

mod shares;

/// The parts in which the share of a kind of land that a crop has is counted.
pub(super) const LAND_PARTS: u128 = 1_000_000;

/// Opens an account for each rural unit, in the order of their identifiers, with what its people
/// have left of the last harvest of the land that they work. It has no money.
pub(super) fn open_rural_units(
    layers: &Layers,
    ruleset: &Ruleset,
    owners: &Owners<'_>,
    accounts: &mut Accounts,
) -> Result<(), PopulateError> {
    let units = owners.rural.units();
    let worked = owners.rural.worked_by_units(owners.holdings);
    let dues = FieldDues::read(ruleset);
    let mut left: Vec<_> = worked.iter().map(|_| Left::default()).collect();
    for crop in crops(ruleset) {
        let field = field(ruleset, crop);
        let grown = worked.iter().flat_map(|(_, land)| land);
        if !grown.into_iter().any(|land| land.kind == field) {
            continue;
        }
        let harvest = Harvest::read(ruleset, crop, &dues, owners.first_day)?;
        for ((_, land), left) in worked.iter().zip(&mut left) {
            for land in land.iter().filter(|land| land.kind == field) {
                left.add(&harvest, land.area, land.tenure);
            }
        }
    }
    for ((unit, _), left) in worked.iter().zip(left) {
        let id = *units.id(*unit).expect("the unit is one of the run's");
        let opened = accounts.open(Owner::RuralUnit(id));
        let account = opened.expect("no two rural units have the same identifier");
        let goods = left.goods(ruleset);
        let given = goods.and_then(|goods| give_goods(accounts, Account::Holder(account), goods));
        given.ok_or_else(|| {
            let row = units.table().get(*unit);
            let feature = row.expect("the unit is one of the run's").feature;
            let id = layers.region.rural_units.id(feature);
            PopulateError::TooMuch {
                what: "rural unit",
                id: id.expect("the unit is one of the document's").clone(),
            }
        })?;
    }
    Ok(())
}

/// What a crop yields, and how much of its last harvest is left.
struct Harvest {
    /// The share of its kind of land that it is grown on, in [`LAND_PARTS`].
    share: u128,
    outputs: Vec<Output>,
    /// The days for which what is left lasts, the first day of the run included.
    days: u128,
    /// The days from the end of the last harvest to that of the next, for which all of it lasts.
    year: u128,
}

/// One of the goods that a crop yields.
struct Output {
    good: Good,
    /// The product of a hectare.
    per_hectare: u128,
    /// The share of it that the holder of each tenure keeps, in [`SHARE_PARTS`].
    kept: Vec<u128>,
}

impl Harvest {
    fn read(
        ruleset: &Ruleset,
        crop: &Crop,
        dues: &FieldDues<'_>,
        first_day: i64,
    ) -> Result<Self, PopulateError> {
        let next = harvested(ruleset, crop, first_day)?;
        let last = last_harvested(ruleset, crop, first_day - 1)?;
        let tenures = &ruleset.mechanisms.holdings.tenures;
        let outputs = crop.outputs.iter().map(|output| {
            let kept = tenures.iter();
            let kept = kept.map(|tenure| SHARE_PARTS - dues.taken(crop, &output.good, &tenure.id));
            Output {
                good: good(ruleset, &output.good),
                per_hectare: amount(output.quantity.get()),
                kept: kept.collect(),
            }
        });
        Ok(Self {
            share: share_of_land(ruleset, crop),
            outputs: outputs.collect(),
            days: u128::from((next - first_day + 1).unsigned_abs()),
            year: u128::from((next - last).unsigned_abs()),
        })
    }

    /// Whether the harvest ended on the day before the run starts.
    fn has_just_come_in(&self) -> bool {
        self.days == self.year
    }
}

/// What a rural unit has left, and `None` once it is too much to count.
struct Left {
    /// The goods of the crops of which a whole harvest is left.
    whole: Option<BTreeMap<Good, u128>>,
    /// Those of the crops of which only part of one is left.
    part: Option<BTreeMap<Good, u128>>,
}

impl Default for Left {
    fn default() -> Self {
        Self {
            whole: Some(BTreeMap::new()),
            part: Some(BTreeMap::new()),
        }
    }
}

impl Left {
    /// Adds what is left of a crop from so many square metres of its kind of land, held on a
    /// tenure or in no holding.
    fn add(&mut self, harvest: &Harvest, area: u64, tenure: Option<u8>) {
        let goods = if harvest.has_just_come_in() {
            &mut self.whole
        } else {
            &mut self.part
        };
        let add = |goods: &mut BTreeMap<Good, u128>| {
            for output in &harvest.outputs {
                let kept = tenure.map(|tenure| output.kept[usize::from(tenure)]);
                let kept = kept.unwrap_or(SHARE_PARTS);
                let grown = u128::from(area) * harvest.share;
                let yielded =
                    grown.checked_mul(output.per_hectare)? / LAND_PARTS / u128::from(HECTARE);
                let lasting = yielded.checked_mul(harvest.days)? / harvest.year;
                let kept = lasting.checked_mul(kept)? / SHARE_PARTS;
                let held = goods.entry(output.good).or_default();
                *held = held.checked_add(kept)?;
            }
            Some(())
        };
        if goods.as_mut().and_then(add).is_none() {
            *goods = None;
        }
    }

    /// All the goods, each once. What is left of a part of a harvest has been worked by the
    /// recipes of the unit. It is `None` if there is too much to count.
    fn goods(self, ruleset: &Ruleset) -> Option<Vec<(Good, Quantity)>> {
        let mut goods = self.whole?;
        for (good, quantity) in self.part? {
            let Some(recipe) = recipe_for(ruleset, good) else {
                let held = goods.entry(good).or_default();
                *held = held.checked_add(quantity)?;
                continue;
            };
            let input = amount(recipe.inputs[0].quantity.get());
            for output in &recipe.outputs {
                let made = quantity.checked_mul(amount(output.quantity.get()))? / input;
                let held = goods.entry(self::good(ruleset, &output.good)).or_default();
                *held = held.checked_add(made)?;
            }
        }
        let goods = goods.into_iter();
        goods
            .map(|(good, held)| Some((good, Quantity(i64::try_from(held).ok()?))))
            .collect()
    }
}

/// The first recipe that a rural unit or its households work with the good and no other input, in
/// no season, while each switch has its default value.
fn recipe_for(ruleset: &Ruleset, input: Good) -> Option<&Recipe> {
    let mut recipes = ruleset.mechanisms.production.recipes.iter();
    recipes.find(|recipe| {
        let at_home = matches!(recipe.venue, Venue::RuralUnit {} | Venue::Household {});
        let input = matches!(&recipe.inputs[..], [one] if good(ruleset, &one.good) == input);
        at_home && input && recipe.season.is_none() && is_in_force(ruleset, recipe.when.as_ref())
    })
}

/// The share of its kind of land that a crop is grown on in a year, in [`LAND_PARTS`], as the
/// crop of a course and as a second crop.
pub(super) fn share_of_land(ruleset: &Ruleset, crop: &Crop) -> u128 {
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

/// A quantity that a ruleset gives, which is above zero.
pub(super) fn amount(quantity: Quantity) -> u128 {
    u128::from(quantity.0.unsigned_abs())
}

#[cfg(test)]
mod tests;
