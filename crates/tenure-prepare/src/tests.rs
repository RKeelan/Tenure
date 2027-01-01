//! The limits, which the client's functions don't have

use std::collections::BTreeMap;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, edge, inside, unit};
use tenure_buildings::site::{CourtFace, Site};
use tenure_town::town;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::access::{Bounds, Contact, POST, Well, bounds, distance, meeting, obstruction, strip};
use crate::align::{Comparisons, align};
use crate::effort::Effort;
use crate::fences::{lay_fences, openings};
use crate::index::{Facing, Index};
use crate::lanes::lay_lanes;
use crate::layers::{Layers, Parcel, Route, Structure, check_parcels};
use crate::lots::classify;
use crate::outdoors::Outdoors;
use crate::plot::plot_of;
use crate::routes::lay_routes;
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
        ..Layers::default()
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
            ..Route::default()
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
    let many = |lots| check_parcels(&vec![surveyed(4_000); lots]);
    assert!(many(400).is_ok());
    let message = many(401).unwrap_err().to_string();
    assert_eq!(message, "Too many surveyed points");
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
    assert!(Comparisons::default().count(2, u64::MAX / 2 + 2).is_err());
    assert!(Effort::left(5_000_000_000).compare(15_000_000, 1).is_err());
    assert!(Effort::left(5_000_000_000).cross(35_000_000, 1).is_err());
    assert!(Effort::default().spend(2, u64::MAX / 2 + 2).is_err());
}

/// The work to check one strip exceeds 32 bits, even before counting the other fourteen.
#[test]
fn a_path_past_many_buildings_exceeds_the_limit_on_every_platform() {
    let site = Site {
        ring: vec![[0.0, 0.0]; 1_000],
        ..Site::default()
    };
    let sites = std::iter::repeat_n(&site, 12_272);
    let reach = bounds(&site.ring, 1.0);
    assert!(Effort::default().pass(15, &reach, sites, 0).is_err());
}

/// The boxes of the divisions cover a gap between two rows, but none of the boxes inside do.
#[test]
fn a_search_counts_boxes_even_when_it_finds_nothing() {
    let boxes = (0..1_024).map(|i| {
        let x = f64::from(i);
        let y = if i % 2 == 0 { -10.0 } else { 10.0 };
        bounds(&[[x - 2_000.0, y], [x + 2_000.0, y]], 0.0)
    });
    let tree = Tree::new(boxes);
    let gap = boxed(0.0);
    let found = tree.near(&gap);
    assert!(found.places.is_empty());
    assert_eq!(found.tested, 1_024 + 255);
    assert!(Effort::left(5_000).search(&tree, &gap).is_err());
    assert!(Effort::left(5_000).about(&tree, &gap).is_err());
    assert!(Effort::left(5_000).search(&tree, &boxed(4_000.0)).is_ok());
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
            assert_eq!(tree.near(near).places, scan.collect::<Vec<_>>());
        }
    }
}

/// The rule for the nearest lot, without a search
fn nearest(point: Point, parcels: &[town::Parcel]) -> Point {
    let (mut best, mut axis) = (f64::INFINITY, [1.0, 0.0]);
    for town::Parcel { ring, .. } in parcels {
        let apart = if inside(ring, point, true) {
            0.0
        } else {
            distance(point, ring)
        };
        // A lot without a distance passes too.
        if apart > best - 1e-3 {
            continue;
        }
        (best, axis) = (apart, unit(edge(ring, 0)));
    }
    axis
}

#[test]
fn a_well_faces_as_the_nearest_lot_does() {
    // Each lot is turned by its own angle. Many of them are less than a millimetre nearer than others.
    let mut parcels: Vec<_> = (0..60_u32)
        .map(|i| {
            let n = f64::from(i);
            let [x, y] = [f64::from(i % 8) * 30.0, f64::from(i / 8) * 30.0];
            let [c, s] = unit([40.0, n + 1.0]);
            let off = f64::from(i * 7 % 13) * 0.0004;
            let corners = [[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 9.0]];
            let ring = corners.map(|[u, v]| [x + off + u * c - v * s, y + u * s + v * c]);
            parcel(ring.to_vec())
        })
        .collect();
    let wells: Vec<Point> = (0..400_u32)
        .map(|i| [i * 37 % 263, i * 53 % 271].map(f64::from))
        .chain([[-4e3, 70.0], [3e10, 0.0], [20.0, 1e5]])
        .collect();
    let check = |parcels: &[town::Parcel]| {
        let facing = Facing::new(parcels).unwrap();
        for &well in &wells {
            let axis = facing.axis(well, &mut Effort::default()).unwrap();
            assert_eq!(axis, nearest(well, parcels), "{well:?}");
        }
    };
    check(&parcels);
    // Lots that each touch a circle round the first well, a little nearer each time
    for from in [5.0, 16.0035] {
        let round = |i: u32| {
            let r = from - f64::from(i) * 0.0007;
            parcel(vec![[r, -1.0], [r + 1.0, f64::from(i)], [r, 1.0]])
        };
        check(&(0..10).map(round).collect::<Vec<_>>());
        check(&(0..10).rev().map(round).collect::<Vec<_>>());
    }
    // The first two are nearer to the well along either axis, and the last in a straight line.
    let corner = |x: f64, y: f64| parcel(vec![[x, y], [x + 1.0, y + x], [x, y + 1.0]]);
    let lots = [[12.1, 12.1], [14.0, 14.0], [16.5, -0.5]];
    check(&lots.map(|[x, y]| corner(x, y)));
    check(&[]);
    // A lot with a corner twice has no distance from a well outside it.
    for place in [20, 59] {
        let first = parcels[place].ring[0];
        parcels[place].ring.insert(0, first);
        parcels[place].ring.rotate_left(1);
        check(&parcels);
    }
    let empty = Facing::new(&[parcel(vec![])]).err().unwrap();
    assert_eq!(empty.to_string(), "Lot without an outline");
}

#[test]
fn a_region_holds_every_point_in_it() {
    let slanted = vec![[3.0, 1.0], [10.9, 4.0], [4.9, 20.6], [-3.1, 17.6]];
    let steep = vec![[0.0, 0.0], [0.3, 0.1], [0.2, 0.4], [-0.1, 0.2]];
    let square = vec![[3.0, 1.0], [12.0, 1.0], [12.0, 21.0], [3.0, 21.0]];
    for (ring, simple) in [(slanted, true), (square, true), (steep, false)] {
        let plot = plot_of(&ring, unit(edge(&ring, 0)));
        let Some(plot) = plot else {
            assert!(!simple);
            continue;
        };
        let (along, across) = ([-3.0, 9.0], [-1.5, 4.0]);
        let region = plot.region(along, across);
        assert_eq!(region.is_some(), simple);
        for i in 0..900 {
            let p = [f64::from(i % 30) - 15.0, f64::from(i / 30) - 15.0];
            let [u, v] = [plot.u(p), plot.v(p)];
            let within = u > along[0] && u < along[1] && v < across[1];
            if let Some(region) = region {
                assert!(!within || v < across[0] || region.holds(p), "{p:?}");
            }
            let point = bounds(&[p], 0.0);
            let near = |n: f64| [n - 0.01, n + 0.01];
            let small = plot.region(near(u), near(v));
            assert!(small.map_or(!simple, |region| region.holds(p)));
            assert!(plot.could_hold(&point, near(u), v + 0.01));
            assert!(!within || plot.could_hold(&point, along, across[1]));
            // A box with the point in a corner, and one with it in the middle
            let near = bounds(&[p, [p[0] + 40.0, p[1] - 70.0]], 0.0);
            assert!(!within || plot.could_hold(&near, along, across[1]));
            assert!(!within || plot.could_hold(&bounds(&[p], 50.0), along, across[1]));
        }
        if plot.region(along, across).is_some() && ring[0][1] == ring[1][1] {
            let far = bounds(&[[90.0, 5.0]], 1.0);
            assert!(!plot.could_hold(&far, along, across[1]));
        }
    }
}

fn parcel(ring: Vec<Point>) -> town::Parcel {
    town::Parcel {
        id: String::new(),
        ring,
        structures: Vec::new(),
        purpose: String::new(),
        access: Vec::new(),
        routes: Vec::new(),
        establishments: Vec::new(),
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
        result.map(|_| works.len()).map_err(|e| e.to_string())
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

#[test]
fn cuts_count_even_if_a_later_pond_covers_the_patch() {
    let patch = [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]];
    let mut ponds: Vec<_> = (1..=20)
        .map(|i| {
            let x = f64::from(i) * 4.0;
            vec![[x, 1.0], [x + 1.0, 1.0], [x, 2.0]]
        })
        .collect();
    ponds.push(vec![[-1.0, -1.0], [210.0, -1.0], [-1.0, 210.0]]);
    let cover = |ponds: &[Vec<Point>]| {
        Outdoors::new(&mut Vec::new(), 0, ponds)
            .cover("earth", &patch, 0.0, &mut Effort::left(50_000))
            .map_err(|e| e.to_string())
    };
    assert_eq!(
        cover(&ponds),
        Err("Too much in the town to lay out".to_owned())
    );
    // When the large pond comes first, no small pond has anything left to cut.
    ponds.reverse();
    assert_eq!(cover(&ponds), Ok(0));
}

/// Lays out the lots of a town in metres, given what is on record of them, and counts the works.
fn lay_out(surveys: &[Parcel], sites: Vec<Site>, wells: &[Well]) -> Result<usize, Failure> {
    lay_out_within(&mut Effort::default(), surveys, sites, wells)
}

fn lay_out_within(
    effort: &mut Effort,
    surveys: &[Parcel],
    mut sites: Vec<Site>,
    wells: &[Well],
) -> Result<usize, Failure> {
    let parcels = surveys.iter().map(|survey| town::Parcel {
        id: survey.id.clone(),
        structures: sites.iter().map(|site| site.id.clone()).collect(),
        ..parcel(survey.ring.iter().map(|p| p.map(|n| n / 10.0)).collect())
    });
    let layers = Layers {
        parcels: surveys.to_vec(),
        ..Layers::default()
    };
    let fences = layers.surveyed_fences();
    let index = Index::new(&sites, wells, &fences)?;
    let (mut works, mut notices) = (Vec::new(), Vec::new());
    let mut outdoors = Outdoors::new(&mut works, 0, &[]);
    let mut lots = classify(
        parcels.collect(),
        surveys,
        &sites,
        &index,
        &BTreeMap::new(),
        effort,
    )?;
    let lanes = lay_lanes(&mut lots, &sites, &index, effort)?;
    let paths = lay_routes(
        &mut lots,
        &lanes,
        &mut sites,
        &index,
        &mut outdoors,
        &mut notices,
        effort,
    )?;
    lay_fences(
        &lots,
        &sites,
        &index,
        &paths,
        &mut outdoors,
        &mut notices,
        effort,
    )?;
    Ok(works.len())
}

fn message(result: Result<usize, Failure>) -> String {
    result.unwrap_err().to_string()
}

#[test]
fn a_layout_has_limits_of_wells_and_corners() {
    let square = vec![[0.0, 0.0], [90.0, 0.0], [90.0, 90.0], [0.0, 90.0]];
    let site = |ring| Site {
        ring,
        ..Site::default()
    };
    let well = Well {
        id: String::new(),
        point: [50.0, 50.0],
        axis: [1.0, 0.0],
    };
    let town = |ring, footprint, wells| {
        let wells = vec![well.clone(); wells];
        message(lay_out(&[lot(ring)], vec![site(footprint)], &wells))
    };
    let long = vec![[0.0, 0.0]; 1_001];
    assert_eq!(
        town(square.clone(), square.clone(), 240_001),
        "Too many wells"
    );
    let buildings = vec![Site::default(); 240_001];
    let result = lay_out(&[lot(square.clone())], buildings, &[]);
    assert_eq!(message(result), "Too many buildings");
    let corners = "Too many corners in an outline";
    assert_eq!(town(square.clone(), long.clone(), 0), corners);
    assert_eq!(town(long, square.clone(), 0), corners);
    let nothing = "Building without an outline";
    assert_eq!(town(square.clone(), vec![], 0), nothing);
    assert_eq!(town(vec![], square, 0), "Lot without an outline");
    // Classification checks every outline before laying even the first lot's routes.
    let first = Parcel {
        routes: vec![Route {
            path: vec![[1.0, 1.0]],
            ..Route::default()
        }],
        ..lot(vec![[0.0, 0.0], [90.0, 0.0], [90.0, 90.0]])
    };
    let empty = lot(vec![[0.0, 0.0]; 3]);
    assert_eq!(
        message(lay_out(&[first, empty], vec![], &[])),
        "Lot without an outline"
    );
}

/// Laying out the town would take far too long, so it is refused first.
#[test]
fn a_layout_has_a_limit_of_work() {
    let too_much = "Too much in the town to lay out";
    // A surveyed path of 9,000 points, in a lot and past a house with 1,000 corners each
    let ring = comb(250, 9.0);
    let house = Site {
        id: "house".to_owned(),
        ring: ring.clone(),
        ..Site::default()
    };
    let path = |points| Route {
        structure: house.id.clone(),
        path: vec![[0.0, 0.0]; points],
        ..Route::default()
    };
    let surveyed = |routes| Parcel {
        routes,
        ..lot(ring.iter().map(|p| p.map(|n| n * 10.0)).collect())
    };
    let houses = vec![house.clone(); 20];
    let laid = |routes| message(lay_out(&[surveyed(routes)], houses.clone(), &[]));
    assert_eq!(laid(vec![path(100)]), "/house: Empty path segment");
    assert_eq!(laid(vec![path(9_000)]), too_much);
    // Fences of 200 km and of 200,000 km
    let square = vec![[0.0, 0.0], [90.0, 0.0], [90.0, 90.0], [0.0, 90.0]];
    let fenced = |length| Parcel {
        fences: vec![[[0.0, 0.0], [length, 0.0]]],
        ..lot(square.clone())
    };
    assert_eq!(lay_out(&[fenced(2e6)], vec![], &[]).unwrap(), 100_001);
    assert_eq!(message(lay_out(&[fenced(2e9)], vec![], &[])), too_much);
}

/// The panels of a fence and its end post must all fit before any are placed.
#[test]
fn fences_have_a_separate_memory_limit() {
    let too_large = "Too much memory needed to lay out the town";
    let mut effort = Effort::default();
    // Four thousand 9 km fences would fit in the step budget.
    assert_eq!(
        effort.add(4_000 * 4_501).unwrap_err().to_string(),
        too_large
    );
    let fence = Parcel {
        fences: vec![[[0.0, 0.0], [90_000.0, 0.0]]],
        ..lot(vec![[0.0, 0.0], [90.0, 0.0], [90.0, 90.0]])
    };
    let run =
        |effort: &mut Effort| lay_out_within(effort, std::slice::from_ref(&fence), vec![], &[]);
    let mut effort = Effort::default();
    assert_eq!(run(&mut effort).unwrap(), 4_501);
    let bytes = effort.held();
    let mut minimum = Effort::default();
    let empty = lot(fence.ring.clone());
    assert_eq!(
        lay_out_within(&mut minimum, &[empty], vec![], &[]).unwrap(),
        0
    );
    minimum.add(4_501).unwrap();
    assert!(bytes >= minimum.held());
    assert_eq!(message(run(&mut Effort::room_for(bytes - 1))), too_large);
    assert_eq!(run(&mut Effort::room_for(bytes)).unwrap(), 4_501);
}

/// Only the first well with an id can be the end of a route.
#[test]
fn a_route_leads_to_the_first_well_with_its_name() {
    let square =
        |[x, y]: Point, [w, h]: Point| vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
    let house = Site {
        id: "house".to_owned(),
        ring: square([0.0, 0.0], [10.0, 8.0]),
        ..Site::default()
    };
    let survey = Parcel {
        routes: vec![Route {
            structure: house.id.clone(),
            path: vec![[50.0, 80.0], [50.0, 150.0]],
            well: Some("well".to_owned()),
            ..Route::default()
        }],
        ..lot(square([0.0, 0.0], [100.0, 300.0]))
    };
    let well = |y| Well {
        id: "well".to_owned(),
        point: [5.0, y],
        axis: [1.0, 0.0],
    };
    let laid =
        |wells: [Well; 2]| lay_out(std::slice::from_ref(&survey), vec![house.clone()], &wells);
    assert!(laid([well(17.0), well(900.0)]).is_ok());
    let message = message(laid([well(900.0), well(17.0)]));
    assert_eq!(message, "/house: Unreachable well");
}

/// What the lots keep of what is around them takes room, and the wells behind their doors take time.
#[test]
fn the_surroundings_of_lots_are_limited() {
    let square = |size: f64| vec![[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]];
    let too_much = "Too much in the town to lay out";
    let laid = |steps, lots: &[Parcel], sites: &[Site], wells: &[Well]| {
        let effort = &mut Effort::left(steps);
        let result = lay_out_within(effort, lots, sites.to_vec(), wells);
        result.map(|_| ()).map_err(|failure| failure.to_string())
    };
    // Every lot is beside all of the fences.
    let lots = vec![lot(square(90.0)); 10];
    let fences = vec![[[0.0, 0.0], [9.0, 0.0]]; 400];
    let index = Index::new(&[], &[], &fences).unwrap();
    let kept = |bytes| {
        let parcels = lots.iter().map(|lot| parcel(lot.ring.clone())).collect();
        let effort = &mut Effort::room_for(bytes);
        let result = classify(parcels, &lots, &[], &index, &BTreeMap::new(), effort);
        result
            .map(|lots| lots.len())
            .map_err(|failure| failure.to_string())
    };
    let too_large = "Too much memory needed to lay out the town";
    assert_eq!(kept(30_000), Err(too_large.to_owned()));
    assert_eq!(kept(60_000), Ok(10));
    // Each well behind the door is compared with every corner of the lot.
    let house = Site {
        id: "house".to_owned(),
        kind: "house".to_owned(),
        ring: vec![[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]],
        court_faces: vec![CourtFace {
            edge: 2,
            start: 0.0,
            end: 8.0,
            door_only: false,
        }],
        ..Site::default()
    };
    let wells: Vec<_> = (0..2_000)
        .map(|_| Well {
            id: String::new(),
            point: [4.0, 60.0],
            axis: [1.0, 0.0],
        })
        .collect();
    let long: Vec<_> = (0..900)
        .map(|i| [-f64::from(i % 2), 900.0 - f64::from(i)])
        .collect();
    let ring = [vec![[0.0, 0.0], [80.0, 0.0], [80.0, 900.0]], long].concat();
    let houses = [house];
    assert_eq!(
        laid(30_000_000, &[lot(ring)], &houses, &wells),
        Err(too_much.to_owned())
    );
    assert_eq!(
        laid(30_000_000, &[lot(square(900.0))], &houses, &wells),
        Ok(())
    );

    // A hundred houses share every well. Once all the wells are accounted for there is
    // no need to find them again. The first well wins a tie.
    let sites = vec![houses[0].clone(); 100];
    let index = Index::new(&sites, &wells, &[]).unwrap();
    let surveys = [lot(square(600.0))];
    let mut shared = parcel(square(60.0));
    shared.structures.push(houses[0].id.clone());
    let lots = classify(
        vec![shared],
        &surveys,
        &sites,
        &index,
        &BTreeMap::new(),
        &mut Effort::left(3_000_000),
    )
    .unwrap();
    assert_eq!(lots[0].homes.len(), 100);
    assert_eq!(lots[0].well, Some(0));
}

/// The client compares a path with every shape, and finds what the finite sides of one are near.
#[test]
fn a_shape_that_is_not_finite_can_be_in_the_way() {
    let odd = vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [f64::NAN, 4.0]];
    let site = |x: f64| Site {
        ring: vec![[x, 1.0], [x + 2.0, 1.0], [x + 2.0, 3.0], [x, 3.0]],
        ..Site::default()
    };
    let well = |x| Well {
        id: String::new(),
        point: [x, 2.0],
        axis: [1.0, 0.0],
    };
    let (building, broken) = (
        site(3.0),
        Site {
            ring: odd.clone(),
            ..Site::default()
        },
    );
    let crosses = |shape: &[Point], site| obstruction(shape, [site], []);
    assert_eq!(
        obstruction(&odd, [], [&well(2.0)]),
        Some("Path crosses well")
    );
    assert_eq!(crosses(&odd, &building), Some("Path crosses building"));
    assert_eq!(
        crosses(&building.ring, &broken),
        Some("Path crosses building")
    );
    assert_eq!(
        obstruction(&odd, [&site(30.0)], [&well(20.0), &well(f64::NAN)]),
        None
    );

    // A well can be inside such a lot, and a patch inside such a pond.
    let lots = [
        parcel(odd.clone()),
        parcel(vec![[6.0, 0.0], [6.0, 4.0], [9.0, 4.0], [9.0, 0.0]]),
    ];
    let facing = Facing::new(&lots).unwrap();
    let point = [2.0, 2.0];
    assert_eq!(
        facing.axis(point, &mut Effort::default()).unwrap(),
        nearest(point, &lots)
    );
    let ponds = [vec![[0.0, 0.0], [4.0, 4.0], [f64::NAN, 4.0]]];
    let patch = [[-3.0, 1.0], [-2.0, 1.0], [-2.0, 2.0], [-3.0, 2.0]];
    let mut works = Vec::new();
    assert_eq!(
        Outdoors::new(&mut works, 0, &ponds)
            .patch("earth", &patch, 0.0)
            .unwrap(),
        2
    );

    // A tree finds such shapes wherever it looks, and everything for one of them.
    let rings = [site(0.0).ring, odd, site(30.0).ring];
    let tree = Tree::new(rings.iter().map(|ring| bounds(ring, 0.0)));
    assert_eq!(tree.about(&bounds(&site(31.0).ring, 0.0)).places, [1, 2]);
    assert_eq!(tree.near(&bounds(&site(31.0).ring, 0.0)).places, [2]);
    assert_eq!(tree.about(&bounds(&rings[1], 0.0)).places, [0, 1, 2]);
}

/// A path beside a fence doesn't count where another path opens the fence.
#[test]
fn openings_hide_the_paths_beside_a_fence() {
    let fence = [[0.0, 0.0], [40.0, 0.0]];
    let mut hidden = 0;
    for town in 0..200 {
        let paths: Vec<_> = (0..12)
            .map(|i| {
                let i = 12 * town + i;
                let from = f64::from(i * i * 7 % 401) / 10.0;
                let [y, to, end] = if i % 2 == 0 {
                    [0.6, from + f64::from(i * 53 % 89) / 89.0, 0.6]
                } else {
                    [-3.0, from + f64::from(i * 53 % 89) / 10.0, 3.0]
                };
                strip([from, y], [to, end])
            })
            .collect();
        let found = openings(fence, &paths, |_| Ok(true)).unwrap();
        let contacts = paths.iter().filter_map(|path| meeting(path, fence));
        let open: Vec<_> = contacts
            .clone()
            .filter(|c| c.how != Contact::Beside)
            .map(|c| {
                let middle = (c.from + c.to) / 2.0;
                let half = POST.max((c.to - c.from) / 2.0 + 0.06);
                [middle - half, middle + half]
            })
            .collect();
        assert_eq!(found.open, open, "town {town}");
        let beside = contacts.filter(|found| found.how == Contact::Beside);
        let beside: Vec<_> = beside.map(|found| [found.from, found.to]).collect();
        let clear = |[a, b]: &&[f64; 2]| !open.iter().any(|[from, to]| from <= a && to >= b);
        let expected: Vec<_> = beside.iter().filter(clear).copied().collect();
        hidden += beside.len() - expected.len();
        assert_eq!(found.tight, expected, "town {town}");
    }
    assert!(hidden > 100, "{hidden}");
}
