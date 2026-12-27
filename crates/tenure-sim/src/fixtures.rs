//! The runs that tests start from.

use std::path::Path;
use std::sync::Arc;

use tenure_core::document::ParsedDocument;
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::Seed;
use tenure_core::ruleset::Ruleset;

use crate::step::Run;

/// The fixtures of the data model, which hold a small town and a ruleset for it.
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../tenure-core/tests/fixtures");

fn run(mut document: ParsedDocument) -> Run {
    let ruleset = Ruleset::read_dir(&Path::new(FIXTURES).join("ruleset")).unwrap();
    let place = Layers::load(&mut document).unwrap();
    Run::new(place, Arc::new(ruleset), Seed(1)).unwrap()
}

/// A run in a city with nothing in it.
pub(crate) fn empty_run() -> Run {
    run(ParsedDocument::from_files([], &LAYERS).unwrap())
}

/// A run in the small town, with nobody in it.
pub(crate) fn town_run() -> Run {
    run(ParsedDocument::read_dir(&Path::new(FIXTURES).join("city"), &LAYERS).unwrap())
}
