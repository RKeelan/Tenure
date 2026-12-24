//! Tests of travel, on small cities whose distances are worked out by hand.

use std::path::PathBuf;

use tenure_core::document::{DocumentWriter, Feature, Id, Layer, ParsedDocument, Status};
use tenure_core::geom::{Point, Rect};
use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::streets::{
    StreetNode, StreetNodeRecord, StreetSegment, StreetSegmentRecord,
};
use tenure_core::layers::{PHYSICAL_LAYERS, PhysicalLayers};
use tenure_core::ruleset::Ruleset;

use super::*;

mod level;
mod network;
mod place;

fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

/// The ruleset of `tenure-core`'s tests. Its bridge makes a segment a road, is scaled below 600
/// and fails at 250. Its paving has a multiple of 800, is scaled below 500 and fails at 100.
fn ruleset() -> Ruleset {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    Ruleset::read_dir(&root.join("../tenure-core/tests/fixtures/ruleset")).unwrap()
}

/// A city being drawn.
#[derive(Default)]
struct Draft(DocumentWriter);

impl Draft {
    fn add<L: Layer>(&mut self, id: Id, record: L::Record) {
        let feature = Feature {
            id,
            status: Status::Canon,
            external: None,
            record,
        };
        self.0.add::<L>(&feature).unwrap();
    }

    fn node(&mut self, name: &str, x: i32, y: i32) {
        let at = Point::new(x, y);
        self.add::<StreetNode>(id(name), StreetNodeRecord { gate: None, at });
    }

    /// Adds a segment of the kind `kind` between two nodes.
    fn street(&mut self, name: &str, from: &str, to: &str, kind: &str) {
        self.street_through(name, from, to, kind, Vec::new());
    }

    fn street_through(&mut self, name: &str, from: &str, to: &str, kind: &str, via: Vec<Point>) {
        let record = StreetSegmentRecord {
            from: id(from),
            to: id(to),
            kind: id(kind),
            works: Vec::new(),
            rank: None,
            width: 40,
            via,
        };
        self.add::<StreetSegment>(id(name), record);
    }

    fn finish(self) -> PhysicalLayers {
        let files = self.0.finish().unwrap();
        let mut document = ParsedDocument::from_files(files, &PHYSICAL_LAYERS).unwrap();
        PhysicalLayers::load(&mut document).unwrap()
    }
}

/// An open segment on land, in the lowest band, without works.
const OPEN: SegmentState = SegmentState {
    way: Way::Land,
    works: 1000,
    carried: false,
    band: Band::Free,
};

/// Level ground, 10 km on a side.
fn level_ground() -> HeightGrid {
    let plane = Rect::new(Point::new(0, 0), Point::new(100_000, 100_000));
    HeightGrid::flat(plane, 0).unwrap()
}

/// The foot network of a city on level ground, with the state that `state` gives the segment of
/// each name.
fn network_with(city: &PhysicalLayers, state: impl Fn(&str) -> SegmentState) -> Network {
    let segments = &city.streets.segments;
    let state = |segment| state(segments.id(segment).unwrap().as_str());
    Network::foot(&city.streets, &level_ground(), state)
}

/// The foot network of a city on level ground, with every segment open.
fn network(city: &PhysicalLayers) -> Network {
    network_with(city, |_| OPEN)
}
