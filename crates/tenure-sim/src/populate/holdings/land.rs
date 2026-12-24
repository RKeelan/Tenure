//! The land of the rural units, and who holds it when a run starts.
//!
//! "Land" in `docs/specs/run-state.md` specifies the rules.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::layers::holdings::Holding as Feature;
use tenure_core::layers::region::{RuralStanding, RuralUnit as UnitFeature};
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::table::Handle;

use super::Document;
use crate::holdings::Holder;
use crate::populate::{PopulateError, Start, check_count, position};
use crate::rural::{LandHolder, LandHoldingRow, LandRow, LandSuperior, RuralUnits};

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

/// Makes the rural units of the document, in the order of their identifiers, with their land and
/// the holdings of it.
pub(super) fn rural_units(
    start: Start<'_>,
    document: &Document,
) -> Result<RuralUnits, PopulateError> {
    let mut rural = RuralUnits::default();
    let features = &start.layers.region.rural_units;
    // The units, each with whether households live there, who then hold the land that is open.
    let mut units = BTreeMap::new();
    for (_, feature) in features.index().iter() {
        let Some((_, row)) = features.get(feature) else {
            continue;
        };
        let mut land = Vec::new();
        for given in &row.land {
            let kind = kind(start, &given.kind)?;
            let area = given.area;
            land.push(LandRow { kind, area });
        }
        // People of a status form households, and those under a bond do not.
        let mut standings = row.people.iter().map(|people| &people.standing);
        let settled = row.households > 0
            || standings.any(|standing| matches!(standing, RuralStanding::Status(_)));
        units.insert(feature, (rural.add(feature, land), settled));
    }

    let mut whole: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for given in &document.land {
        let Some(&(unit, settled)) = units.get(&given.unit) else {
            continue;
        };
        let holder = match (given.holder, given.class) {
            (Some(holder), _) => Some(LandHolder::One(holder)),
            (None, Some(class)) if settled => Some(LandHolder::Class(class)),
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
    Ok(rural)
}

#[cfg(test)]
mod tests;
