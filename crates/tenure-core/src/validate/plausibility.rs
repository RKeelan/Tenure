//! Tier 3, plausibility: whether the city's features stand where such features can, and whether
//! the city falls within the ruleset's priors for a place of its kind.
//!
//! `physical` holds the checks that need no prior, of gates, streets, city blocks, parcels and
//! structures against one another. `priors` measures one feature against the priors, and
//! `shares` the city as a whole. The document does not say what kind of settlement the city is,
//! so a measure is unusual only when no kind of settlement that gives a range for it admits it.
//!
//! Each check reads other features and the ruleset as those of topology do, through the
//! [`Context`], so that an edit rechecks every subject whose findings it can change.

mod physical;
mod priors;
mod shares;

pub use physical::{frontage_gap, reaches_carriageway, side_of_street};

use super::Context;
use super::topology::error;
use crate::document::Id;
use crate::finding::{Finding, Severity};

/// A street node that does not stand at its gate's point on the wall.
pub const GATE_NODE_OFF_GATE: &str = "gate-node-off-gate";
/// A city block that reaches into the carriageway of a street.
pub const BLOCK_ON_STREET: &str = "block-on-street";
/// A parcel that reaches into the carriageway of a street its city block does not.
pub const PARCEL_ON_STREET: &str = "parcel-on-street";
/// Two parcels of different city blocks that overlap.
pub const PARCELS_OVERLAP_ACROSS_BLOCKS: &str = "parcels-overlap-across-blocks";
/// A span of frontage whose ends lie along its parcel's edge and whose middle does not.
pub const FRONTAGE_GAP: &str = "frontage-gap";
/// An entrance on the side of its street that its structure does not stand on.
pub const ENTRANCE_ON_WRONG_SIDE: &str = "entrance-on-wrong-side";
/// An entrance far from its structure.
pub const ENTRANCE_FAR_FROM_STRUCTURE: &str = "entrance-far-from-structure";
/// Two buildings whose footprints overlap.
pub const STRUCTURES_OVERLAP: &str = "structures-overlap";
/// A street wider or narrower than is usual for its rank.
pub const STREET_WIDTH_UNUSUAL: &str = "street-width-unusual";
/// A city block larger or smaller than is usual.
pub const BLOCK_AREA_UNUSUAL: &str = "block-area-unusual";
/// An ordinary plot wider or narrower along the street than is usual.
pub const PLOT_FRONTAGE_UNUSUAL: &str = "plot-frontage-unusual";
/// An ordinary plot deeper or shallower than is usual.
pub const PLOT_DEPTH_UNUSUAL: &str = "plot-depth-unusual";
/// A building too low to have the storeys usual for its building type.
pub const BUILDING_LOW_FOR_STOREYS: &str = "building-low-for-storeys";
/// A building with more or fewer dwellings than the households usual in one.
pub const BUILDING_DWELLINGS_UNUSUAL: &str = "building-dwellings-unusual";
/// A dwelling too small for the people of a usual household.
pub const DWELLING_SMALL_FOR_HOUSEHOLD: &str = "dwelling-small-for-household";
/// A rural unit with fewer households than is usual for a village.
pub const VILLAGE_HOUSEHOLDS_UNUSUAL: &str = "village-households-unusual";
/// A rural unit with more or less land of a kind for each household than is usual.
pub const LAND_PER_HOUSEHOLD_UNUSUAL: &str = "land-per-household-unusual";
/// A building type that is an unusual share of the city's buildings.
pub const BUILDING_SHARE_UNUSUAL: &str = "building-share-unusual";
/// A material that is an unusual share of the roofs or walls of a building type.
pub const MATERIAL_SHARE_UNUSUAL: &str = "material-share-unusual";
/// A dwelling share that is an unusual share of the dwellings of a building type.
pub const DWELLING_SHARE_UNUSUAL: &str = "dwelling-share-unusual";
/// A class that is an unusual share of the households that live in the city's dwellings.
pub const CLASS_SHARE_UNUSUAL: &str = "class-share-unusual";
/// A tenure under which an unusual share of parcels or dwellings is held.
pub const TENURE_SHARE_UNUSUAL: &str = "tenure-share-unusual";

/// Every finding of plausibility of the subject of `context`, in the order of the checks. The
/// city as a whole has the findings of shares.
pub(crate) fn check(context: &mut Context<'_>) -> Vec<Finding> {
    if context.layer().is_none() {
        return shares::check(context);
    }
    let Some(handle) = context.handle() else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    physical::check(context, handle, &mut findings);
    priors::check(context, handle, &mut findings);
    findings
}

/// A warning about the subject of `context`, naming it and then `others`.
fn warning(
    context: &Context<'_>,
    code: &'static str,
    others: impl IntoIterator<Item = Id>,
    message: String,
) -> Finding {
    Finding {
        severity: Severity::Warning,
        ..error(context, code, others, message)
    }
}

/// A length in decimetres as a message writes it, in metres.
fn metres(decimetres: u64) -> String {
    match decimetres % 10 {
        0 => format!("{} m", decimetres / 10),
        tenth => format!("{}.{tenth} m", decimetres / 10),
    }
}

/// A number of things, as `1 storey` or `2 storeys`.
fn counted(n: u64, what: &str) -> String {
    match n {
        1 => format!("1 {what}"),
        n => format!("{n} {what}s"),
    }
}

#[cfg(test)]
mod tests;
