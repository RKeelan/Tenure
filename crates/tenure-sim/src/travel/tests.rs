//! Tests of travel, on small cities whose distances are worked out by hand.

use std::path::PathBuf;

use tenure_core::document::{DocumentWriter, Feature, Id, Layer, ParsedDocument, Status};
use tenure_core::geom::{Point, Rect};
use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::streets::{
    StreetNode, StreetNodeRecord, StreetSegment, StreetSegmentRecord,
};
use tenure_core::layers::{PHYSICAL_LAYERS, PhysicalLayers};
use tenure_core::plane::Plane;
use tenure_core::ruleset::Ruleset;

use super::*;

mod accuracy;
mod carriage;
mod compass;
mod facilities;
mod giving;
mod kinds;
mod level;
mod levy;
mod network;
mod place;
mod runner;
mod search;
mod tables;
mod trip;
mod zones;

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

/// An open segment on land that carts can use, of the first kind of leg, in the lowest band, without
/// works.
const OPEN: SegmentState = SegmentState {
    way: Way::Land,
    leg: 0,
    carts: true,
    works: 1000,
    carried: false,
    band: Band::Free,
};

/// The plane of a city 10 km on a side.
fn plane() -> Plane {
    Plane::around(Rect::new(Point::new(0, 0), Point::new(100_000, 100_000))).unwrap()
}

/// Level ground, as far as the bounds of the city.
fn level_ground() -> HeightGrid {
    HeightGrid::flat(plane().bounds(), 0).unwrap()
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

/// Adds a row of `count` nodes from west to east, 16 m apart, with a street between each two, all
/// named for `row` and numbered from 0.
fn add_row(draft: &mut Draft, row: &str, count: i32, y: i32) {
    for n in 0..count {
        draft.node(&format!("{row}-{n:03}"), 160 * n, y);
        if n > 0 {
            let (from, to) = (format!("{row}-{:03}", n - 1), format!("{row}-{n:03}"));
            draft.street(&format!("street-{row}-{n:03}"), &from, &to, "road");
        }
    }
}

/// One street of 600 nodes, 16 m apart.
fn long_street() -> PhysicalLayers {
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 600, 0);
    draft.finish()
}

/// Two streets of 300 nodes, 16 m apart, on the banks of a river 30 m wide, with one bridge, at
/// their western ends.
fn river() -> PhysicalLayers {
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 300, 0);
    add_row(&mut draft, "b", 300, 300);
    draft.street("bridge", "a-000", "b-000", "road");
    draft.finish()
}

/// A square grid of `side` × `side` nodes, 50 m apart, whose segments along the rows come first.
fn grid(side: i32) -> PhysicalLayers {
    let mut draft = Draft::default();
    let name = |x: i32, y: i32| format!("n-{y:02}-{x:02}");
    for y in 0..side {
        for x in 0..side {
            draft.node(&name(x, y), 500 * x, 500 * y);
            if x > 0 {
                draft.street(
                    &format!("e-{y:02}-{x:02}"),
                    &name(x - 1, y),
                    &name(x, y),
                    "road",
                );
            }
            if y > 0 {
                draft.street(
                    &format!("s-{y:02}-{x:02}"),
                    &name(x, y - 1),
                    &name(x, y),
                    "road",
                );
            }
        }
    }
    draft.finish()
}

/// The travel tables of a city on level ground, with every segment open.
fn travel(city: &PhysicalLayers) -> TravelTables {
    TravelTables::new(network(city), &plane(), None)
}

/// The place of a node.
fn at_node(city: &PhysicalLayers, travel: &TravelTables, name: &str) -> Place {
    let node = city.streets.nodes.handle(name).unwrap();
    travel.network().node_place(node).unwrap()
}
