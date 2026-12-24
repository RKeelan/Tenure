//! One feature measured against the ruleset's priors: the width of a street, the area of a city
//! block, the frontage and depth of an ordinary plot, the storeys and dwellings of a building,
//! the people a dwelling holds, and the households and land of a rural unit.

use super::{
    BLOCK_AREA_UNUSUAL, BUILDING_DWELLINGS_UNUSUAL, BUILDING_LOW_FOR_STOREYS,
    DWELLING_SMALL_FOR_HOUSEHOLD, LAND_PER_HOUSEHOLD_UNUSUAL, PLOT_DEPTH_UNUSUAL,
    PLOT_FRONTAGE_UNUSUAL, STREET_WIDTH_UNUSUAL, VILLAGE_HOUSEHOLDS_UNUSUAL, counted, metres,
    warning,
};
use crate::document::{FeatureTable, Id, Layer};
use crate::finding::Finding;
use crate::geom::{Point, squared_distance_to_segment, twice_area};
use crate::layers::cadastre::{CityBlock, Parcel, ParcelRow};
use crate::layers::dwellings::Dwelling;
use crate::layers::gazetteer::Named;
use crate::layers::region::{RuralUnit, RuralUnitRow};
use crate::layers::streets::StreetSegment;
use crate::layers::structures::Structure;
use crate::query::{line_length, pieces};
use crate::ruleset::Ruleset;
use crate::ruleset::generation::{Location, Prior, Range};
use crate::table::{Columns, Handle};
use crate::validate::features::{FeatureHandle, layer_of};
use crate::validate::topology::{count, measure, segment_line, subject_capitalised, usable_ring};
use crate::validate::{Context, Subject};

/// The fewest parcels a city block is divided into for its area to be measured. A city block
/// held whole, such as a cathedral close, is not a block of plots.
const LEAST_PARCELS: usize = 2;

/// What the document says of where a feature lies, against which the location of a row of priors
/// is decided.
#[derive(Clone, Debug)]
pub(super) struct Site {
    /// The rank of each street it is on, `None` for a street whose rank is not given.
    ranks: Vec<Option<Id>>,
    /// Whether it fronts a street, if the document says.
    fronts: Option<bool>,
}

/// Whether a row of priors applies to a site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fit {
    /// It applies.
    Here,
    /// It turns on something the document does not say.
    Perhaps,
    /// It applies elsewhere.
    Elsewhere,
}

impl Site {
    /// A feature of which the document says nothing about where it lies, to which only the rows
    /// without a location are known to apply.
    pub(super) fn unknown() -> Self {
        Self {
            ranks: vec![None],
            fronts: None,
        }
    }

    /// The site of a parcel, by its spans of frontage.
    pub(super) fn of_parcel(context: &mut Context<'_>, row: &ParcelRow) -> Self {
        let segments = &context.layers().physical.streets.segments;
        let ranks = row
            .frontage
            .iter()
            .map(|span| {
                context
                    .get(segments, span.along)
                    .and_then(|(_, segment)| segment.rank)
            })
            .collect();
        Self {
            ranks,
            fronts: Some(!row.frontage.is_empty()),
        }
    }

    /// Whether a row with the location `location` applies here. The document does not say where
    /// the settlement's centre and markets are, what a wall encloses, or which quarter a place is
    /// in.
    pub(super) fn fit(&self, location: Option<&Location>) -> Fit {
        let Some(location) = location else {
            return Fit::Here;
        };
        let rank = location.street_rank.as_ref().map(|rank| {
            if self.ranks.iter().flatten().any(|here| here == rank) {
                Some(true)
            } else if self.ranks.contains(&None) {
                None
            } else {
                Some(false)
            }
        });
        let fronts = location
            .frontage
            .map(|frontage| self.fronts.map(|here| here == frontage));
        let decided = [rank, fronts];
        if decided.contains(&Some(Some(false))) {
            Fit::Elsewhere
        } else if decided.contains(&Some(None))
            || location.market_distance.is_some()
            || location.centre_distance.is_some()
            || location.enclosure.is_some()
            || location.quarter.is_some()
        {
            Fit::Perhaps
        } else {
            Fit::Here
        }
    }
}

/// The usual range nearest a feature whose measures all lie outside every one that could apply.
struct Usual<'r> {
    /// The measure nearest the range.
    value: u64,
    /// The kind of settlement whose range it is.
    kind: &'r Id,
    least: u32,
    most: u32,
}

impl Usual<'_> {
    /// `finding` with the measure, named `name`, and the bounds of the range as its numbers.
    fn on(&self, finding: Finding, name: &'static str) -> Finding {
        finding
            .with(name, measure(self.value))
            .with("least", self.least)
            .with("most", self.most)
    }

    /// The range in words, each bound followed by `unit`.
    fn in_units(&self, unit: &str) -> String {
        format!(
            "{} to {}{unit} is usual in a `{}`",
            self.least, self.most, self.kind
        )
    }

    /// The range of a length in decimetres in words.
    fn in_metres(&self) -> String {
        format!(
            "{} to {} is usual in a `{}`",
            metres(u64::from(self.least)),
            metres(u64::from(self.most)),
            self.kind
        )
    }
}

/// A measure of a feature, known to lie from its first number to its second.
type Measure = (u64, u64);

/// The nearest of the ranges that `range` finds in the rows of priors that apply at `site`, if
/// none of `measures`, the ways the feature may be measured, meets any of them. Of two measures
/// as near a range, the first is given. A row that turns on what the document does not say can
/// admit a measure, but not refuse it.
fn unusual<'r>(
    ruleset: &'r Ruleset,
    site: &Site,
    measures: &[Measure],
    range: impl Fn(&'r Prior) -> Option<&'r Range>,
) -> Option<Usual<'r>> {
    let mut nearest: Option<(u64, Usual<'r>)> = None;
    for prior in &ruleset.mechanisms.generation.priors {
        let fit = site.fit(prior.location.as_ref());
        let Some(range) = range(prior).filter(|_| fit != Fit::Elsewhere) else {
            continue;
        };
        let (least, most) = (range.least.get(), range.most.get());
        for &(low, high) in measures {
            let below = u64::from(least).saturating_sub(high);
            let above = low.saturating_sub(u64::from(most));
            let miss = below.max(above);
            if miss == 0 {
                return None;
            }
            if fit == Fit::Here && nearest.as_ref().is_none_or(|(best, _)| miss < *best) {
                let usual = Usual {
                    value: if below > 0 { high } else { low },
                    kind: &prior.settlement_kind,
                    least,
                    most,
                };
                nearest = Some((miss, usual));
            }
        }
    }
    nearest.map(|(_, usual)| usual)
}

/// Whether some row of priors names the building type `kind` in its `buildings`, as the ordinary
/// building of a place. A church or a castle is named by none, and its plot is like no other.
fn is_ordinary(ruleset: &Ruleset, kind: &Id) -> bool {
    ruleset
        .mechanisms
        .generation
        .priors
        .iter()
        .filter_map(|prior| prior.plan.as_ref())
        .any(|plan| plan.buildings.get(kind.as_str()).is_some())
}

/// The features of `table` that name the subject, in identifier order.
fn referrers_in<L: Layer, C: Columns + Clone>(
    context: &mut Context<'_>,
    table: &FeatureTable<L, C>,
) -> Vec<Handle<L>> {
    context
        .referrers()
        .into_iter()
        .filter_map(|referrer| match referrer {
            Subject::Feature { layer, id } if layer == layer_of::<L>() => table.handle(id.as_str()),
            _ => None,
        })
        .collect()
}

/// Reports what is outside the priors. Only a feature with something to measure reads the
/// ruleset.
pub(super) fn check(context: &mut Context<'_>, handle: FeatureHandle, findings: &mut Vec<Finding>) {
    match handle {
        FeatureHandle::Beneath(Named::StreetSegment(h)) => {
            findings.extend(street_width(context, h));
        }
        FeatureHandle::Beneath(Named::CityBlock(h)) => findings.extend(block_area(context, h)),
        FeatureHandle::Beneath(Named::Parcel(h)) => plot(context, h, findings),
        FeatureHandle::Beneath(Named::Structure(h)) => building(context, h, findings),
        FeatureHandle::Beneath(Named::Dwelling(h)) => findings.extend(dwelling(context, h)),
        FeatureHandle::Beneath(Named::RuralUnit(h)) => rural_unit(context, h, findings),
        _ => {}
    }
}

/// Reports a street whose width is unusual for its rank. A street without a rank is not measured.
/// It fronts itself, so a row for locations that front a street applies to it.
fn street_width(context: &mut Context<'_>, h: Handle<StreetSegment>) -> Option<Finding> {
    let (_, row) = context.layers().physical.streets.segments.get(h)?;
    let rank = row.rank?;
    let ruleset = context.ruleset()?;
    let site = Site {
        ranks: vec![Some(rank.clone())],
        fronts: Some(true),
    };
    let width = u64::from(row.width);
    let usual = unusual(ruleset, &site, &[(width, width)], |prior| {
        let widths = &prior.plan.as_ref()?.street_widths;
        widths.get(rank.as_str()).map(|row| &row.range)
    })?;
    let message = format!(
        "{} is {} wide, where for a street of the rank `{rank}` {}. Change its width or its rank.",
        subject_capitalised(context),
        metres(width),
        usual.in_metres()
    );
    let finding = warning(context, STREET_WIDTH_UNUSUAL, [], message);
    Some(usual.on(finding, "width"))
}

/// Reports a city block of an unusual area, if it is divided into plots.
fn block_area(context: &mut Context<'_>, h: Handle<CityBlock>) -> Option<Finding> {
    let cadastre = &context.layers().physical.cadastre;
    let (_, row) = cadastre.city_blocks.get(h)?;
    let parcels = referrers_in(context, &cadastre.parcels);
    if parcels.len() < LEAST_PARCELS || !usable_ring(&row.ring) {
        return None;
    }
    let ruleset = context.ruleset()?;
    let area = square_metres(&row.ring);
    let usual = unusual(ruleset, &Site::unknown(), &[(area, area)], |prior| {
        prior.plan.as_ref()?.block_area.as_ref()
    })?;
    let message = format!(
        "{} covers {area} m², where {}. Divide it with a street or join it to its neighbour.",
        subject_capitalised(context),
        usual.in_units(" m²")
    );
    let finding = warning(context, BLOCK_AREA_UNUSUAL, [], message);
    Some(usual.on(finding, "area"))
}

/// The area of a ring in whole square metres, rounded down.
fn square_metres(ring: &[Point]) -> u64 {
    u64::try_from(twice_area(ring).unsigned_abs() / 200).unwrap_or(u64::MAX)
}

/// How far a ring reaches back from the edge of a street, in decimetres: the distance from the
/// street's centreline to the furthest vertex, less half the width, rounded half up.
fn depth(ring: &[Point], line: &[Point], width: u32) -> u64 {
    let pieces = pieces(line);
    let furthest = ring
        .iter()
        .filter_map(|&p| {
            pieces
                .iter()
                .map(|&(a, b)| squared_distance_to_segment(p, a, b))
                .min()
        })
        .max();
    furthest.map_or(0, |d| {
        let twice = (4 * d.numerator() / u128::from(d.denominator())).isqrt();
        let depth = twice.saturating_sub(u128::from(width)).div_ceil(2);
        u64::try_from(depth).unwrap_or(u64::MAX)
    })
}

/// Reports an ordinary plot of an unusual frontage or depth. A plot is ordinary if a building on
/// it is of a type the priors name. One that fronts several stretches of street, as a corner plot
/// does, may be measured along any one of them or along them all, and back from any one of them,
/// and is unusual if every such measure is.
fn plot(context: &mut Context<'_>, h: Handle<Parcel>, findings: &mut Vec<Finding>) {
    let physical = &context.layers().physical;
    let Some((_, row)) = physical.cadastre.parcels.get(h) else {
        return;
    };
    if row.frontage.is_empty() || !usable_ring(&row.ring) {
        return;
    }
    let kinds: Vec<Id> = referrers_in(context, &physical.structures)
        .into_iter()
        .filter_map(|h| context.get(&physical.structures, h))
        .map(|(_, structure)| structure.kind)
        .collect();
    if kinds.is_empty() {
        return;
    }
    let Some(ruleset) = context.ruleset() else {
        return;
    };
    if !kinds.iter().any(|kind| is_ordinary(ruleset, kind)) {
        return;
    }
    let mut lengths: Vec<u64> = Vec::new();
    let mut depths: Vec<u64> = Vec::new();
    for span in &row.frontage {
        let Some((_, street, line)) = segment_line(context, span.along) else {
            continue;
        };
        if span.from < span.to && u64::from(span.to) <= line_length(&line) {
            lengths.push(u64::from(span.to - span.from));
            depths.push(depth(&row.ring, &line, street.width));
        }
    }
    // A span that cannot be measured has a finding of topology.
    if lengths.len() < row.frontage.len() {
        return;
    }
    let site = Site::of_parcel(context, &row);
    let subject = subject_capitalised(context);
    let several = lengths.len() > 1;

    let total: u64 = lengths.iter().sum();
    lengths.push(total);
    if let Some(usual) = unusual(ruleset, &site, &exactly(lengths), |prior| {
        prior.plan.as_ref()?.plot_frontage.as_ref()
    }) {
        let message = format!(
            "{subject} has a frontage of {}{}, where for an ordinary plot {}. {}.",
            metres(usual.value),
            match (several, usual.value == total) {
                (false, _) => "",
                (true, true) => " in all",
                (true, false) => " along one of its stretches of street",
            },
            usual.in_metres(),
            if usual.value < u64::from(usual.least) {
                "Join it to its neighbour"
            } else {
                "Divide it"
            }
        );
        let finding = warning(context, PLOT_FRONTAGE_UNUSUAL, [], message);
        findings.push(usual.on(finding, "frontage"));
    }
    if let Some(usual) = unusual(ruleset, &site, &exactly(depths), |prior| {
        prior.plan.as_ref()?.plot_depth.as_ref()
    }) {
        let message = format!(
            "{subject} reaches {} back from {}, where for an ordinary plot {}. Move its back edge.",
            metres(usual.value),
            if several {
                "one of its streets"
            } else {
                "its street"
            },
            usual.in_metres()
        );
        let finding = warning(context, PLOT_DEPTH_UNUSUAL, [], message);
        findings.push(usual.on(finding, "depth"));
    }
}

/// Measures known exactly, the least first.
fn exactly(mut values: Vec<u64>) -> Vec<Measure> {
    values.sort_unstable();
    values.into_iter().map(|value| (value, value)).collect()
}

/// Reports a building too low for the storeys usual for its type, at 2 m for each, and an ordinary
/// one with an unusual number of dwellings, each of which houses a household. A building the
/// document gives no dwellings has not been divided.
fn building(context: &mut Context<'_>, h: Handle<Structure>, findings: &mut Vec<Finding>) {
    let layers = context.layers();
    let Some((_, row)) = layers.physical.structures.get(h) else {
        return;
    };
    let dwellings = referrers_in(context, &layers.dwellings).len();
    let Some(ruleset) = context.ruleset() else {
        return;
    };
    if !is_ordinary(ruleset, &row.kind) {
        return;
    }
    let parcels = &layers.physical.cadastre.parcels;
    let site = match context.get(parcels, row.parcel) {
        Some((_, parcel)) => Site::of_parcel(context, &parcel),
        None => Site::unknown(),
    };
    let subject = subject_capitalised(context);
    let kind = &row.kind;

    // The document gives no count of storeys, only a height with room for so many at most.
    let storeys = u64::from(row.height / 200).max(1);
    if let Some(usual) = unusual(ruleset, &site, &[(1, storeys)], |prior| {
        let buildings = &prior.plan.as_ref()?.buildings;
        buildings.get(kind.as_str())?.storeys.as_ref()
    }) {
        let message = format!(
            "{subject} is {} cm high, which leaves room for {} at most, where for \
             the building type `{kind}` {}. Raise it, or give another building type.",
            row.height,
            counted(storeys, "storey"),
            usual.in_units(" storeys")
        );
        let finding = warning(context, BUILDING_LOW_FOR_STOREYS, [], message);
        findings.push(usual.on(finding, "storeys"));
    }
    let households = dwellings as u64;
    if dwellings > 0
        && let Some(usual) = unusual(ruleset, &site, &[(households, households)], |prior| {
            prior.plan.as_ref()?.households_per_building.as_ref()
        })
    {
        let message = format!(
            "{subject} has {}, each for a household, where {}. Divide it into more or fewer.",
            counted(households, "dwelling"),
            usual.in_units(" households")
        );
        let finding = warning(context, BUILDING_DWELLINGS_UNUSUAL, [], message);
        findings.push(usual.on(finding, "dwellings"));
    }
}

/// Reports a dwelling that holds fewer people than any usual household has.
fn dwelling(context: &mut Context<'_>, h: Handle<Dwelling>) -> Option<Finding> {
    let (_, row) = context.layers().dwellings.get(h)?;
    let ruleset = context.ruleset()?;
    let shares = &ruleset.mechanisms.society.dwelling_shares;
    let most = shares.get(row.share.as_str())?.holds(row.floor_area)?;
    let usual = unusual(ruleset, &Site::unknown(), &[(1, most.into())], |prior| {
        prior.people.as_ref()?.household_size.as_ref()
    })?;
    let message = format!(
        "{} has {} m² of floor, which holds {} at most, where for a household {}. Make it \
         larger, or join it to another.",
        subject_capitalised(context),
        row.floor_area,
        if most == 1 {
            "1 person".to_owned()
        } else {
            format!("{most} people")
        },
        usual.in_units(" people")
    );
    let finding = warning(context, DWELLING_SMALL_FOR_HOUSEHOLD, [], message);
    Some(usual.on(finding, "people"))
}

/// The least and the most households a rural unit's people may be: its own, and the people it gives
/// apart from them in households of the most and of the fewest persons usual by any row of priors.
/// Where no row gives a size, they may be in one household or each in their own.
fn rural_households(ruleset: &Ruleset, row: &RuralUnitRow) -> (u64, u64) {
    let priors = ruleset.mechanisms.generation.priors.iter();
    let sizes: Vec<(u32, u32)> = priors
        .filter_map(|prior| prior.people.as_ref()?.household_size.as_ref())
        .map(|size| (size.least.get(), size.most.get()))
        .collect();
    let least = sizes.iter().map(|size| size.0).min().unwrap_or(1).max(1);
    let most = sizes.iter().map(|size| size.1).max().unwrap_or(u32::MAX);
    let people: u64 = row.people.iter().map(|p| u64::from(p.number.get())).sum();
    let own = u64::from(row.households);
    (
        own + people.div_ceil(u64::from(most.max(1))),
        own + people.div_ceil(u64::from(least)),
    )
}

/// Reports a rural unit of too few households for a village, or with an unusual area of a kind of
/// land for each household. A rural unit may be a group of villages, so none has too many, and one
/// with no households of its own, such as an estate worked by slaves, is not a village.
fn rural_unit(context: &mut Context<'_>, h: Handle<RuralUnit>, findings: &mut Vec<Finding>) {
    let Some((_, row)) = context.layers().region.rural_units.get(h) else {
        return;
    };
    if row.households == 0 && row.people.is_empty() {
        return;
    }
    let Some(ruleset) = context.ruleset() else {
        return;
    };
    let site = Site::unknown();
    let subject = subject_capitalised(context);
    let (fewest, most) = rural_households(ruleset, &row);
    let counting = if row.people.is_empty() {
        ""
    } else {
        ", with those its `people` would make"
    };
    if row.households > 0
        && let Some(usual) = unusual(ruleset, &site, &[(1, most)], |prior| {
            prior.country.as_ref()?.households_per_village.as_ref()
        })
    {
        let message = format!(
            "{subject} has {}{counting}, where {}. Give it more, or join it to another.",
            counted(most, "household"),
            usual.in_units(" households")
        );
        let finding = warning(context, VILLAGE_HOUSEHOLDS_UNUSUAL, [], message);
        findings.push(usual.on(finding, "households"));
    }
    for (i, land) in row.land.iter().enumerate() {
        let areas = (land.area / most, land.area / fewest);
        let Some(usual) = unusual(ruleset, &site, &[areas], |prior| {
            let lands = &prior.country.as_ref()?.land_per_household;
            lands.get(land.kind.as_str()).map(|row| &row.range)
        }) else {
            continue;
        };
        let message = format!(
            "{subject} has {} m² of `{}` for each household{counting}, where {}. Change its land \
             or its households.",
            usual.value,
            land.kind,
            usual.in_units(" m²")
        );
        let finding = warning(context, LAND_PER_HOUSEHOLD_UNUSUAL, [], message);
        findings.push(usual.on(finding, "area").with("index", count(i)));
    }
}
