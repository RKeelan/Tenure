//! The limits and ordering of streets.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use super::*;
use crate::layers::{Layers, Node, Road, Span};

fn node(id: &str, x: f64, y: f64) -> Node {
    Node {
        id: id.into(),
        at: [x, y],
    }
}

fn road(id: &str, from: &str, to: &str) -> Road {
    Road {
        id: id.into(),
        from: from.into(),
        to: to.into(),
        width: 20.0,
        via: Vec::new(),
        works: Vec::new(),
        surveyed: false,
    }
}

#[test]
fn a_street_continues_along_the_first_of_two_equal_turns() {
    // At these lengths both cosines round to one, but their sines are distinct.
    let mut layers = Layers {
        street_nodes: vec![
            node("a", -100.0, 0.0),
            node("b", 0.0, 0.0),
            node("c", 1e9, 1.0),
            node("d", 1e9, -2.0),
        ],
        street_segments: vec![
            road("in", "a", "b"),
            road("z", "b", "c"),
            road("a", "d", "b"),
        ],
        ..Layers::default()
    };
    for turn in [1e-9, 2e-9] {
        let lines = Lines::new(&layers, &mut Effort::default()).unwrap();
        let line = lines.line("in").unwrap();
        assert_eq!(line.outside(80.0, 2.0), turn);
        assert_eq!(line.outside(79.0, 2.0), 0.0);
        layers.street_segments.swap(1, 2);
    }
}

#[test]
fn the_last_node_and_street_with_a_name_supply_its_geometry() {
    let mut street = road("lane", "a", "b");
    street.via = vec![[0.0, 0.0], [4.0, 4.0], [4.0, 4.0]];
    let mut layers = Layers {
        street_nodes: vec![
            node("a", 5.0, 5.0),
            node("b", 8.0, 8.0),
            node("a", 0.0, 0.0),
        ],
        street_segments: vec![road("lane", "b", "a"), street],
        ..Layers::default()
    };
    let lines = Lines::new(&layers, &mut Effort::default()).unwrap();
    let pieces = lines.pieces("lane").unwrap();
    assert_eq!(pieces.len(), 2);
    assert_eq!(pieces[0].a, [0.0; 2]);
    assert_eq!(pieces[1].b, [0.8; 2]);
    // Round the length of each run before adding it to the offset.
    assert_eq!(pieces[1].to, 12.0);
    layers.street_segments[0].from = "missing".to_owned();
    let err = Lines::new(&layers, &mut Effort::default()).err().unwrap();
    assert_eq!(err.to_string(), "Unknown feature missing");
}

#[test]
fn the_work_at_a_junction_depends_on_how_many_streets_meet_there() {
    let mut layers = Layers {
        street_nodes: vec![node("a", 0.0, 0.0), node("b", 100.0, 0.0)],
        street_segments: (0..50).map(|i| road(&i.to_string(), "a", "b")).collect(),
        ..Layers::default()
    };
    let err = Lines::new(&layers, &mut Effort::left(80_000))
        .err()
        .unwrap();
    assert_eq!(err.to_string(), "Too much in the town to lay out");
    for (i, r) in layers.street_segments.iter_mut().enumerate() {
        let a = node(&format!("a{i}"), 0.0, i as f64);
        let b = node(&format!("b{i}"), 100.0, i as f64);
        r.from.clone_from(&a.id);
        r.to.clone_from(&b.id);
        layers.street_nodes.extend([a, b]);
    }
    let mut effort = Effort::left(80_000);
    let lines = Lines::new(&layers, &mut effort).unwrap();
    assert!(effort.held() > 0);
    lines.release(&mut effort);
    assert_eq!(effort.held(), 0);
}

#[test]
fn the_lots_that_share_a_street_pay_for_their_own_searches() {
    let mut lane = road("lane", "a", "b");
    lane.via = (1..100).map(|i| [i as f64 * 10.0, 0.0]).collect();
    let mut layers = Layers {
        street_nodes: vec![node("a", 0.0, 0.0), node("b", 1000.0, 0.0)],
        street_segments: vec![lane],
        ..Layers::default()
    };
    let plot = [[0.0, 1.0], [4.0, 1.0], [4.0, 10.0], [0.0, 10.0]];
    let claim = Span {
        along: "lane".into(),
        from: 0.0,
        to: 40.0,
        side: StopSide::Left,
    };
    let lines = Lines::new(&layers, &mut Effort::default()).unwrap();
    let line = lines.line("lane").unwrap();
    let err = line
        .fronts(&plot, &claim, &mut Effort::left(50_000))
        .unwrap_err();
    assert_eq!(err.to_string(), "Too much in the town to lay out");
    layers.street_segments[0].via.clear();
    let lines = Lines::new(&layers, &mut Effort::default()).unwrap();
    let line = lines.line("lane").unwrap();
    let fronts = line
        .fronts(&plot, &claim, &mut Effort::left(50_000))
        .unwrap();
    assert_eq!(fronts.len(), 1);
    assert_eq!(fronts[0].hi, 4.0);
}
