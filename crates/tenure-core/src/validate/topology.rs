//! Tier 2, topology: whether references resolve and ruleset keys resolve against the ruleset,
//! references make no cycles, the street graph is connected where it must be, parcels tile their
//! blocks, structures stand on their parcels, positions, spans and gates lie where they must, and
//! dwellings and households fit what holds them, and whether the rules of loading that an edit can
//! break still hold.
//!
//! Each check reads other features only through [`Context::get`] or [`Context::read`], and the
//! features that name its subject through [`Context::referrers`], so that an edit rechecks every
//! subject whose findings it can change. The street graph and the finishes given twice are checks
//! of the city as a whole, which are made after every edit whatever they read.

mod cadastre;
mod graph;
mod keys;
mod lines;
mod records;
mod references;
mod works;

pub(super) use cadastre::{FRONTAGE_REACH, near_ring, point_at, side_name};
pub use cadastre::{SpanFault, span_fault};
pub(super) use graph::connection;

use super::Context;
use crate::document::Id;
use crate::finding::{Finding, Severity};
use crate::geom::{Point, RingError, check_ring};
use crate::layers::LAYERS;
use crate::layers::streets::{StreetNode, StreetNodes, StreetSegment, StreetSegmentRow};
use crate::table::Handle;

/// A reference to a feature that is no longer in the place.
pub const DANGLING_REFERENCE: &str = "dangling-reference";
/// An identifier given to features of two layers.
pub const DUPLICATE_IDENTIFIER: &str = "duplicate-identifier";
/// A feature that leads back to itself through `within`, `fed_by`, `on`, `overlord` or `held_of`.
pub const REFERENCE_CYCLE: &str = "reference-cycle";
/// A ruleset key that the ruleset does not declare.
pub const UNKNOWN_RULESET_KEY: &str = "unknown-ruleset-key";
/// A person's status given in a dimension other than its own.
pub const STATUS_NOT_IN_DIMENSION: &str = "status-not-in-dimension";
/// A kind of work whose form does not fit its placement.
pub const KIND_OF_WORK_MISPLACED: &str = "kind-of-work-misplaced";
/// A kind of work given twice on the same feature.
pub const WORK_KIND_TWICE: &str = "work-kind-twice";
/// A region channel whose kind of water has a role incompatible with its feeds.
pub const WATER_KIND_NOT_CHANNEL: &str = "water-kind-not-channel";
/// A structure that gives a material its kind of work does not allow.
pub const MATERIAL_NOT_ALLOWED: &str = "material-not-allowed";
/// A dwelling whose share its structure's kind of work is not divided into.
pub const SHARE_NOT_IN_BUILDING_TYPE: &str = "share-not-in-building-type";
/// An establishment whose kind its structure's kind of work does not house.
pub const ESTABLISHMENT_NOT_HOUSED: &str = "establishment-not-housed";
/// An empty external reference.
pub const EXTERNAL_EMPTY: &str = "external-empty";
/// A generated feature whose identifier does not have the generated form.
pub const IDENTIFIER_NOT_GENERATED_FORM: &str = "identifier-not-generated-form";
/// A generated feature from a generation its city block has not reached.
pub const GENERATION_NOT_REACHED: &str = "generation-not-reached";
/// A generated feature of a layer inside city blocks whose scope is not a city block.
pub const SCOPE_NOT_A_CITY_BLOCK: &str = "scope-not-a-city-block";
/// A generated parcel, structure, dwelling or establishment that lies in a city block other than
/// its scope.
pub const GENERATED_OUTSIDE_SCOPE: &str = "generated-outside-scope";
/// A rural unit that gives a kind of land twice.
pub const LAND_KIND_TWICE: &str = "land-kind-twice";
/// A rural unit that gives people under a bond, or of a status, twice.
pub const PEOPLE_GIVEN_TWICE: &str = "people-given-twice";
/// A rural unit with people of a status that is held only under a bond.
pub const PEOPLE_STATUS_BONDABLE: &str = "people-status-bondable";
/// A rural unit with people under a bond, of whose land nobody is the holder.
pub const BOUND_PEOPLE_WITHOUT_MASTER: &str = "bound-people-without-master";
/// A route with no legs.
pub const ROUTE_WITHOUT_LEGS: &str = "route-without-legs";
/// A tract with no rural units, districts or parcels.
pub const TRACT_WITHOUT_MEMBERS: &str = "tract-without-members";
/// A feature given twice in a tract's list.
pub const TRACT_REFERENCE_TWICE: &str = "tract-reference-twice";
/// A tract's protecting work lacks a protection effect.
pub const TRACT_WORK_WITHOUT_PROTECTION: &str = "tract-work-without-protection";
/// A tract's flooding work lacks a flooding effect.
pub const TRACT_WORK_WITHOUT_FLOODING: &str = "tract-work-without-flooding";
/// An actor that gives a place of its jurisdiction twice.
pub const JURISDICTION_PLACE_TWICE: &str = "jurisdiction-place-twice";
/// An actor authorised by an overlord it does not have.
pub const AUTHORISED_WITHOUT_OVERLORD: &str = "authorised-without-overlord";
/// An authorised actor of a kind that needs no authorisation.
pub const AUTHORISATION_NOT_NEEDED: &str = "authorisation-not-needed";
/// An institutional household with a class.
pub const INSTITUTIONAL_HOUSEHOLD_WITH_CLASS: &str = "institutional-household-with-class";
/// An institutional household that is an actor's family household.
pub const INSTITUTIONAL_HOUSEHOLD_WITH_FAMILY_OF: &str = "institutional-household-with-family-of";
/// An ordinary household with a keeper.
pub const HOUSEHOLD_KEEPER_WITHOUT_KIND: &str = "household-keeper-without-kind";
/// A household with a size of 0.
pub const HOUSEHOLD_SIZE_ZERO: &str = "household-size-zero";
/// A household headed by more than one person.
pub const HOUSEHOLD_TWO_HEADS: &str = "household-two-heads";
/// An institutional household with a member who is not a dependant.
pub const INSTITUTIONAL_HOUSEHOLD_WITH_KIN: &str = "institutional-household-with-kin";
/// A household whose head has a child born before the head.
pub const CHILD_BORN_BEFORE_HEAD: &str = "child-born-before-head";
/// The head of a household with a relation to its head.
pub const HEAD_WITH_RELATION: &str = "head-with-relation";
/// A household with more persons than its size.
pub const HOUSEHOLD_MORE_PERSONS_THAN_SIZE: &str = "household-more-persons-than-size";
/// A person who gives a dimension of status twice.
pub const STATUS_DIMENSION_TWICE: &str = "status-dimension-twice";
/// An entry of the gazetteer with an empty name.
pub const NAME_EMPTY: &str = "name-empty";
/// An entry of the gazetteer that names no feature.
pub const NAME_NAMES_NOTHING: &str = "name-names-nothing";
/// A feature named more than once, by one entry of the gazetteer or by several.
pub const FEATURE_NAMED_TWICE: &str = "feature-named-twice";
/// A factor of a finish above the greatest a town can give.
pub const FINISH_FACTOR_TOO_HIGH: &str = "finish-factor-too-high";
/// A finish given a factor by more than one feature.
pub const FINISH_GIVEN_TWICE: &str = "finish-given-twice";
/// A position at an offset beyond the end of the line it lies along.
pub const POSITION_BEYOND_END: &str = "position-beyond-end";
/// A fortification placed `on` a fortification that is not given as a line.
pub const POSITION_NOT_ON_LINE: &str = "position-not-on-line";
/// A street node whose gate is not placed `on` a fortification.
pub const GATE_NOT_PLACED_ON_WALL: &str = "gate-not-placed-on-wall";
/// A span that does not end after it starts.
pub const SPAN_EMPTY: &str = "span-empty";
/// A span that runs beyond the end of the line it lies along.
pub const SPAN_BEYOND_END: &str = "span-beyond-end";
/// A parcel that does not lie within its city block.
pub const PARCEL_OUTSIDE_BLOCK: &str = "parcel-outside-block";
/// Two parcels of a city block that overlap.
pub const PARCELS_OVERLAP: &str = "parcels-overlap";
/// A city block that its parcels do not cover.
pub const BLOCK_NOT_TILED: &str = "block-not-tiled";
/// A structure that does not stand within its parcel.
pub const STRUCTURE_OFF_PARCEL: &str = "structure-off-parcel";
/// A point work that lies outside its parcel.
pub const POINT_WORK_OFF_PARCEL: &str = "point-work-off-parcel";
/// A frontage that does not lie along its parcel's edge, or faces the street from the other side.
pub const FRONTAGE_OFF_PARCEL_EDGE: &str = "frontage-off-parcel-edge";
/// A structure whose dwellings have more floor area than it holds.
pub const DWELLINGS_EXCEED_STRUCTURE: &str = "dwellings-exceed-structure";
/// A street node of a gate or gateway that no street segment reaches.
pub const NODE_WITHOUT_STREET: &str = "node-without-street";
/// A street graph whose gateways, gates, entrances and frontages are not all joined.
pub const STREET_GRAPH_DISCONNECTED: &str = "street-graph-disconnected";

/// Every topological finding of the subject of `context`, in the order of the checks. The city
/// as a whole has the findings of finishes given twice and of the street graph.
pub(crate) fn check(context: &mut Context<'_>) -> Vec<Finding> {
    if context.layer().is_none() {
        let mut findings = records::finishes_twice(context);
        findings.extend(graph::check(context));
        return findings;
    }
    let Some(handle) = context.handle() else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    references::identifier(context, &mut findings);
    records::envelope(context, handle, &mut findings);
    references::dangling(context, handle, &mut findings);
    references::cycles(context, handle, &mut findings);
    keys::check(context, handle, &mut findings);
    records::rules(context, handle, &mut findings);
    lines::check(context, handle, &mut findings);
    cadastre::check(context, handle, &mut findings);
    findings
}

/// What a feature of layer `layer`, an index into [`LAYERS`], is, in words.
fn kind(layer: usize) -> &'static str {
    const KINDS: [&str; LAYERS.len()] = [
        "district",
        "terrace",
        "spot height",
        "breakline",
        "water",
        "fortification",
        "street node",
        "street segment",
        "city block",
        "parcel",
        "structure",
        "rural unit",
        "gateway",
        "route leg",
        "route",
        "channel",
        "tract",
        "dwelling",
        "actor",
        "household",
        "person",
        "holding",
        "establishment",
        "entry of the gazetteer",
        "finish",
    ];
    KINDS[layer]
}

/// The subject of `context` in words, as "the household `smiths`".
pub(super) fn subject(context: &Context<'_>) -> String {
    let layer = context.layer().expect("a feature has a layer");
    let id = context.id().expect("a feature has an identifier");
    format!("the {} `{id}`", kind(layer))
}

/// The subject of `context` in words at the start of a sentence, as "The household `smiths`".
pub(super) fn subject_capitalised(context: &Context<'_>) -> String {
    let mut text = subject(context);
    text.replace_range(..1, "T");
    text
}

/// An error found in the subject of `context`, naming it and then `others`.
pub(super) fn error(
    context: &Context<'_>,
    code: &'static str,
    others: impl IntoIterator<Item = crate::document::Id>,
    message: String,
) -> Finding {
    let mut features = vec![context.id().expect("a feature has an identifier").clone()];
    features.extend(others);
    Finding::new(Severity::Error, code, features, message)
}

/// A count or an index as a number of a finding.
pub(super) fn count(n: usize) -> i64 {
    i64::try_from(n).expect("a count fits in an i64")
}

/// A measure as a number of a finding, the greatest number for one too large to hold.
pub(super) fn measure(n: impl TryInto<i64>) -> i64 {
    n.try_into().unwrap_or(i64::MAX)
}

/// Whether every point lies within the coordinate limit, so that the predicates of
/// [`crate::geom`] can be used on them.
pub(super) fn within_limit(points: &[Point]) -> bool {
    points.iter().all(|p| p.is_within_limit())
}

/// Whether a ring can be measured and compared with others: within the coordinate limit and
/// simple, in either winding. A ring that is not has a finding of geometry.
pub(super) fn usable_ring(ring: &[Point]) -> bool {
    within_limit(ring) && matches!(check_ring(ring), Ok(()) | Err(RingError::Clockwise))
}

/// The street segment `handle`, its identifier, and its line from its `from` node through its
/// `via` vertices to its `to` node, reading the segment and its nodes. It is `None` if the segment
/// or a node is not in the place, or a point of the line lies beyond the coordinate limit.
pub(super) fn segment_line(
    context: &mut Context<'_>,
    handle: Handle<StreetSegment>,
) -> Option<(Id, StreetSegmentRow, Vec<Point>)> {
    let streets = &context.layers().physical.streets;
    let (_, row) = context.get(&streets.segments, handle)?;
    let id = streets.segments.id(handle)?.clone();
    let from = node_point(context, &streets.nodes, row.from)?;
    let to = node_point(context, &streets.nodes, row.to)?;
    let mut line = Vec::with_capacity(row.via.len() + 2);
    line.push(from);
    line.extend_from_slice(&row.via);
    line.push(to);
    within_limit(&line).then_some((id, row, line))
}

/// The point of the street node `handle`, reading it.
fn node_point(
    context: &mut Context<'_>,
    nodes: &StreetNodes,
    handle: Handle<StreetNode>,
) -> Option<Point> {
    context.get(nodes, handle).map(|(_, (at, _))| at)
}

#[cfg(test)]
mod tests;
