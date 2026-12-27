//! The land of the rural units, and who holds it when a run starts.
//!
//! "Land" in `docs/specs/run-state.md` specifies the rules. Households of the city hold land that
//! the document leaves open only in a unit where no household lives, as a town's own fields are.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::document::Id;
use tenure_core::layers::holdings::Holding as Feature;
use tenure_core::layers::region::RuralUnit as UnitFeature;
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::table::Handle;

use super::villages::Villages;
use super::{Chain, Claimant, Document};
use crate::holdings::Holder;
use crate::populate::{PopulateError, Start, check_count, position};
use crate::rural::{
    LandHolder, LandHoldingRow, LandRow, LandSuperior, MOST_BAND_ROWS, RuralUnit, RuralUnits,
};

/// A holding of land in the document, with what the ruleset declares given by position.
pub(super) struct Given {
    pub(super) feature: Handle<Feature>,
    pub(super) unit: Handle<UnitFeature>,
    pub(super) kind: u8,
    pub(super) tenure: u8,
    pub(super) held_of: Option<Handle<Feature>>,
    /// The holder whom the document names.
    pub(super) holder: Option<Holder>,
    /// The class of the households that hold it, if the document names nobody and gives one, and
    /// they don't let it as landlords.
    pub(super) class: Option<u8>,
    pub(super) number: u32,
    pub(super) area: u32,
}

/// The position of a kind of land among those of the ruleset.
pub(super) fn kind(start: Start<'_>, id: &Id) -> Result<u8, PopulateError> {
    let none = Declarations::default();
    let land_use = start.ruleset.mechanisms.production.land_use.as_ref();
    let kinds = land_use.map_or(&none, |land_use| &land_use.kinds);
    check_count("kinds of land", kinds.len())?;
    position(kinds, "kind of land", id)
}

/// Checks that a run has room for `rows` rows of numbers of people by band of age.
fn check_band_rows(rows: usize) -> Result<(), PopulateError> {
    if rows > MOST_BAND_ROWS {
        return Err(PopulateError::TooManyBandRows);
    }
    Ok(())
}

/// Makes the rural units of the document, in the order of their identifiers, with their land, the
/// holdings of it, and their households and people. The holdings that households of the city share
/// come after all the others.
pub(super) fn rural_units(
    start: Start<'_>,
    claimants: &[Claimant<'_>],
    document: &Document,
) -> Result<RuralUnits, PopulateError> {
    let mut rural = RuralUnits::default();
    let features = &start.layers.region.rural_units;
    let villages = Villages::read(start)?;
    let mut on_land: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for given in &document.land {
        on_land.entry(given.unit).or_default().push(given);
    }
    // The units, each with the classes of the households that live there, who then hold the land
    // that is open.
    let mut units = BTreeMap::new();
    let mut band_rows = 0;
    for (id, feature) in features.index().iter() {
        let Some((_, row)) = features.get(feature) else {
            continue;
        };
        let mut land = Vec::new();
        for given in &row.land {
            let kind = kind(start, &given.kind)?;
            let area = given.area;
            land.push(LandRow { kind, area });
        }
        let unit = rural.add(feature, land);
        let on_land = on_land.get(&feature).map_or(&[][..], Vec::as_slice);
        let count = villages.count(id, &row)?;
        let households = villages.households(count.households, on_land);
        let classes: BTreeSet<_> = households.iter().map(|row| row.class).collect();
        rural.add_households(unit, households);
        for people in villages.people(id, &row, &count)? {
            band_rows += people.bands.len();
            check_band_rows(band_rows)?;
            rural.add_people(unit, people.statuses, people.bond, people.bands);
        }
        units.insert(feature, (unit, classes));
    }

    let let_out: BTreeSet<_> = document
        .land
        .iter()
        .filter_map(|given| given.held_of)
        .collect();
    let mut whole: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut shared = Vec::new();
    for given in &document.land {
        let Some((unit, classes)) = units.get(&given.unit) else {
            continue;
        };
        let unit = *unit;
        let holder = match (given.holder, given.class) {
            (Some(holder), _) => Some(LandHolder::One(holder)),
            (None, Some(class)) if classes.contains(&class) => Some(LandHolder::Class(class)),
            (None, Some(class)) if classes.is_empty() && !let_out.contains(&given.feature) => {
                shared.push((unit, class, given));
                continue;
            }
            _ => None,
        };
        whole.entry(unit).or_default().push((given, holder));
    }

    let mut made = BTreeMap::new();
    for (&unit, holdings) in &whole {
        let rows = holdings.iter().map(|(given, holder)| LandHoldingRow {
            kind: given.kind,
            tenure: given.tenure,
            superior: None,
            holder: *holder,
            number: given.number,
            area: given.area,
        });
        let ids = rural.add_holdings(unit, rows.collect());
        let features = holdings.iter().map(|(given, _)| given.feature);
        made.extend(features.zip(ids));
    }
    let superior = |given: &Given| {
        let above = given.held_of?;
        let holding = document.of_features.get(&above).copied();
        let holding = holding.map(LandSuperior::Holding);
        holding.or_else(|| made.get(&above).copied().map(LandSuperior::Land))
    };
    for (&unit, holdings) in &whole {
        for (position, (given, _)) in holdings.iter().enumerate() {
            if let Some(superior) = superior(given) {
                rural.set_superior(unit, position, superior);
            }
        }
    }
    for (unit, rows) in share_out(start, claimants, document, &shared) {
        let rows = rows.into_iter().map(|(given, row)| LandHoldingRow {
            superior: superior(given),
            ..row
        });
        rural.add_holdings(unit, rows.collect());
    }
    Ok(rural)
}

/// Holdings of the document with the rows that they become, by rural unit.
type Shares<'a> = BTreeMap<Handle<RuralUnit>, Vec<(&'a Given, LandHoldingRow)>>;

/// Households in the order in which they take land, each as the land that it has of one kind and in
/// all, and its index.
type Pool = BTreeSet<(u64, u64, usize)>;

/// Shares out holdings of land, each given with its unit and class, among the households of the
/// city. Each in order goes to as many households of its class as it has holdings, those with the
/// least land of its kind first, then with the least land in all, and then in the order in which
/// they are planned. If there are fewer households, all have as near as possible the same number.
fn share_out<'a>(
    start: Start<'_>,
    claimants: &[Claimant<'_>],
    document: &Document,
    shared: &[(Handle<RuralUnit>, u8, &'a Given)],
) -> Shares<'a> {
    let mechanisms = &start.ruleset.mechanisms;
    let named: BTreeMap<_, _> = document
        .land
        .iter()
        .filter_map(|given| Some((given.feature, given.holder?)))
        .collect();
    let mut shares: Shares<'a> = BTreeMap::new();
    // The land that each household has from this, by kind and in all.
    let mut of_kind: BTreeMap<(usize, u8), u64> = BTreeMap::new();
    let mut in_all = vec![0_u64; claimants.len()];
    // The households for each class, kind of land and tenure.
    let mut pools: BTreeMap<(u8, u8, u8), Pool> = BTreeMap::new();
    for &(unit, class, given) in shared {
        let Given { kind, tenure, .. } = *given;
        let pool = pools.entry((class, kind, tenure)).or_insert_with(|| {
            let mut tenures = mechanisms.holdings.tenures.iter();
            let tenure = tenures.nth(usize::from(tenure));
            let households = claimants.iter().enumerate().filter(|(_, claimant)| {
                tenure.is_some_and(|tenure| {
                    claimant.may_hold(Some(class), tenure, &mechanisms.society)
                })
            });
            let had = |at| of_kind.get(&(at, kind)).copied().unwrap_or(0);
            households
                .map(|(at, _)| (had(at), in_all[at], at))
                .collect()
        });
        let above = holders_above(start, document, &named, given);
        let holders: Vec<_> = pool
            .iter()
            .map(|&(_, _, at)| at)
            .filter(|&at| claimants[at].is_outside(&above))
            .take(usize::try_from(given.number).unwrap_or(usize::MAX))
            .collect();
        let rows = shares.entry(unit).or_default();
        let row = LandHoldingRow {
            kind,
            tenure,
            superior: None,
            holder: None,
            number: given.number,
            area: given.area,
        };
        if holders.is_empty() {
            rows.push((given, row));
            continue;
        }
        // The first so many holdings, and their area, for each number of households served.
        let households = holders.len() as u64;
        let (number, area) = (u64::from(given.number), u64::from(given.area));
        let holdings_to =
            |served: u64| served * (number / households) + served.min(number % households);
        let area_to = |served: u64| area * holdings_to(served) / number;
        for (served, at) in (0..).zip(holders) {
            let number = holdings_to(served + 1) - holdings_to(served);
            let area = area_to(served + 1) - area_to(served);
            rows.push((
                given,
                LandHoldingRow {
                    holder: Some(LandHolder::One(Holder::Household(claimants[at].household))),
                    number: u32::try_from(number).expect("a part is no more than the whole"),
                    area: u32::try_from(area).expect("a part is no more than the whole"),
                    ..row
                },
            ));
            let all = in_all[at];
            for (&(_, of, _), pool) in pools.range_mut((class, 0, 0)..=(class, u8::MAX, u8::MAX)) {
                let had = of_kind.get(&(at, of)).copied().unwrap_or(0);
                if pool.remove(&(had, all, at)) {
                    let more = if of == kind { area } else { 0 };
                    pool.insert((had + more, all + area, at));
                }
            }
            *of_kind.entry((at, kind)).or_default() += area;
            in_all[at] += area;
        }
    }
    shares
}

/// Who holds above a holding of land. `named` are the holders of land whom the document names.
fn holders_above(
    start: Start<'_>,
    document: &Document,
    named: &BTreeMap<Handle<Feature>, Holder>,
    given: &Given,
) -> Chain {
    let table = document.holdings.holdings().table();
    let mut chain = Chain::default();
    // The document may have holdings held of one another in a circle.
    let mut seen = BTreeSet::new();
    let mut next = given.held_of;
    while let Some(above) = next.filter(|&above| seen.insert(above)) {
        chain.add_above(match document.of_features.get(&above) {
            Some(&holding) => table.get(holding).and_then(|row| row.holder),
            None => named.get(&above).copied(),
        });
        let above = start.layers.holdings.get(above);
        next = above.and_then(|(_, row)| row.held_of);
    }
    chain
}

#[cfg(test)]
mod tests;
