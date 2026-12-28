//! The date on which a run starts, and the grain, the teams and the seed of the households that
//! farm.
//!
//! "The first day" and "Farm stock" in `docs/specs/run-state.md` specify the rules.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use tenure_core::document::Id;
use tenure_core::fixed::Quantity;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::calendar::DateExpr;
use tenure_core::ruleset::production::Crop;
use tenure_core::table::Handle;

use super::harvest::{LAND_PARTS, amount, share_of_land};
use crate::accounts::Good;
use crate::holdings::Holdings;
use crate::populate::PopulateError;
use crate::population::Household;
use crate::rural::RuralUnits;
use crate::switches::is_in_force;

/// The square metres of a hectare.
pub(super) const HECTARE: u64 = 10_000;

/// The day on which a run that starts in `year` starts, as a number of days from 1 January 1970 in
/// the modern calendar. It is the day after the main grain harvest, or the first day of the year if
/// there is none.
pub(in crate::populate) fn first_day(ruleset: &Ruleset, year: i32) -> Result<i64, PopulateError> {
    let calendar = &ruleset.mechanisms.time.calendar;
    let year = calendar.first_day_of(year);
    let year = year.ok_or(PopulateError::NotModernYear)?;
    match main_crop(ruleset) {
        Some(crop) => Ok(harvested(ruleset, crop, year)? + 1),
        None => Ok(year),
    }
}

/// The crop whose harvest is the main one: that of the staple which the most classes work at home,
/// and the first of those in the ruleset's order. It is `None` if no such staple is grown.
fn main_crop(ruleset: &Ruleset) -> Option<&Crop> {
    let classes = &ruleset.mechanisms.society.classes;
    let eaten = crops(ruleset).filter_map(|crop| {
        let staples = classes.iter().filter_map(|class| class.staple.as_ref());
        let classes = staples.filter(|staple| is_sown_with(crop, &staple.good));
        let classes = classes.count();
        (classes > 0).then_some((classes, crop))
    });
    // The first of equals is the least.
    let main = eaten.min_by_key(|&(classes, _)| Reverse(classes));
    main.map(|(_, crop)| crop)
}

/// The crops that are grown.
pub(super) fn crops(ruleset: &Ruleset) -> impl Iterator<Item = &Crop> {
    let crops = ruleset.mechanisms.production.crops.iter();
    crops.filter(|crop| is_in_force(ruleset, crop.when.as_ref()))
}

/// Whether a crop is sown with a good. A grain is its own seed, so such a crop yields that grain,
/// even where it is stored in the sheaf.
fn is_sown_with(crop: &Crop, good: &Id) -> bool {
    crop.seed.as_ref().is_some_and(|seed| seed.good == *good)
}

/// The last day of the first harvest of a crop to end on the day `from` or later.
pub(super) fn harvested(ruleset: &Ruleset, crop: &Crop, from: i64) -> Result<i64, PopulateError> {
    last_day(ruleset, &crop.harvest, from).ok_or_else(|| PopulateError::Undated {
        crop: crop.id.clone(),
    })
}

/// The last day of the last harvest of a crop to end on the day `to` or earlier.
pub(super) fn last_harvested(
    ruleset: &Ruleset,
    crop: &Crop,
    to: i64,
) -> Result<i64, PopulateError> {
    let mechanisms = &ruleset.mechanisms;
    let calendar = &mechanisms.time.calendar;
    let day = calendar.previous_last_day(&crop.harvest, &mechanisms.production.crops, to);
    day.ok_or_else(|| PopulateError::Undated {
        crop: crop.id.clone(),
    })
}

/// The last day of a span of days, the first time that it ends on the day `from` or later. It is
/// `None` if its days are not worked out.
fn last_day(ruleset: &Ruleset, span: &DateExpr, from: i64) -> Option<i64> {
    let mechanisms = &ruleset.mechanisms;
    let calendar = &mechanisms.time.calendar;
    calendar.next_last_day(span, &mechanisms.production.crops, from)
}

/// What the households that work land have for it.
pub(super) struct Farms {
    /// The staple that each class works at home, if it is grown.
    staples: Vec<Option<Staple>>,
    teams: Vec<Team>,
    seeds: Vec<Seed>,
    /// The square metres of each kind of land that each household works, by the position of the
    /// kind among the ruleset's.
    worked: BTreeMap<Handle<Household>, BTreeMap<u8, u64>>,
}

/// A staple that is grown.
struct Staple {
    good: Good,
    /// The kinds of land on which it is grown, each with the days from the first day of the run to
    /// the end of the next harvest there, counting both.
    fields: Vec<(u8, u32)>,
}

/// So much of a good as works so much land, for a task of some crops.
struct Team {
    good: Good,
    quantity: i64,
    /// The land that it works, in square metres.
    area: u64,
    /// The kinds of land on which those crops are grown.
    fields: BTreeSet<u8>,
}

/// The seed of a crop that is sown before its next harvest.
struct Seed {
    good: Good,
    /// How much of it a hectare of the crop takes.
    per_hectare: u128,
    /// The kind of land on which the crop is grown.
    field: u8,
    /// The share of that land which it is grown on, in [`LAND_PARTS`].
    share: u128,
}

impl Farms {
    /// Reads who works what. `first_day` is that of the run, as [`first_day`] gives it.
    pub(super) fn read(
        ruleset: &Ruleset,
        rural: &RuralUnits,
        holdings: &Holdings,
        first_day: i64,
    ) -> Result<Self, PopulateError> {
        let mut worked: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
        for (household, holding) in rural.worked_by_city(holdings) {
            let of_household = worked.entry(household).or_default();
            *of_household.entry(holding.kind).or_default() += u64::from(holding.area);
        }
        let classes = ruleset.mechanisms.society.classes.iter();
        let staples = classes.map(|class| {
            let Some(staple) = &class.staple else {
                return Ok(None);
            };
            let grown = crops(ruleset).filter(|crop| is_sown_with(crop, &staple.good));
            let fields = grown.map(|crop| {
                let days = harvested(ruleset, crop, first_day)? - first_day + 1;
                let days = u32::try_from(days);
                let days = days.map_err(|_| PopulateError::FarHarvest {
                    crop: crop.id.clone(),
                })?;
                Ok((field(ruleset, crop), days))
            });
            Ok(Some(Staple {
                good: good(ruleset, &staple.good),
                fields: fields.collect::<Result<_, PopulateError>>()?,
            }))
        });
        Ok(Self {
            staples: staples.collect::<Result<_, PopulateError>>()?,
            teams: teams(ruleset),
            seeds: seeds(ruleset, first_day),
            worked,
        })
    }

    /// The grain that a household of a class grows and eats, and the days until more of it is in.
    /// It is `None` if the household works no land on which its class's staple is grown.
    pub(super) fn own_grain(&self, class: u8, household: Handle<Household>) -> Option<(Good, u32)> {
        let staple = self.staples[usize::from(class)].as_ref()?;
        let worked = self.worked.get(&household)?;
        let fields = staple.fields.iter();
        let fields = fields.filter(|(kind, _)| worked.get(kind).is_some_and(|&area| area > 0));
        let days = fields.map(|&(_, days)| days).min()?;
        Some((staple.good, days))
    }

    /// The teams that the land which a household works fills, or `None` if they are too much to
    /// count. A good that several tasks take is had once, in the most that any of them needs.
    pub(super) fn teams_of(&self, household: Handle<Household>) -> Option<Vec<(Good, Quantity)>> {
        let Some(worked) = self.worked.get(&household) else {
            return Some(Vec::new());
        };
        let mut most: BTreeMap<_, i64> = BTreeMap::new();
        for team in &self.teams {
            let area = team.fields.iter().filter_map(|kind| worked.get(kind));
            let full = area.sum::<u64>() / team.area;
            if full > 0 {
                let quantity = team.quantity.checked_mul(i64::try_from(full).ok()?)?;
                let held = most.entry(team.good).or_default();
                *held = quantity.max(*held);
            }
        }
        let goods = most.into_iter();
        Some(goods.map(|(good, held)| (good, Quantity(held))).collect())
    }

    /// The seed for the next sowing of the land that a household works, or `None` if it is too much
    /// to count. A good that is the seed of several crops may be there several times.
    pub(super) fn seed_of(&self, household: Handle<Household>) -> Option<Vec<(Good, Quantity)>> {
        let Some(worked) = self.worked.get(&household) else {
            return Some(Vec::new());
        };
        let sown = self.seeds.iter().filter_map(|seed| {
            let area = worked.get(&seed.field).filter(|&&area| area > 0)?;
            Some((seed, u128::from(*area) * seed.share))
        });
        let sown = sown.map(|(seed, area)| {
            let quantity = area.checked_mul(seed.per_hectare)?;
            let quantity = quantity.div_ceil(LAND_PARTS * u128::from(HECTARE));
            Some((seed.good, Quantity(i64::try_from(quantity).ok()?)))
        });
        sown.collect()
    }
}

/// The seeds of the crops that are sown before their next harvest, in the ruleset's order. A crop
/// whose dates are not worked out has none.
fn seeds(ruleset: &Ruleset, first_day: i64) -> Vec<Seed> {
    let sown = crops(ruleset).filter_map(|crop| {
        let (seed, sowing) = crop.seed.as_ref().zip(crop.sowing.as_ref())?;
        let sowing = last_day(ruleset, sowing, first_day)?;
        let harvest = last_day(ruleset, &crop.harvest, first_day)?;
        (sowing < harvest).then(|| Seed {
            good: good(ruleset, &seed.good),
            per_hectare: amount(seed.quantity.get()),
            field: field(ruleset, crop),
            share: share_of_land(ruleset, crop),
        })
    });
    sown.collect()
}

/// The teams that the tasks of the crops take, in the ruleset's order. Tasks that take as much of a
/// good for as much land share one, so land under different crops is counted together.
fn teams(ruleset: &Ruleset) -> Vec<Team> {
    let mut teams: Vec<Team> = Vec::new();
    for crop in crops(ruleset) {
        let field = field(ruleset, crop);
        for capital in crop.tasks.iter().flat_map(|task| &task.capital) {
            let good = good(ruleset, &capital.good);
            let quantity = capital.quantity.get().0;
            let area = u64::from(capital.hectares.get()) * HECTARE;
            let same = teams
                .iter_mut()
                .find(|team| (team.good, team.quantity, team.area) == (good, quantity, area));
            if let Some(team) = same {
                team.fields.insert(field);
            } else {
                teams.push(Team {
                    good,
                    quantity,
                    area,
                    fields: BTreeSet::from([field]),
                });
            }
        }
    }
    teams
}

/// The kind of land on which a crop is grown, as its position among the ruleset's.
pub(super) fn field(ruleset: &Ruleset, crop: &Crop) -> u8 {
    let land_use = ruleset.mechanisms.production.land_use.as_ref();
    let mut kinds = land_use.into_iter().flat_map(|land_use| &land_use.kinds);
    let kind = kinds.position(|kind| kind.id == crop.land_kind);
    let kind = kind.and_then(|kind| u8::try_from(kind).ok());
    kind.expect("a run has room for the ruleset's kinds of land, and loading resolves them")
}

pub(super) fn good(ruleset: &Ruleset, id: &Id) -> Good {
    let mut goods = ruleset.mechanisms.goods.goods.iter();
    let good = goods.position(|good| good.id == *id);
    let good = good.and_then(|good| u8::try_from(good).ok());
    Good(good.expect("loading a ruleset resolves its references"))
}

#[cfg(test)]
mod tests;
