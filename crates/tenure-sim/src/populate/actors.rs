//! The actors that a run starts with, and their funds.

use tenure_core::layers::Layers;
use tenure_core::ruleset::Ruleset;

use super::{PopulateError, check_count, position};
use crate::actors::Actors;

/// Makes the actors of the document, in the order of their identifiers. Each has the funds of its
/// kind, but one that is seated outside the map has none.
pub(super) fn actors(layers: &Layers, ruleset: &Ruleset) -> Result<Actors, PopulateError> {
    let kinds = &ruleset.mechanisms.actors.actors;
    check_count("kinds of actor", kinds.len())?;
    let features = &layers.actors.actors;
    let mut actors = Actors::default();
    for (_, feature) in features.index().iter() {
        let Some((_, row)) = features.get(feature) else {
            continue;
        };
        let at = position(kinds, "kind of actor", &row.kind)?;
        let funds = kinds.get(row.kind.as_str()).map(|kind| &kind.funds);
        let funds = funds.filter(|_| !row.outside).into_iter().flatten();
        let funds: Vec<_> = funds.collect();
        check_count("funds of one kind of actor", funds.len())?;
        actors.add(feature, at, (0..=u8::MAX).zip(funds).map(|(at, _)| at));
    }
    Ok(actors)
}

#[cfg(test)]
mod tests;
