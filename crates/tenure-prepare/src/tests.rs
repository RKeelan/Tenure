//! The limits, which the client's functions don't have

use tenure_buildings::geometry::Point;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::access::Bounds;
use crate::align::{Comparisons, align};
use crate::layers::{Layers, Parcel, Route, Structure};
use crate::outdoors::Outdoors;
use crate::tree::Tree;

/// The outline of a comb with a number of teeth, which has four corners for each and is anticlockwise
fn comb(teeth: usize, height: f64) -> Vec<Point> {
    let n = teeth as f64;
    let mut ring = vec![[0.0, 0.0], [2.0 * n - 1.0, 0.0]];
    for i in (0..teeth).rev() {
        let x = 2.0 * i as f64;
        ring.extend([[x + 1.0, height], [x, height]]);
        if i > 0 {
            ring.extend([[x, 1.0], [x - 1.0, 1.0]]);
        }
    }
    ring
}

fn lot(ring: Vec<Point>) -> Parcel {
    Parcel {
        ring,
        ..Parcel::default()
    }
}

fn building(footprint: Vec<Point>) -> Structure {
    Structure {
        footprint,
        ..Structure::default()
    }
}

/// What is wrong with some layers
fn fault(parcels: Vec<Parcel>, structures: Vec<Structure>) -> Option<String> {
    let mut layers = Layers {
        parcels,
        structures,
    };
    align(&mut layers).err().map(|failure| failure.to_string())
}

#[test]
fn a_town_has_a_limit_of_lots_and_buildings() {
    let lots = |n| vec![Parcel::default(); n];
    let buildings = |n| vec![Structure::default(); n];
    assert_eq!(fault(lots(400_000), buildings(240_000)), None);
    assert_eq!(fault(lots(400_001), vec![]).unwrap(), "Too many lots");
    assert_eq!(
        fault(vec![], buildings(240_001)).unwrap(),
        "Too many buildings"
    );
}

#[test]
fn an_outline_has_a_limit_of_corners() {
    let ring = |n| vec![[0.0, 0.0]; n];
    let message = "Too many corners in an outline";
    assert_eq!(
        fault(vec![lot(ring(1_000))], vec![building(ring(1_000))]),
        None
    );
    assert_eq!(fault(vec![lot(ring(1_001))], vec![]).unwrap(), message);
    assert_eq!(fault(vec![], vec![building(ring(1_001))]).unwrap(), message);
}

#[test]
fn a_lot_has_a_limit_of_surveyed_points() {
    let surveyed = |points| {
        let route = |points| Route {
            path: vec![[0.0, 0.0]; points],
        };
        Parcel {
            routes: vec![route(points), route(4_000)],
            fences: vec![[[0.0, 0.0]; 2]; 1_000],
            ..Parcel::default()
        }
    };
    assert_eq!(fault(vec![surveyed(4_000)], vec![]), None);
    assert_eq!(
        fault(vec![surveyed(4_001)], vec![]).unwrap(),
        "Too many surveyed points in a lot"
    );
}

/// The 1,000 walls of the building are compared with the 1,000 sides of each lot.
#[test]
fn alignment_has_a_limit_of_comparisons() {
    let ring: Vec<Point> = comb(250, 9.0)
        .into_iter()
        .map(|[x, y]| [10.0 * x, 10.0 * y + x])
        .collect();
    let lots = |n| vec![lot(ring.clone()); n];
    assert_eq!(fault(lots(2), vec![building(ring.clone())]), None);
    assert_eq!(
        fault(lots(499), vec![building(ring.clone())]).unwrap(),
        "Too many walls to align"
    );
}

/// The product of the two counts can be too large for a number.
#[test]
fn comparisons_are_counted_without_overflow() {
    let mut comparisons = Comparisons::default();
    assert!(comparisons.count(1_000, 500_000).is_ok());
    assert!(comparisons.count(1, 1).is_err());
    assert!(Comparisons::default().count(2, usize::MAX / 2 + 2).is_err());
}

/// The boxes are of many sizes, some are in one place, and some have a side that isn't a number.
#[test]
fn a_tree_finds_the_boxes_that_a_scan_does() {
    let boxes: Vec<_> = (0..500_u32)
        .map(|i| {
            let [x, y] = [i * 37 % 101, i * 53 % 89].map(f64::from);
            let size = f64::from([1, 2, 5, 40][i as usize % 4]);
            Bounds {
                west: if i % 50 == 7 { f64::NAN } else { x },
                east: x + size,
                south: y,
                north: y + size,
            }
        })
        .chain([boxed(7.0); 20])
        .collect();
    for n in [0, 1, 8, 9, 520] {
        let tree = Tree::new(boxes[..n].iter().copied());
        for near in &boxes {
            let scan = (0..n).filter(|&i| boxes[i].meet(near));
            assert_eq!(tree.near(near), scan.collect::<Vec<_>>());
        }
    }
}

fn boxed(x: f64) -> Bounds {
    Bounds {
        west: x,
        east: x + 3.0,
        south: x,
        north: x + 3.0,
    }
}

#[test]
fn a_patch_has_limits() {
    let patch = |ring: &[Point], ponds: &[Vec<Point>]| {
        let mut works = Vec::new();
        let result = Outdoors::new(&mut works, 0, ponds).patch("mud", ring, 0.0);
        result.map(|()| works.len()).map_err(|e| e.to_string())
    };
    let square = |size: f64| vec![[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]];
    let long = vec![[0.0, 0.0]; 1_001];
    let message = Err("Too many corners in an outline".to_owned());
    assert_eq!(patch(&long, &[]), message);
    assert_eq!(patch(&square(9.0), std::slice::from_ref(&long)), message);
    // Ponds that are apart from the patch don't count.
    let ponds = |n| vec![square(1.0); n];
    let apart = [[20.0, 0.0], [30.0, 0.0], [30.0, 9.0]];
    assert_eq!(patch(&apart, &ponds(251)), Ok(1));
    assert_eq!(patch(&square(9.0), &ponds(250)).map(|_| ()), Ok(()));
    assert_eq!(
        patch(&square(9.0), &ponds(251)),
        Err("Too many corners of ponds in a patch".to_owned())
    );
    // The teeth of one comb cross those of the other.
    let across: Vec<Point> = comb(100, 199.0)
        .into_iter()
        .map(|[x, y]| [199.0 - y, x])
        .collect();
    assert_eq!(
        patch(&comb(100, 199.0), &[across]),
        Err("Too many pieces of a patch".to_owned())
    );
}
