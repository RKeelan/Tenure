//! What the rural units have left of the last harvest when a run starts, and the seed of the
//! households of the city that farm.
//!
//! "Rural units" and "Farm stock" in `docs/specs/run-state.md` specify the rules.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::fixed::Quantity;
use tenure_core::layers::Layers;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::production::{Course, Crop};
use tenure_core::table::Handle;

use self::shares::{FieldDues, SHARE_PARTS};
use super::farm::{HECTARE, crops, field, good, harvested, last_harvested};
use super::{Owners, give_goods};
use crate::accounts::{Account, Accounts, Good, Owner};
use crate::herds;
use crate::needs::NeedRules;
use crate::needs::filling::{AlikeDays, Goods, Stores};
use crate::populate::PopulateError;
use crate::rural::needs::{Diets, Masters, feed};
use crate::rural::produce::{Conversion, recipe_for};
use crate::rural::{RuralUnit, WorkedLand, sites};
use crate::span::Span;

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
    let month = FirstMonth::read(ruleset, owners);
    for ((unit, land), left) in worked.iter().zip(left) {
        let id = *units.id(*unit).expect("the unit is one of the run's");
        let opened = accounts.open(Owner::RuralUnit(id));
        let account = opened.expect("no two rural units have the same identifier");
        let goods = left.goods(ruleset);
        let goods = goods.and_then(|goods| month.stock(ruleset, owners, *unit, land, goods));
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
    fn goods(self, ruleset: &Ruleset) -> Option<UnitGoods> {
        let mut goods = self.whole?;
        let reaped = goods.keys().map(|good| good.0).collect();
        for (good, quantity) in self.part? {
            let declared = ruleset.mechanisms.goods.goods.iter().nth(good.0.into());
            let recipe = declared.and_then(|declared| recipe_for(ruleset, &declared.id));
            let Some(recipe) = recipe else {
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
        let held = goods.into_iter();
        let held = held.map(|(good, held)| Some((good.0, i64::try_from(held).ok()?)));
        Some(UnitGoods {
            held: held.collect::<Option<_>>()?,
            reaped,
        })
    }
}

/// What a rural unit has of its harvests.
struct UnitGoods {
    held: Goods,
    /// The goods of the crops that have just come in, as positions among the ruleset's.
    reaped: BTreeSet<u8>,
}

/// What the people of the rural units use in the first month of a run, and how they come by it.
struct FirstMonth {
    rules: NeedRules,
    stores: Stores,
    diets: Diets,
    masters: Masters,
    days: Vec<AlikeDays>,
    /// What they make of their own produce.
    conversions: Vec<Conversion>,
}

impl FirstMonth {
    fn read(ruleset: &Ruleset, owners: &Owners<'_>) -> Self {
        let rules = NeedRules::read(ruleset);
        let month = Span::Month.days();
        Self {
            stores: Stores::read(ruleset),
            diets: Diets::read(ruleset, &rules),
            masters: Masters::read(owners.rural, owners.holdings),
            days: AlikeDays::read(ruleset, None, &rules.marks(), owners.first_day, month),
            conversions: Conversion::read_all(ruleset),
            rules,
        }
    }

    /// All that a unit starts with: `goods`, with what its people use in the first month of what
    /// they would have made in the month before. That is what comes of a harvest that has just
    /// come in by the recipes of the unit, taken out of that harvest, and what the unit's woods
    /// and its herds yield in a month. It is `None` if that is too much to count.
    fn stock(
        &self,
        ruleset: &Ruleset,
        owners: &Owners<'_>,
        unit: Handle<RuralUnit>,
        land: &[WorkedLand],
        goods: UnitGoods,
    ) -> Option<Vec<(Good, Quantity)>> {
        let UnitGoods { mut held, reaped } = goods;
        let month = Span::Month.days();
        let gathered = [
            sites::yield_on(ruleset, land, month),
            herds::yield_on(ruleset, land, month),
        ];
        let conversions = self.conversions.iter();
        let conversions = conversions.filter(|conversion| reaped.contains(&conversion.from));
        let conversions: Vec<_> = conversions.collect();
        let of = |goods: &Goods, good: u8| goods.get(&good).copied().unwrap_or(0);

        // What they use if they may choose from all that they could have.
        let mut store = held.clone();
        for (&good, &quantity) in gathered.iter().flatten() {
            add(&mut store, good, quantity);
        }
        for conversion in &conversions {
            for (good, quantity) in conversion.made_of(of(&held, conversion.from)) {
                add(&mut store, good, quantity);
            }
        }
        let eaters = self
            .diets
            .of_unit(owners.rural, owners.population, &self.masters, unit);
        let used = feed(&self.rules, &self.stores, &eaters, &self.days, &mut store);

        let short = |held: &Goods, good: u8| (of(&used, good) - of(held, good)).max(0);
        for conversion in conversions {
            // They keep what they use of it as it is.
            let spare = of(&held, conversion.from) - of(&used, conversion.from);
            let wanted = conversion.input_for(|good| short(&held, good));
            let input = wanted.min(spare.max(0));
            add(&mut held, conversion.from, -input);
            for (good, quantity) in conversion.made_of(input) {
                let sum = held.entry(good).or_default();
                *sum = sum.checked_add(quantity)?;
            }
        }
        for (&good, &quantity) in gathered.iter().flatten() {
            let part = short(&held, good).min(quantity);
            add(&mut held, good, part);
        }
        let held = held.into_iter().filter(|&(_, held)| held > 0);
        Some(
            held.map(|(good, held)| (Good(good), Quantity(held)))
                .collect(),
        )
    }
}

/// Adds a quantity of a good to what is there, up to the most that can be counted.
fn add(goods: &mut Goods, good: u8, quantity: i64) {
    let held = goods.entry(good).or_default();
    *held = held.saturating_add(quantity);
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
