//! Tier 2, topology: whether references resolve and ruleset keys resolve against the ruleset,
//! references make no cycles, the street graph is connected where it must be, parcels tile their
//! blocks, structures stand on their parcels, positions, spans and gates lie where they must, and
//! dwellings and households fit what holds them, and whether the rules of loading that an edit can
//! break still hold.
//!
//! The checks of references, cycles, ruleset keys and the rules of loading are made here. Each
//! reads other features only through [`Context::get`] or [`Context::read`], and the features that
//! name its subject through [`Context::referrers`], so that an edit rechecks every subject whose
//! findings it can change.

mod keys;
mod records;
mod references;

use super::Context;
use super::features::NAMES;
use crate::finding::{Finding, Severity};

/// A reference to a feature that is no longer in the place.
pub const DANGLING_REFERENCE: &str = "dangling-reference";
/// An identifier given to features of two layers.
pub const DUPLICATE_IDENTIFIER: &str = "duplicate-identifier";
/// A feature that leads back to itself through `within`, `fed_by`, `on` or `overlord`.
pub const REFERENCE_CYCLE: &str = "reference-cycle";
/// A ruleset key that the ruleset does not declare.
pub const UNKNOWN_RULESET_KEY: &str = "unknown-ruleset-key";
/// A person's status given in a dimension other than its own.
pub const STATUS_NOT_IN_DIMENSION: &str = "status-not-in-dimension";
/// An empty external reference.
pub const EXTERNAL_EMPTY: &str = "external-empty";
/// A generated feature whose identifier does not have the generated form.
pub const IDENTIFIER_NOT_GENERATED_FORM: &str = "identifier-not-generated-form";
/// A generated feature from a generation its city block has not reached.
pub const GENERATION_NOT_REACHED: &str = "generation-not-reached";
/// A generated feature of a layer inside city blocks whose scope is not a city block.
pub const SCOPE_NOT_A_CITY_BLOCK: &str = "scope-not-a-city-block";
/// A generated parcel, structure or dwelling that lies in a city block other than its scope.
pub const GENERATED_OUTSIDE_SCOPE: &str = "generated-outside-scope";
/// A rural unit that gives a kind of land twice.
pub const LAND_KIND_TWICE: &str = "land-kind-twice";
/// A route with no legs.
pub const ROUTE_WITHOUT_LEGS: &str = "route-without-legs";
/// An actor that gives a place of its jurisdiction twice.
pub const JURISDICTION_PLACE_TWICE: &str = "jurisdiction-place-twice";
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

/// Every topological finding of the subject of `context`, in the order of the checks. The city
/// as a whole has none.
pub(crate) fn check(context: &mut Context<'_>) -> Vec<Finding> {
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
    findings
}

/// What a feature of layer `layer`, an index into [`LAYERS`](crate::layers::LAYERS), is, in
/// words.
fn kind(layer: usize) -> &'static str {
    const KINDS: [&str; NAMES] = [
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
        "dwelling",
        "actor",
        "household",
        "person",
    ];
    KINDS
        .get(layer)
        .copied()
        .unwrap_or("entry of the gazetteer")
}

/// The subject of `context` in words, as "the household `smiths`".
fn subject(context: &Context<'_>) -> String {
    let layer = context.layer().expect("a feature has a layer");
    let id = context.id().expect("a feature has an identifier");
    format!("the {} `{id}`", kind(layer))
}

/// The subject of `context` in words at the start of a sentence, as "The household `smiths`".
fn subject_capitalised(context: &Context<'_>) -> String {
    let mut text = subject(context);
    text.replace_range(..1, "T");
    text
}

/// An error found in the subject of `context`, naming it and then `others`.
fn error(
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
fn count(n: usize) -> i64 {
    i64::try_from(n).expect("a count fits in an i64")
}

#[cfg(test)]
mod tests;
